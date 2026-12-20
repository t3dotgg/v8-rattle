// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-generator.cc, src/interpreter/bytecode-generator.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_callbacks::JitCodeEvent;
use crate::include::v8_extension::Extension_vtable;
use crate::include::v8_local_handle::Local;
use crate::include::v8_template::FunctionTemplate;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_PrototypeAssignments;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_ContextScope_0, __optional_move_base_CurrentScope_0,
    __optional_move_base_HoleCheckElisionScope_0,
};
use crate::lib::__split_buffer::__Cr___split_buffer_03b59;
use crate::lib::__tree::{
    __tree_const_iterator_e3e2, __tree_const_iterator_e8ab, __tree_const_iterator_feec, __tree_node_11e7,
    __tree_node_73e4, __tree_node_c9a1,
};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_108e, vector_27de, vector_FunctionLiteral_ptr, vector_i32};
use crate::lib::map::{
    __Cr_op_eq_T_T_70eaf, __Cr_op_ne_T_T_02a41, __map_const_iterator, map_40e3, map_acea, map_i32_CaseClause_ptr,
};
use crate::lib::tuple::tuple_SlotKind_i32_const_void_ptr;
use crate::src::api::api::Utils;
use crate::src::ast::ast::{
    ArrayLiteral, ArrayLiteralBoilerplateBuilder, AssignType, Assignment, AstNode, AstVisitor, AutoAccessorGetterBody,
    AutoAccessorInfo, AutoAccessorSetterBody, Await, BinaryOperation, Block, BreakStatement, BreakableStatement, Call,
    CallBase, CallNew, CallRuntime, CaseClause, ClassLiteral, ClassLiteralProperty, ClassLiteralStaticElement,
    CompareOperation, CompoundAssignment, Conditional, ConditionalChain, ContinueStatement, CountOperation,
    DebuggerStatement, Declaration, DoWhileStatement, EmptyParentheses, EmptyStatement, Expression,
    ExpressionStatement, ForEachStatement, ForInStatement, ForOfStatement, ForStatement, FunctionDeclaration,
    FunctionLiteral, GetTemplateObject, HoleCheckMode, IfStatement, ImportCallExpression,
    InitializeClassMembersStatement, InitializeClassStaticElementsStatement, IterationStatement, IteratorType,
    KEYED_PROPERTY, KEYED_SUPER_PROPERTY, Literal, LiteralProperty, NAMED_PROPERTY, NAMED_SUPER_PROPERTY, NON_PROPERTY,
    NaryOperation, NativeFunctionLiteral, ObjectLiteral, ObjectLiteralBoilerplateBuilder, ObjectLiteralProperty,
    OptionalChain, PRIVATE_DEBUG_DYNAMIC, PRIVATE_GETTER_AND_SETTER, PRIVATE_GETTER_ONLY, PRIVATE_METHOD,
    PRIVATE_SETTER_ONLY, Property, RegExpLiteral, ReturnStatement, SloppyBlockFunctionStatement, Spread, Statement,
    SuperCallForwardArgs, SuperCallReference, SuperPropertyReference, Suspend, SwitchStatement, TemplateLiteral,
    ThisExpression, Throw, TryCatchStatement, TryFinallyStatement, UnaryOperation, VariableDeclaration, VariableProxy,
    WhileStatement, WithStatement, Yield, YieldStar, hole_check_mode, iterator_type,
};
use crate::src::ast::ast_source_ranges::{SourceRangeKind, source_range_kind};
use crate::src::ast::ast_value_factory::{AstRawString, AstStringConstants};
use crate::src::ast::modules::{SourceTextModuleDescriptor, SourceTextModuleDescriptor_Entry};
use crate::src::ast::scopes::{ClassScope, ClassScope_HeritageParsingScope, DeclarationScope, ModuleScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::flags::Flags;
use crate::src::base::hashmap::{TemplateHashMap, TemplateHashMap_Iterator_};
use crate::src::base::logging::{
    CmpLTImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_f7a63,
    base_CmpEQImpl_T_T_424_ff5e1,
};
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBase_Iterator_};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::builtins::builtins_constructor::ConstructorBuiltins;
use crate::src::codegen::compiler::Compiler;
use crate::src::codegen::handler_table::{HandlerTable, HandlerTable_CatchPrediction};
use crate::src::codegen::unoptimized_compilation_info::UnoptimizedCompilationInfo;
use crate::src::common::globals::{
    AllocationHint, CONTEXT, ContextMode, EVAL_SCOPE, FUNCTION_SCOPE, IsImmutableLexicalVariableMode,
    IsPrivateMethodOrAccessorVariableMode, JSParameterCount, LOCAL, LOOKUP, LanguageMode, LookupHoistingMode, MODULE,
    PARAMETER, REPL_GLOBAL, TypeofMode, UNALLOCATED, VariableMode, add_string_constant_and_internalize_variant,
    allocation_type, context_mode, create_arguments_type, define_keyed_own_property_flag,
    define_keyed_own_property_in_literal_flag, is_strict, kAcquireLoad, kDontAdaptArgumentsSentinel,
    kFeedbackIsEmbedded, kNoSourcePosition, kNotAssigned, kReleaseStore, language_mode, lookup_hoisting_mode,
    typeof_mode, variable_mode,
};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher;
use crate::src::copies::base::iterator::IterateWithoutFirst_ZoneVector_Entry;
use crate::src::copies::base::logging::CmpEQImpl_Scope_ptr_DeclarationScope_ptr;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_c0e0;
use crate::src::copies::lib::tuple::make_tuple_SlotKind_ref_5606;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, indirect_handle_Isolate_ptr, indirect_handle_LocalIsolate_ptr};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::parked_scope::UnparkedScopeIfOnBackground;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::interpreter::block_coverage_builder::BlockCoverageBuilder;
use crate::src::interpreter::bytecode_array_builder::{
    BytecodeArrayBuilder, BytecodeArrayBuilder_NilValue, BytecodeArrayBuilder_ToBooleanMode, ThrowTrackingScope,
    bytecode_array_builder_to_boolean_mode,
};
use crate::src::interpreter::bytecode_flags_and_tokens::{
    CreateArrayLiteralFlags, CreateClosureFlags, CreateObjectLiteralFlags, ResolveEvalFlags, TestTypeOfFlags,
    TestTypeOfFlags_LiteralFlag, test_type_of_flags_literal_flag, try_finally_continuation_token,
};
use crate::src::interpreter::bytecode_jump_table::BytecodeJumpTable;
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLabels};
use crate::src::interpreter::bytecode_register::{Register, RegisterList};
use crate::src::interpreter::bytecode_register_allocator::BytecodeRegisterAllocator;
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer;
use crate::src::interpreter::bytecode_source_info::BytecodeSourceInfo;
use crate::src::interpreter::control_flow_builders::{
    BlockBuilder, BreakableControlFlowBuilder, ConditionalChainControlFlowBuilder, ConditionalControlFlowBuilder,
    LoopBuilder, SwitchBuilder, TryCatchBuilder, TryFinallyBuilder,
};
use crate::src::interpreter::prototype_assignment_sequence_builder::ProtoAssignmentSeqBuilder;
use crate::src::logging::local_logger::LocalLogger;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::contexts::Context;
use crate::src::objects::debug_objects::CoverageInfo;
use crate::src::objects::feedback_vector::{FeedbackVector, FeedbackVectorSpec, SharedFeedbackSlot, feedback_slot_kind};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, WeakFixedArray, kDefaultMode};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::function_kind::{
    FunctionKind, IsAsyncFunction, IsAsyncGeneratorFunction, IsBaseConstructor, IsDefaultConstructor,
    IsDerivedConstructor, IsModuleWithTopLevelAwait, IsResumableFunction, function_kind,
};
use crate::src::objects::js_disposable_stack::disposable_stack_resources_type;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::literal_objects::{ArrayBoilerplateDescription, ClassBoilerplate, ObjectBoilerplateDescription};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::NONE;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::{
    MakeWeak, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Smi, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::MaybeObject;
use crate::src::parsing::scanner::Utf16CharacterStream_vtable;
use crate::src::parsing::token::{Token, Token_Value};
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::{FeedbackSlot, GetCurrentStackPosition};
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy, ZoneObject};
use crate::src::zone::zone_containers::{
    ZoneMap_0ae1, ZoneVector, ZoneVector_011a, ZoneVector_04d5, ZoneVector_379b, ZoneVector_8bb0, ZoneVector_b0f7,
    ZoneVector_pair_Call_ptr_Scope_ptr, ZoneVector_pair_ClassLiteral_ptr_usize,
    ZoneVector_pair_FunctionLiteral_ptr_usize, ZoneVector_pair_GetTemplateObject_ptr_usize,
};
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, flat_hash_set_edcb};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::container_internal_raw_hash_set_60269;

/// Scoped class tracking context objects created by the visitor. Represents
/// mutations of the context chain within the function body, allowing pushing and
/// popping of the current {context_register} during visitation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ContextScope {
    pub generator_: *mut BytecodeGenerator,
    pub scope_: *mut Scope,
    pub outer_: *mut BytecodeGenerator_ContextScope,
    pub register_: Register,
    pub depth_: i32,
}

impl rt::Destroy for BytecodeGenerator_ContextScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_ContextScope) { BytecodeGenerator_ContextScope::dtor(this) }
}

impl BytecodeGenerator_ContextScope {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        generator: *mut BytecodeGenerator,
        scope: *mut Scope,
        mut outer_context_reg: Register,
    ) {
        (*this).generator_ = generator;
        (*this).scope_ = scope;
        (*this).outer_ = BytecodeGenerator::execution_context((*this).generator_);
        (*this).register_ = Register::current_context();
        (*this).depth_ = 0;
        if !(*this).outer_.is_null() {
            (*this).depth_ = (*(*this).outer_).depth_.wrapping_add(1);
            // Push the outer context into a new context register.
            if !outer_context_reg.is_valid() {
                outer_context_reg =
                    BytecodeRegisterAllocator::NewRegister(BytecodeGenerator::register_allocator((*this).generator_));
            }
            Self::set_register((*this).outer_, outer_context_reg);
            BytecodeArrayBuilder::PushContext(BytecodeGenerator::builder((*this).generator_), outer_context_reg);
        }
        BytecodeGenerator::set_execution_context((*this).generator_, this);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).outer_.is_null() {
            BytecodeArrayBuilder::PopContext(BytecodeGenerator::builder((*this).generator_), Self::reg((*this).outer_));
            Self::set_register((*this).outer_, (*this).register_);
        }
        BytecodeGenerator::set_execution_context((*this).generator_, (*this).outer_);
    }

    /// Returns the depth of the given |scope| for the current execution context.
    #[inline]
    pub unsafe fn ContextChainDepth(this: *mut Self, scope: *mut Scope) -> i32 {
        Scope::ContextChainLength((*this).scope_, scope)
    }

    /// Returns the execution context at |depth| in the current context chain if it
    /// is a function local execution context, otherwise returns nullptr.
    #[inline]
    pub unsafe fn Previous(this: *mut Self, depth: i32) -> *mut Self {
        if depth > (*this).depth_ {
            return std::ptr::null_mut::<Self>();
        }
        let mut previous = this;
        let mut i = depth;
        while i > 0 {
            previous = (*previous).outer_;
            i = i.wrapping_sub(1);
        }
        previous
    }

    #[inline]
    pub unsafe fn reg(this: *const Self) -> Register { (*this).register_ }

    #[inline]
    pub unsafe fn set_register(this: *mut Self, reg: Register) { (*this).register_ = reg; }
}

/// Scoped class for tracking control statements entered by the
/// visitor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ControlScope_vtable {
    pub Execute: unsafe fn(
        *mut BytecodeGenerator_ControlScope,
        BytecodeGenerator_ControlScope_Command,
        *mut Statement,
        i32,
    ) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ControlScope {
    pub vptr: *const rt::Table,
    pub generator_: *mut BytecodeGenerator,
    pub outer_: *mut BytecodeGenerator_ControlScope,
    pub context_: *mut BytecodeGenerator_ContextScope,
}

pub static BytecodeGenerator_ControlScope_VTABLE: rt::Const<(rt::VTable<BytecodeGenerator_ControlScope_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeGenerator_ControlScope_vtable { Execute: |p0, p1, p2, p3| rt::pure_virtual() },
    },));

impl BytecodeGenerator_ControlScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, generator: *mut BytecodeGenerator) {
        (*this).vptr = &raw const BytecodeGenerator_ControlScope_VTABLE.0.0.slots as *const rt::Table;
        (*this).generator_ = generator;
        (*this).outer_ = BytecodeGenerator::execution_control(generator);
        (*this).context_ = BytecodeGenerator::execution_context(generator);
        BytecodeGenerator::set_execution_control((*this).generator_, this);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const BytecodeGenerator_ControlScope_VTABLE.0.0.slots as *const rt::Table;
        BytecodeGenerator::set_execution_control((*this).generator_, Self::outer(this));
    }

    #[inline]
    pub unsafe fn Break(this: *mut Self, stmt: *mut Statement) {
        Self::PerformCommand(this, Self::CMD_BREAK, stmt, kNoSourcePosition);
    }

    #[inline]
    pub unsafe fn Continue(this: *mut Self, stmt: *mut Statement) {
        Self::PerformCommand(this, Self::CMD_CONTINUE, stmt, kNoSourcePosition);
    }

    #[inline]
    pub unsafe fn ReturnAccumulator(this: *mut Self, source_position: i32) {
        Self::PerformCommand(this, Self::CMD_RETURN, std::ptr::null_mut::<Statement>(), source_position);
    }

    #[inline]
    pub unsafe fn AsyncReturnAccumulator(this: *mut Self, source_position: i32) {
        Self::PerformCommand(this, Self::CMD_ASYNC_RETURN, std::ptr::null_mut::<Statement>(), source_position);
    }
}

pub type BytecodeGenerator_ControlScope_Command = u32;
impl BytecodeGenerator_ControlScope {
    pub const CMD_BREAK: BytecodeGenerator_ControlScope_Command = 0;
    pub const CMD_CONTINUE: BytecodeGenerator_ControlScope_Command = 1;
    pub const CMD_RETURN: BytecodeGenerator_ControlScope_Command = 2;
    pub const CMD_ASYNC_RETURN: BytecodeGenerator_ControlScope_Command = 3;
    pub const CMD_RETHROW: BytecodeGenerator_ControlScope_Command = 4;

    #[inline]
    pub unsafe fn CommandUsesAccumulator(command: BytecodeGenerator_ControlScope_Command) -> bool {
        command != Self::CMD_BREAK && command != Self::CMD_CONTINUE
    }

    #[inline]
    pub unsafe fn generator(this: *const Self) -> *mut BytecodeGenerator { (*this).generator_ }

    #[inline]
    pub unsafe fn outer(this: *const Self) -> *mut Self { (*this).outer_ }

    #[inline]
    pub unsafe fn context(this: *const Self) -> *mut BytecodeGenerator_ContextScope { (*this).context_ }
}

/// Helper class for a try-finally control scope. It can record intercepted
/// control-flow commands that cause entry into a finally-block, and re-apply
/// them after again leaving that block. Special tokens are used to identify
/// paths going through the finally-block to dispatch after leaving the block.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ControlScope_DeferredCommands {
    pub generator_: *mut BytecodeGenerator,
    pub deferred_: ZoneVector<BytecodeGenerator_ControlScope_DeferredCommands_Entry>,
    pub token_register_: Register,
    pub result_register_: Register,
    pub message_register_: Register,
    /// Tokens for commands that don't need a statement.
    pub return_token_: i32,
    pub async_return_token_: i32,
    /// Whether a fallthrough is possible.
    pub fallthrough_from_try_block_needed_: bool,
}

impl BytecodeGenerator_ControlScope_DeferredCommands {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        generator: *mut BytecodeGenerator,
        token_register: Register,
        result_register: Register,
        message_register: Register,
    ) {
        (*this).generator_ = generator;
        (*this).deferred_ = ZoneVector::<BytecodeGenerator_ControlScope_DeferredCommands_Entry>::new(
            BytecodeGenerator::zone(generator),
        );
        (*this).token_register_ = token_register;
        (*this).result_register_ = result_register;
        (*this).message_register_ = message_register;
        (*this).return_token_ = -1;
        (*this).async_return_token_ = -1;
        (*this).fallthrough_from_try_block_needed_ = false;
        // There's always a rethrow path.
        // TODO(leszeks): We could decouple deferred_ index and token to allow us
        // to still push this lazily.
        const { assert!(try_finally_continuation_token::kRethrowToken == 0) };
        ZoneVector::<BytecodeGenerator_ControlScope_DeferredCommands_Entry>::internal_push_back_T_ed28d(
            &raw mut (*this).deferred_,
            &mut BytecodeGenerator_ControlScope_DeferredCommands_Entry {
                command: BytecodeGenerator_ControlScope::CMD_RETHROW,
                statement: std::ptr::null_mut::<Statement>(),
                token: try_finally_continuation_token::kRethrowToken,
            },
        );
    }
}

/// One recorded control-flow command.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ControlScope_DeferredCommands_Entry {
    /// The command type being applied on this path.
    pub command: BytecodeGenerator_ControlScope_Command,
    /// The target statement for the command or {nullptr}.
    pub statement: *mut Statement,
    /// A token identifying this particular path.
    pub token: i32,
}

impl BytecodeGenerator_ControlScope_DeferredCommands {
    /// Records a control-flow command while entering the finally-block. This also
    /// generates a new dispatch token that identifies one particular path. This
    /// expects the result to be in the accumulator.
    #[inline]
    pub unsafe fn RecordCommand(
        this: *mut Self,
        command: BytecodeGenerator_ControlScope_Command,
        statement: *mut Statement,
    ) {
        let token = Self::GetTokenForCommand(this, command, statement);
        if BytecodeGenerator_ControlScope::CommandUsesAccumulator(command) {
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), (*this).result_register_);
        }
        BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(Self::builder(this), Smi::FromInt(token));
        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), (*this).token_register_);
        if !BytecodeGenerator_ControlScope::CommandUsesAccumulator(command) {
            // If we're not saving the accumulator in the result register, shove a
            // harmless value there instead so that it is still considered "killed" in
            // the liveness analysis. Normally we would LdaUndefined first, but the
            // Smi token value is just as good, and by reusing it we save a bytecode.
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), (*this).result_register_);
        }
        if command == BytecodeGenerator_ControlScope::CMD_RETHROW {
            // Clear message object as we enter the catch block. It will be restored
            // if we rethrow.
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::SetPendingMessage(BytecodeArrayBuilder::LoadTheHole(Self::builder(this))),
                (*this).message_register_,
            );
        }
    }

    /// Records the dispatch token to be used to identify the re-throw path when
    /// the finally-block has been entered through the exception handler. This
    /// expects the exception to be in the accumulator.
    #[inline]
    pub unsafe fn RecordHandlerReThrowPath(this: *mut Self) {
        // The accumulator contains the exception object.
        Self::RecordCommand(this, BytecodeGenerator_ControlScope::CMD_RETHROW, std::ptr::null_mut::<Statement>());
    }

    /// Records the dispatch token to be used to identify the implicit fall-through
    /// path at the end of a try-block into the corresponding finally-block.
    #[inline]
    pub unsafe fn RecordFallThroughPath(this: *mut Self) {
        (*this).fallthrough_from_try_block_needed_ = true;
        BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
            Self::builder(this),
            Smi::FromInt(try_finally_continuation_token::kFallthroughToken),
        );
        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), (*this).token_register_);
        // Since we're not saving the accumulator in the result register, shove a
        // harmless value there instead so that it is still considered "killed" in
        // the liveness analysis. Normally we would LdaUndefined first, but the Smi
        // token value is just as good, and by reusing it we save a bytecode.
        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), (*this).result_register_);
    }

    #[inline]
    pub unsafe fn ApplyDeferredCommand(
        this: *mut Self,
        entry: *const BytecodeGenerator_ControlScope_DeferredCommands_Entry,
    ) {
        if (*entry).command == BytecodeGenerator_ControlScope::CMD_RETHROW {
            // Pending message object is restored on exit.
            BytecodeArrayBuilder::SetPendingMessage(BytecodeArrayBuilder::LoadAccumulatorWithRegister(
                Self::builder(this),
                (*this).message_register_,
            ));
        }
        if BytecodeGenerator_ControlScope::CommandUsesAccumulator((*entry).command) {
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), (*this).result_register_);
        }
        BytecodeGenerator_ControlScope::PerformCommand(
            Self::execution_control(this),
            (*entry).command,
            (*entry).statement,
            kNoSourcePosition,
        );
    }

    /// Applies all recorded control-flow commands after the finally-block again.
    /// This generates a dynamic dispatch on the token from the entry point.
    #[inline]
    pub unsafe fn ApplyDeferredCommands(this: *mut Self) {
        if ZoneVector::<BytecodeGenerator_ControlScope_DeferredCommands_Entry>::empty(&raw const (*this).deferred_)
            || BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this))
        {
            return;
        }
        let mut fall_through_from_try_block = BytecodeLabel::new();
        if ZoneVector::<BytecodeGenerator_ControlScope_DeferredCommands_Entry>::size(&raw const (*this).deferred_) == 1
        {
            // For a single entry, just jump to the fallthrough if we don't match the
            // entry token.
            let entry = ZoneVector::<BytecodeGenerator_ControlScope_DeferredCommands_Entry>::op_index(
                &raw mut (*this).deferred_,
                0,
            ) as *const BytecodeGenerator_ControlScope_DeferredCommands_Entry;
            if (*this).fallthrough_from_try_block_needed_ {
                BytecodeArrayBuilder::JumpIfFalse(
                    BytecodeArrayBuilder::CompareReference(
                        BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(Self::builder(this), Smi::FromInt((*entry).token)),
                        (*this).token_register_,
                    ),
                    bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
                    &raw mut fall_through_from_try_block,
                );
            }
            Self::ApplyDeferredCommand(this, entry);
        } else {
            // For multiple entries, build a jump table and switch on the token,
            // jumping to the fallthrough if none of them match.
            //
            // If fallthrough from the try block is not needed, generate a jump table
            // with one (1) fewer entries and reuse the fallthrough path for the final
            // entry.
            let jump_table_base_value: i32 = if (*this).fallthrough_from_try_block_needed_ { 0 } else { 1 };
            let jump_table_size = (ZoneVector::<BytecodeGenerator_ControlScope_DeferredCommands_Entry>::size(
                &raw const (*this).deferred_,
            ) as i32)
                .wrapping_sub(jump_table_base_value);
            if jump_table_size == 1 {
                let mut fall_through_to_final_entry = BytecodeLabel::new();
                let first_entry = ZoneVector::<BytecodeGenerator_ControlScope_DeferredCommands_Entry>::op_index(
                    &raw mut (*this).deferred_,
                    0,
                ) as *const BytecodeGenerator_ControlScope_DeferredCommands_Entry;
                let final_entry = ZoneVector::<BytecodeGenerator_ControlScope_DeferredCommands_Entry>::op_index(
                    &raw mut (*this).deferred_,
                    1,
                ) as *const BytecodeGenerator_ControlScope_DeferredCommands_Entry;
                BytecodeArrayBuilder::JumpIfFalse(
                    BytecodeArrayBuilder::CompareReference(
                        BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                            Self::builder(this),
                            Smi::FromInt((*first_entry).token),
                        ),
                        (*this).token_register_,
                    ),
                    bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
                    &raw mut fall_through_to_final_entry,
                );
                Self::ApplyDeferredCommand(this, first_entry);
                BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut fall_through_to_final_entry);
                Self::ApplyDeferredCommand(this, final_entry);
            } else {
                let jump_table = BytecodeArrayBuilder::AllocateJumpTable(
                    Self::builder(this),
                    jump_table_size,
                    jump_table_base_value,
                );
                BytecodeArrayBuilder::SwitchOnSmiNoFeedback(
                    BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), (*this).token_register_),
                    jump_table,
                );
                let first_entry = ZoneVector::<BytecodeGenerator_ControlScope_DeferredCommands_Entry>::front(
                    &raw mut (*this).deferred_,
                ) as *const BytecodeGenerator_ControlScope_DeferredCommands_Entry;
                if (*this).fallthrough_from_try_block_needed_ {
                    BytecodeArrayBuilder::Jump(Self::builder(this), &raw mut fall_through_from_try_block);
                    BytecodeArrayBuilder::Bind_BytecodeJumpTable_ptr(
                        Self::builder(this),
                        jump_table,
                        (*first_entry).token,
                    );
                }
                Self::ApplyDeferredCommand(this, first_entry);
                let range_1 = IterateWithoutFirst_ZoneVector_Entry(&raw mut (*this).deferred_);
                for entry in rt::each(range_1.base_begin_const_9c209(), range_1.base_end_const_3780d()) {
                    BytecodeArrayBuilder::Bind_BytecodeJumpTable_ptr(Self::builder(this), jump_table, (*entry).token);
                    Self::ApplyDeferredCommand(this, entry);
                }
            }
        }
        if (*this).fallthrough_from_try_block_needed_ {
            BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut fall_through_from_try_block);
        }
    }

    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut BytecodeArrayBuilder {
        BytecodeGenerator::builder((*this).generator_)
    }

    #[inline]
    pub unsafe fn execution_control(this: *mut Self) -> *mut BytecodeGenerator_ControlScope {
        BytecodeGenerator::execution_control((*this).generator_)
    }

    #[inline]
    pub unsafe fn GetTokenForCommand(
        this: *mut Self,
        command: BytecodeGenerator_ControlScope_Command,
        statement: *mut Statement,
    ) -> i32 {
        match command {
            BytecodeGenerator_ControlScope::CMD_RETURN => Self::GetReturnToken(this),
            BytecodeGenerator_ControlScope::CMD_ASYNC_RETURN => Self::GetAsyncReturnToken(this),
            BytecodeGenerator_ControlScope::CMD_RETHROW => try_finally_continuation_token::kRethrowToken,
            _ => {
                // TODO(leszeks): We could also search for entries with the same
                // command and statement.
                Self::GetNewTokenForCommand(this, command, statement)
            }
        }
    }

    #[inline]
    pub unsafe fn GetReturnToken(this: *mut Self) -> i32 {
        if (*this).return_token_ == -1 {
            (*this).return_token_ = Self::GetNewTokenForCommand(
                this,
                BytecodeGenerator_ControlScope::CMD_RETURN,
                std::ptr::null_mut::<Statement>(),
            );
        }
        (*this).return_token_
    }

    #[inline]
    pub unsafe fn GetAsyncReturnToken(this: *mut Self) -> i32 {
        if (*this).async_return_token_ == -1 {
            (*this).async_return_token_ = Self::GetNewTokenForCommand(
                this,
                BytecodeGenerator_ControlScope::CMD_ASYNC_RETURN,
                std::ptr::null_mut::<Statement>(),
            );
        }
        (*this).async_return_token_
    }

    #[inline]
    pub unsafe fn GetNewTokenForCommand(
        this: *mut Self,
        command: BytecodeGenerator_ControlScope_Command,
        statement: *mut Statement,
    ) -> i32 {
        let token =
            ZoneVector::<BytecodeGenerator_ControlScope_DeferredCommands_Entry>::size(&raw const (*this).deferred_)
                as i32;
        ZoneVector::<BytecodeGenerator_ControlScope_DeferredCommands_Entry>::internal_push_back_T_ed28d(
            &raw mut (*this).deferred_,
            &mut BytecodeGenerator_ControlScope_DeferredCommands_Entry { command, statement, token },
        );
        token
    }
}

/// Scoped class for dealing with control flow reaching the function level.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ControlScopeForTopLevel_vtable {
    pub Execute: unsafe fn(
        *mut BytecodeGenerator_ControlScopeForTopLevel,
        BytecodeGenerator_ControlScope_Command,
        *mut Statement,
        i32,
    ) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ControlScopeForTopLevel {
    pub base: BytecodeGenerator_ControlScope,
}

impl rt::Destroy for BytecodeGenerator_ControlScopeForTopLevel {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_ControlScopeForTopLevel) {
        BytecodeGenerator_ControlScopeForTopLevel::dtor(this)
    }
}

pub static BytecodeGenerator_ControlScopeForTopLevel_VTABLE: rt::Const<(
    rt::VTable<BytecodeGenerator_ControlScopeForTopLevel_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeGenerator_ControlScopeForTopLevel_vtable {
        Execute: BytecodeGenerator_ControlScopeForTopLevel::Execute,
    },
},));

impl BytecodeGenerator_ControlScopeForTopLevel {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeGenerator_ControlScope::dtor(this as *mut BytecodeGenerator_ControlScope);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, generator: *mut BytecodeGenerator) {
        BytecodeGenerator_ControlScope::ctor(this as *mut BytecodeGenerator_ControlScope, generator);
        (*this).base.vptr = &raw const BytecodeGenerator_ControlScopeForTopLevel_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Execute(
        this: *mut Self,
        command: BytecodeGenerator_ControlScope_Command,
        statement: *mut Statement,
        source_position: i32,
    ) -> bool {
        match command {
            // We should never see break/continue in top-level.
            BytecodeGenerator_ControlScope::CMD_BREAK | BytecodeGenerator_ControlScope::CMD_CONTINUE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            BytecodeGenerator_ControlScope::CMD_RETURN => {
                // No need to pop contexts, execution leaves the method body.
                BytecodeGenerator::BuildReturn(
                    BytecodeGenerator_ControlScope::generator(this as *const BytecodeGenerator_ControlScope),
                    source_position,
                );
                return true;
            }
            BytecodeGenerator_ControlScope::CMD_ASYNC_RETURN => {
                // No need to pop contexts, execution leaves the method body.
                BytecodeGenerator::BuildAsyncReturn(
                    BytecodeGenerator_ControlScope::generator(this as *const BytecodeGenerator_ControlScope),
                    source_position,
                );
                return true;
            }
            BytecodeGenerator_ControlScope::CMD_RETHROW => {
                // No need to pop contexts, execution leaves the method body.
                BytecodeGenerator::BuildReThrow(BytecodeGenerator_ControlScope::generator(
                    this as *const BytecodeGenerator_ControlScope,
                ));
                return true;
            }
            _ => {}
        }
        false
    }
}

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
pub struct BytecodeGenerator_HoleCheckElisionScope {
    pub bitmap_: *mut usize,
    pub prev_bitmap_value_: usize,
}

impl rt::Destroy for BytecodeGenerator_HoleCheckElisionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_HoleCheckElisionScope) {
        BytecodeGenerator_HoleCheckElisionScope::dtor(this)
    }
}

impl BytecodeGenerator_HoleCheckElisionScope {
    #[inline]
    pub unsafe fn new_BytecodeGenerator_ptr(bytecode_generator: *mut BytecodeGenerator) -> Self {
        Self::new(&raw mut (*bytecode_generator).hole_check_bitmap_)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *(*this).bitmap_ = (*this).prev_bitmap_value_; }

    #[inline]
    pub unsafe fn new(bitmap: *mut usize) -> Self { Self { bitmap_: bitmap, prev_bitmap_value_: *bitmap } }
}

/// Scoped class to help elide hole checks within control flow that branch and
/// merge.
///
/// Each such control flow construct (e.g., if-else, ternary expressions) must
/// have a scope to emit hole checks correctly. Additionally, each branch must
/// have a Branch.
///
/// The Merge or MergeIf method must be called to merge variables that have been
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
pub struct BytecodeGenerator_HoleCheckElisionMergeScope {
    pub bitmap_: *mut usize,
    pub merge_value_: usize,
}

impl BytecodeGenerator_HoleCheckElisionMergeScope {
    #[inline]
    pub unsafe fn new(bytecode_generator: *mut BytecodeGenerator) -> Self {
        Self { bitmap_: &raw mut (*bytecode_generator).hole_check_bitmap_, merge_value_: usize::MAX }
    }

    #[inline]
    pub unsafe fn MergeBranch(this: *mut Self, generator: *mut BytecodeGenerator) {
        (*this).merge_value_ &= (*generator).hole_check_bitmap_;
    }

    #[inline]
    pub unsafe fn Merge(this: *mut Self) { *(*this).bitmap_ = (*this).merge_value_; }

    #[inline]
    pub unsafe fn MergeIf(this: *mut Self, cond: bool) {
        if cond {
            Self::Merge(this);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_HoleCheckElisionMergeScope_Branch {
    pub base: BytecodeGenerator_HoleCheckElisionScope,
    pub merge_into_bitmap_: *mut usize,
}

impl rt::Destroy for BytecodeGenerator_HoleCheckElisionMergeScope_Branch {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_HoleCheckElisionMergeScope_Branch) {
        BytecodeGenerator_HoleCheckElisionMergeScope_Branch::dtor(this)
    }
}

impl BytecodeGenerator_HoleCheckElisionMergeScope_Branch {
    #[inline]
    pub unsafe fn new(merge_into: *mut BytecodeGenerator_HoleCheckElisionMergeScope) -> Self {
        Self {
            base: BytecodeGenerator_HoleCheckElisionScope::new((*merge_into).bitmap_),
            merge_into_bitmap_: &raw mut (*merge_into).merge_value_,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(*this).merge_into_bitmap_ &= *(*this).base.bitmap_;
        BytecodeGenerator_HoleCheckElisionScope::dtor(this as *mut BytecodeGenerator_HoleCheckElisionScope);
    }
}

/// Scoped class for enabling break inside blocks and switch blocks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ControlScopeForBreakable_vtable {
    pub Execute: unsafe fn(
        *mut BytecodeGenerator_ControlScopeForBreakable,
        BytecodeGenerator_ControlScope_Command,
        *mut Statement,
        i32,
    ) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ControlScopeForBreakable {
    pub base: BytecodeGenerator_ControlScope,
    pub statement_: *mut Statement,
    pub control_builder_: *mut BreakableControlFlowBuilder,
    pub merge_elider_: BytecodeGenerator_HoleCheckElisionMergeScope,
}

impl rt::Destroy for BytecodeGenerator_ControlScopeForBreakable {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_ControlScopeForBreakable) {
        BytecodeGenerator_ControlScopeForBreakable::dtor(this)
    }
}

pub static BytecodeGenerator_ControlScopeForBreakable_VTABLE: rt::Const<(
    rt::VTable<BytecodeGenerator_ControlScopeForBreakable_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeGenerator_ControlScopeForBreakable_vtable {
        Execute: BytecodeGenerator_ControlScopeForBreakable::Execute,
    },
},));

impl BytecodeGenerator_ControlScopeForBreakable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeGenerator_ControlScope::dtor(this as *mut BytecodeGenerator_ControlScope);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        generator: *mut BytecodeGenerator,
        statement: *mut BreakableStatement,
        control_builder: *mut BreakableControlFlowBuilder,
    ) {
        BytecodeGenerator_ControlScope::ctor(this as *mut BytecodeGenerator_ControlScope, generator);
        (*this).base.vptr = &raw const BytecodeGenerator_ControlScopeForBreakable_VTABLE.0.0.slots as *const rt::Table;
        (*this).statement_ = statement as *mut Statement;
        (*this).control_builder_ = control_builder;
        (*this).merge_elider_ = BytecodeGenerator_HoleCheckElisionMergeScope::new(generator);
    }

    #[inline]
    pub unsafe fn merge_elider(this: *mut Self) -> *mut BytecodeGenerator_HoleCheckElisionMergeScope {
        &raw mut (*this).merge_elider_
    }

    #[inline]
    pub unsafe fn Execute(
        this: *mut Self,
        command: BytecodeGenerator_ControlScope_Command,
        statement: *mut Statement,
        source_position: i32,
    ) -> bool {
        if statement != (*this).statement_ {
            return false;
        }
        match command {
            BytecodeGenerator_ControlScope::CMD_BREAK => {
                BytecodeGenerator_HoleCheckElisionMergeScope::MergeBranch(
                    &raw mut (*this).merge_elider_,
                    BytecodeGenerator_ControlScope::generator(this as *const BytecodeGenerator_ControlScope),
                );
                BytecodeGenerator_ControlScope::PopContextToExpectedDepth(this as *mut BytecodeGenerator_ControlScope);
                BreakableControlFlowBuilder::Break((*this).control_builder_);
                return true;
            }
            BytecodeGenerator_ControlScope::CMD_CONTINUE
            | BytecodeGenerator_ControlScope::CMD_RETURN
            | BytecodeGenerator_ControlScope::CMD_ASYNC_RETURN
            | BytecodeGenerator_ControlScope::CMD_RETHROW => {}
            _ => {}
        }
        false
    }
}

/// Scoped class for enabling 'break' and 'continue' in iteration
/// constructs, e.g. do...while, while..., for...
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ControlScopeForIteration_vtable {
    pub Execute: unsafe fn(
        *mut BytecodeGenerator_ControlScopeForIteration,
        BytecodeGenerator_ControlScope_Command,
        *mut Statement,
        i32,
    ) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ControlScopeForIteration {
    pub base: BytecodeGenerator_ControlScope,
    pub statement_: *mut Statement,
    pub loop_builder_: *mut LoopBuilder,
    pub merge_elider_: BytecodeGenerator_HoleCheckElisionMergeScope,
}

impl rt::Destroy for BytecodeGenerator_ControlScopeForIteration {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_ControlScopeForIteration) {
        BytecodeGenerator_ControlScopeForIteration::dtor(this)
    }
}

pub static BytecodeGenerator_ControlScopeForIteration_VTABLE: rt::Const<(
    rt::VTable<BytecodeGenerator_ControlScopeForIteration_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeGenerator_ControlScopeForIteration_vtable {
        Execute: BytecodeGenerator_ControlScopeForIteration::Execute,
    },
},));

impl BytecodeGenerator_ControlScopeForIteration {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeGenerator_ControlScope::dtor(this as *mut BytecodeGenerator_ControlScope);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        generator: *mut BytecodeGenerator,
        statement: *mut IterationStatement,
        loop_builder: *mut LoopBuilder,
    ) {
        BytecodeGenerator_ControlScope::ctor(this as *mut BytecodeGenerator_ControlScope, generator);
        (*this).base.vptr = &raw const BytecodeGenerator_ControlScopeForIteration_VTABLE.0.0.slots as *const rt::Table;
        (*this).statement_ = &raw mut (*statement).base.base;
        (*this).loop_builder_ = loop_builder;
        (*this).merge_elider_ = BytecodeGenerator_HoleCheckElisionMergeScope::new(generator);
    }

    #[inline]
    pub unsafe fn merge_elider(this: *mut Self) -> *mut BytecodeGenerator_HoleCheckElisionMergeScope {
        &raw mut (*this).merge_elider_
    }

    #[inline]
    pub unsafe fn Execute(
        this: *mut Self,
        command: BytecodeGenerator_ControlScope_Command,
        statement: *mut Statement,
        source_position: i32,
    ) -> bool {
        if statement != (*this).statement_ {
            return false;
        }
        match command {
            BytecodeGenerator_ControlScope::CMD_BREAK => {
                BytecodeGenerator_ControlScope::PopContextToExpectedDepth(this as *mut BytecodeGenerator_ControlScope);
                BreakableControlFlowBuilder::Break((*this).loop_builder_ as *mut BreakableControlFlowBuilder);
                return true;
            }
            BytecodeGenerator_ControlScope::CMD_CONTINUE => {
                BytecodeGenerator_HoleCheckElisionMergeScope::MergeBranch(
                    &raw mut (*this).merge_elider_,
                    BytecodeGenerator_ControlScope::generator(this as *const BytecodeGenerator_ControlScope),
                );
                BytecodeGenerator_ControlScope::PopContextToExpectedDepth(this as *mut BytecodeGenerator_ControlScope);
                LoopBuilder::Continue((*this).loop_builder_);
                return true;
            }
            BytecodeGenerator_ControlScope::CMD_RETURN
            | BytecodeGenerator_ControlScope::CMD_ASYNC_RETURN
            | BytecodeGenerator_ControlScope::CMD_RETHROW => {}
            _ => {}
        }
        false
    }
}

/// Scoped class for enabling 'throw' in try-catch constructs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ControlScopeForTryCatch_vtable {
    pub Execute: unsafe fn(
        *mut BytecodeGenerator_ControlScopeForTryCatch,
        BytecodeGenerator_ControlScope_Command,
        *mut Statement,
        i32,
    ) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ControlScopeForTryCatch {
    pub base: BytecodeGenerator_ControlScope,
}

impl rt::Destroy for BytecodeGenerator_ControlScopeForTryCatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_ControlScopeForTryCatch) {
        BytecodeGenerator_ControlScopeForTryCatch::dtor(this)
    }
}

pub static BytecodeGenerator_ControlScopeForTryCatch_VTABLE: rt::Const<(
    rt::VTable<BytecodeGenerator_ControlScopeForTryCatch_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeGenerator_ControlScopeForTryCatch_vtable {
        Execute: BytecodeGenerator_ControlScopeForTryCatch::Execute,
    },
},));

impl BytecodeGenerator_ControlScopeForTryCatch {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeGenerator_ControlScope::dtor(this as *mut BytecodeGenerator_ControlScope);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, generator: *mut BytecodeGenerator, try_catch_builder: *mut TryCatchBuilder) {
        BytecodeGenerator_ControlScope::ctor(this as *mut BytecodeGenerator_ControlScope, generator);
        (*this).base.vptr = &raw const BytecodeGenerator_ControlScopeForTryCatch_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Execute(
        this: *mut Self,
        command: BytecodeGenerator_ControlScope_Command,
        statement: *mut Statement,
        source_position: i32,
    ) -> bool {
        match command {
            BytecodeGenerator_ControlScope::CMD_BREAK
            | BytecodeGenerator_ControlScope::CMD_CONTINUE
            | BytecodeGenerator_ControlScope::CMD_RETURN
            | BytecodeGenerator_ControlScope::CMD_ASYNC_RETURN => {}
            BytecodeGenerator_ControlScope::CMD_RETHROW => {
                // No need to pop contexts, execution re-enters the method body via the
                // stack unwinding mechanism which itself restores contexts correctly.
                BytecodeGenerator::BuildReThrow(BytecodeGenerator_ControlScope::generator(
                    this as *const BytecodeGenerator_ControlScope,
                ));
                return true;
            }
            _ => {}
        }
        false
    }
}

/// Scoped class for enabling control flow through try-finally constructs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ControlScopeForTryFinally_vtable {
    pub Execute: unsafe fn(
        *mut BytecodeGenerator_ControlScopeForTryFinally,
        BytecodeGenerator_ControlScope_Command,
        *mut Statement,
        i32,
    ) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ControlScopeForTryFinally {
    pub base: BytecodeGenerator_ControlScope,
    pub try_finally_builder_: *mut TryFinallyBuilder,
    pub commands_: *mut BytecodeGenerator_ControlScope_DeferredCommands,
}

impl rt::Destroy for BytecodeGenerator_ControlScopeForTryFinally {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_ControlScopeForTryFinally) {
        BytecodeGenerator_ControlScopeForTryFinally::dtor(this)
    }
}

pub static BytecodeGenerator_ControlScopeForTryFinally_VTABLE: rt::Const<(
    rt::VTable<BytecodeGenerator_ControlScopeForTryFinally_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeGenerator_ControlScopeForTryFinally_vtable {
        Execute: BytecodeGenerator_ControlScopeForTryFinally::Execute,
    },
},));

impl BytecodeGenerator_ControlScopeForTryFinally {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeGenerator_ControlScope::dtor(this as *mut BytecodeGenerator_ControlScope);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        generator: *mut BytecodeGenerator,
        try_finally_builder: *mut TryFinallyBuilder,
        commands: *mut BytecodeGenerator_ControlScope_DeferredCommands,
    ) {
        BytecodeGenerator_ControlScope::ctor(this as *mut BytecodeGenerator_ControlScope, generator);
        (*this).base.vptr = &raw const BytecodeGenerator_ControlScopeForTryFinally_VTABLE.0.0.slots as *const rt::Table;
        (*this).try_finally_builder_ = try_finally_builder;
        (*this).commands_ = commands;
    }

    #[inline]
    pub unsafe fn Execute(
        this: *mut Self,
        command: BytecodeGenerator_ControlScope_Command,
        statement: *mut Statement,
        source_position: i32,
    ) -> bool {
        match command {
            BytecodeGenerator_ControlScope::CMD_BREAK
            | BytecodeGenerator_ControlScope::CMD_CONTINUE
            | BytecodeGenerator_ControlScope::CMD_RETURN
            | BytecodeGenerator_ControlScope::CMD_ASYNC_RETURN
            | BytecodeGenerator_ControlScope::CMD_RETHROW => {
                BytecodeGenerator_ControlScope::PopContextToExpectedDepth(this as *mut BytecodeGenerator_ControlScope);
                // We don't record source_position here since we don't generate return
                // bytecode right here and will generate it later as part of finally
                // block. Each return bytecode generated in finally block will get own
                // return source position from corresponded return statement or we'll
                // use end of function if no return statement is presented.
                BytecodeGenerator_ControlScope_DeferredCommands::RecordCommand((*this).commands_, command, statement);
                TryFinallyBuilder::LeaveTry((*this).try_finally_builder_);
                return true;
            }
            _ => {}
        }
        false
    }
}

/// Scoped class for collecting 'return' statements in a derived constructor.
/// Derived constructors can only return undefined or objects, and this check
/// must occur right before return (e.g., after `finally` blocks execute).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ControlScopeForDerivedConstructor_vtable {
    pub Execute: unsafe fn(
        *mut BytecodeGenerator_ControlScopeForDerivedConstructor,
        BytecodeGenerator_ControlScope_Command,
        *mut Statement,
        i32,
    ) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ControlScopeForDerivedConstructor {
    pub base: BytecodeGenerator_ControlScope,
    pub result_register_: Register,
    pub check_return_value_labels_: *mut BytecodeLabels,
}

impl rt::Destroy for BytecodeGenerator_ControlScopeForDerivedConstructor {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_ControlScopeForDerivedConstructor) {
        BytecodeGenerator_ControlScopeForDerivedConstructor::dtor(this)
    }
}

pub static BytecodeGenerator_ControlScopeForDerivedConstructor_VTABLE: rt::Const<(
    rt::VTable<BytecodeGenerator_ControlScopeForDerivedConstructor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeGenerator_ControlScopeForDerivedConstructor_vtable {
        Execute: BytecodeGenerator_ControlScopeForDerivedConstructor::Execute,
    },
},));

impl BytecodeGenerator_ControlScopeForDerivedConstructor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeGenerator_ControlScope::dtor(this as *mut BytecodeGenerator_ControlScope);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        generator: *mut BytecodeGenerator,
        result_register: Register,
        check_return_value_labels: *mut BytecodeLabels,
    ) {
        BytecodeGenerator_ControlScope::ctor(this as *mut BytecodeGenerator_ControlScope, generator);
        (*this).base.vptr =
            &raw const BytecodeGenerator_ControlScopeForDerivedConstructor_VTABLE.0.0.slots as *const rt::Table;
        (*this).result_register_ = result_register;
        (*this).check_return_value_labels_ = check_return_value_labels;
    }

    #[inline]
    pub unsafe fn Execute(
        this: *mut Self,
        command: BytecodeGenerator_ControlScope_Command,
        statement: *mut Statement,
        source_position: i32,
    ) -> bool {
        // Constructors are never async.
        if command == BytecodeGenerator_ControlScope::CMD_RETURN {
            BytecodeGenerator_ControlScope::PopContextToExpectedDepth(this as *mut BytecodeGenerator_ControlScope);
            BytecodeArrayBuilder::SetStatementPosition(
                BytecodeGenerator::builder(BytecodeGenerator_ControlScope::generator(
                    this as *const BytecodeGenerator_ControlScope,
                )),
                source_position,
                true,
            );
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeGenerator::builder(BytecodeGenerator_ControlScope::generator(
                    this as *const BytecodeGenerator_ControlScope,
                )),
                (*this).result_register_,
            );
            BytecodeArrayBuilder::Jump(
                BytecodeGenerator::builder(BytecodeGenerator_ControlScope::generator(
                    this as *const BytecodeGenerator_ControlScope,
                )),
                BytecodeLabels::New((*this).check_return_value_labels_),
            );
            return true;
        }
        false
    }
}

/// Allocate and fetch the coverage indices tracking NaryLogical Expressions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_NaryCodeCoverageSlots {
    pub generator_: *mut BytecodeGenerator,
    pub coverage_slots_: vector_i32,
}

impl rt::Destroy for BytecodeGenerator_NaryCodeCoverageSlots {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_NaryCodeCoverageSlots) {
        BytecodeGenerator_NaryCodeCoverageSlots::dtor(this)
    }
}

impl BytecodeGenerator_NaryCodeCoverageSlots {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_i32::__Cr_dtor_6810b(&raw mut (*this).coverage_slots_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, generator: *mut BytecodeGenerator, expr: *mut NaryOperation) {
        (*this).generator_ = generator;
        (*this).coverage_slots_ = vector_i32::new();
        if (*(*this).generator_).block_coverage_builder_.is_null() {
            return;
        }
        let mut i: usize = 0;
        while i < NaryOperation::subsequent_length(expr) {
            vector_i32::__Cr_push_back_T_780bf(
                &raw mut (*this).coverage_slots_,
                BytecodeGenerator::AllocateNaryBlockCoverageSlotIfEnabled((*this).generator_, expr, i),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn GetSlotFor(this: *const Self, subsequent_expr_index: usize) -> i32 {
        if (*(*this).generator_).block_coverage_builder_.is_null() {
            return BlockCoverageBuilder::kNoCoverageArraySlot;
        }
        *vector_i32::op_index_const(&raw const (*this).coverage_slots_, subsequent_expr_index)
    }
}

impl BytecodeGenerator_ControlScope {
    pub unsafe fn PerformCommand(
        this: *mut Self,
        command: BytecodeGenerator_ControlScope_Command,
        statement: *mut Statement,
        source_position: i32,
    ) {
        let mut current = this;
        loop {
            if ((**(current as *const *const BytecodeGenerator_ControlScope_vtable)).Execute)(
                current,
                command,
                statement,
                source_position,
            ) {
                return;
            }
            current = Self::outer(current);
            if current.is_null() {
                break;
            }
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Helper to pop the context chain to a depth expected by this control scope.
    /// Note that it is the responsibility of each individual {Execute} method to
    /// trigger this when commands are handled and control-flow continues locally.
    pub unsafe fn PopContextToExpectedDepth(this: *mut Self) {
        // Pop context to the expected depth. Note that this can in fact pop multiple
        // contexts at once because the {PopContext} bytecode takes a saved register.
        if BytecodeGenerator::execution_context(Self::generator(this)) != Self::context(this) {
            BytecodeArrayBuilder::PopContext(
                BytecodeGenerator::builder(Self::generator(this)),
                BytecodeGenerator_ContextScope::reg(Self::context(this)),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_RegisterAllocationScope {
    pub generator_: *mut BytecodeGenerator,
    pub outer_next_register_index_: i32,
}

impl rt::Destroy for BytecodeGenerator_RegisterAllocationScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_RegisterAllocationScope) {
        BytecodeGenerator_RegisterAllocationScope::dtor(this)
    }
}

impl BytecodeGenerator_RegisterAllocationScope {
    #[inline]
    pub unsafe fn new(generator: *mut BytecodeGenerator) -> Self {
        Self {
            generator_: generator,
            outer_next_register_index_: BytecodeRegisterAllocator::next_register_index(
                BytecodeGenerator::register_allocator(generator),
            ),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeRegisterAllocator::ReleaseRegisters(
            BytecodeGenerator::register_allocator((*this).generator_),
            (*this).outer_next_register_index_,
        );
    }

    #[inline]
    pub unsafe fn generator(this: *const Self) -> *mut BytecodeGenerator { (*this).generator_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_AccumulatorPreservingScope {
    pub generator_: *mut BytecodeGenerator,
    pub saved_accumulator_register_: Register,
}

impl rt::Destroy for BytecodeGenerator_AccumulatorPreservingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_AccumulatorPreservingScope) {
        BytecodeGenerator_AccumulatorPreservingScope::dtor(this)
    }
}

impl BytecodeGenerator_AccumulatorPreservingScope {
    #[inline]
    pub unsafe fn new(generator: *mut BytecodeGenerator, mode: BytecodeGenerator_AccumulatorPreservingMode) -> Self {
        let mut this =
            Self { generator_: generator, saved_accumulator_register_: Register::new(Register::kInvalidIndex) };
        if mode == bytecode_generator_accumulator_preserving_mode::kPreserve {
            this.saved_accumulator_register_ =
                BytecodeRegisterAllocator::NewRegister(BytecodeGenerator::register_allocator(this.generator_));
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeGenerator::builder(this.generator_),
                this.saved_accumulator_register_,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).saved_accumulator_register_.is_valid() {
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(
                BytecodeGenerator::builder((*this).generator_),
                (*this).saved_accumulator_register_,
            );
        }
    }
}

/// Scoped base class for determining how the result of an expression will be
/// used.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ExpressionResultScope {
    pub outer_: *mut BytecodeGenerator_ExpressionResultScope,
    pub allocator_: BytecodeGenerator_RegisterAllocationScope,
    pub kind_: BytecodeGenerator_ExpressionResultScope_Kind,
    pub type_hint_: BytecodeGenerator_TypeHint,
}

pub type BytecodeGenerator_ExpressionResultScope_Kind = u8;
impl BytecodeGenerator_ExpressionResultScope {
    /// Evaluated for its side effects.
    pub const kEffect: BytecodeGenerator_ExpressionResultScope_Kind = 0;
    /// Evaluated for its value (and side effects).
    pub const kValue: BytecodeGenerator_ExpressionResultScope_Kind = 1;
    pub const kValueAsPropertyKey: BytecodeGenerator_ExpressionResultScope_Kind = 2;
    /// Evaluated for control flow (and side effects).
    pub const kTest: BytecodeGenerator_ExpressionResultScope_Kind = 3;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        generator: *mut BytecodeGenerator,
        kind: BytecodeGenerator_ExpressionResultScope_Kind,
    ) {
        (*this).outer_ = BytecodeGenerator::execution_result(generator);
        (*this).allocator_ = BytecodeGenerator_RegisterAllocationScope::new(generator);
        (*this).kind_ = kind;
        (*this).type_hint_ = BytecodeGenerator::kUnknown;
        BytecodeGenerator::set_execution_result(generator, this);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeGenerator::set_execution_result(
            BytecodeGenerator_RegisterAllocationScope::generator(&raw const (*this).allocator_),
            (*this).outer_,
        );
        BytecodeGenerator_RegisterAllocationScope::dtor(&raw mut (*this).allocator_);
    }

    #[inline]
    pub unsafe fn IsEffect(this: *const Self) -> bool { (*this).kind_ == Self::kEffect }

    #[inline]
    pub unsafe fn IsValueAsPropertyKey(this: *const Self) -> bool { (*this).kind_ == Self::kValueAsPropertyKey }

    #[inline]
    pub unsafe fn IsTest(this: *const Self) -> bool { (*this).kind_ == Self::kTest }

    #[inline]
    pub unsafe fn AsTest(this: *mut Self) -> *mut BytecodeGenerator_TestResultScope {
        this as *mut BytecodeGenerator_TestResultScope
    }

    /// Specify expression always returns a Boolean result value.
    #[inline]
    pub unsafe fn SetResultIsBoolean(this: *mut Self) { (*this).type_hint_ = BytecodeGenerator::kBoolean; }

    #[inline]
    pub unsafe fn SetResultIsString(this: *mut Self) { (*this).type_hint_ = BytecodeGenerator::kString; }

    #[inline]
    pub unsafe fn SetResultIsInternalizedString(this: *mut Self) {
        (*this).type_hint_ = BytecodeGenerator::kInternalizedString;
    }

    #[inline]
    pub unsafe fn type_hint(this: *const Self) -> BytecodeGenerator_TypeHint { (*this).type_hint_ }
}

/// Scoped class used when the result of the current expression is not
/// expected to produce a result.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_EffectResultScope {
    pub base: BytecodeGenerator_ExpressionResultScope,
}

impl rt::Destroy for BytecodeGenerator_EffectResultScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_EffectResultScope) {
        BytecodeGenerator_EffectResultScope::dtor(this)
    }
}

impl BytecodeGenerator_EffectResultScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeGenerator_ExpressionResultScope::dtor(this as *mut BytecodeGenerator_ExpressionResultScope);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, generator: *mut BytecodeGenerator) {
        BytecodeGenerator_ExpressionResultScope::ctor(
            this as *mut BytecodeGenerator_ExpressionResultScope,
            generator,
            BytecodeGenerator_ExpressionResultScope::kEffect,
        );
    }
}

/// Scoped class used when the result of the current expression to be
/// evaluated should go into the interpreter's accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ValueResultScope {
    pub base: BytecodeGenerator_ExpressionResultScope,
}

impl rt::Destroy for BytecodeGenerator_ValueResultScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_ValueResultScope) { BytecodeGenerator_ValueResultScope::dtor(this) }
}

impl BytecodeGenerator_ValueResultScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeGenerator_ExpressionResultScope::dtor(this as *mut BytecodeGenerator_ExpressionResultScope);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, generator: *mut BytecodeGenerator) {
        Self::ctor_Kind(this, generator, BytecodeGenerator_ExpressionResultScope::kValue);
    }

    #[inline]
    pub unsafe fn ctor_Kind(
        this: *mut Self,
        generator: *mut BytecodeGenerator,
        kind: BytecodeGenerator_ExpressionResultScope_Kind,
    ) {
        BytecodeGenerator_ExpressionResultScope::ctor(
            this as *mut BytecodeGenerator_ExpressionResultScope,
            generator,
            kind,
        );
    }
}

/// Scoped class used when the result of the current expression to be
/// evaluated is only tested with jumps to two branches.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_TestResultScope {
    pub outer_: *mut BytecodeGenerator_ExpressionResultScope,
    pub allocator_: BytecodeGenerator_RegisterAllocationScope,
    pub kind_: BytecodeGenerator_ExpressionResultScope_Kind,
    pub type_hint_: BytecodeGenerator_TypeHint,
    pub result_consumed_by_test_: bool,
    pub fallthrough_: BytecodeGenerator_TestFallthrough,
    pub then_labels_: *mut BytecodeLabels,
    pub else_labels_: *mut BytecodeLabels,
}

impl rt::Destroy for BytecodeGenerator_TestResultScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_TestResultScope) { BytecodeGenerator_TestResultScope::dtor(this) }
}

impl BytecodeGenerator_TestResultScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeGenerator_ExpressionResultScope::dtor(this as *mut BytecodeGenerator_ExpressionResultScope);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        generator: *mut BytecodeGenerator,
        then_labels: *mut BytecodeLabels,
        else_labels: *mut BytecodeLabels,
        fallthrough: BytecodeGenerator_TestFallthrough,
    ) {
        BytecodeGenerator_ExpressionResultScope::ctor(
            this as *mut BytecodeGenerator_ExpressionResultScope,
            generator,
            BytecodeGenerator_ExpressionResultScope::kTest,
        );
        (*this).result_consumed_by_test_ = false;
        (*this).fallthrough_ = fallthrough;
        (*this).then_labels_ = then_labels;
        (*this).else_labels_ = else_labels;
    }

    /// Used when code special cases for TestResultScope and consumes any
    /// possible value by testing and jumping to a then/else label.
    #[inline]
    pub unsafe fn SetResultConsumedByTest(this: *mut Self) { (*this).result_consumed_by_test_ = true; }

    #[inline]
    pub unsafe fn result_consumed_by_test(this: *mut Self) -> bool { (*this).result_consumed_by_test_ }

    /// Inverts the control flow of the operation, swapping the then and else
    /// labels and the fallthrough.
    #[inline]
    pub unsafe fn InvertControlFlow(this: *mut Self) {
        __Cr_swap_T_T_41_4e003::<*mut BytecodeLabels>(&raw mut (*this).then_labels_, &raw mut (*this).else_labels_);
        (*this).fallthrough_ = Self::inverted_fallthrough(this);
    }

    #[inline]
    pub unsafe fn NewThenLabel(this: *mut Self) -> *mut BytecodeLabel { BytecodeLabels::New((*this).then_labels_) }

    #[inline]
    pub unsafe fn NewElseLabel(this: *mut Self) -> *mut BytecodeLabel { BytecodeLabels::New((*this).else_labels_) }

    #[inline]
    pub unsafe fn then_labels(this: *const Self) -> *mut BytecodeLabels { (*this).then_labels_ }

    #[inline]
    pub unsafe fn else_labels(this: *const Self) -> *mut BytecodeLabels { (*this).else_labels_ }

    #[inline]
    pub unsafe fn fallthrough(this: *const Self) -> BytecodeGenerator_TestFallthrough { (*this).fallthrough_ }

    #[inline]
    pub unsafe fn inverted_fallthrough(this: *const Self) -> BytecodeGenerator_TestFallthrough {
        match (*this).fallthrough_ {
            bytecode_generator_test_fallthrough::kThen => bytecode_generator_test_fallthrough::kElse,
            bytecode_generator_test_fallthrough::kElse => bytecode_generator_test_fallthrough::kThen,
            _ => bytecode_generator_test_fallthrough::kNone,
        }
    }
}

/// Used to build a list of toplevel declaration data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_TopLevelDeclarationsBuilder {
    pub kGlobalVariableDeclarationSize: i32,
    pub kGlobalFunctionDeclarationSize: i32,
    pub kModuleVariableDeclarationSize: i32,
    pub kModuleFunctionDeclarationSize: i32,
    pub constant_pool_entry_: usize,
    pub entry_slots_: i32,
    pub has_constant_pool_entry_: bool,
    pub processed_: bool,
}

impl BytecodeGenerator_TopLevelDeclarationsBuilder {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            kGlobalVariableDeclarationSize: 1,
            kGlobalFunctionDeclarationSize: 2,
            kModuleVariableDeclarationSize: 1,
            kModuleFunctionDeclarationSize: 3,
            constant_pool_entry_: 0,
            entry_slots_: 0,
            has_constant_pool_entry_: false,
            processed_: false,
        }
    }

    #[inline]
    pub unsafe fn AllocateDeclarations_Isolate(
        this: *mut Self,
        info: *mut UnoptimizedCompilationInfo,
        generator: *mut BytecodeGenerator,
        script: Handle<Script>,
        isolate: *mut Isolate,
    ) -> Handle<FixedArray> {
        let data = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            (*this).entry_slots_ as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        );
        let mut array_index: u32 = 0;
        if Scope::is_module_scope(UnoptimizedCompilationInfo::scope(info) as *const Scope) {
            let range_1 = Scope::declarations(UnoptimizedCompilationInfo::scope(info) as *mut Scope);
            let mut begin_1 = <ThreadedListBase<Declaration>>::base_begin_1acd5(range_1);
            let end_1 = <ThreadedListBase<Declaration>>::end(range_1);
            while !begin_1.op_eq(end_1) {
                'next: {
                    let decl = *<ThreadedListBase_Iterator_<Declaration>>::op_deref(&raw mut begin_1);
                    let var = Declaration::var(decl);
                    if !Variable::is_used(var) {
                        break 'next;
                    }
                    if Variable::location(var) != MODULE {
                        break 'next;
                    }
                    if (*decl).base.IsFunctionDeclaration() {
                        let f = FunctionDeclaration::fun(decl as *const FunctionDeclaration);
                        let sfi = Compiler::GetSharedFunctionInfo_Isolate(
                            f,
                            DirectHandle::<Script>::internal_new_T_674_f08ef(script),
                            isolate,
                        );
                        // Return a null handle if any initial values can't be created. Caller
                        // will set stack overflow.
                        if sfi.is_null() {
                            return Handle::<FixedArray>::new();
                        }
                        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                            data.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Tagged_Object::new_TaggedImpl_1_usize(sfi.internal_op_deref_const_6bcd5().base.base),
                            kDefaultMode,
                        );
                        array_index = array_index.wrapping_add(1);
                        let literal_index = BytecodeGenerator::GetNewClosureSlot(generator, f);
                        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                            data.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Smi::FromInt(literal_index),
                        );
                        array_index = array_index.wrapping_add(1);
                        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                            data.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Smi::FromInt(Variable::index(var)),
                        );
                        array_index = array_index.wrapping_add(1);
                    } else if Variable::IsExport(var) && Variable::binding_needs_init(var) {
                        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                            data.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Smi::FromInt(Variable::index(var)),
                        );
                        array_index = array_index.wrapping_add(1);
                    }
                }
                <ThreadedListBase_Iterator_<Declaration>>::base_op_inc_7d594(&raw mut begin_1);
            }
        } else {
            let range_2 = Scope::declarations(UnoptimizedCompilationInfo::scope(info) as *mut Scope);
            let mut begin_2 = <ThreadedListBase<Declaration>>::base_begin_1acd5(range_2);
            let end_2 = <ThreadedListBase<Declaration>>::end(range_2);
            while !begin_2.op_eq(end_2) {
                'next: {
                    let decl = *<ThreadedListBase_Iterator_<Declaration>>::op_deref(&raw mut begin_2);
                    let var = Declaration::var(decl);
                    if !Variable::is_used(var) {
                        break 'next;
                    }
                    if Variable::location(var) != UNALLOCATED {
                        break 'next;
                    }
                    if (*decl).base.IsVariableDeclaration() {
                        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                            data.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                AstRawString::string(Variable::raw_name(var)).internal_op_deref_const_a21ff().base.base,
                            ),
                            kDefaultMode,
                        );
                        array_index = array_index.wrapping_add(1);
                    } else {
                        let f = FunctionDeclaration::fun(decl as *const FunctionDeclaration);
                        let sfi = Compiler::GetSharedFunctionInfo_Isolate(
                            f,
                            DirectHandle::<Script>::internal_new_T_674_f08ef(script),
                            isolate,
                        );
                        // Return a null handle if any initial values can't be created. Caller
                        // will set stack overflow.
                        if sfi.is_null() {
                            return Handle::<FixedArray>::new();
                        }
                        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                            data.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Tagged_Object::new_TaggedImpl_1_usize(sfi.internal_op_deref_const_6bcd5().base.base),
                            kDefaultMode,
                        );
                        array_index = array_index.wrapping_add(1);
                        let literal_index = BytecodeGenerator::GetNewClosureSlot(generator, f);
                        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                            data.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Smi::FromInt(literal_index),
                        );
                        array_index = array_index.wrapping_add(1);
                    }
                }
                <ThreadedListBase_Iterator_<Declaration>>::base_op_inc_7d594(&raw mut begin_2);
            }
        }
        data
    }

    #[inline]
    pub unsafe fn AllocateDeclarations_LocalIsolate(
        this: *mut Self,
        info: *mut UnoptimizedCompilationInfo,
        generator: *mut BytecodeGenerator,
        script: Handle<Script>,
        isolate: *mut LocalIsolate,
    ) -> Handle<FixedArray> {
        let data = FactoryBase::<LocalFactory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_c317a(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            (*this).entry_slots_ as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        );
        let mut array_index: u32 = 0;
        if Scope::is_module_scope(UnoptimizedCompilationInfo::scope(info) as *const Scope) {
            let range_1 = Scope::declarations(UnoptimizedCompilationInfo::scope(info) as *mut Scope);
            let mut begin_1 = <ThreadedListBase<Declaration>>::base_begin_1acd5(range_1);
            let end_1 = <ThreadedListBase<Declaration>>::end(range_1);
            while !begin_1.op_eq(end_1) {
                'next: {
                    let decl = *<ThreadedListBase_Iterator_<Declaration>>::op_deref(&raw mut begin_1);
                    let var = Declaration::var(decl);
                    if !Variable::is_used(var) {
                        break 'next;
                    }
                    if Variable::location(var) != MODULE {
                        break 'next;
                    }
                    if (*decl).base.IsFunctionDeclaration() {
                        let f = FunctionDeclaration::fun(decl as *const FunctionDeclaration);
                        let sfi = Compiler::GetSharedFunctionInfo_LocalIsolate(
                            f,
                            DirectHandle::<Script>::internal_new_T_674_f08ef(script),
                            isolate,
                        );
                        // Return a null handle if any initial values can't be created. Caller
                        // will set stack overflow.
                        if sfi.is_null() {
                            return Handle::<FixedArray>::new();
                        }
                        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                            data.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Tagged_Object::new_TaggedImpl_1_usize(sfi.internal_op_deref_const_6bcd5().base.base),
                            kDefaultMode,
                        );
                        array_index = array_index.wrapping_add(1);
                        let literal_index = BytecodeGenerator::GetNewClosureSlot(generator, f);
                        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                            data.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Smi::FromInt(literal_index),
                        );
                        array_index = array_index.wrapping_add(1);
                        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                            data.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Smi::FromInt(Variable::index(var)),
                        );
                        array_index = array_index.wrapping_add(1);
                    } else if Variable::IsExport(var) && Variable::binding_needs_init(var) {
                        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                            data.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Smi::FromInt(Variable::index(var)),
                        );
                        array_index = array_index.wrapping_add(1);
                    }
                }
                <ThreadedListBase_Iterator_<Declaration>>::base_op_inc_7d594(&raw mut begin_1);
            }
        } else {
            let range_2 = Scope::declarations(UnoptimizedCompilationInfo::scope(info) as *mut Scope);
            let mut begin_2 = <ThreadedListBase<Declaration>>::base_begin_1acd5(range_2);
            let end_2 = <ThreadedListBase<Declaration>>::end(range_2);
            while !begin_2.op_eq(end_2) {
                'next: {
                    let decl = *<ThreadedListBase_Iterator_<Declaration>>::op_deref(&raw mut begin_2);
                    let var = Declaration::var(decl);
                    if !Variable::is_used(var) {
                        break 'next;
                    }
                    if Variable::location(var) != UNALLOCATED {
                        break 'next;
                    }
                    if (*decl).base.IsVariableDeclaration() {
                        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                            data.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Tagged_Object::new_TaggedImpl_1_usize(
                                AstRawString::string(Variable::raw_name(var)).internal_op_deref_const_a21ff().base.base,
                            ),
                            kDefaultMode,
                        );
                        array_index = array_index.wrapping_add(1);
                    } else {
                        let f = FunctionDeclaration::fun(decl as *const FunctionDeclaration);
                        let sfi = Compiler::GetSharedFunctionInfo_LocalIsolate(
                            f,
                            DirectHandle::<Script>::internal_new_T_674_f08ef(script),
                            isolate,
                        );
                        // Return a null handle if any initial values can't be created. Caller
                        // will set stack overflow.
                        if sfi.is_null() {
                            return Handle::<FixedArray>::new();
                        }
                        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                            data.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Tagged_Object::new_TaggedImpl_1_usize(sfi.internal_op_deref_const_6bcd5().base.base),
                            kDefaultMode,
                        );
                        array_index = array_index.wrapping_add(1);
                        let literal_index = BytecodeGenerator::GetNewClosureSlot(generator, f);
                        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                            data.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Smi::FromInt(literal_index),
                        );
                        array_index = array_index.wrapping_add(1);
                    }
                }
                <ThreadedListBase_Iterator_<Declaration>>::base_op_inc_7d594(&raw mut begin_2);
            }
        }
        data
    }

    #[inline]
    pub unsafe fn constant_pool_entry(this: *mut Self) -> usize { (*this).constant_pool_entry_ }

    #[inline]
    pub unsafe fn set_constant_pool_entry(this: *mut Self, constant_pool_entry: usize) {
        (*this).constant_pool_entry_ = constant_pool_entry;
        (*this).has_constant_pool_entry_ = true;
    }

    #[inline]
    pub unsafe fn record_global_variable_declaration(this: *mut Self) {
        (*this).entry_slots_ = (*this).entry_slots_.wrapping_add((*this).kGlobalVariableDeclarationSize);
    }

    #[inline]
    pub unsafe fn record_global_function_declaration(this: *mut Self) {
        (*this).entry_slots_ = (*this).entry_slots_.wrapping_add((*this).kGlobalFunctionDeclarationSize);
    }

    #[inline]
    pub unsafe fn record_module_variable_declaration(this: *mut Self) {
        (*this).entry_slots_ = (*this).entry_slots_.wrapping_add((*this).kModuleVariableDeclarationSize);
    }

    #[inline]
    pub unsafe fn record_module_function_declaration(this: *mut Self) {
        (*this).entry_slots_ = (*this).entry_slots_.wrapping_add((*this).kModuleFunctionDeclarationSize);
    }

    #[inline]
    pub unsafe fn has_top_level_declaration(this: *mut Self) -> bool { (*this).entry_slots_ > 0 }

    #[inline]
    pub unsafe fn mark_processed(this: *mut Self) { (*this).processed_ = true; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_CurrentScope {
    pub generator_: *mut BytecodeGenerator,
    pub outer_scope_: *mut Scope,
}

impl rt::Destroy for BytecodeGenerator_CurrentScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_CurrentScope) { BytecodeGenerator_CurrentScope::dtor(this) }
}

impl BytecodeGenerator_CurrentScope {
    #[inline]
    pub unsafe fn new(generator: *mut BytecodeGenerator, scope: *mut Scope) -> Self {
        let this = Self { generator_: generator, outer_scope_: BytecodeGenerator::current_scope(generator) };
        if !scope.is_null() {
            BytecodeGenerator::set_current_scope(this.generator_, scope);
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).outer_scope_ != BytecodeGenerator::current_scope((*this).generator_) {
            BytecodeGenerator::set_current_scope((*this).generator_, (*this).outer_scope_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_MultipleEntryBlockContextScope {
    pub generator_: *mut BytecodeGenerator,
    pub scope_: *mut Scope,
    pub inner_context_: Register,
    pub outer_context_: Register,
    pub is_in_scope_: bool,
    pub current_scope_: __Cr_optional_695cf<BytecodeGenerator_CurrentScope, __optional_move_base_CurrentScope_0>,
    pub context_scope_: __Cr_optional_695cf<BytecodeGenerator_ContextScope, __optional_move_base_ContextScope_0>,
}

impl rt::Destroy for BytecodeGenerator_MultipleEntryBlockContextScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_MultipleEntryBlockContextScope) {
        BytecodeGenerator_MultipleEntryBlockContextScope::dtor(this)
    }
}

impl BytecodeGenerator_MultipleEntryBlockContextScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, generator: *mut BytecodeGenerator, scope: *mut Scope) {
        (*this).generator_ = generator;
        (*this).scope_ = scope;
        (*this).inner_context_ = Register::new(Register::kInvalidIndex);
        (*this).outer_context_ = Register::new(Register::kInvalidIndex);
        (*this).is_in_scope_ = false;
        (*this).current_scope_ =
            __Cr_optional_695cf::<BytecodeGenerator_CurrentScope, __optional_move_base_CurrentScope_0>::__Cr_new_5e35f(
            );
        (*this).context_scope_ =
            __Cr_optional_695cf::<BytecodeGenerator_ContextScope, __optional_move_base_ContextScope_0>::__Cr_new_5e35f(
            );
        if !scope.is_null() {
            (*this).inner_context_ =
                BytecodeRegisterAllocator::NewRegister(BytecodeGenerator::register_allocator(generator));
            (*this).outer_context_ =
                BytecodeRegisterAllocator::NewRegister(BytecodeGenerator::register_allocator(generator));
            BytecodeGenerator::BuildNewLocalBlockContext(generator, (*this).scope_);
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeGenerator::builder(generator),
                (*this).inner_context_,
            );
        }
    }

    #[inline]
    pub unsafe fn SetEnteredIf(this: *mut Self, condition: bool) {
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new((*this).generator_));
        if condition && !(*this).scope_.is_null() && !(*this).is_in_scope_ {
            Self::EnterScope(this);
        } else if !condition && (*this).is_in_scope_ {
            Self::ExitScope(this);
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<BytecodeGenerator_ContextScope, __optional_move_base_ContextScope_0>::__Cr_dtor_2dc39(
            &raw mut (*this).context_scope_,
        );
        __Cr_optional_695cf::<BytecodeGenerator_CurrentScope, __optional_move_base_CurrentScope_0>::__Cr_dtor_11a50(
            &raw mut (*this).current_scope_,
        );
    }

    #[inline]
    pub unsafe fn EnterScope(this: *mut Self) {
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(
            BytecodeGenerator::builder((*this).generator_),
            (*this).inner_context_,
        );
        __Cr_optional_695cf::<BytecodeGenerator_CurrentScope, __optional_move_base_CurrentScope_0>::emplace_4bc7(
            &raw mut (*this).current_scope_,
            &raw mut (*this).generator_,
            &raw mut (*this).scope_,
        );
        __Cr_optional_695cf::<BytecodeGenerator_ContextScope, __optional_move_base_ContextScope_0>::emplace_99cc(
            &raw mut (*this).context_scope_,
            &raw mut (*this).generator_,
            &raw mut (*this).scope_,
            &raw mut (*this).outer_context_,
        );
        (*this).is_in_scope_ = true;
    }

    #[inline]
    pub unsafe fn ExitScope(this: *mut Self) {
        __Cr_optional_695cf::<BytecodeGenerator_ContextScope, __optional_move_base_ContextScope_0>::__Cr_op_assign_nullopt_t_0720c(&raw mut (*this).context_scope_, nullopt);
        __Cr_optional_695cf::<BytecodeGenerator_CurrentScope, __optional_move_base_CurrentScope_0>::__Cr_op_assign_nullopt_t_638e9(&raw mut (*this).current_scope_, nullopt);
        (*this).is_in_scope_ = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_FeedbackSlotCache {
    pub map_: ZoneMap_0ae1,
}

pub type BytecodeGenerator_FeedbackSlotCache_SlotKind = i32;
pub mod bytecode_generator_feedback_slot_cache_slot_kind {
    pub const kStoreGlobalSloppy: i32 = 0;
    pub const kStoreGlobalStrict: i32 = 1;
    pub const kSetNamedStrict: i32 = 2;
    pub const kSetNamedSloppy: i32 = 3;
    pub const kLoadProperty: i32 = 4;
    pub const kLoadSuperProperty: i32 = 5;
    pub const kLoadGlobalNotInsideTypeof: i32 = 6;
    pub const kLoadGlobalInsideTypeof: i32 = 7;
    pub const kClosureFeedbackCell: i32 = 8;
}

impl BytecodeGenerator_FeedbackSlotCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) { ZoneMap_0ae1::ctor(&raw mut (*this).map_, zone); }

    #[inline]
    pub unsafe fn Put(
        this: *mut Self,
        slot_kind: BytecodeGenerator_FeedbackSlotCache_SlotKind,
        variable: *mut Variable,
        slot_index: i32,
    ) {
        Self::PutImpl(this, slot_kind, 0, variable as *const rt::c_void, slot_index);
    }

    #[inline]
    pub unsafe fn Put_i32(
        this: *mut Self,
        slot_kind: BytecodeGenerator_FeedbackSlotCache_SlotKind,
        variable_index: i32,
        name: *const AstRawString,
        slot_index: i32,
    ) {
        Self::PutImpl(this, slot_kind, variable_index, name as *const rt::c_void, slot_index);
    }

    #[inline]
    pub unsafe fn Put_AstRawString_ptr(
        this: *mut Self,
        slot_kind: BytecodeGenerator_FeedbackSlotCache_SlotKind,
        name: *const AstRawString,
        slot_index: i32,
    ) {
        Self::PutImpl(this, slot_kind, 0, name as *const rt::c_void, slot_index);
    }

    #[inline]
    pub unsafe fn Get(
        this: *const Self,
        slot_kind: BytecodeGenerator_FeedbackSlotCache_SlotKind,
        variable: *mut Variable,
    ) -> i32 {
        Self::GetImpl(this, slot_kind, 0, variable as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Get_i32(
        this: *const Self,
        slot_kind: BytecodeGenerator_FeedbackSlotCache_SlotKind,
        variable_index: i32,
        name: *const AstRawString,
    ) -> i32 {
        Self::GetImpl(this, slot_kind, variable_index, name as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn Get_AstRawString_ptr(
        this: *const Self,
        slot_kind: BytecodeGenerator_FeedbackSlotCache_SlotKind,
        name: *const AstRawString,
    ) -> i32 {
        Self::GetImpl(this, slot_kind, 0, name as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn PutImpl(
        this: *mut Self,
        slot_kind: BytecodeGenerator_FeedbackSlotCache_SlotKind,
        index: i32,
        node: *const rt::c_void,
        slot_index: i32,
    ) {
        let key = make_tuple_SlotKind_ref_5606(slot_kind, index, node);
        let mut entry = __Cr_make_pair_T_T_525_9be21::<tuple_SlotKind_i32_const_void_ptr, i32>(key, slot_index);
        map_acea::insert_5004(&raw mut (*this).map_.base, &raw mut entry);
    }

    #[inline]
    pub unsafe fn GetImpl(
        this: *const Self,
        slot_kind: BytecodeGenerator_FeedbackSlotCache_SlotKind,
        index: i32,
        node: *const rt::c_void,
    ) -> i32 {
        let key = make_tuple_SlotKind_ref_5606(slot_kind, index, node);
        let iter = map_acea::find_tuple_SlotKind_i32_const_void_ptr_ref(&raw const (*this).map_.base, &raw const key);
        if __Cr_op_ne_T_T_02a41::<tuple_SlotKind_i32_const_void_ptr, i32, __tree_node_73e4>(
            iter,
            map_acea::end_const(&raw const (*this).map_.base),
        ) {
            return (*__map_const_iterator::<__tree_const_iterator_feec>::__Cr_op_arrow_const_d574b(&raw const iter))
                .second;
        }
        -1
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_IteratorRecord {
    pub type_: IteratorType,
    pub object_: Register,
    pub next_: Register,
}

impl BytecodeGenerator_IteratorRecord {
    #[inline]
    pub unsafe fn new(object_register: Register, next_register: Register, type_: IteratorType) -> Self {
        Self { type_, object_: object_register, next_: next_register }
    }

    #[inline]
    pub unsafe fn type_(self) -> IteratorType { self.type_ }

    #[inline]
    pub unsafe fn object(self) -> Register { self.object_ }

    #[inline]
    pub unsafe fn next(self) -> Register { self.next_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_OptionalChainNullLabelScope {
    pub bytecode_generator_: *mut BytecodeGenerator,
    pub labels_: BytecodeLabels,
    pub prev_: *mut BytecodeLabels,
    /// Use the same scope for the entire optional chain, as links earlier in the
    /// chain dominate later links, linearly.
    pub hole_check_scope_: BytecodeGenerator_HoleCheckElisionScope,
}

impl rt::Destroy for BytecodeGenerator_OptionalChainNullLabelScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_OptionalChainNullLabelScope) {
        BytecodeGenerator_OptionalChainNullLabelScope::dtor(this)
    }
}

impl BytecodeGenerator_OptionalChainNullLabelScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, bytecode_generator: *mut BytecodeGenerator) {
        (*this).bytecode_generator_ = bytecode_generator;
        BytecodeLabels::ctor(&raw mut (*this).labels_, BytecodeGenerator::zone(bytecode_generator));
        (*this).hole_check_scope_ =
            BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(bytecode_generator);
        (*this).prev_ = (*(*this).bytecode_generator_).optional_chaining_null_labels_;
        (*(*this).bytecode_generator_).optional_chaining_null_labels_ = &raw mut (*this).labels_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).bytecode_generator_).optional_chaining_null_labels_ = (*this).prev_;
        BytecodeGenerator_HoleCheckElisionScope::dtor(&raw mut (*this).hole_check_scope_);
        BytecodeLabels::dtor(&raw mut (*this).labels_);
    }

    #[inline]
    pub unsafe fn labels(this: *mut Self) -> *mut BytecodeLabels { &raw mut (*this).labels_ }
}

/// LoopScope delimits the scope of {loop}, from its header to its final jump.
/// It should be constructed iff a (conceptual) back edge should be produced. In
/// the case of creating a LoopBuilder but never emitting the loop, it is valid
/// to skip the creation of LoopScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_LoopScope {
    pub bytecode_generator_: *mut BytecodeGenerator,
    pub parent_loop_scope_: *mut BytecodeGenerator_LoopScope,
    pub loop_builder_: *mut LoopBuilder,
}

impl rt::Destroy for BytecodeGenerator_LoopScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_LoopScope) { BytecodeGenerator_LoopScope::dtor(this) }
}

impl BytecodeGenerator_LoopScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, bytecode_generator: *mut BytecodeGenerator, loop_: *mut LoopBuilder) {
        (*this).bytecode_generator_ = bytecode_generator;
        (*this).parent_loop_scope_ = BytecodeGenerator::current_loop_scope((*this).bytecode_generator_);
        (*this).loop_builder_ = loop_;
        LoopBuilder::LoopHeader((*this).loop_builder_);
        BytecodeGenerator::set_current_loop_scope((*this).bytecode_generator_, this);
        (*(*this).bytecode_generator_).loop_depth_ = (*(*this).bytecode_generator_).loop_depth_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).bytecode_generator_).loop_depth_ = (*(*this).bytecode_generator_).loop_depth_.wrapping_sub(1);
        BytecodeGenerator::set_current_loop_scope((*this).bytecode_generator_, (*this).parent_loop_scope_);
        LoopBuilder::JumpToHeader(
            (*this).loop_builder_,
            (*(*this).bytecode_generator_).loop_depth_,
            if !(*this).parent_loop_scope_.is_null() {
                (*(*this).parent_loop_scope_).loop_builder_
            } else {
                std::ptr::null_mut::<LoopBuilder>()
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_ForInScope {
    pub bytecode_generator_: *mut BytecodeGenerator,
    pub parent_for_in_scope_: *mut BytecodeGenerator_ForInScope,
    pub each_var_: *mut Variable,
    pub enum_index_: Register,
    pub cache_type_: Register,
}

impl rt::Destroy for BytecodeGenerator_ForInScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_ForInScope) { BytecodeGenerator_ForInScope::dtor(this) }
}

impl BytecodeGenerator_ForInScope {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        bytecode_generator: *mut BytecodeGenerator,
        stmt: *mut ForInStatement,
        enum_index: Register,
        cache_type: Register,
    ) {
        (*this).bytecode_generator_ = bytecode_generator;
        (*this).parent_for_in_scope_ = BytecodeGenerator::current_for_in_scope((*this).bytecode_generator_);
        (*this).each_var_ = std::ptr::null_mut::<Variable>();
        (*this).enum_index_ = enum_index;
        (*this).cache_type_ = cache_type;
        if (*v8_flags.p()).enable_enumerated_keyed_access_bytecode.to_bool() {
            let each = ForEachStatement::each(stmt as *const ForEachStatement);
            if (*each).base.IsVariableProxy() {
                let each_var = VariableProxy::var(AstNode::AsVariableProxy(each as *mut AstNode));
                if Variable::IsStackLocal(each_var) {
                    (*this).each_var_ = each_var;
                    BytecodeGenerator::SetVariableInRegister(
                        (*this).bytecode_generator_,
                        (*this).each_var_,
                        BytecodeArrayBuilder::Local(
                            BytecodeGenerator::builder((*this).bytecode_generator_),
                            Variable::index((*this).each_var_),
                        ),
                    );
                }
            }
            BytecodeGenerator::set_current_for_in_scope((*this).bytecode_generator_, this);
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*v8_flags.p()).enable_enumerated_keyed_access_bytecode.to_bool() {
            BytecodeGenerator::set_current_for_in_scope((*this).bytecode_generator_, (*this).parent_for_in_scope_);
        }
    }

    /// Get corresponding {ForInScope} for a given {each} variable.
    #[inline]
    pub unsafe fn GetForInScope(this: *mut Self, each: *mut Variable) -> *mut Self {
        let mut scope = this;
        loop {
            if each == (*scope).each_var_ {
                break;
            }
            scope = (*scope).parent_for_in_scope_;
            if scope.is_null() {
                break;
            }
        }
        scope
    }

    #[inline]
    pub unsafe fn enum_index(this: *mut Self) -> Register { (*this).enum_index_ }

    #[inline]
    pub unsafe fn cache_type(this: *mut Self) -> Register { (*this).cache_type_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_DisposablesStackScope {
    pub bytecode_generator_: *mut BytecodeGenerator,
    pub prev_disposables_stack_: Register,
}

impl rt::Destroy for BytecodeGenerator_DisposablesStackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGenerator_DisposablesStackScope) {
        BytecodeGenerator_DisposablesStackScope::dtor(this)
    }
}

impl BytecodeGenerator_DisposablesStackScope {
    #[inline]
    pub unsafe fn new(bytecode_generator: *mut BytecodeGenerator) -> Self {
        let mut this = Self { bytecode_generator_: bytecode_generator, prev_disposables_stack_: rt::room!(Register) };
        this.prev_disposables_stack_ = (*this.bytecode_generator_).current_disposables_stack_;
        BytecodeGenerator::set_current_disposables_stack(
            this.bytecode_generator_,
            BytecodeRegisterAllocator::NewRegister(BytecodeGenerator::register_allocator(bytecode_generator)),
        );
        BytecodeArrayBuilder::CallRuntime(
            BytecodeGenerator::builder(bytecode_generator),
            Runtime::kInitializeDisposableStack,
        );
        BytecodeArrayBuilder::StoreAccumulatorInRegister(
            BytecodeGenerator::builder(bytecode_generator),
            BytecodeGenerator::current_disposables_stack(this.bytecode_generator_),
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeGenerator::set_current_disposables_stack((*this).bytecode_generator_, (*this).prev_disposables_stack_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Accessors<PropertyT> {
    pub getter: *mut PropertyT,
    pub setter: *mut PropertyT,
}

impl<PropertyT: Copy> Accessors<PropertyT> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { getter: std::ptr::null_mut::<PropertyT>(), setter: std::ptr::null_mut::<PropertyT>() }
    }
}

/// A map from property names to getter/setter pairs allocated in the zone that
/// also provides a way of accessing the pairs in the order they were first
/// added so that the generated bytecode is always the same.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorTable<PropertyT> {
    pub base: TemplateHashMap<Accessors<PropertyT>>,
    pub ordered_accessors_: __Cr_vector_a38e9<
        pair<*mut Literal, *mut Accessors<PropertyT>>,
        allocator<pair<*mut Literal, *mut Accessors<PropertyT>>>,
    >,
    pub zone_: *mut Zone,
}

impl<PropertyT: Copy> rt::Destroy for AccessorTable<PropertyT> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccessorTable<PropertyT>) { AccessorTable::<PropertyT>::dtor(this) }
}

impl<PropertyT: Copy> AccessorTable<PropertyT> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_a38e9::<
            pair<*mut Literal, *mut Accessors<PropertyT>>,
            allocator<pair<*mut Literal, *mut Accessors<PropertyT>>>,
        >::__Cr_dtor_6810b(&raw mut (*this).ordered_accessors_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        TemplateHashMap::<Accessors<PropertyT>>::ctor(
            this as *mut TemplateHashMap<Accessors<PropertyT>>,
            Some(Literal::Match),
            ZoneAllocationPolicy::new_Zone_ptr(zone),
        );
        (*this).ordered_accessors_ = __Cr_vector_a38e9::<
            pair<*mut Literal, *mut Accessors<PropertyT>>,
            allocator<pair<*mut Literal, *mut Accessors<PropertyT>>>,
        >::new();
        (*this).zone_ = zone;
    }

    #[inline]
    pub unsafe fn LookupOrInsert(this: *mut Self, key: *mut Literal) -> *mut Accessors<PropertyT>
    where
        __Cr___split_buffer_03b59<pair<*mut Literal, *mut Accessors<PropertyT>>>: rt::Destroy,
    {
        let mut it = TemplateHashMap::<Accessors<PropertyT>>::find(
            this as *mut TemplateHashMap<Accessors<PropertyT>>,
            key,
            true,
        );
        if (*TemplateHashMap_Iterator_::<Accessors<PropertyT>>::op_arrow(&raw mut it)).second.is_null() {
            (*TemplateHashMap_Iterator_::<Accessors<PropertyT>>::op_arrow(&raw mut it)).second =
                Zone::internal_New_T_102_41a51::<Accessors<PropertyT>>((*this).zone_, Accessors::<PropertyT>::new());
            __Cr_vector_a38e9::<
                pair<*mut Literal, *mut Accessors<PropertyT>>,
                allocator<pair<*mut Literal, *mut Accessors<PropertyT>>>,
            >::__Cr_push_back_T_780bf(
                &raw mut (*this).ordered_accessors_,
                pair::<*mut Literal, *mut Accessors<PropertyT>>::__Cr_new_T_T_155_a811d(
                    key,
                    (*TemplateHashMap_Iterator_::<Accessors<PropertyT>>::op_arrow(&raw mut it)).second,
                ),
            );
        }
        (*TemplateHashMap_Iterator_::<Accessors<PropertyT>>::op_arrow(&raw mut it)).second
    }

    #[inline]
    pub unsafe fn ordered_accessors(
        this: *mut Self,
    ) -> *const __Cr_vector_a38e9<
        pair<*mut Literal, *mut Accessors<PropertyT>>,
        allocator<pair<*mut Literal, *mut Accessors<PropertyT>>>,
    > {
        &raw const (*this).ordered_accessors_
    }
}

impl BytecodeGenerator {
    pub unsafe fn ctor(
        this: *mut Self,
        local_isolate: *mut LocalIsolate,
        compile_zone: *mut Zone,
        info: *mut UnoptimizedCompilationInfo,
        ast_string_constants: *const AstStringConstants,
        eager_inner_literals: *mut vector_FunctionLiteral_ptr,
        script: Handle<Script>,
    ) {
        (*this).local_isolate_ = local_isolate;
        (*this).zone_ = compile_zone;
        BytecodeArrayBuilder::ctor(
            &raw mut (*this).builder_,
            Self::zone(this),
            UnoptimizedCompilationInfo::num_parameters_including_this(info),
            Scope::num_stack_slots(UnoptimizedCompilationInfo::scope(info) as *const Scope),
            UnoptimizedCompilationInfo::feedback_vector_spec(info),
            UnoptimizedCompilationInfo::SourcePositionRecordingMode(info),
        );
        (*this).info_ = info;
        (*this).ast_string_constants_ = ast_string_constants;
        (*this).closure_scope_ = UnoptimizedCompilationInfo::scope(info);
        (*this).current_scope_ = UnoptimizedCompilationInfo::scope(info) as *mut Scope;
        (*this).eager_inner_literals_ = eager_inner_literals;
        (*this).script_ = script;
        (*this).feedback_slot_cache_ = Zone::New_FeedbackSlotCache(Self::zone(this), Self::zone(this));
        (*this).top_level_builder_ = Zone::internal_New_T_102_41a51::<BytecodeGenerator_TopLevelDeclarationsBuilder>(
            Self::zone(this),
            BytecodeGenerator_TopLevelDeclarationsBuilder::new(),
        );
        (*this).block_coverage_builder_ = std::ptr::null_mut::<BlockCoverageBuilder>();
        (*this).function_literals_ =
            ZoneVector_pair_FunctionLiteral_ptr_usize::internal_new_usize_Zone_ptr_20dcb(0, Self::zone(this));
        (*this).native_function_literals_ = ZoneVector_b0f7::internal_new_usize_Zone_ptr_20dcb(0, Self::zone(this));
        (*this).object_literals_ = ZoneVector_04d5::internal_new_usize_Zone_ptr_20dcb(0, Self::zone(this));
        (*this).array_literals_ = ZoneVector_011a::internal_new_usize_Zone_ptr_20dcb(0, Self::zone(this));
        (*this).class_literals_ =
            ZoneVector_pair_ClassLiteral_ptr_usize::internal_new_usize_Zone_ptr_20dcb(0, Self::zone(this));
        (*this).template_objects_ =
            ZoneVector_pair_GetTemplateObject_ptr_usize::internal_new_usize_Zone_ptr_20dcb(0, Self::zone(this));
        (*this).vars_in_hole_check_bitmap_ =
            ZoneVector::<*mut Variable>::internal_new_usize_Zone_ptr_b8ab7(0, Self::zone(this));
        (*this).eval_calls_ =
            ZoneVector_pair_Call_ptr_Scope_ptr::internal_new_usize_Zone_ptr_95fd7(0, Self::zone(this));
        (*this).proto_assign_seq_ = ZoneVector_8bb0::internal_new_usize_Zone_ptr_20dcb(0, Self::zone(this));
        (*this).execution_control_ = std::ptr::null_mut::<BytecodeGenerator_ControlScope>();
        (*this).execution_context_ = std::ptr::null_mut::<BytecodeGenerator_ContextScope>();
        (*this).execution_result_ = std::ptr::null_mut::<BytecodeGenerator_ExpressionResultScope>();
        (*this).incoming_new_target_or_generator_ = Register::new(Register::kInvalidIndex);
        (*this).current_disposables_stack_ = Register::new(Register::kInvalidIndex);
        (*this).optional_chaining_null_labels_ = std::ptr::null_mut::<BytecodeLabels>();
        (*this).dummy_feedback_slot_ =
            SharedFeedbackSlot::new(Self::feedback_spec(this), feedback_slot_kind::kCompareOp);
        (*this).generator_jump_table_ = std::ptr::null_mut::<BytecodeJumpTable>();
        (*this).suspend_count_ = 0;
        (*this).loop_depth_ = 0;
        (*this).hole_check_bitmap_ = 0;
        (*this).current_loop_scope_ = std::ptr::null_mut::<BytecodeGenerator_LoopScope>();
        (*this).current_for_in_scope_ = std::ptr::null_mut::<BytecodeGenerator_ForInScope>();
        (*this).catch_prediction_ = HandlerTable::UNCAUGHT;
        if UnoptimizedCompilationInfo::has_source_range_map(info) {
            (*this).block_coverage_builder_ = Zone::internal_New_T_102_41a51::<BlockCoverageBuilder>(
                Self::zone(this),
                BlockCoverageBuilder::new(
                    Self::zone(this),
                    Self::builder(this),
                    UnoptimizedCompilationInfo::source_range_map(info),
                ),
            );
        }
    }

    pub unsafe fn FinalizeBytecode_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        script: Handle<Script>,
    ) -> Handle<BytecodeArray> {
        Self::AllocateDeferredConstants_Isolate(this, isolate, script);
        if !(*this).block_coverage_builder_.is_null() {
            let coverage_info = FactoryBase::<Factory>::internal_NewCoverageInfo_ZoneVector_SourceRange_ref_05472(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                BlockCoverageBuilder::slots((*this).block_coverage_builder_),
            );
            UnoptimizedCompilationInfo::set_coverage_info(Self::info(this), coverage_info);
            if (*v8_flags.p()).trace_block_coverage.to_bool() {
                rt::local!(os, StdoutStream);
                StdoutStream::ctor(os);
                let _os = rt::guard(os);
                CoverageInfo::CoverageInfoPrint(
                    coverage_info.internal_op_arrow_const_e867b().op_arrow(),
                    os as *mut ostream,
                    FunctionLiteral::GetDebugName(UnoptimizedCompilationInfo::literal(Self::info(this))),
                );
            }
        }
        if Self::HasStackOverflow(this) {
            return Handle::<BytecodeArray>::new();
        }
        let bytecode_array = BytecodeArrayBuilder::ToBytecodeArray_Isolate(Self::builder(this), isolate);
        BytecodeArray::set_source_positions_coverage_flags(
            bytecode_array.internal_op_arrow_const_e867b().op_arrow(),
            (*UnoptimizedCompilationInfo::flags(Self::info(this))).coverage_enabled(),
            (*UnoptimizedCompilationInfo::flags(Self::info(this))).block_coverage_enabled(),
        );
        if (*this).incoming_new_target_or_generator_.is_valid() {
            BytecodeArray::set_incoming_new_target_or_generator_register(
                bytecode_array.internal_op_arrow_const_e867b().op_arrow(),
                (*this).incoming_new_target_or_generator_,
            );
        }
        bytecode_array
    }

    pub unsafe fn FinalizeBytecode_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        script: Handle<Script>,
    ) -> Handle<BytecodeArray> {
        Self::AllocateDeferredConstants_LocalIsolate(this, isolate, script);
        if !(*this).block_coverage_builder_.is_null() {
            let coverage_info = FactoryBase::<LocalFactory>::internal_NewCoverageInfo_ZoneVector_SourceRange_ref_e7f2a(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                BlockCoverageBuilder::slots((*this).block_coverage_builder_),
            );
            UnoptimizedCompilationInfo::set_coverage_info(Self::info(this), coverage_info);
            if (*v8_flags.p()).trace_block_coverage.to_bool() {
                rt::local!(os, StdoutStream);
                StdoutStream::ctor(os);
                let _os = rt::guard(os);
                CoverageInfo::CoverageInfoPrint(
                    coverage_info.internal_op_arrow_const_e867b().op_arrow(),
                    os as *mut ostream,
                    FunctionLiteral::GetDebugName(UnoptimizedCompilationInfo::literal(Self::info(this))),
                );
            }
        }
        if Self::HasStackOverflow(this) {
            return Handle::<BytecodeArray>::new();
        }
        let bytecode_array = BytecodeArrayBuilder::ToBytecodeArray_LocalIsolate(Self::builder(this), isolate);
        BytecodeArray::set_source_positions_coverage_flags(
            bytecode_array.internal_op_arrow_const_e867b().op_arrow(),
            (*UnoptimizedCompilationInfo::flags(Self::info(this))).coverage_enabled(),
            (*UnoptimizedCompilationInfo::flags(Self::info(this))).block_coverage_enabled(),
        );
        if (*this).incoming_new_target_or_generator_.is_valid() {
            BytecodeArray::set_incoming_new_target_or_generator_register(
                bytecode_array.internal_op_arrow_const_e867b().op_arrow(),
                (*this).incoming_new_target_or_generator_,
            );
        }
        bytecode_array
    }

    pub unsafe fn FinalizeSourcePositionTable_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
    ) -> DirectHandle<TrustedByteArray> {
        let source_position_table = BytecodeArrayBuilder::ToSourcePositionTable_Isolate(Self::builder(this), isolate);
        let logger = Isolate::v8_file_logger(isolate);
        if V8FileLogger::is_listening_to_code_events(logger) {
            V8FileLogger::CodeLinePosInfoRecordEvent(
                logger,
                BytecodeArray::GetFirstBytecodeAddress(
                    UnoptimizedCompilationInfo::bytecode_array((*this).info_)
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                ),
                source_position_table.internal_op_deref_const_6bcd5(),
                JitCodeEvent::BYTE_CODE,
            );
        }
        source_position_table
    }

    pub unsafe fn FinalizeSourcePositionTable_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
    ) -> DirectHandle<TrustedByteArray> {
        let source_position_table =
            BytecodeArrayBuilder::ToSourcePositionTable_LocalIsolate(Self::builder(this), isolate);
        let logger = LocalIsolate::v8_file_logger(isolate);
        if (*logger).is_listening_to_code_events() {
            LocalLogger::CodeLinePosInfoRecordEvent(
                logger,
                BytecodeArray::GetFirstBytecodeAddress(
                    UnoptimizedCompilationInfo::bytecode_array((*this).info_)
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                ),
                source_position_table.internal_op_deref_const_6bcd5(),
                JitCodeEvent::BYTE_CODE,
            );
        }
        source_position_table
    }

    pub unsafe fn AllocateDeferredConstants_Isolate(this: *mut Self, isolate: *mut Isolate, script: Handle<Script>) {
        if BytecodeGenerator_TopLevelDeclarationsBuilder::has_top_level_declaration(Self::top_level_builder(this)) {
            // Build global declaration pair array.
            let declarations = BytecodeGenerator_TopLevelDeclarationsBuilder::AllocateDeclarations_Isolate(
                Self::top_level_builder(this),
                Self::info(this),
                this,
                script,
                isolate,
            );
            if declarations.base.is_null() {
                Self::SetStackOverflow(this);
                return;
            }
            BytecodeArrayBuilder::SetDeferredConstantPoolEntry(
                Self::builder(this),
                BytecodeGenerator_TopLevelDeclarationsBuilder::constant_pool_entry(Self::top_level_builder(this)),
                Handle::<Object>::new_T_172::<FixedArray>(declarations),
            );
        }
        // Find or build shared function infos.
        for literal in rt::values(
            ZoneVector_pair_FunctionLiteral_ptr_usize::begin(&raw mut (*this).function_literals_),
            ZoneVector_pair_FunctionLiteral_ptr_usize::end(&raw mut (*this).function_literals_),
        ) {
            let expr = literal.first;
            let shared_info = Compiler::GetSharedFunctionInfo_Isolate(
                expr,
                DirectHandle::<Script>::internal_new_T_674_f08ef(script),
                isolate,
            );
            if shared_info.is_null() {
                Self::SetStackOverflow(this);
                return;
            }
            BytecodeArrayBuilder::SetDeferredConstantPoolEntry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::new_T_172::<SharedFunctionInfo>(indirect_handle_Isolate_ptr::<SharedFunctionInfo>(
                    shared_info,
                    isolate,
                )),
            );
        }
        // Find or build shared function infos for the native function templates.
        for literal in rt::values(
            ZoneVector_b0f7::begin(&raw mut (*this).native_function_literals_),
            ZoneVector_b0f7::end(&raw mut (*this).native_function_literals_),
        ) {
            // This should only happen for main-thread compilations.
            let expr = literal.first;
            let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
            // Compute the function template for the native function.
            let this_1 = NativeFunctionLiteral::extension(expr);
            let info: Local<FunctionTemplate> = ((**(this_1 as *const *const Extension_vtable))
                .GetNativeFunctionTemplate)(
                this_1,
                v8_isolate,
                rt::same_bytes(Utils::ToLocal_DirectHandle_InternalizedString(NativeFunctionLiteral::name(expr))),
            );
            let shared_info = FunctionTemplateInfo::GetOrCreateSharedFunctionInfo(
                isolate,
                Utils::OpenDirectHandle_FunctionTemplate_ptr(
                    Local::<FunctionTemplate>::op_deref(&raw const info),
                    false,
                ),
                MaybeDirectHandle::<Name>::new_T_259::<InternalizedString>(NativeFunctionLiteral::name(expr)),
            );
            BytecodeArrayBuilder::SetDeferredConstantPoolEntry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::new_T_172::<SharedFunctionInfo>(shared_info),
            );
        }
        for call in rt::values(
            ZoneVector_pair_Call_ptr_Scope_ptr::begin(&raw mut (*this).eval_calls_),
            ZoneVector_pair_Call_ptr_Scope_ptr::end(&raw mut (*this).eval_calls_),
        ) {
            let mut current = <internal_Tagged_c3d49<ScopeInfo>>::new();
            let index = Call::eval_scope_info_index(call.first) as i32;
            if <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_AcquireLoadTag_const_546b8(
                Script::infos(script.internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                index as u32,
                kAcquireLoad,
            )
            .base
            .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut current as *mut Tagged_HeapObject,
            ) {
                let _cmp = base_CmpEQImpl_T_T_424_f7a63::<ScopeInfo, ScopeInfo>(
                    current,
                    Scope::scope_info(call.second).internal_op_deref_const_a21ff(),
                );
                rt::check!(_cmp, V8_Fatal, c"current == *call.second->scope_info()");
            } else {
                <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_set_u32_Tagged_MaybeObject_ReleaseStoreTag_WriteBar_6ede2(Script::infos(script.internal_op_arrow_const_e867b().op_arrow()).op_arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, Call::eval_scope_info_index(call.first), Tagged_MaybeObject::internal_new_T_674_249b7::<ScopeInfo>(MakeWeak::<ScopeInfo>(Scope::scope_info(call.second).internal_op_deref_const_a21ff())), kReleaseStore, kDefaultMode);
            }
        }
        // Build object literal constant properties
        for literal in rt::values(
            ZoneVector_04d5::begin(&raw mut (*this).object_literals_),
            ZoneVector_04d5::end(&raw mut (*this).object_literals_),
        ) {
            let object_literal_builder = literal.first;
            if ObjectLiteralBoilerplateBuilder::properties_count(object_literal_builder) > 0 {
                // If constant properties is an empty fixed array, we've already added it
                // to the constant pool when visiting the object literal.
                let constant_properties = ObjectLiteralBoilerplateBuilder::GetOrBuildBoilerplateDescription_Isolate(
                    object_literal_builder,
                    isolate,
                );
                BytecodeArrayBuilder::SetDeferredConstantPoolEntry(
                    Self::builder(this),
                    literal.second,
                    Handle::<Object>::new_T_172::<ObjectBoilerplateDescription>(constant_properties),
                );
            }
        }
        // Build array literal constant elements
        for literal in rt::values(
            ZoneVector_011a::begin(&raw mut (*this).array_literals_),
            ZoneVector_011a::end(&raw mut (*this).array_literals_),
        ) {
            let array_literal_builder = literal.first;
            let constant_elements = ArrayLiteralBoilerplateBuilder::GetOrBuildBoilerplateDescription_Isolate(
                array_literal_builder,
                isolate,
            );
            BytecodeArrayBuilder::SetDeferredConstantPoolEntry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::new_T_172::<ArrayBoilerplateDescription>(constant_elements),
            );
        }
        // Build class literal boilerplates.
        for literal in rt::values(
            ZoneVector_pair_ClassLiteral_ptr_usize::begin(&raw mut (*this).class_literals_),
            ZoneVector_pair_ClassLiteral_ptr_usize::end(&raw mut (*this).class_literals_),
        ) {
            let class_literal = literal.first;
            let class_boilerplate = ClassBoilerplate::New_Isolate(isolate, class_literal, allocation_type::kOld);
            BytecodeArrayBuilder::SetDeferredConstantPoolEntry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::new_T_172::<ClassBoilerplate>(class_boilerplate),
            );
        }
        // Build template literals.
        for literal in rt::values(
            ZoneVector_pair_GetTemplateObject_ptr_usize::begin(&raw mut (*this).template_objects_),
            ZoneVector_pair_GetTemplateObject_ptr_usize::end(&raw mut (*this).template_objects_),
        ) {
            let get_template_object = literal.first;
            let description = GetTemplateObject::GetOrBuildDescription_Isolate(get_template_object, isolate);
            BytecodeArrayBuilder::SetDeferredConstantPoolEntry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::new_T_172::<TemplateObjectDescription>(description),
            );
        }
        // Build sequence proto object literal constant properties
        for literal in rt::each(
            ZoneVector_8bb0::begin(&raw mut (*this).proto_assign_seq_),
            ZoneVector_8bb0::end(&raw mut (*this).proto_assign_seq_),
        ) {
            // If constant properties is an empty fixed array, we've already added it
            // to the constant pool when visiting the object literal.
            let constant_properties =
                ProtoAssignmentSeqBuilder::GetOrBuildBoilerplateDescription_Isolate((*literal).first, isolate, script);
            BytecodeArrayBuilder::SetDeferredConstantPoolEntry(
                Self::builder(this),
                (*literal).second,
                Handle::<Object>::new_T_172::<ObjectBoilerplateDescription>(constant_properties),
            );
        }
    }

    pub unsafe fn AllocateDeferredConstants_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        script: Handle<Script>,
    ) {
        if BytecodeGenerator_TopLevelDeclarationsBuilder::has_top_level_declaration(Self::top_level_builder(this)) {
            // Build global declaration pair array.
            let declarations = BytecodeGenerator_TopLevelDeclarationsBuilder::AllocateDeclarations_LocalIsolate(
                Self::top_level_builder(this),
                Self::info(this),
                this,
                script,
                isolate,
            );
            if declarations.base.is_null() {
                Self::SetStackOverflow(this);
                return;
            }
            BytecodeArrayBuilder::SetDeferredConstantPoolEntry(
                Self::builder(this),
                BytecodeGenerator_TopLevelDeclarationsBuilder::constant_pool_entry(Self::top_level_builder(this)),
                Handle::<Object>::new_T_172::<FixedArray>(declarations),
            );
        }
        // Find or build shared function infos.
        for literal in rt::values(
            ZoneVector_pair_FunctionLiteral_ptr_usize::begin(&raw mut (*this).function_literals_),
            ZoneVector_pair_FunctionLiteral_ptr_usize::end(&raw mut (*this).function_literals_),
        ) {
            let expr = literal.first;
            let shared_info = Compiler::GetSharedFunctionInfo_LocalIsolate(
                expr,
                DirectHandle::<Script>::internal_new_T_674_f08ef(script),
                isolate,
            );
            if shared_info.is_null() {
                Self::SetStackOverflow(this);
                return;
            }
            BytecodeArrayBuilder::SetDeferredConstantPoolEntry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::new_T_172::<SharedFunctionInfo>(
                    indirect_handle_LocalIsolate_ptr::<SharedFunctionInfo>(shared_info, isolate),
                ),
            );
        }
        // Find or build shared function infos for the native function templates.
        for literal in rt::values(
            ZoneVector_b0f7::begin(&raw mut (*this).native_function_literals_),
            ZoneVector_b0f7::end(&raw mut (*this).native_function_literals_),
        ) {
            // This should only happen for main-thread compilations.
            let expr = literal.first;
            let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
            // Compute the function template for the native function.
            let this_1 = NativeFunctionLiteral::extension(expr);
            let info: Local<FunctionTemplate> = ((**(this_1 as *const *const Extension_vtable))
                .GetNativeFunctionTemplate)(
                this_1,
                v8_isolate,
                rt::same_bytes(Utils::ToLocal_DirectHandle_InternalizedString(NativeFunctionLiteral::name(expr))),
            );
            let shared_info = FunctionTemplateInfo::GetOrCreateSharedFunctionInfo_LocalIsolate_ptr(
                isolate,
                Utils::OpenDirectHandle_FunctionTemplate_ptr(
                    Local::<FunctionTemplate>::op_deref(&raw const info),
                    false,
                ),
                DirectHandle::<Name>::new_T_669::<InternalizedString>(NativeFunctionLiteral::name(expr)),
            );
            BytecodeArrayBuilder::SetDeferredConstantPoolEntry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::new_T_172::<SharedFunctionInfo>(shared_info),
            );
        }
        for call in rt::values(
            ZoneVector_pair_Call_ptr_Scope_ptr::begin(&raw mut (*this).eval_calls_),
            ZoneVector_pair_Call_ptr_Scope_ptr::end(&raw mut (*this).eval_calls_),
        ) {
            let mut current = <internal_Tagged_c3d49<ScopeInfo>>::new();
            let index = Call::eval_scope_info_index(call.first) as i32;
            if <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_AcquireLoadTag_const_546b8(
                Script::infos(script.internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                index as u32,
                kAcquireLoad,
            )
            .base
            .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut current as *mut Tagged_HeapObject,
            ) {
                let _cmp = base_CmpEQImpl_T_T_424_f7a63::<ScopeInfo, ScopeInfo>(
                    current,
                    Scope::scope_info(call.second).internal_op_deref_const_a21ff(),
                );
                rt::check!(_cmp, V8_Fatal, c"current == *call.second->scope_info()");
            } else {
                <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_set_u32_Tagged_MaybeObject_ReleaseStoreTag_WriteBar_6ede2(Script::infos(script.internal_op_arrow_const_e867b().op_arrow()).op_arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, Call::eval_scope_info_index(call.first), Tagged_MaybeObject::internal_new_T_674_249b7::<ScopeInfo>(MakeWeak::<ScopeInfo>(Scope::scope_info(call.second).internal_op_deref_const_a21ff())), kReleaseStore, kDefaultMode);
            }
        }
        // Build object literal constant properties
        for literal in rt::values(
            ZoneVector_04d5::begin(&raw mut (*this).object_literals_),
            ZoneVector_04d5::end(&raw mut (*this).object_literals_),
        ) {
            let object_literal_builder = literal.first;
            if ObjectLiteralBoilerplateBuilder::properties_count(object_literal_builder) > 0 {
                // If constant properties is an empty fixed array, we've already added it
                // to the constant pool when visiting the object literal.
                let constant_properties =
                    ObjectLiteralBoilerplateBuilder::GetOrBuildBoilerplateDescription_LocalIsolate(
                        object_literal_builder,
                        isolate,
                    );
                BytecodeArrayBuilder::SetDeferredConstantPoolEntry(
                    Self::builder(this),
                    literal.second,
                    Handle::<Object>::new_T_172::<ObjectBoilerplateDescription>(constant_properties),
                );
            }
        }
        // Build array literal constant elements
        for literal in rt::values(
            ZoneVector_011a::begin(&raw mut (*this).array_literals_),
            ZoneVector_011a::end(&raw mut (*this).array_literals_),
        ) {
            let array_literal_builder = literal.first;
            let constant_elements = ArrayLiteralBoilerplateBuilder::GetOrBuildBoilerplateDescription_LocalIsolate(
                array_literal_builder,
                isolate,
            );
            BytecodeArrayBuilder::SetDeferredConstantPoolEntry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::new_T_172::<ArrayBoilerplateDescription>(constant_elements),
            );
        }
        // Build class literal boilerplates.
        for literal in rt::values(
            ZoneVector_pair_ClassLiteral_ptr_usize::begin(&raw mut (*this).class_literals_),
            ZoneVector_pair_ClassLiteral_ptr_usize::end(&raw mut (*this).class_literals_),
        ) {
            let class_literal = literal.first;
            let class_boilerplate = ClassBoilerplate::New_LocalIsolate(isolate, class_literal, allocation_type::kOld);
            BytecodeArrayBuilder::SetDeferredConstantPoolEntry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::new_T_172::<ClassBoilerplate>(class_boilerplate),
            );
        }
        // Build template literals.
        for literal in rt::values(
            ZoneVector_pair_GetTemplateObject_ptr_usize::begin(&raw mut (*this).template_objects_),
            ZoneVector_pair_GetTemplateObject_ptr_usize::end(&raw mut (*this).template_objects_),
        ) {
            let get_template_object = literal.first;
            let description = GetTemplateObject::GetOrBuildDescription_LocalIsolate(get_template_object, isolate);
            BytecodeArrayBuilder::SetDeferredConstantPoolEntry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::new_T_172::<TemplateObjectDescription>(description),
            );
        }
        // Build sequence proto object literal constant properties
        for literal in rt::each(
            ZoneVector_8bb0::begin(&raw mut (*this).proto_assign_seq_),
            ZoneVector_8bb0::end(&raw mut (*this).proto_assign_seq_),
        ) {
            // If constant properties is an empty fixed array, we've already added it
            // to the constant pool when visiting the object literal.
            let constant_properties = ProtoAssignmentSeqBuilder::GetOrBuildBoilerplateDescription_LocalIsolate(
                (*literal).first,
                isolate,
                script,
            );
            BytecodeArrayBuilder::SetDeferredConstantPoolEntry(
                Self::builder(this),
                (*literal).second,
                Handle::<Object>::new_T_172::<ObjectBoilerplateDescription>(constant_properties),
            );
        }
    }
}

pub unsafe fn NeedsContextInitialization(scope: *mut DeclarationScope) -> bool {
    Scope::NeedsContext(scope as *const Scope)
        && !Scope::is_script_scope(scope as *const Scope)
        && !Scope::is_module_scope(scope as *const Scope)
}

impl BytecodeGenerator {
    pub unsafe fn GenerateBytecode(this: *mut Self, stack_limit: usize) {
        Self::InitializeAstVisitor(this, stack_limit);
        if (*v8_flags.p()).stress_lazy_compilation.to_u32() != 0
            && LocalIsolate::is_main_thread((*this).local_isolate_)
            && !Bootstrapper::IsActive(Isolate::bootstrapper(LocalIsolate::AsIsolate((*this).local_isolate_)))
        {
            // Trigger stack overflow with 1/stress_lazy_compilation probability.
            // Do this only for the main thread compilations because querying random
            // numbers from background threads will make the random values dependent
            // on the thread scheduling and thus non-deterministic.
            (*this).stack_overflow_ =
                RandomNumberGenerator::NextDouble(LocalIsolate::fuzzer_rng((*this).local_isolate_))
                    < 1.0 / (*v8_flags.p()).stress_lazy_compilation.to_u32() as f64;
        }
        // Initialize the incoming context.
        rt::local!(incoming_context, BytecodeGenerator_ContextScope);
        BytecodeGenerator_ContextScope::ctor(
            incoming_context,
            this,
            Self::closure_scope(this) as *mut Scope,
            Register::new(Register::kInvalidIndex),
        );
        let _incoming_context = rt::guard(incoming_context);
        // Initialize control scope.
        rt::local!(control, BytecodeGenerator_ControlScopeForTopLevel);
        BytecodeGenerator_ControlScopeForTopLevel::ctor(control, this);
        let _control = rt::guard(control);
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        Self::AllocateTopLevelRegisters(this);
        BytecodeArrayBuilder::EmitFunctionStartSourcePosition(
            Self::builder(this),
            FunctionLiteral::start_position(UnoptimizedCompilationInfo::literal(Self::info(this))),
        );
        if FunctionLiteral::CanSuspend(UnoptimizedCompilationInfo::literal(Self::info(this))) {
            Self::BuildGeneratorPrologue(this);
        }
        if NeedsContextInitialization(Self::closure_scope(this)) {
            // Push a new inner context scope for the function.
            Self::BuildNewLocalActivationContext(this);
            rt::local!(local_function_context, BytecodeGenerator_ContextScope);
            BytecodeGenerator_ContextScope::ctor(
                local_function_context,
                this,
                Self::closure_scope(this) as *mut Scope,
                Register::new(Register::kInvalidIndex),
            );
            let _local_function_context = rt::guard(local_function_context);
            Self::BuildLocalActivationContextInitialization(this);
            Self::GenerateBytecodeBody(this);
        } else {
            Self::GenerateBytecodeBody(this);
        }
        // Reset variables with hole check bitmap indices for subsequent compilations
        // in the same parsing zone.
        for var in rt::values(
            ZoneVector::<*mut Variable>::begin(&raw mut (*this).vars_in_hole_check_bitmap_),
            ZoneVector::<*mut Variable>::end(&raw mut (*this).vars_in_hole_check_bitmap_),
        ) {
            Variable::ResetHoleCheckBitmapIndex(var);
        }
        // Check that we are not falling off the end.
        if FunctionLiteral::CanSuspend(UnoptimizedCompilationInfo::literal(Self::info(this))) {
            Self::BuildGeneratorEpilogue(this);
        }
    }

    pub unsafe fn GenerateBytecodeBody(this: *mut Self) {
        Self::GenerateBodyPrologue(this);
        if IsBaseConstructor(Self::function_kind(this)) {
            Self::GenerateBaseConstructorBody(this);
        } else if Self::function_kind(this) == function_kind::kDerivedConstructor {
            Self::GenerateDerivedConstructorBody(this);
        } else if IsAsyncFunction(Self::function_kind(this)) || IsModuleWithTopLevelAwait(Self::function_kind(this)) {
            if IsAsyncGeneratorFunction(Self::function_kind(this)) {
                Self::GenerateAsyncGeneratorFunctionBody(this);
            } else {
                Self::GenerateAsyncFunctionBody(this);
            }
        } else {
            let mut start: i32 = 0;
            if Self::BuildInitializationBlockForParametersIfExist(this) {
                start = 1;
            }
            if IsResumableFunction(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(this)))) {
                Self::BuildGeneratorObjectVariableInitialization(this);
            }
            Self::GenerateBodyStatements(this, start);
        }
    }

    pub unsafe fn GenerateBodyPrologue(this: *mut Self) {
        // Build the arguments object if it is used.
        Self::VisitArgumentsObject(this, DeclarationScope::arguments(Self::closure_scope(this)));
        // Build rest arguments array if it is used.
        let rest_parameter = DeclarationScope::rest_parameter(Self::closure_scope(this));
        Self::VisitRestArgumentsArray(this, rest_parameter);
        // Build assignment to the function name or {.this_function}
        // variables if used.
        Self::VisitThisFunctionVariable(this, DeclarationScope::function_var(Self::closure_scope(this)));
        Self::VisitThisFunctionVariable(this, DeclarationScope::this_function_var(Self::closure_scope(this)));
        // Build assignment to {new.target} variable if it is used.
        Self::VisitNewTargetVariable(this, DeclarationScope::new_target_var(Self::closure_scope(this)));
        let literal = UnoptimizedCompilationInfo::literal(Self::info(this));
        // Emit tracing call if requested to do so.
        if (*v8_flags.p()).trace.to_bool() {
            BytecodeArrayBuilder::CallRuntime(Self::builder(this), Runtime::kTraceEnter);
        }
        // Increment the function-scope block coverage counter.
        Self::BuildIncrementBlockCoverageCounterIfEnabled_AstNode_ptr(
            this,
            literal as *mut AstNode,
            source_range_kind::kBody,
        );
        // Visit declarations within the function scope.
        if Scope::is_script_scope(Self::closure_scope(this) as *const Scope) {
            Self::VisitGlobalDeclarations(this, Scope::declarations(Self::closure_scope(this) as *mut Scope));
        } else if Scope::is_module_scope(Self::closure_scope(this) as *const Scope) {
            Self::VisitModuleDeclarations(this, Scope::declarations(Self::closure_scope(this) as *mut Scope));
        } else {
            Self::VisitDeclarations(this, Scope::declarations(Self::closure_scope(this) as *mut Scope));
        }
        // Emit initializing assignments for module namespace imports (if any).
        Self::VisitModuleNamespaceImports(this);
    }

    pub unsafe fn GenerateBaseConstructorBody(this: *mut Self) {
        let literal = UnoptimizedCompilationInfo::literal(Self::info(this));
        // The derived constructor case is handled in VisitCallSuper.
        if FunctionLiteral::class_scope_has_private_brand(literal) {
            let scope = Scope::AsClassScope(Scope::outer_scope(
                UnoptimizedCompilationInfo::scope(Self::info(this)) as *const Scope
            ));
            Self::BuildPrivateBrandInitialization(
                this,
                BytecodeArrayBuilder::Receiver(Self::builder(this)),
                ClassScope::brand(scope),
            );
        }
        if FunctionLiteral::requires_instance_members_initializer(literal) {
            Self::BuildInstanceMemberInitialization(
                this,
                Register::function_closure(),
                BytecodeArrayBuilder::Receiver(Self::builder(this)),
            );
        }
        Self::GenerateBodyStatements(this, 0);
    }

    pub unsafe fn GenerateDerivedConstructorBody(this: *mut Self) {
        let literal = UnoptimizedCompilationInfo::literal(Self::info(this));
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

        rt::local!(check_return_value, BytecodeLabels);
        BytecodeLabels::ctor(check_return_value, Self::zone(this));
        let _check_return_value = rt::guard(check_return_value);
        let result = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        rt::local!(control, BytecodeGenerator_ControlScopeForDerivedConstructor);
        BytecodeGenerator_ControlScopeForDerivedConstructor::ctor(control, this, result, check_return_value);
        let _control = rt::guard(control);
        {
            let _elider = rt::scoped(BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(this));
            Self::GenerateBodyStatementsWithoutImplicitFinalReturn(this, 0);
        }
        if BytecodeLabels::empty(check_return_value) {
            if !BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
                Self::BuildThisVariableLoad(this);
                Self::BuildReturn(this, FunctionLiteral::return_position(literal));
            }
        } else {
            rt::local!(return_this, BytecodeLabels);
            BytecodeLabels::ctor(return_this, Self::zone(this));
            let _return_this = rt::guard(return_this);
            if !BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
                BytecodeArrayBuilder::Jump(Self::builder(this), BytecodeLabels::New(return_this));
            }
            BytecodeLabels::Bind(check_return_value, Self::builder(this));
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), result);
            BytecodeArrayBuilder::JumpIfUndefined(Self::builder(this), BytecodeLabels::New(return_this));
            Self::BuildReturn(this, FunctionLiteral::return_position(literal));
            BytecodeLabels::Bind(return_this, Self::builder(this));
            Self::BuildThisVariableLoad(this);
            Self::BuildReturn(this, FunctionLiteral::return_position(literal));
        }
    }

    pub unsafe fn GenerateAsyncFunctionBody(this: *mut Self) {
        // Async functions always return promises. Return values fulfill that promise,
        // while synchronously thrown exceptions reject that promise. This is handled
        // by surrounding the body statements in a try-catch block as follows:
        //
        // try {
        //   <inner_block>
        // } catch (.catch) {
        //   return %_AsyncFunctionReject(.generator_object, .catch);
        // }

        let mut literal = UnoptimizedCompilationInfo::literal(Self::info(this));
        Self::BuildGeneratorObjectVariableInitialization(this);
        let mut outer_catch_prediction = Self::catch_prediction(this);
        // When compiling a REPL script, use UNCAUGHT_ASYNC_AWAIT to preserve the
        // pending message so DevTools can inspect it.
        Self::set_catch_prediction(
            this,
            if Scope::is_repl_mode_scope(FunctionLiteral::scope(literal) as *const Scope) {
                HandlerTable::UNCAUGHT_ASYNC_AWAIT
            } else {
                HandlerTable::ASYNC_AWAIT
            },
        );
        Self::interpreter_BuildTryCatch_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryCatchStatement_97faf(
            this,
            BytecodeGenerator_GenerateAsyncFunctionBody_Lambda_1929 {
                this_: this,
                outer_catch_prediction: &raw mut outer_catch_prediction,
            },
            BytecodeGenerator_GenerateAsyncFunctionBody_Lambda_1933 { this_: this, literal: &raw mut literal },
            Self::catch_prediction(this),
            std::ptr::null_mut::<TryCatchStatement>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_GenerateAsyncFunctionBody_Lambda_1929 {
    pub this_: *mut BytecodeGenerator,
    pub outer_catch_prediction: *mut HandlerTable_CatchPrediction,
}

impl BytecodeGenerator_GenerateAsyncFunctionBody_Lambda_1929 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeGenerator::GenerateBodyStatements((*this).this_, 0);
        BytecodeGenerator::set_catch_prediction((*this).this_, *(*this).outer_catch_prediction);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_GenerateAsyncFunctionBody_Lambda_1933 {
    pub this_: *mut BytecodeGenerator,
    pub literal: *mut *mut FunctionLiteral,
}

impl BytecodeGenerator_GenerateAsyncFunctionBody_Lambda_1933 {
    #[inline]
    pub unsafe fn call(this: *const Self, context: Register) {
        let args = BytecodeRegisterAllocator::NewRegisterList(BytecodeGenerator::register_allocator((*this).this_), 2);
        BytecodeArrayBuilder::StoreAccumulatorInRegister(
            BytecodeArrayBuilder::MoveRegister(
                BytecodeGenerator::builder((*this).this_),
                BytecodeGenerator::generator_object((*this).this_),
                args.op_index(0),
            ),
            args.op_index(1),
        ); // exception
        if !Scope::is_repl_mode_scope(FunctionLiteral::scope(*(*this).literal) as *const Scope) {
            BytecodeArrayBuilder::SetPendingMessage(BytecodeArrayBuilder::LoadTheHole(BytecodeGenerator::builder(
                (*this).this_,
            )));
        }
        BytecodeArrayBuilder::CallRuntime_RegisterList(
            BytecodeGenerator::builder((*this).this_),
            Runtime::kInlineAsyncFunctionReject,
            args,
        );
        // TODO(358404372): Should this return have a statement position?
        // Without one it is not possible to apply a debugger breakpoint.
        BytecodeGenerator::BuildReturn((*this).this_, kNoSourcePosition);
    }
}

impl BytecodeGenerator {
    pub unsafe fn BuildInitializationBlockForParametersIfExist(this: *mut Self) -> bool {
        let body = FunctionLiteral::body(UnoptimizedCompilationInfo::literal(Self::info(this)));
        if ZoneList::<*mut Statement>::length(body) > 0 && (**ZoneList::<*mut Statement>::at(body, 0)).base.IsBlock() {
            let block = AstNode::AsBlock(*ZoneList::<*mut Statement>::at(body, 0) as *mut AstNode);
            if Block::is_initialization_block_for_parameters(block) {
                let _allocation_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                Self::VisitBlockDeclarationsAndStatements(this, block);
                return true;
            }
        }
        false
    }

    pub unsafe fn GenerateAsyncGeneratorFunctionBody(this: *mut Self) {
        Self::set_catch_prediction(this, HandlerTable::ASYNC_AWAIT);
        // For ES2017 Async Generators, we produce:
        //
        // try {
        //   InitialYield;
        //   ...body...;
        // } catch (.catch) {
        //   %AsyncGeneratorReject(generator, .catch);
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
        if Self::BuildInitializationBlockForParametersIfExist(this) {
            start = 1;
        }
        Self::BuildGeneratorObjectVariableInitialization(this);
        Self::interpreter_BuildTryFinally_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryFinallyStateme_56294(
            this,
            BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_1998 { this_: this, start: &raw mut start },
            BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_2014 { this_: this },
            Self::catch_prediction(this),
            std::ptr::null_mut::<TryFinallyStatement>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_1998 {
    pub this_: *mut BytecodeGenerator,
    pub start: *mut i32,
}

impl BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_1998 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeGenerator::interpreter_BuildTryCatch_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryCatchStatement_1ea27((*this).this_, BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_call_Lambda_2000 { this_: (*this).this_, start: (*this).start }, BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_call_Lambda_2001 { this_: (*this).this_ }, BytecodeGenerator::catch_prediction((*this).this_), std::ptr::null_mut::<TryCatchStatement>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_call_Lambda_2000 {
    pub this_: *mut BytecodeGenerator,
    pub start: *mut i32,
}

impl BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_call_Lambda_2000 {
    #[inline]
    pub unsafe fn call(this: *const Self) { BytecodeGenerator::GenerateBodyStatements((*this).this_, *(*this).start); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_call_Lambda_2001 {
    pub this_: *mut BytecodeGenerator,
}

impl BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_call_Lambda_2001 {
    #[inline]
    pub unsafe fn call(this: *const Self, context: Register) {
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new((*this).this_));
        let args = BytecodeRegisterAllocator::NewRegisterList(BytecodeGenerator::register_allocator((*this).this_), 2);
        // exception
        BytecodeArrayBuilder::CallRuntime_RegisterList(
            BytecodeArrayBuilder::SetPendingMessage(BytecodeArrayBuilder::LoadTheHole(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::MoveRegister(
                        BytecodeGenerator::builder((*this).this_),
                        BytecodeGenerator::generator_object((*this).this_),
                        args.op_index(0),
                    ),
                    args.op_index(1),
                ),
            )),
            Runtime::kInlineAsyncGeneratorReject,
            args,
        );
        BytecodeGenerator_ControlScope::ReturnAccumulator(
            BytecodeGenerator::execution_control((*this).this_),
            kNoSourcePosition,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_2014 {
    pub this_: *mut BytecodeGenerator,
}

impl BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_2014 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        body_continuation_token: Register,
        body_continuation_result: Register,
        message: Register,
    ) {
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new((*this).this_));
        let arg = BytecodeRegisterAllocator::NewRegister(BytecodeGenerator::register_allocator((*this).this_));
        BytecodeArrayBuilder::CallRuntime_Register(
            BytecodeArrayBuilder::MoveRegister(
                BytecodeGenerator::builder((*this).this_),
                BytecodeGenerator::generator_object((*this).this_),
                arg,
            ),
            Runtime::kInlineGeneratorClose,
            arg,
        );
    }
}

impl BytecodeGenerator {
    pub unsafe fn GenerateBodyStatements(this: *mut Self, start: i32) {
        Self::GenerateBodyStatementsWithoutImplicitFinalReturn(this, start);
        // Emit an implicit return instruction in case control flow can fall off the
        // end of the function without an explicit return being present on all paths.
        //
        // ControlScope is used instead of building the Return bytecode directly, as
        // the entire body is wrapped in a try-finally block for async generators.
        if !BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            BytecodeArrayBuilder::LoadUndefined(Self::builder(this));
            let pos = FunctionLiteral::return_position(UnoptimizedCompilationInfo::literal(Self::info(this)));
            if IsAsyncFunction(Self::function_kind(this)) || IsModuleWithTopLevelAwait(Self::function_kind(this)) {
                BytecodeGenerator_ControlScope::AsyncReturnAccumulator(Self::execution_control(this), pos);
            } else {
                BytecodeGenerator_ControlScope::ReturnAccumulator(Self::execution_control(this), pos);
            }
        }
    }

    pub unsafe fn GenerateBodyStatementsWithoutImplicitFinalReturn(this: *mut Self, mut start: i32) {
        let mut body = FunctionLiteral::body(UnoptimizedCompilationInfo::literal(Self::info(this)));
        if !Self::closure_scope(this).is_null()
            && (Scope::has_using_declaration(Self::closure_scope(this) as *const Scope)
                || Scope::has_await_using_declaration(Self::closure_scope(this) as *const Scope))
        {
            Self::interpreter_BuildDisposeScope_Lambda_Lambda_bool_3062_c23de(
                this,
                BytecodeGenerator_GenerateBodyStatementsWithoutImplicitFinalReturn_Lambda {
                    this_: this,
                    body: &raw mut body,
                    start: &raw mut start,
                },
                Scope::has_await_using_declaration(Self::closure_scope(this) as *const Scope),
            );
        } else {
            Self::VisitStatements(this, body, start);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_GenerateBodyStatementsWithoutImplicitFinalReturn_Lambda {
    pub this_: *mut BytecodeGenerator,
    pub body: *mut *mut ZoneList<*mut Statement>,
    pub start: *mut i32,
}

impl BytecodeGenerator_GenerateBodyStatementsWithoutImplicitFinalReturn_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeGenerator::VisitStatements((*this).this_, *(*this).body, *(*this).start);
    }
}

impl BytecodeGenerator {
    pub unsafe fn AllocateTopLevelRegisters(this: *mut Self) {
        if IsResumableFunction(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(this)))) {
            // Either directly use generator_object_var or allocate a new register for
            // the incoming generator object.
            let generator_object_var = DeclarationScope::generator_object_var(Self::closure_scope(this));
            if Variable::location(generator_object_var) == LOCAL {
                (*this).incoming_new_target_or_generator_ =
                    Self::GetRegisterForLocalVariable(this, generator_object_var);
            } else {
                (*this).incoming_new_target_or_generator_ =
                    BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            }
        } else if !DeclarationScope::new_target_var(Self::closure_scope(this)).is_null() {
            // Either directly use new_target_var or allocate a new register for
            // the incoming new target object.
            let new_target_var = DeclarationScope::new_target_var(Self::closure_scope(this));
            if Variable::location(new_target_var) == LOCAL {
                (*this).incoming_new_target_or_generator_ = Self::GetRegisterForLocalVariable(this, new_target_var);
            } else {
                (*this).incoming_new_target_or_generator_ =
                    BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            }
        }
    }

    pub unsafe fn BuildGeneratorPrologue(this: *mut Self) {
        (*this).generator_jump_table_ = BytecodeArrayBuilder::AllocateJumpTable(
            Self::builder(this),
            FunctionLiteral::suspend_count(UnoptimizedCompilationInfo::literal(Self::info(this))),
            0,
        );
        // If the generator is not undefined, this is a resume, so perform state
        // dispatch.
        BytecodeArrayBuilder::SwitchOnGeneratorState(
            Self::builder(this),
            Self::generator_object(this),
            (*this).generator_jump_table_,
        );
        // Otherwise, fall-through to the ordinary function prologue, after which we
        // will run into the generator object creation and other extra code inserted
        // by the parser.
    }

    pub unsafe fn BuildGeneratorEpilogue(this: *mut Self) {
        BytecodeArrayBuilder::TrimJumpTable(Self::builder(this), (*this).generator_jump_table_, (*this).suspend_count_);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*this).suspend_count_,
            BytecodeJumpTable::size((*this).generator_jump_table_),
        );
        rt::check!(_cmp, V8_Fatal, c"suspend_count_ == generator_jump_table_->size()");
    }

    pub unsafe fn VisitBlock(this: *mut Self, stmt: *mut Block) {
        // Visit declarations and statements.
        let _current_scope = rt::scoped(BytecodeGenerator_CurrentScope::new(this, Block::scope(stmt)));
        if !Block::scope(stmt).is_null() && Scope::NeedsContext(Block::scope(stmt)) {
            Self::BuildNewLocalBlockContext(this, Block::scope(stmt));
            rt::local!(scope, BytecodeGenerator_ContextScope);
            BytecodeGenerator_ContextScope::ctor(
                scope,
                this,
                Block::scope(stmt),
                Register::new(Register::kInvalidIndex),
            );
            let _scope = rt::guard(scope);
            Self::VisitBlockMaybeDispose(this, stmt);
        } else {
            Self::VisitBlockMaybeDispose(this, stmt);
        }
    }

    pub unsafe fn VisitBlockMaybeDispose(this: *mut Self, mut stmt: *mut Block) {
        if !Block::scope(stmt).is_null()
            && (Scope::has_using_declaration(Block::scope(stmt))
                || Scope::has_await_using_declaration(Block::scope(stmt)))
        {
            Self::interpreter_BuildDisposeScope_Lambda_Lambda_bool_3062_93f97(
                this,
                BytecodeGenerator_VisitBlockMaybeDispose_Lambda { this_: this, stmt: &raw mut stmt },
                Scope::has_await_using_declaration(Block::scope(stmt)),
            );
        } else {
            Self::VisitBlockDeclarationsAndStatements(this, stmt);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_VisitBlockMaybeDispose_Lambda {
    pub this_: *mut BytecodeGenerator,
    pub stmt: *mut *mut Block,
}

impl BytecodeGenerator_VisitBlockMaybeDispose_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeGenerator::VisitBlockDeclarationsAndStatements((*this).this_, *(*this).stmt);
    }
}

impl BytecodeGenerator {
    pub unsafe fn VisitBlockDeclarationsAndStatements(this: *mut Self, stmt: *mut Block) {
        rt::local!(block_builder, BlockBuilder);
        BlockBuilder::ctor(
            block_builder,
            Self::builder(this),
            (*this).block_coverage_builder_,
            stmt as *mut BreakableStatement,
        );
        let _block_builder = rt::guard(block_builder);
        if !Block::scope(stmt).is_null() {
            Self::VisitDeclarations(this, Scope::declarations(Block::scope(stmt)));
        }
        if Block::is_breakable(stmt) {
            rt::local!(execution_control, BytecodeGenerator_ControlScopeForBreakable);
            BytecodeGenerator_ControlScopeForBreakable::ctor(
                execution_control,
                this,
                stmt as *mut BreakableStatement,
                block_builder as *mut BreakableControlFlowBuilder,
            );
            let _execution_control = rt::guard(execution_control);
            {
                let _branch_elider = rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(
                    BytecodeGenerator_ControlScopeForBreakable::merge_elider(execution_control),
                ));
                Self::VisitStatements(this, Block::statements(stmt), 0);
            }
            BytecodeGenerator_HoleCheckElisionMergeScope::Merge(
                BytecodeGenerator_ControlScopeForBreakable::merge_elider(execution_control),
            );
        } else {
            Self::VisitStatements(this, Block::statements(stmt), 0);
        }
    }

    pub unsafe fn VisitVariableDeclaration(this: *mut Self, decl: *mut VariableDeclaration) {
        let variable = Declaration::var(decl as *const Declaration);
        // Unused variables don't need to be visited.
        if !Variable::is_used(variable) {
            return;
        }
        match Variable::location(variable) {
            UNALLOCATED | MODULE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            LOCAL => {
                if Variable::binding_needs_init(variable) {
                    let destination = BytecodeArrayBuilder::Local(Self::builder(this), Variable::index(variable));
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::LoadTdzHole(Self::builder(this)),
                        destination,
                    );
                }
            }
            PARAMETER => {
                if Variable::binding_needs_init(variable) {
                    let destination = BytecodeArrayBuilder::Parameter(Self::builder(this), Variable::index(variable));
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::LoadTdzHole(Self::builder(this)),
                        destination,
                    );
                }
            }
            // REPL let's are stored in script contexts. They get initialized
            // with the hole the same way as normal context allocated variables.
            REPL_GLOBAL | CONTEXT => {
                if Variable::binding_needs_init(variable) {
                    BytecodeArrayBuilder::StoreContextSlot(
                        BytecodeArrayBuilder::LoadTdzHole(Self::builder(this)),
                        BytecodeGenerator_ContextScope::reg(Self::execution_context(this)),
                        variable,
                        0,
                    );
                }
            }
            LOOKUP => {
                let name = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                BytecodeArrayBuilder::CallRuntime_Register(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                            Self::builder(this),
                            Variable::raw_name(variable),
                        ),
                        name,
                    ),
                    Runtime::kDeclareEvalVar,
                    name,
                );
            }
            _ => {}
        }
    }

    pub unsafe fn VisitFunctionDeclaration(this: *mut Self, decl: *mut FunctionDeclaration) {
        let variable = Declaration::var(decl as *const Declaration);
        // Unused variables don't need to be visited.
        if !Variable::is_used(variable) {
            return;
        }
        match Variable::location(variable) {
            UNALLOCATED | MODULE => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            PARAMETER | LOCAL => {
                Self::VisitFunctionLiteral(this, FunctionDeclaration::fun(decl));
                Self::BuildVariableAssignment(
                    this,
                    variable,
                    Token::kInit,
                    hole_check_mode::kElided,
                    lookup_hoisting_mode::kNormal,
                );
            }
            REPL_GLOBAL | CONTEXT => {
                Self::VisitFunctionLiteral(this, FunctionDeclaration::fun(decl));
                BytecodeArrayBuilder::StoreContextSlot(
                    Self::builder(this),
                    BytecodeGenerator_ContextScope::reg(Self::execution_context(this)),
                    variable,
                    0,
                );
            }
            LOOKUP => {
                let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                        Self::builder(this),
                        Variable::raw_name(variable),
                    ),
                    args.op_index(0),
                );
                Self::VisitFunctionLiteral(this, FunctionDeclaration::fun(decl));
                BytecodeArrayBuilder::CallRuntime_RegisterList(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), args.op_index(1)),
                    Runtime::kDeclareEvalFunction,
                    args,
                );
            }
            _ => {}
        }
    }

    pub unsafe fn VisitModuleNamespaceImports(this: *mut Self) {
        if !Scope::is_module_scope(Self::closure_scope(this) as *const Scope) {
            return;
        }
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        let module_request = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let descriptor = ModuleScope::module(Scope::AsModuleScope(Self::closure_scope(this) as *mut Scope));
        let range_1 = SourceTextModuleDescriptor::namespace_imports(descriptor);
        let mut begin_1 = map_40e3::begin_const(range_1 as *const map_40e3);
        let end_1 = map_40e3::end_const(range_1 as *const map_40e3);
        while __Cr_op_ne_T_T_02a41::<*const AstRawString, *const SourceTextModuleDescriptor_Entry, __tree_node_c9a1>(
            begin_1, end_1,
        ) {
            'next: {
                let entry =
                    *__map_const_iterator::<__tree_const_iterator_e3e2>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
                let var = DeclarationScope::LookupInModule(Self::closure_scope(this), entry.first);
                if !Variable::is_used(var) {
                    break 'next;
                }
                BytecodeArrayBuilder::CallRuntime_Register(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                            Self::builder(this),
                            Smi::FromInt((*entry.second).module_request),
                        ),
                        module_request,
                    ),
                    Runtime::kGetModuleNamespace,
                    module_request,
                );
                Self::BuildVariableAssignment(
                    this,
                    var,
                    Token::kInit,
                    hole_check_mode::kElided,
                    lookup_hoisting_mode::kNormal,
                );
            }
            __map_const_iterator::<__tree_const_iterator_e3e2>::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn BuildDeclareCall(this: *mut Self, id: Runtime_FunctionId) {
        if !BytecodeGenerator_TopLevelDeclarationsBuilder::has_top_level_declaration(Self::top_level_builder(this)) {
            return;
        }
        BytecodeGenerator_TopLevelDeclarationsBuilder::set_constant_pool_entry(
            Self::top_level_builder(this),
            BytecodeArrayBuilder::AllocateDeferredConstantPoolEntry(Self::builder(this)),
        );
        // Emit code to declare globals.
        let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
        BytecodeArrayBuilder::CallRuntime_RegisterList(
            BytecodeArrayBuilder::MoveRegister(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::LoadConstantPoolEntry(
                        Self::builder(this),
                        BytecodeGenerator_TopLevelDeclarationsBuilder::constant_pool_entry(Self::top_level_builder(
                            this,
                        )),
                    ),
                    args.op_index(0),
                ),
                Register::function_closure(),
                args.op_index(1),
            ),
            id,
            args,
        );
        BytecodeGenerator_TopLevelDeclarationsBuilder::mark_processed(Self::top_level_builder(this));
    }

    /// Visiting function for declarations list and statements are overridden.
    pub unsafe fn VisitModuleDeclarations(this: *mut Self, decls: *mut ThreadedListBase<Declaration>) {
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        let mut begin_1 = <ThreadedListBase<Declaration>>::base_begin_1acd5(decls);
        let end_1 = <ThreadedListBase<Declaration>>::end(decls);
        while !begin_1.op_eq(end_1) {
            'next: {
                let decl = *<ThreadedListBase_Iterator_<Declaration>>::op_deref(&raw mut begin_1);
                let var = Declaration::var(decl);
                if !Variable::is_used(var) {
                    break 'next;
                }
                if Variable::location(var) == MODULE {
                    if (*decl).base.IsFunctionDeclaration() {
                        let f = decl as *mut FunctionDeclaration;
                        Self::AddToEagerLiteralsIfEager(this, FunctionDeclaration::fun(f));
                        BytecodeGenerator_TopLevelDeclarationsBuilder::record_module_function_declaration(
                            Self::top_level_builder(this),
                        );
                    } else if Variable::IsExport(var) && Variable::binding_needs_init(var) {
                        BytecodeGenerator_TopLevelDeclarationsBuilder::record_module_variable_declaration(
                            Self::top_level_builder(this),
                        );
                    }
                } else {
                    let _inner_register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                    Self::Visit(this, decl as *mut AstNode);
                }
            }
            <ThreadedListBase_Iterator_<Declaration>>::base_op_inc_7d594(&raw mut begin_1);
        }
        Self::BuildDeclareCall(this, Runtime::kDeclareModuleExports);
    }

    pub unsafe fn VisitGlobalDeclarations(this: *mut Self, decls: *mut ThreadedListBase<Declaration>) {
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        let mut begin_1 = <ThreadedListBase<Declaration>>::base_begin_1acd5(decls);
        let end_1 = <ThreadedListBase<Declaration>>::end(decls);
        while !begin_1.op_eq(end_1) {
            let decl = *<ThreadedListBase_Iterator_<Declaration>>::op_deref(&raw mut begin_1);
            let var = Declaration::var(decl);
            if Variable::location(var) == UNALLOCATED {
                // var or function.
                if (*decl).base.IsFunctionDeclaration() {
                    BytecodeGenerator_TopLevelDeclarationsBuilder::record_global_function_declaration(
                        Self::top_level_builder(this),
                    );
                    let f = decl as *mut FunctionDeclaration;
                    Self::AddToEagerLiteralsIfEager(this, FunctionDeclaration::fun(f));
                } else {
                    BytecodeGenerator_TopLevelDeclarationsBuilder::record_global_variable_declaration(
                        Self::top_level_builder(this),
                    );
                }
            } else {
                // let or const. Handled in NewScriptContext.
            }
            <ThreadedListBase_Iterator_<Declaration>>::base_op_inc_7d594(&raw mut begin_1);
        }
        Self::BuildDeclareCall(this, Runtime::kDeclareGlobals);
    }

    pub unsafe fn VisitDeclarations(this: *mut Self, declarations: *mut ThreadedListBase<Declaration>) {
        let mut begin_1 = <ThreadedListBase<Declaration>>::base_begin_1acd5(declarations);
        let end_1 = <ThreadedListBase<Declaration>>::end(declarations);
        while !begin_1.op_eq(end_1) {
            {
                let decl = *<ThreadedListBase_Iterator_<Declaration>>::op_deref(&raw mut begin_1);
                let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                Self::Visit(this, decl as *mut AstNode);
            }
            <ThreadedListBase_Iterator_<Declaration>>::base_op_inc_7d594(&raw mut begin_1);
        }
    }

    // Helper to match a sequence of statements of the form:
    //   <Var>.prototype.<key> = <literal|function literal>
    // The first one in the sequence will assign <var>.
    // The subsequent ones must be about the same <var> to return true.

    pub unsafe fn IsPrototypeAssignment(
        this: *mut Self,
        stmt: *mut Statement,
        assignments: *mut unique_ptr_PrototypeAssignments,
    ) -> bool {
        // The expression Statement is an assignment
        // ========================================
        let expr_stmt = AstNode::AsExpressionStatement(stmt as *mut AstNode);
        if expr_stmt.is_null() {
            return false;
        }
        let assign = AstNode::AsAssignment((*expr_stmt).expression() as *mut AstNode);
        if assign.is_null() {
            return false;
        }
        let target = Assignment::target(assign) as *mut AstNode;
        let value = Assignment::value(assign);
        if Assignment::op(assign) != Token::kAssign {
            return false;
        }
        // The value (RHS) is something reasonable
        // =======================================
        if !(*value).base.IsLiteral() && !(*value).base.IsFunctionLiteral() {
            return false;
        }
        // The target (LHS) is a property
        // ==============================
        if !(*target).IsProperty() {
            return false;
        }
        let prop = AstNode::AsProperty(target);
        if !Expression::IsPropertyName(Property::key(prop)) {
            return false;
        }
        let prop_str = Literal::AsRawString(AstNode::AsLiteral(Property::key(prop) as *mut AstNode));
        if prop_str == AstStringConstants::proto_string(Self::ast_string_constants(this))
            || prop_str == AstStringConstants::constructor_string(Self::ast_string_constants(this))
        {
            return false;
        }
        // The target Object is the "prototype" property
        // =============================================
        if !(*Property::obj(prop)).base.IsProperty() {
            return false;
        }
        let proto_prop = AstNode::AsProperty(Property::obj(prop) as *mut AstNode);
        if !Expression::IsStringLiteral(Property::key(proto_prop))
            || AstStringConstants::prototype_string(Self::ast_string_constants(this))
                != Literal::AsRawString(AstNode::AsLiteral(Property::key(proto_prop) as *mut AstNode))
        {
            return false;
        }
        // Immediately on the left of "prototype" should be the leftmost object
        // ====================================================================
        if !(*Property::obj(proto_prop)).base.IsVariableProxy() {
            return false;
        }
        let tmp_var = VariableProxy::var(AstNode::AsVariableProxy(Property::obj(proto_prop) as *mut AstNode));
        let loc = Variable::location(tmp_var);
        if loc != PARAMETER && loc != LOCAL && !(loc == CONTEXT && Variable::maybe_assigned(tmp_var) == kNotAssigned) {
            return false;
        }
        if !(*assignments).to_bool() {
            // This is the first prototype assignment in the sequence.
            unique_ptr_PrototypeAssignments::op_assign_unique_ptr_PrototypeAssignments_ref(
                assignments,
                &mut rt::scoped(make_unique_c0e0(
                    tmp_var,
                    VariableProxy::hole_check_mode(AstNode::AsVariableProxy(Property::obj(proto_prop) as *mut AstNode)),
                    &mut ZoneVector_379b::new(Self::zone(this)),
                ))
                .0,
            );
            ZoneVector_379b::internal_reserve_usize_6018d(&raw mut (*(*assignments).op_arrow()).properties, 8);
            container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*const AstRawString>>::insert_AstRawString_ptr(
                &raw mut (*(*assignments).op_arrow()).duplicates.base,
                prop_str,
            );
        } else {
            if !container_internal_raw_hash_set_60269::<FlatHashSetPolicy<*const AstRawString>>::insert_AstRawString_ptr(&raw mut (*(*assignments).op_arrow()).duplicates.base, prop_str).second {
                return false;
            }
            if (*(*assignments).op_arrow()).var != tmp_var {
                // This prototype assignment is about another var.
                return false;
            }
        }
        // Success!
        ZoneVector_379b::internal_push_back_T_687cb(
            &raw mut (*(*assignments).op_arrow()).properties,
            &mut __Cr_make_pair_T_T_525_9be21::<*const AstRawString, *mut Expression>(prop_str, value),
        ); // This will be reused as part of an ObjectLiteral.
        true
    }

    #[inline(never)]
    pub unsafe fn VisitConsecutivePrototypeAssignments(
        this: *mut Self,
        mut assignments: unique_ptr_PrototypeAssignments,
    ) {
        let _assignments = rt::guard(&raw mut assignments);
        // Create a boiler plate object in the constant pool to be merged into the
        // proto.
        let entry = BytecodeArrayBuilder::AllocateDeferredConstantPoolEntry(Self::builder(this));
        ZoneVector_8bb0::internal_push_back_T_687cb(
            &raw mut (*this).proto_assign_seq_,
            &mut __Cr_make_pair_T_T_525_9be21::<*mut ProtoAssignmentSeqBuilder, usize>(
                Zone::New_ProtoAssignmentSeqBuilder(Self::zone(this), &raw mut (*assignments.op_arrow()).properties),
                entry,
            ),
        );
        let props =
            ProtoAssignmentSeqBuilder::properties((*ZoneVector_8bb0::back(&raw mut (*this).proto_assign_seq_)).first);
        let mut first_idx: i32 = -1;
        for p in rt::each(ZoneVector_379b::begin_const(props), ZoneVector_379b::end_const(props)) {
            let func = AstNode::AsFunctionLiteral((*p).second as *mut AstNode);
            if !func.is_null() {
                let idx = Self::GetNewClosureSlot(this, func);
                if first_idx == -1 {
                    first_idx = idx;
                }
                Self::AddToEagerLiteralsIfEager(this, func);
            }
        }
        // We need {first_idx} to be valid, even if it's unused.
        if first_idx == -1 {
            first_idx = 0;
        }
        // Load the variable whose prototype is to be set into the Accumulator.
        Self::BuildVariableLoad(
            this,
            (*assignments.op_arrow()).var,
            (*assignments.op_arrow()).hole_check_mode,
            typeof_mode::kNotInside,
        );
        // Merge in-place proto-def boilerplate object into the Accumulator.
        BytecodeArrayBuilder::SetPrototypeProperties(Self::builder(this), entry, first_idx as usize);
    }

    pub unsafe fn VisitStatements(this: *mut Self, statements: *const ZoneList<*mut Statement>, start: i32) {
        if BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            return;
        }
        let mut stmt_idx = start;
        'outer: while stmt_idx < ZoneList::<*mut Statement>::length(statements) {
            'next: {
                if (*v8_flags.p()).proto_assign_seq_opt.to_bool() {
                    let mut proto_assign_idx = stmt_idx;
                    // {VisitStatements} can be used for deep recursions, so this is a
                    // stack-friendly design: statically we only need one {unique_ptr}, and
                    // the actual storage is heap-allocated when it is needed.
                    let mut assignments = unique_ptr_PrototypeAssignments::new_157();
                    let _assignments = rt::guard(&raw mut assignments);
                    while proto_assign_idx < ZoneList::<*mut Statement>::length(statements)
                        && Self::IsPrototypeAssignment(
                            this,
                            *ZoneList::<*mut Statement>::at(statements, proto_assign_idx),
                            &raw mut assignments,
                        )
                    {
                        proto_assign_idx = proto_assign_idx.wrapping_add(1);
                    }
                    let num_assignments = proto_assign_idx.wrapping_sub(stmt_idx);
                    if num_assignments >= (*v8_flags.p()).proto_assign_seq_opt_count.to_u32() as i32 {
                        Self::VisitConsecutivePrototypeAssignments(
                            this,
                            unique_ptr_PrototypeAssignments::new(&raw mut assignments),
                        );
                        // The outer loop should now ignore
                        // these statements.
                        stmt_idx = proto_assign_idx.wrapping_sub(1);
                        break 'next;
                    }
                }
                // Allocate an outer register allocations scope for the statement.
                let stmt = *ZoneList::<*mut Statement>::at(statements, stmt_idx);
                // Allocate an outer register allocations scope for the statement.
                let _allocation_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                Self::Visit(this, stmt as *mut AstNode);
                if BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
                    break 'outer;
                }
            }
            stmt_idx = stmt_idx.wrapping_add(1);
        }
    }

    pub unsafe fn VisitExpressionStatement(this: *mut Self, stmt: *mut ExpressionStatement) {
        BytecodeArrayBuilder::SetStatementPosition_Statement_ptr(Self::builder(this), stmt as *mut Statement, true);
        Self::VisitForEffect(this, (*stmt).expression());
    }

    pub unsafe fn VisitEmptyStatement(this: *mut Self, stmt: *mut EmptyStatement) {}

    pub unsafe fn VisitIfStatement(this: *mut Self, stmt: *mut IfStatement) {
        rt::local!(conditional_builder, ConditionalControlFlowBuilder);
        ConditionalControlFlowBuilder::ctor(
            conditional_builder,
            Self::builder(this),
            (*this).block_coverage_builder_,
            &raw mut (*stmt).base.base,
        );
        let _conditional_builder = rt::guard(conditional_builder);
        BytecodeArrayBuilder::SetStatementPosition_Statement_ptr(Self::builder(this), stmt as *mut Statement, true);
        if Expression::ToBooleanIsTrue(IfStatement::condition(stmt)) {
            // Generate then block unconditionally as always true.
            ConditionalControlFlowBuilder::Then(conditional_builder);
            Self::Visit(this, IfStatement::then_statement(stmt) as *mut AstNode);
        } else if Expression::ToBooleanIsFalse(IfStatement::condition(stmt)) {
            // Generate else block unconditionally if it exists.
            if IfStatement::HasElseStatement(stmt) {
                ConditionalControlFlowBuilder::Else(conditional_builder);
                Self::Visit(this, IfStatement::else_statement(stmt) as *mut AstNode);
            }
        } else {
            // TODO(oth): If then statement is BreakStatement or
            // ContinueStatement we can reduce number of generated
            // jump/jump_ifs here. See BasicLoops test.
            Self::VisitForTest(
                this,
                IfStatement::condition(stmt),
                ConditionalControlFlowBuilder::then_labels(conditional_builder),
                ConditionalControlFlowBuilder::else_labels(conditional_builder),
                bytecode_generator_test_fallthrough::kThen,
            );
            let mut merge_elider = BytecodeGenerator_HoleCheckElisionMergeScope::new(this);
            {
                let _branch =
                    rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(&raw mut merge_elider));
                ConditionalControlFlowBuilder::Then(conditional_builder);
                Self::Visit(this, IfStatement::then_statement(stmt) as *mut AstNode);
            }
            {
                let _branch_2 =
                    rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(&raw mut merge_elider));
                if IfStatement::HasElseStatement(stmt) {
                    ConditionalControlFlowBuilder::JumpToEnd(conditional_builder);
                    ConditionalControlFlowBuilder::Else(conditional_builder);
                    Self::Visit(this, IfStatement::else_statement(stmt) as *mut AstNode);
                }
            }
            BytecodeGenerator_HoleCheckElisionMergeScope::Merge(&raw mut merge_elider);
        }
    }

    pub unsafe fn VisitSloppyBlockFunctionStatement(this: *mut Self, stmt: *mut SloppyBlockFunctionStatement) {
        Self::Visit(this, SloppyBlockFunctionStatement::statement(stmt) as *mut AstNode);
    }

    pub unsafe fn VisitContinueStatement(this: *mut Self, stmt: *mut ContinueStatement) {
        Self::AllocateBlockCoverageSlotIfEnabled(
            this,
            &raw mut (*stmt).base.base.base,
            source_range_kind::kContinuation,
        );
        BytecodeArrayBuilder::SetStatementPosition_Statement_ptr(Self::builder(this), &raw mut (*stmt).base.base, true);
        BytecodeGenerator_ControlScope::Continue(Self::execution_control(this), &raw mut (*(*stmt).target()).base.base);
    }

    pub unsafe fn VisitBreakStatement(this: *mut Self, stmt: *mut BreakStatement) {
        Self::AllocateBlockCoverageSlotIfEnabled(
            this,
            &raw mut (*stmt).base.base.base,
            source_range_kind::kContinuation,
        );
        BytecodeArrayBuilder::SetStatementPosition_Statement_ptr(Self::builder(this), &raw mut (*stmt).base.base, true);
        BytecodeGenerator_ControlScope::Break(Self::execution_control(this), (*stmt).target() as *mut Statement);
    }

    pub unsafe fn VisitReturnStatement(this: *mut Self, stmt: *mut ReturnStatement) {
        Self::AllocateBlockCoverageSlotIfEnabled(
            this,
            &raw mut (*stmt).base.base.base,
            source_range_kind::kContinuation,
        );
        BytecodeArrayBuilder::SetStatementPosition_Statement_ptr(Self::builder(this), &raw mut (*stmt).base.base, true);
        Self::VisitForAccumulatorValue(this, ReturnStatement::expression(stmt));
        let mut return_position = ReturnStatement::end_position(stmt);
        if return_position == ReturnStatement::kFunctionLiteralReturnPosition {
            return_position = FunctionLiteral::return_position(UnoptimizedCompilationInfo::literal(Self::info(this)));
        }
        if ReturnStatement::is_async_return(stmt) {
            BytecodeGenerator_ControlScope::AsyncReturnAccumulator(Self::execution_control(this), return_position);
        } else {
            BytecodeGenerator_ControlScope::ReturnAccumulator(Self::execution_control(this), return_position);
        }
    }

    pub unsafe fn VisitWithStatement(this: *mut Self, stmt: *mut WithStatement) {
        BytecodeArrayBuilder::SetStatementPosition_Statement_ptr(Self::builder(this), stmt as *mut Statement, true);
        Self::VisitForAccumulatorValue(this, WithStatement::expression(stmt));
        Self::BuildNewLocalWithContext(this, WithStatement::scope(stmt));
        Self::VisitInScope(this, WithStatement::statement(stmt), WithStatement::scope(stmt));
    }
}

#[inline]
pub unsafe fn TryReduceToSmiSwitchCaseValue(expr: *mut Expression) -> __Cr_optional_15d95<i32> {
    if Expression::IsSmiLiteral(expr) {
        return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(
            (*AstNode::AsLiteral(expr as *mut AstNode)).AsSmiLiteral().value(),
        );
    }
    if (*expr).base.IsLiteral()
        && (*AstNode::AsLiteral(expr as *mut AstNode)).IsNumber()
        && (*AstNode::AsLiteral(expr as *mut AstNode)).AsNumber() == 0.0
    {
        return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(0);
    }
    __Cr_optional_15d95::<i32>::__Cr_new_fc009()
}

/// Is the range of Smi's small enough relative to number of cases?
#[inline]
pub unsafe fn IsSpreadAcceptable(spread: i32, ncases: i32) -> bool {
    spread < (*v8_flags.p()).switch_table_spread_threshold.to_i32().wrapping_mul(ncases)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchInfo {
    pub covered_cases: map_i32_CaseClause_ptr,
    pub default_case: i32,
}

impl rt::Destroy for SwitchInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut SwitchInfo) { SwitchInfo::dtor(this) }
}

impl SwitchInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { map_i32_CaseClause_ptr::__Cr_dtor_d75ed(&raw mut (*this).covered_cases); }

    pub const kDefaultNotFound: i32 = -1;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        map_i32_CaseClause_ptr::ctor(&raw mut (*this).covered_cases);
        (*this).default_case = Self::kDefaultNotFound;
    }

    #[inline]
    pub unsafe fn DefaultExists(this: *mut Self) -> bool { (*this).default_case != Self::kDefaultNotFound }

    #[inline]
    pub unsafe fn CaseExists(this: *const Self, j: i32) -> bool {
        __Cr_op_ne_T_T_02a41::<i32, *mut CaseClause, __tree_node_11e7>(
            map_i32_CaseClause_ptr::__Cr_find_i32_ref_const_dff29(&raw const (*this).covered_cases, &raw const j),
            map_i32_CaseClause_ptr::end_const::<__tree_node_11e7>(&raw const (*this).covered_cases),
        )
    }

    #[inline]
    pub unsafe fn CaseExists_Expression_ptr(this: *const Self, expr: *mut Expression) -> bool {
        let mut j = TryReduceToSmiSwitchCaseValue(expr);
        if !j.__Cr_to_bool_const_b2e93() {
            return false;
        }
        Self::CaseExists(this, *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut j))
    }

    /// Returns true if this clause represents a case value, but there already
    /// exists another clause with the same case value.
    #[inline]
    pub unsafe fn IsDuplicate(this: *const Self, clause: *mut CaseClause) -> bool {
        let mut j = TryReduceToSmiSwitchCaseValue(CaseClause::label(clause));
        if !j.__Cr_to_bool_const_b2e93() {
            return false;
        }
        let it = map_i32_CaseClause_ptr::__Cr_find_i32_ref_const_dff29(
            &raw const (*this).covered_cases,
            __Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut j),
        );
        if __Cr_op_eq_T_T_70eaf::<i32, *mut CaseClause, __tree_node_11e7>(
            it,
            map_i32_CaseClause_ptr::end_const::<__tree_node_11e7>(&raw const (*this).covered_cases),
        ) {
            return false;
        }
        (*__map_const_iterator::<__tree_const_iterator_e8ab>::__Cr_op_arrow_const_d574b(&raw const it)).second != clause
    }

    #[inline]
    pub unsafe fn MinCase(this: *const Self) -> i32 {
        (*__map_const_iterator::<__tree_const_iterator_e8ab>::__Cr_op_arrow_const_d574b(
            &map_i32_CaseClause_ptr::begin_const::<__tree_node_11e7>(&raw const (*this).covered_cases),
        ))
        .first
    }

    #[inline]
    pub unsafe fn MaxCase(this: *const Self) -> i32 {
        (*map_i32_CaseClause_ptr::rbegin_const(&raw const (*this).covered_cases).__Cr_op_arrow_const_9a5ec()).first
    }
}

/// Checks whether we should use a jump table to implement a switch operation.
pub unsafe fn IsSwitchOptimizable(stmt: *mut SwitchStatement, info: *mut SwitchInfo) -> bool {
    let cases = SwitchStatement::cases(stmt);
    let mut i: i32 = 0;
    while i < ZoneList::<*mut CaseClause>::length(cases) {
        let clause = *ZoneList::<*mut CaseClause>::at(cases, i);
        if !CaseClause::is_default(clause) {
            if !(*CaseClause::label(clause)).base.IsLiteral() {
                // Don't consider Smi cases after a non-literal, because we
                // need to evaluate the non-literal.
                break;
            } else {
                let mut maybe_value = TryReduceToSmiSwitchCaseValue(CaseClause::label(clause));
                if maybe_value.__Cr_to_bool_const_b2e93() {
                    map_i32_CaseClause_ptr::__Cr_insert_T_c123b(
                        &raw mut (*info).covered_cases,
                        &mut pair::<i32, *mut CaseClause>::__Cr_new_T_T_155_a811d(
                            *__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut maybe_value),
                            clause,
                        ),
                    );
                }
            }
        }
        i = i.wrapping_add(1);
    }
    // This flag is not allowed to be <= 0.
    // GCC also jump-table optimizes switch statements with 6 cases or more.
    if map_i32_CaseClause_ptr::size(&raw const (*info).covered_cases)
        >= (*v8_flags.p()).switch_table_min_cases.to_u32() as usize
    {
        // Due to case spread will be used as the size of jump-table,
        // we need to check if it doesn't overflow by casting its
        // min and max bounds to int64_t, and calculate if the difference is less
        // than or equal to INT_MAX.
        let min = SwitchInfo::MinCase(info) as isize;
        let max = SwitchInfo::MaxCase(info) as isize;
        let spread = max.wrapping_sub(min).wrapping_add(1);
        // Check if casted spread is acceptable and doesn't overflow.
        if spread <= 2147483647 && IsSpreadAcceptable(spread as i32, ZoneList::<*mut CaseClause>::length(cases)) {
            return true;
        }
    }
    // Invariant- covered_cases has all cases and only cases that will go in the
    // jump table.
    map_i32_CaseClause_ptr::__Cr_clear_c66c5(&raw mut (*info).covered_cases);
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

    pub unsafe fn VisitSwitchStatement(this: *mut Self, stmt: *mut SwitchStatement) {
        if BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            return;
        }
        // We need this scope because we visit for register values. We have to
        // maintain an execution result scope where registers can be allocated.
        let clauses = SwitchStatement::cases(stmt);
        BytecodeArrayBuilder::SetStatementPosition_Statement_ptr(Self::builder(this), &raw mut (*stmt).base.base, true);
        Self::VisitForAccumulatorValue(this, SwitchStatement::tag(stmt));
        if BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            return;
        }
        rt::local!(info, SwitchInfo);
        SwitchInfo::ctor(info);
        let _info = rt::guard(info);
        let mut jump_table: *mut BytecodeJumpTable = std::ptr::null_mut::<BytecodeJumpTable>();
        let use_jump_table = IsSwitchOptimizable(stmt, info);
        // N_comp_cases is number of cases we will generate comparison jumps for.
        // Note we ignore duplicate cases, since they are very unlikely.

        let mut n_comp_cases = ZoneList::<*mut CaseClause>::length(clauses);
        if use_jump_table {
            n_comp_cases =
                n_comp_cases.wrapping_sub(map_i32_CaseClause_ptr::size(&raw const (*info).covered_cases) as i32);
            jump_table = BytecodeArrayBuilder::AllocateJumpTable(
                Self::builder(this),
                SwitchInfo::MaxCase(info).wrapping_sub(SwitchInfo::MinCase(info)).wrapping_add(1),
                SwitchInfo::MinCase(info),
            );
        }
        // Are we still using any if-else bytecodes to evaluate the switch?
        let use_jumps = n_comp_cases != 0;
        // Does the comparison for non-jump table jumps need an elision scope?
        let mut jump_comparison_needs_hole_check_elision_scope = false;
        rt::local!(switch_builder, SwitchBuilder);
        SwitchBuilder::ctor(
            switch_builder,
            Self::builder(this),
            (*this).block_coverage_builder_,
            stmt,
            n_comp_cases,
            jump_table,
        );
        let _switch_builder = rt::guard(switch_builder);
        rt::local!(scope, BytecodeGenerator_ControlScopeForBreakable);
        BytecodeGenerator_ControlScopeForBreakable::ctor(
            scope,
            this,
            stmt as *mut BreakableStatement,
            switch_builder as *mut BreakableControlFlowBuilder,
        );
        let _scope = rt::guard(scope);
        if use_jump_table {
            // Release temps so that they can be reused in clauses.
            let _allocation_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
            // This also fills empty slots in jump table.
            let r2 = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            let r1 = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), r1);
            BytecodeArrayBuilder::CompareTypeOf(Self::builder(this), test_type_of_flags_literal_flag::kNumber);
            SwitchBuilder::JumpToFallThroughIfFalse(switch_builder);
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), r1);
            // TODO(leszeks): Note these are duplicated range checks with the
            // SwitchOnSmi handler for the most part.

            BytecodeArrayBuilder::LoadLiteral(Self::builder(this), Smi::kMinValue as f64);
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), r2);
            BytecodeArrayBuilder::CompareOperation(Self::builder(this), Token::kGreaterThanEq, r1, kFeedbackIsEmbedded);
            SwitchBuilder::JumpToFallThroughIfFalse(switch_builder);
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), r1);
            BytecodeArrayBuilder::LoadLiteral(Self::builder(this), Smi::kMaxValue as f64);
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), r2);
            BytecodeArrayBuilder::CompareOperation(Self::builder(this), Token::kLessThanEq, r1, kFeedbackIsEmbedded);
            SwitchBuilder::JumpToFallThroughIfFalse(switch_builder);
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), r1);
            BytecodeArrayBuilder::BinaryOperationSmiLiteral(
                Self::builder(this),
                Token::kBitOr,
                Smi::FromInt(0),
                kFeedbackIsEmbedded,
            );
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), r2);
            BytecodeArrayBuilder::CompareOperation(Self::builder(this), Token::kEqStrict, r1, kFeedbackIsEmbedded);
            SwitchBuilder::JumpToFallThroughIfFalse(switch_builder);
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), r2);
            SwitchBuilder::EmitJumpTableIfExists(
                switch_builder,
                SwitchInfo::MinCase(info),
                SwitchInfo::MaxCase(info),
                &raw mut (*info).covered_cases,
            );
            if use_jumps {
                // When using a jump table, the first jump comparison is conditionally
                // executed if the discriminant wasn't matched by anything in the jump
                // table, and so needs its own elision scope.
                jump_comparison_needs_hole_check_elision_scope = true;
                BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), r1);
            }
        }
        let mut case_compare_ctr: i32 = 0;
        if use_jumps {
            let tag_holder = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), tag_holder);
            {
                // The comparisons linearly dominate, so no need to open a new elision
                // scope for each one.
                let mut elider = __Cr_optional_695cf::<
                    BytecodeGenerator_HoleCheckElisionScope,
                    __optional_move_base_HoleCheckElisionScope_0,
                >::__Cr_new_5e35f();
                let _elider = rt::guard(&raw mut elider);
                let mut i: i32 = 0;
                while i < ZoneList::<*mut CaseClause>::length(clauses) {
                    let clause = *ZoneList::<*mut CaseClause>::at(clauses, i);
                    if CaseClause::is_default(clause) {
                        (*info).default_case = i;
                    } else if !SwitchInfo::CaseExists_Expression_ptr(info, CaseClause::label(clause)) {
                        if jump_comparison_needs_hole_check_elision_scope
                            && !__Cr_optional_695cf::<
                                BytecodeGenerator_HoleCheckElisionScope,
                                __optional_move_base_HoleCheckElisionScope_0,
                            >::__Cr_to_bool_const_a5a8d(&raw const elider)
                        {
                            __Cr_optional_695cf::<
                                BytecodeGenerator_HoleCheckElisionScope,
                                __optional_move_base_HoleCheckElisionScope_0,
                            >::emplace_BytecodeGenerator_ptr_0(&raw mut elider, &mut {
                                this
                            });
                        }
                        // Perform label comparison as if via '===' with tag.
                        Self::VisitForAccumulatorValue(this, CaseClause::label(clause));
                        BytecodeArrayBuilder::CompareOperation(
                            Self::builder(this),
                            Token::kEqStrict,
                            tag_holder,
                            kFeedbackIsEmbedded,
                        );
                        SwitchBuilder::JumpToCaseIfTrue(
                            switch_builder,
                            bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
                            case_compare_ctr,
                        );
                        case_compare_ctr = case_compare_ctr.wrapping_add(1);
                        // The second and subsequent non-default comparisons are always
                        // conditionally executed, and need an elision scope.
                        jump_comparison_needs_hole_check_elision_scope = true;
                    }
                    i = i.wrapping_add(1);
                }
            }
            BytecodeRegisterAllocator::ReleaseRegister(Self::register_allocator(this), tag_holder);
        }
        // For fall-throughs after comparisons (or out-of-range/non-Smi's for jump
        // tables).
        if SwitchInfo::DefaultExists(info) {
            SwitchBuilder::JumpToDefault(switch_builder);
        } else {
            BreakableControlFlowBuilder::Break(switch_builder as *mut BreakableControlFlowBuilder);
        }
        case_compare_ctr = 0;
        let mut i: i32 = 0;
        while i < ZoneList::<*mut CaseClause>::length(clauses) {
            {
                let clause = *ZoneList::<*mut CaseClause>::at(clauses, i);
                if i != (*info).default_case {
                    if !SwitchInfo::IsDuplicate(info, clause) {
                        let use_table =
                            use_jump_table && SwitchInfo::CaseExists_Expression_ptr(info, CaseClause::label(clause));
                        if !use_table {
                            SwitchBuilder::BindCaseTargetForCompareJump(switch_builder, case_compare_ctr, clause);
                            case_compare_ctr = case_compare_ctr.wrapping_add(1);
                        } else {
                            // Use jump table if this is not a duplicate label.
                            SwitchBuilder::BindCaseTargetForJumpTable(
                                switch_builder,
                                *__Cr_optional_15d95::<i32>::__Cr_op_deref_cb595(&mut TryReduceToSmiSwitchCaseValue(
                                    CaseClause::label(clause),
                                )),
                                clause,
                            );
                        }
                    }
                } else {
                    SwitchBuilder::BindDefault(switch_builder, clause);
                }
                // Regardless, generate code (in case of fall throughs).
                let _branch_elider = rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(
                    BytecodeGenerator_ControlScopeForBreakable::merge_elider(scope),
                ));
                Self::VisitStatements(this, CaseClause::statements(clause), 0);
            }
            i = i.wrapping_add(1);
        }
        BytecodeGenerator_HoleCheckElisionMergeScope::MergeIf(
            BytecodeGenerator_ControlScopeForBreakable::merge_elider(scope),
            SwitchInfo::DefaultExists(info),
        );
    }

    pub unsafe fn interpreter_BuildTryCatch_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryCatchStatement_97faf(
        this: *mut Self,
        try_body_func: BytecodeGenerator_GenerateAsyncFunctionBody_Lambda_1929,
        catch_body_func: BytecodeGenerator_GenerateAsyncFunctionBody_Lambda_1933,
        catch_prediction: HandlerTable_CatchPrediction,
        stmt_for_coverage: *mut TryCatchStatement,
    ) {
        if BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            return;
        }
        let mut try_control_builder = TryCatchBuilder::new(
            Self::builder(this),
            if stmt_for_coverage.is_null() {
                std::ptr::null_mut::<BlockCoverageBuilder>()
            } else {
                (*this).block_coverage_builder_
            },
            stmt_for_coverage,
            catch_prediction,
        );
        let _try_control_builder = rt::guard(&raw mut try_control_builder);
        // Preserve the context in a dedicated register, so that it can be restored
        // when the handler is entered by the stack-unwinding machinery.
        // TODO(ignition): Be smarter about register allocation.
        let context = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::MoveRegister(Self::builder(this), Register::current_context(), context);
        // Evaluate the try-block inside a control scope. This simulates a handler
        // that is intercepting 'throw' control commands.
        TryCatchBuilder::BeginTry(&raw mut try_control_builder, context);
        let throw_tracker = ThrowTrackingScope::new(Self::builder(this));
        let mut merge_elider = BytecodeGenerator_HoleCheckElisionMergeScope::new(this);
        {
            rt::local!(scope, BytecodeGenerator_ControlScopeForTryCatch);
            BytecodeGenerator_ControlScopeForTryCatch::ctor(scope, this, &raw mut try_control_builder);
            let _scope = rt::guard(scope);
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
            let _branch_elider =
                rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(&raw mut merge_elider));
            BytecodeGenerator_GenerateAsyncFunctionBody_Lambda_1929::call(&raw const try_body_func);
        }
        let emit_catch = throw_tracker.HasEmittedThrowingBytecode() || !(*this).block_coverage_builder_.is_null();
        TryCatchBuilder::EndTry(&raw mut try_control_builder, emit_catch);
        if emit_catch {
            let _branch_elider_2 =
                rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(&raw mut merge_elider));
            BytecodeGenerator_GenerateAsyncFunctionBody_Lambda_1933::call(&raw const catch_body_func, context);
            TryCatchBuilder::EndCatch(&raw mut try_control_builder);
        }
        BytecodeGenerator_HoleCheckElisionMergeScope::Merge(&raw mut merge_elider);
    }

    pub unsafe fn interpreter_BuildTryCatch_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryCatchStatement_1ea27(
        this: *mut Self,
        try_body_func: BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_call_Lambda_2000,
        catch_body_func: BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_call_Lambda_2001,
        catch_prediction: HandlerTable_CatchPrediction,
        stmt_for_coverage: *mut TryCatchStatement,
    ) {
        if BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            return;
        }
        let mut try_control_builder = TryCatchBuilder::new(
            Self::builder(this),
            if stmt_for_coverage.is_null() {
                std::ptr::null_mut::<BlockCoverageBuilder>()
            } else {
                (*this).block_coverage_builder_
            },
            stmt_for_coverage,
            catch_prediction,
        );
        let _try_control_builder = rt::guard(&raw mut try_control_builder);
        // Preserve the context in a dedicated register, so that it can be restored
        // when the handler is entered by the stack-unwinding machinery.
        // TODO(ignition): Be smarter about register allocation.
        let context = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::MoveRegister(Self::builder(this), Register::current_context(), context);
        // Evaluate the try-block inside a control scope. This simulates a handler
        // that is intercepting 'throw' control commands.
        TryCatchBuilder::BeginTry(&raw mut try_control_builder, context);
        let throw_tracker = ThrowTrackingScope::new(Self::builder(this));
        let mut merge_elider = BytecodeGenerator_HoleCheckElisionMergeScope::new(this);
        {
            rt::local!(scope, BytecodeGenerator_ControlScopeForTryCatch);
            BytecodeGenerator_ControlScopeForTryCatch::ctor(scope, this, &raw mut try_control_builder);
            let _scope = rt::guard(scope);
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
            let _branch_elider =
                rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(&raw mut merge_elider));
            BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_call_Lambda_2000::call(
                &raw const try_body_func,
            );
        }
        let emit_catch = throw_tracker.HasEmittedThrowingBytecode() || !(*this).block_coverage_builder_.is_null();
        TryCatchBuilder::EndTry(&raw mut try_control_builder, emit_catch);
        if emit_catch {
            let _branch_elider_2 =
                rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(&raw mut merge_elider));
            BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_call_Lambda_2001::call(
                &raw const catch_body_func,
                context,
            );
            TryCatchBuilder::EndCatch(&raw mut try_control_builder);
        }
        BytecodeGenerator_HoleCheckElisionMergeScope::Merge(&raw mut merge_elider);
    }

    pub unsafe fn BuildTryCatch<T: Copy>(
        this: *mut Self,
        try_body_func: BytecodeGenerator_BuildDisposeScope_Lambda_call_Lambda_3111<T>,
        catch_body_func: BytecodeGenerator_BuildDisposeScope_Lambda_call_Lambda_3112<T>,
        catch_prediction: HandlerTable_CatchPrediction,
        stmt_for_coverage: *mut TryCatchStatement,
    ) {
        if BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            return;
        }
        let mut try_control_builder = TryCatchBuilder::new(
            Self::builder(this),
            if stmt_for_coverage.is_null() {
                std::ptr::null_mut::<BlockCoverageBuilder>()
            } else {
                (*this).block_coverage_builder_
            },
            stmt_for_coverage,
            catch_prediction,
        );
        let _try_control_builder = rt::guard(&raw mut try_control_builder);
        // Preserve the context in a dedicated register, so that it can be restored
        // when the handler is entered by the stack-unwinding machinery.
        // TODO(ignition): Be smarter about register allocation.
        let context = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::MoveRegister(Self::builder(this), Register::current_context(), context);
        // Evaluate the try-block inside a control scope. This simulates a handler
        // that is intercepting 'throw' control commands.
        TryCatchBuilder::BeginTry(&raw mut try_control_builder, context);
        let throw_tracker = ThrowTrackingScope::new(Self::builder(this));
        let mut merge_elider = BytecodeGenerator_HoleCheckElisionMergeScope::new(this);
        {
            rt::local!(scope, BytecodeGenerator_ControlScopeForTryCatch);
            BytecodeGenerator_ControlScopeForTryCatch::ctor(scope, this, &raw mut try_control_builder);
            let _scope = rt::guard(scope);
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
            let _branch_elider =
                rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(&raw mut merge_elider));
            BytecodeGenerator_BuildDisposeScope_Lambda_call_Lambda_3111::<T>::call(&raw const try_body_func);
        }
        let emit_catch = throw_tracker.HasEmittedThrowingBytecode() || !(*this).block_coverage_builder_.is_null();
        TryCatchBuilder::EndTry(&raw mut try_control_builder, emit_catch);
        if emit_catch {
            let _branch_elider_2 =
                rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(&raw mut merge_elider));
            BytecodeGenerator_BuildDisposeScope_Lambda_call_Lambda_3112::<T>::call(&raw const catch_body_func, context);
            TryCatchBuilder::EndCatch(&raw mut try_control_builder);
        }
        BytecodeGenerator_HoleCheckElisionMergeScope::Merge(&raw mut merge_elider);
    }

    pub unsafe fn interpreter_BuildTryCatch_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryCatchStatement_34dc0(
        this: *mut Self,
        try_body_func: BytecodeGenerator_VisitTryCatchStatement_Lambda_3458,
        catch_body_func: BytecodeGenerator_VisitTryCatchStatement_Lambda_3463,
        catch_prediction: HandlerTable_CatchPrediction,
        stmt_for_coverage: *mut TryCatchStatement,
    ) {
        if BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            return;
        }
        let mut try_control_builder = TryCatchBuilder::new(
            Self::builder(this),
            if stmt_for_coverage.is_null() {
                std::ptr::null_mut::<BlockCoverageBuilder>()
            } else {
                (*this).block_coverage_builder_
            },
            stmt_for_coverage,
            catch_prediction,
        );
        let _try_control_builder = rt::guard(&raw mut try_control_builder);
        // Preserve the context in a dedicated register, so that it can be restored
        // when the handler is entered by the stack-unwinding machinery.
        // TODO(ignition): Be smarter about register allocation.
        let context = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::MoveRegister(Self::builder(this), Register::current_context(), context);
        // Evaluate the try-block inside a control scope. This simulates a handler
        // that is intercepting 'throw' control commands.
        TryCatchBuilder::BeginTry(&raw mut try_control_builder, context);
        let throw_tracker = ThrowTrackingScope::new(Self::builder(this));
        let mut merge_elider = BytecodeGenerator_HoleCheckElisionMergeScope::new(this);
        {
            rt::local!(scope, BytecodeGenerator_ControlScopeForTryCatch);
            BytecodeGenerator_ControlScopeForTryCatch::ctor(scope, this, &raw mut try_control_builder);
            let _scope = rt::guard(scope);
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
            let _branch_elider =
                rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(&raw mut merge_elider));
            BytecodeGenerator_VisitTryCatchStatement_Lambda_3458::call(&raw const try_body_func);
        }
        let emit_catch = throw_tracker.HasEmittedThrowingBytecode() || !(*this).block_coverage_builder_.is_null();
        TryCatchBuilder::EndTry(&raw mut try_control_builder, emit_catch);
        if emit_catch {
            let _branch_elider_2 =
                rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(&raw mut merge_elider));
            BytecodeGenerator_VisitTryCatchStatement_Lambda_3463::call(&raw const catch_body_func, context);
            TryCatchBuilder::EndCatch(&raw mut try_control_builder);
        }
        BytecodeGenerator_HoleCheckElisionMergeScope::Merge(&raw mut merge_elider);
    }

    pub unsafe fn interpreter_BuildTryCatch_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryCatchStatement_1f538(
        this: *mut Self,
        try_body_func: BytecodeGenerator_BuildFinalizeIteration_Lambda_5416,
        catch_body_func: BytecodeGenerator_BuildFinalizeIteration_Lambda_5448,
        catch_prediction: HandlerTable_CatchPrediction,
        stmt_for_coverage: *mut TryCatchStatement,
    ) {
        if BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            return;
        }
        let mut try_control_builder = TryCatchBuilder::new(
            Self::builder(this),
            if stmt_for_coverage.is_null() {
                std::ptr::null_mut::<BlockCoverageBuilder>()
            } else {
                (*this).block_coverage_builder_
            },
            stmt_for_coverage,
            catch_prediction,
        );
        let _try_control_builder = rt::guard(&raw mut try_control_builder);
        // Preserve the context in a dedicated register, so that it can be restored
        // when the handler is entered by the stack-unwinding machinery.
        // TODO(ignition): Be smarter about register allocation.
        let context = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::MoveRegister(Self::builder(this), Register::current_context(), context);
        // Evaluate the try-block inside a control scope. This simulates a handler
        // that is intercepting 'throw' control commands.
        TryCatchBuilder::BeginTry(&raw mut try_control_builder, context);
        let throw_tracker = ThrowTrackingScope::new(Self::builder(this));
        let mut merge_elider = BytecodeGenerator_HoleCheckElisionMergeScope::new(this);
        {
            rt::local!(scope, BytecodeGenerator_ControlScopeForTryCatch);
            BytecodeGenerator_ControlScopeForTryCatch::ctor(scope, this, &raw mut try_control_builder);
            let _scope = rt::guard(scope);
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
            let _branch_elider =
                rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(&raw mut merge_elider));
            BytecodeGenerator_BuildFinalizeIteration_Lambda_5416::call(&raw const try_body_func);
        }
        let emit_catch = throw_tracker.HasEmittedThrowingBytecode() || !(*this).block_coverage_builder_.is_null();
        TryCatchBuilder::EndTry(&raw mut try_control_builder, emit_catch);
        if emit_catch {
            let _branch_elider_2 =
                rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(&raw mut merge_elider));
            BytecodeGenerator_BuildFinalizeIteration_Lambda_5448::call(&raw const catch_body_func, context);
            TryCatchBuilder::EndCatch(&raw mut try_control_builder);
        }
        BytecodeGenerator_HoleCheckElisionMergeScope::Merge(&raw mut merge_elider);
    }

    pub unsafe fn interpreter_BuildTryFinally_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryFinallyStateme_56294(
        this: *mut Self,
        try_body_func: BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_1998,
        finally_body_func: BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_2014,
        catch_prediction: HandlerTable_CatchPrediction,
        stmt_for_coverage: *mut TryFinallyStatement,
    ) {
        if BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            return;
        }
        // We can't know whether the finally block will override ("catch") an
        // exception thrown in the try block, so we just adopt the outer prediction.
        rt::local!(try_control_builder, TryFinallyBuilder);
        TryFinallyBuilder::ctor(
            try_control_builder,
            Self::builder(this),
            if stmt_for_coverage.is_null() {
                std::ptr::null_mut::<BlockCoverageBuilder>()
            } else {
                (*this).block_coverage_builder_
            },
            stmt_for_coverage,
            catch_prediction,
        );
        let _try_control_builder = rt::guard(try_control_builder);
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
        let token = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let result = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let message = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::StoreAccumulatorInRegister(
            BytecodeArrayBuilder::LoadTheHole(Self::builder(this)),
            message,
        );
        rt::local!(commands, BytecodeGenerator_ControlScope_DeferredCommands);
        BytecodeGenerator_ControlScope_DeferredCommands::ctor(commands, this, token, result, message);
        // Preserve the context in a dedicated register, so that it can be restored
        // when the handler is entered by the stack-unwinding machinery.
        // TODO(ignition): Be smarter about register allocation.
        let context = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::MoveRegister(Self::builder(this), Register::current_context(), context);
        // Evaluate the try-block inside a control scope. This simulates a handler
        // that is intercepting all control commands.
        TryFinallyBuilder::BeginTry(try_control_builder, context);
        {
            rt::local!(scope, BytecodeGenerator_ControlScopeForTryFinally);
            BytecodeGenerator_ControlScopeForTryFinally::ctor(scope, this, try_control_builder, commands);
            let _scope = rt::guard(scope);
            // The try-block itself, even though unconditionally executed, can throw
            // basically at any point, and so must be treated as conditional from the
            // perspective of the hole check elision analysis.
            let _elider = rt::scoped(BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(this));
            BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_1998::call(&raw const try_body_func);
        }
        TryFinallyBuilder::EndTry(try_control_builder);
        // Record fall-through and exception cases.
        if !BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            BytecodeGenerator_ControlScope_DeferredCommands::RecordFallThroughPath(commands);
        }
        TryFinallyBuilder::LeaveTry(try_control_builder);
        TryFinallyBuilder::BeginHandler(try_control_builder);
        BytecodeGenerator_ControlScope_DeferredCommands::RecordHandlerReThrowPath(commands);
        TryFinallyBuilder::BeginFinally(try_control_builder);
        // Evaluate the finally-block.
        BytecodeGenerator_GenerateAsyncGeneratorFunctionBody_Lambda_2014::call(
            &raw const finally_body_func,
            token,
            result,
            message,
        );
        TryFinallyBuilder::EndFinally(try_control_builder);
        // Dynamic dispatch after the finally-block.
        BytecodeGenerator_ControlScope_DeferredCommands::ApplyDeferredCommands(commands);
    }

    pub unsafe fn interpreter_BuildTryFinally_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryFinallyStateme_6558a(
        this: *mut Self,
        try_body_func: BytecodeGenerator_BuildDisposeScope_Lambda_3074<
            BytecodeGenerator_GenerateBodyStatementsWithoutImplicitFinalReturn_Lambda,
        >,
        finally_body_func: BytecodeGenerator_BuildDisposeScope_Lambda_3076<
            BytecodeGenerator_GenerateBodyStatementsWithoutImplicitFinalReturn_Lambda,
        >,
        catch_prediction: HandlerTable_CatchPrediction,
        stmt_for_coverage: *mut TryFinallyStatement,
    ) {
        if BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            return;
        }
        // We can't know whether the finally block will override ("catch") an
        // exception thrown in the try block, so we just adopt the outer prediction.
        rt::local!(try_control_builder, TryFinallyBuilder);
        TryFinallyBuilder::ctor(
            try_control_builder,
            Self::builder(this),
            if stmt_for_coverage.is_null() {
                std::ptr::null_mut::<BlockCoverageBuilder>()
            } else {
                (*this).block_coverage_builder_
            },
            stmt_for_coverage,
            catch_prediction,
        );
        let _try_control_builder = rt::guard(try_control_builder);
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
        let token = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let result = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let message = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::StoreAccumulatorInRegister(
            BytecodeArrayBuilder::LoadTheHole(Self::builder(this)),
            message,
        );
        rt::local!(commands, BytecodeGenerator_ControlScope_DeferredCommands);
        BytecodeGenerator_ControlScope_DeferredCommands::ctor(commands, this, token, result, message);
        // Preserve the context in a dedicated register, so that it can be restored
        // when the handler is entered by the stack-unwinding machinery.
        // TODO(ignition): Be smarter about register allocation.
        let context = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::MoveRegister(Self::builder(this), Register::current_context(), context);
        // Evaluate the try-block inside a control scope. This simulates a handler
        // that is intercepting all control commands.
        TryFinallyBuilder::BeginTry(try_control_builder, context);
        {
            rt::local!(scope, BytecodeGenerator_ControlScopeForTryFinally);
            BytecodeGenerator_ControlScopeForTryFinally::ctor(scope, this, try_control_builder, commands);
            let _scope = rt::guard(scope);
            // The try-block itself, even though unconditionally executed, can throw
            // basically at any point, and so must be treated as conditional from the
            // perspective of the hole check elision analysis.
            let _elider = rt::scoped(BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(this));
            BytecodeGenerator_BuildDisposeScope_Lambda_3074::<
                BytecodeGenerator_GenerateBodyStatementsWithoutImplicitFinalReturn_Lambda,
            >::interpreter_call_const_012af(&raw const try_body_func);
        }
        TryFinallyBuilder::EndTry(try_control_builder);
        // Record fall-through and exception cases.
        if !BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            BytecodeGenerator_ControlScope_DeferredCommands::RecordFallThroughPath(commands);
        }
        TryFinallyBuilder::LeaveTry(try_control_builder);
        TryFinallyBuilder::BeginHandler(try_control_builder);
        BytecodeGenerator_ControlScope_DeferredCommands::RecordHandlerReThrowPath(commands);
        TryFinallyBuilder::BeginFinally(try_control_builder);
        // Evaluate the finally-block.
        BytecodeGenerator_BuildDisposeScope_Lambda_3076::<
            BytecodeGenerator_GenerateBodyStatementsWithoutImplicitFinalReturn_Lambda,
        >::call(&raw const finally_body_func, token, result, message);
        TryFinallyBuilder::EndFinally(try_control_builder);
        // Dynamic dispatch after the finally-block.
        BytecodeGenerator_ControlScope_DeferredCommands::ApplyDeferredCommands(commands);
    }

    pub unsafe fn interpreter_BuildTryFinally_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryFinallyStateme_a45ae(
        this: *mut Self,
        try_body_func: BytecodeGenerator_BuildDisposeScope_Lambda_3074<BytecodeGenerator_VisitBlockMaybeDispose_Lambda>,
        finally_body_func: BytecodeGenerator_BuildDisposeScope_Lambda_3076<
            BytecodeGenerator_VisitBlockMaybeDispose_Lambda,
        >,
        catch_prediction: HandlerTable_CatchPrediction,
        stmt_for_coverage: *mut TryFinallyStatement,
    ) {
        if BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            return;
        }
        // We can't know whether the finally block will override ("catch") an
        // exception thrown in the try block, so we just adopt the outer prediction.
        rt::local!(try_control_builder, TryFinallyBuilder);
        TryFinallyBuilder::ctor(
            try_control_builder,
            Self::builder(this),
            if stmt_for_coverage.is_null() {
                std::ptr::null_mut::<BlockCoverageBuilder>()
            } else {
                (*this).block_coverage_builder_
            },
            stmt_for_coverage,
            catch_prediction,
        );
        let _try_control_builder = rt::guard(try_control_builder);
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
        let token = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let result = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let message = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::StoreAccumulatorInRegister(
            BytecodeArrayBuilder::LoadTheHole(Self::builder(this)),
            message,
        );
        rt::local!(commands, BytecodeGenerator_ControlScope_DeferredCommands);
        BytecodeGenerator_ControlScope_DeferredCommands::ctor(commands, this, token, result, message);
        // Preserve the context in a dedicated register, so that it can be restored
        // when the handler is entered by the stack-unwinding machinery.
        // TODO(ignition): Be smarter about register allocation.
        let context = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::MoveRegister(Self::builder(this), Register::current_context(), context);
        // Evaluate the try-block inside a control scope. This simulates a handler
        // that is intercepting all control commands.
        TryFinallyBuilder::BeginTry(try_control_builder, context);
        {
            rt::local!(scope, BytecodeGenerator_ControlScopeForTryFinally);
            BytecodeGenerator_ControlScopeForTryFinally::ctor(scope, this, try_control_builder, commands);
            let _scope = rt::guard(scope);
            // The try-block itself, even though unconditionally executed, can throw
            // basically at any point, and so must be treated as conditional from the
            // perspective of the hole check elision analysis.
            let _elider = rt::scoped(BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(this));
            BytecodeGenerator_BuildDisposeScope_Lambda_3074::<BytecodeGenerator_VisitBlockMaybeDispose_Lambda>::interpreter_call_const_e55c0(&raw const try_body_func);
        }
        TryFinallyBuilder::EndTry(try_control_builder);
        // Record fall-through and exception cases.
        if !BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            BytecodeGenerator_ControlScope_DeferredCommands::RecordFallThroughPath(commands);
        }
        TryFinallyBuilder::LeaveTry(try_control_builder);
        TryFinallyBuilder::BeginHandler(try_control_builder);
        BytecodeGenerator_ControlScope_DeferredCommands::RecordHandlerReThrowPath(commands);
        TryFinallyBuilder::BeginFinally(try_control_builder);
        // Evaluate the finally-block.
        BytecodeGenerator_BuildDisposeScope_Lambda_3076::<BytecodeGenerator_VisitBlockMaybeDispose_Lambda>::call(
            &raw const finally_body_func,
            token,
            result,
            message,
        );
        TryFinallyBuilder::EndFinally(try_control_builder);
        // Dynamic dispatch after the finally-block.
        BytecodeGenerator_ControlScope_DeferredCommands::ApplyDeferredCommands(commands);
    }

    pub unsafe fn interpreter_BuildTryFinally_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryFinallyStateme_b499f(
        this: *mut Self,
        try_body_func: BytecodeGenerator_VisitForOfStatement_Lambda_3375,
        finally_body_func: BytecodeGenerator_VisitForOfStatement_Lambda_3441,
        catch_prediction: HandlerTable_CatchPrediction,
        stmt_for_coverage: *mut TryFinallyStatement,
    ) {
        if BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            return;
        }
        // We can't know whether the finally block will override ("catch") an
        // exception thrown in the try block, so we just adopt the outer prediction.
        rt::local!(try_control_builder, TryFinallyBuilder);
        TryFinallyBuilder::ctor(
            try_control_builder,
            Self::builder(this),
            if stmt_for_coverage.is_null() {
                std::ptr::null_mut::<BlockCoverageBuilder>()
            } else {
                (*this).block_coverage_builder_
            },
            stmt_for_coverage,
            catch_prediction,
        );
        let _try_control_builder = rt::guard(try_control_builder);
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
        let token = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let result = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let message = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::StoreAccumulatorInRegister(
            BytecodeArrayBuilder::LoadTheHole(Self::builder(this)),
            message,
        );
        rt::local!(commands, BytecodeGenerator_ControlScope_DeferredCommands);
        BytecodeGenerator_ControlScope_DeferredCommands::ctor(commands, this, token, result, message);
        // Preserve the context in a dedicated register, so that it can be restored
        // when the handler is entered by the stack-unwinding machinery.
        // TODO(ignition): Be smarter about register allocation.
        let context = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::MoveRegister(Self::builder(this), Register::current_context(), context);
        // Evaluate the try-block inside a control scope. This simulates a handler
        // that is intercepting all control commands.
        TryFinallyBuilder::BeginTry(try_control_builder, context);
        {
            rt::local!(scope, BytecodeGenerator_ControlScopeForTryFinally);
            BytecodeGenerator_ControlScopeForTryFinally::ctor(scope, this, try_control_builder, commands);
            let _scope = rt::guard(scope);
            // The try-block itself, even though unconditionally executed, can throw
            // basically at any point, and so must be treated as conditional from the
            // perspective of the hole check elision analysis.
            let _elider = rt::scoped(BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(this));
            BytecodeGenerator_VisitForOfStatement_Lambda_3375::call(&raw const try_body_func);
        }
        TryFinallyBuilder::EndTry(try_control_builder);
        // Record fall-through and exception cases.
        if !BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            BytecodeGenerator_ControlScope_DeferredCommands::RecordFallThroughPath(commands);
        }
        TryFinallyBuilder::LeaveTry(try_control_builder);
        TryFinallyBuilder::BeginHandler(try_control_builder);
        BytecodeGenerator_ControlScope_DeferredCommands::RecordHandlerReThrowPath(commands);
        TryFinallyBuilder::BeginFinally(try_control_builder);
        // Evaluate the finally-block.
        BytecodeGenerator_VisitForOfStatement_Lambda_3441::call(&raw const finally_body_func, token, result, message);
        TryFinallyBuilder::EndFinally(try_control_builder);
        // Dynamic dispatch after the finally-block.
        BytecodeGenerator_ControlScope_DeferredCommands::ApplyDeferredCommands(commands);
    }

    pub unsafe fn interpreter_BuildTryFinally_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryFinallyStateme_62d9e(
        this: *mut Self,
        try_body_func: BytecodeGenerator_VisitTryFinallyStatement_Lambda_3491,
        finally_body_func: BytecodeGenerator_VisitTryFinallyStatement_Lambda_3493,
        catch_prediction: HandlerTable_CatchPrediction,
        stmt_for_coverage: *mut TryFinallyStatement,
    ) {
        if BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            return;
        }
        // We can't know whether the finally block will override ("catch") an
        // exception thrown in the try block, so we just adopt the outer prediction.
        rt::local!(try_control_builder, TryFinallyBuilder);
        TryFinallyBuilder::ctor(
            try_control_builder,
            Self::builder(this),
            if stmt_for_coverage.is_null() {
                std::ptr::null_mut::<BlockCoverageBuilder>()
            } else {
                (*this).block_coverage_builder_
            },
            stmt_for_coverage,
            catch_prediction,
        );
        let _try_control_builder = rt::guard(try_control_builder);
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
        let token = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let result = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let message = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::StoreAccumulatorInRegister(
            BytecodeArrayBuilder::LoadTheHole(Self::builder(this)),
            message,
        );
        rt::local!(commands, BytecodeGenerator_ControlScope_DeferredCommands);
        BytecodeGenerator_ControlScope_DeferredCommands::ctor(commands, this, token, result, message);
        // Preserve the context in a dedicated register, so that it can be restored
        // when the handler is entered by the stack-unwinding machinery.
        // TODO(ignition): Be smarter about register allocation.
        let context = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::MoveRegister(Self::builder(this), Register::current_context(), context);
        // Evaluate the try-block inside a control scope. This simulates a handler
        // that is intercepting all control commands.
        TryFinallyBuilder::BeginTry(try_control_builder, context);
        {
            rt::local!(scope, BytecodeGenerator_ControlScopeForTryFinally);
            BytecodeGenerator_ControlScopeForTryFinally::ctor(scope, this, try_control_builder, commands);
            let _scope = rt::guard(scope);
            // The try-block itself, even though unconditionally executed, can throw
            // basically at any point, and so must be treated as conditional from the
            // perspective of the hole check elision analysis.
            let _elider = rt::scoped(BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(this));
            BytecodeGenerator_VisitTryFinallyStatement_Lambda_3491::call(&raw const try_body_func);
        }
        TryFinallyBuilder::EndTry(try_control_builder);
        // Record fall-through and exception cases.
        if !BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            BytecodeGenerator_ControlScope_DeferredCommands::RecordFallThroughPath(commands);
        }
        TryFinallyBuilder::LeaveTry(try_control_builder);
        TryFinallyBuilder::BeginHandler(try_control_builder);
        BytecodeGenerator_ControlScope_DeferredCommands::RecordHandlerReThrowPath(commands);
        TryFinallyBuilder::BeginFinally(try_control_builder);
        // Evaluate the finally-block.
        BytecodeGenerator_VisitTryFinallyStatement_Lambda_3493::call(
            &raw const finally_body_func,
            token,
            result,
            message,
        );
        TryFinallyBuilder::EndFinally(try_control_builder);
        // Dynamic dispatch after the finally-block.
        BytecodeGenerator_ControlScope_DeferredCommands::ApplyDeferredCommands(commands);
    }

    pub unsafe fn interpreter_BuildTryFinally_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryFinallyStateme_3853a(
        this: *mut Self,
        try_body_func: BytecodeGenerator_BuildDestructuringArrayAssignment_Lambda_5592,
        finally_body_func: BytecodeGenerator_BuildDestructuringArrayAssignment_Lambda_5716,
        catch_prediction: HandlerTable_CatchPrediction,
        stmt_for_coverage: *mut TryFinallyStatement,
    ) {
        if BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            return;
        }
        // We can't know whether the finally block will override ("catch") an
        // exception thrown in the try block, so we just adopt the outer prediction.
        rt::local!(try_control_builder, TryFinallyBuilder);
        TryFinallyBuilder::ctor(
            try_control_builder,
            Self::builder(this),
            if stmt_for_coverage.is_null() {
                std::ptr::null_mut::<BlockCoverageBuilder>()
            } else {
                (*this).block_coverage_builder_
            },
            stmt_for_coverage,
            catch_prediction,
        );
        let _try_control_builder = rt::guard(try_control_builder);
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
        let token = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let result = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let message = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::StoreAccumulatorInRegister(
            BytecodeArrayBuilder::LoadTheHole(Self::builder(this)),
            message,
        );
        rt::local!(commands, BytecodeGenerator_ControlScope_DeferredCommands);
        BytecodeGenerator_ControlScope_DeferredCommands::ctor(commands, this, token, result, message);
        // Preserve the context in a dedicated register, so that it can be restored
        // when the handler is entered by the stack-unwinding machinery.
        // TODO(ignition): Be smarter about register allocation.
        let context = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::MoveRegister(Self::builder(this), Register::current_context(), context);
        // Evaluate the try-block inside a control scope. This simulates a handler
        // that is intercepting all control commands.
        TryFinallyBuilder::BeginTry(try_control_builder, context);
        {
            rt::local!(scope, BytecodeGenerator_ControlScopeForTryFinally);
            BytecodeGenerator_ControlScopeForTryFinally::ctor(scope, this, try_control_builder, commands);
            let _scope = rt::guard(scope);
            // The try-block itself, even though unconditionally executed, can throw
            // basically at any point, and so must be treated as conditional from the
            // perspective of the hole check elision analysis.
            let _elider = rt::scoped(BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(this));
            BytecodeGenerator_BuildDestructuringArrayAssignment_Lambda_5592::call(&raw const try_body_func);
        }
        TryFinallyBuilder::EndTry(try_control_builder);
        // Record fall-through and exception cases.
        if !BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            BytecodeGenerator_ControlScope_DeferredCommands::RecordFallThroughPath(commands);
        }
        TryFinallyBuilder::LeaveTry(try_control_builder);
        TryFinallyBuilder::BeginHandler(try_control_builder);
        BytecodeGenerator_ControlScope_DeferredCommands::RecordHandlerReThrowPath(commands);
        TryFinallyBuilder::BeginFinally(try_control_builder);
        // Evaluate the finally-block.
        BytecodeGenerator_BuildDestructuringArrayAssignment_Lambda_5716::call(
            &raw const finally_body_func,
            token,
            result,
            message,
        );
        TryFinallyBuilder::EndFinally(try_control_builder);
        // Dynamic dispatch after the finally-block.
        BytecodeGenerator_ControlScope_DeferredCommands::ApplyDeferredCommands(commands);
    }

    pub unsafe fn interpreter_BuildDisposeScope_Lambda_Lambda_bool_3062_c23de(
        this: *mut Self,
        mut wrapped_func: BytecodeGenerator_GenerateBodyStatementsWithoutImplicitFinalReturn_Lambda,
        mut has_await_using: bool,
    ) {
        let _allocation_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        let _disposables_stack_scope = rt::scoped(BytecodeGenerator_DisposablesStackScope::new(this));
        if has_await_using {
            Self::set_catch_prediction(
                this,
                if Scope::is_repl_mode_scope(UnoptimizedCompilationInfo::scope(Self::info(this)) as *const Scope) {
                    HandlerTable::UNCAUGHT_ASYNC_AWAIT
                } else {
                    HandlerTable::ASYNC_AWAIT
                },
            );
        }
        // Try block
        // Finally block
        Self::interpreter_BuildTryFinally_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryFinallyStateme_6558a(
            this,
            BytecodeGenerator_BuildDisposeScope_Lambda_3074::<
                BytecodeGenerator_GenerateBodyStatementsWithoutImplicitFinalReturn_Lambda,
            > {
                wrapped_func: &raw mut wrapped_func,
            },
            BytecodeGenerator_BuildDisposeScope_Lambda_3076::<
                BytecodeGenerator_GenerateBodyStatementsWithoutImplicitFinalReturn_Lambda,
            > {
                has_await_using: &raw mut has_await_using,
                this_: this,
                _of: std::marker::PhantomData,
            },
            Self::catch_prediction(this),
            std::ptr::null_mut::<TryFinallyStatement>(),
        );
    }

    pub unsafe fn interpreter_BuildDisposeScope_Lambda_Lambda_bool_3062_93f97(
        this: *mut Self,
        mut wrapped_func: BytecodeGenerator_VisitBlockMaybeDispose_Lambda,
        mut has_await_using: bool,
    ) {
        let _allocation_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        let _disposables_stack_scope = rt::scoped(BytecodeGenerator_DisposablesStackScope::new(this));
        if has_await_using {
            Self::set_catch_prediction(
                this,
                if Scope::is_repl_mode_scope(UnoptimizedCompilationInfo::scope(Self::info(this)) as *const Scope) {
                    HandlerTable::UNCAUGHT_ASYNC_AWAIT
                } else {
                    HandlerTable::ASYNC_AWAIT
                },
            );
        }
        // Try block
        // Finally block
        Self::interpreter_BuildTryFinally_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryFinallyStateme_a45ae(
            this,
            BytecodeGenerator_BuildDisposeScope_Lambda_3074::<BytecodeGenerator_VisitBlockMaybeDispose_Lambda> {
                wrapped_func: &raw mut wrapped_func,
            },
            BytecodeGenerator_BuildDisposeScope_Lambda_3076::<BytecodeGenerator_VisitBlockMaybeDispose_Lambda> {
                has_await_using: &raw mut has_await_using,
                this_: this,
                _of: std::marker::PhantomData,
            },
            Self::catch_prediction(this),
            std::ptr::null_mut::<TryFinallyStatement>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_BuildDisposeScope_Lambda_3074<WrappedFunc> {
    pub wrapped_func: *mut WrappedFunc,
}

impl
    BytecodeGenerator_BuildDisposeScope_Lambda_3074<
        BytecodeGenerator_GenerateBodyStatementsWithoutImplicitFinalReturn_Lambda,
    >
{
    #[inline]
    pub unsafe fn interpreter_call_const_012af(this: *const Self) {
        BytecodeGenerator_GenerateBodyStatementsWithoutImplicitFinalReturn_Lambda::call((*this).wrapped_func);
    }
}

impl BytecodeGenerator_BuildDisposeScope_Lambda_3074<BytecodeGenerator_VisitBlockMaybeDispose_Lambda> {
    #[inline]
    pub unsafe fn interpreter_call_const_e55c0(this: *const Self) {
        BytecodeGenerator_VisitBlockMaybeDispose_Lambda::call((*this).wrapped_func);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_BuildDisposeScope_Lambda_3076<WrappedFunc> {
    pub has_await_using: *mut bool,
    pub this_: *mut BytecodeGenerator,
    pub _of: std::marker::PhantomData<WrappedFunc>,
}

impl<WrappedFunc: Copy> BytecodeGenerator_BuildDisposeScope_Lambda_3076<WrappedFunc> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        body_continuation_token: Register,
        body_continuation_result: Register,
        message: Register,
    ) {
        if *(*this).has_await_using {
            let result_register =
                BytecodeRegisterAllocator::NewRegister(BytecodeGenerator::register_allocator((*this).this_));
            let mut disposable_stack_register =
                BytecodeRegisterAllocator::NewRegister(BytecodeGenerator::register_allocator((*this).this_));
            BytecodeArrayBuilder::MoveRegister(
                BytecodeGenerator::builder((*this).this_),
                BytecodeGenerator::current_disposables_stack((*this).this_),
                disposable_stack_register,
            );
            rt::local!(loop_builder, LoopBuilder);
            LoopBuilder::ctor(
                loop_builder,
                BytecodeGenerator::builder((*this).this_),
                std::ptr::null_mut::<BlockCoverageBuilder>(),
                std::ptr::null_mut::<AstNode>(),
                BytecodeGenerator::feedback_spec((*this).this_),
            );
            let _loop_builder = rt::guard(loop_builder);
            rt::local!(loop_scope, BytecodeGenerator_LoopScope);
            BytecodeGenerator_LoopScope::ctor(loop_scope, (*this).this_, loop_builder);
            let _loop_scope = rt::guard(loop_scope);
            {
                let _allocation_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new((*this).this_));
                let args =
                    BytecodeRegisterAllocator::NewRegisterList(BytecodeGenerator::register_allocator((*this).this_), 5);
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                        BytecodeArrayBuilder::MoveRegister(
                            BytecodeArrayBuilder::MoveRegister(
                                BytecodeArrayBuilder::MoveRegister(
                                    BytecodeArrayBuilder::MoveRegister(
                                        BytecodeGenerator::builder((*this).this_),
                                        disposable_stack_register,
                                        args.op_index(0),
                                    ),
                                    body_continuation_token,
                                    args.op_index(1),
                                ),
                                body_continuation_result,
                                args.op_index(2),
                            ),
                            message,
                            args.op_index(3),
                        ),
                        Smi::internal_FromEnum_T_92_7a213(disposable_stack_resources_type::kAtLeastOneAsync),
                    ),
                    args.op_index(4),
                );
                BytecodeArrayBuilder::CallRuntime_RegisterList(
                    BytecodeGenerator::builder((*this).this_),
                    Runtime::kDisposeDisposableStack,
                    args,
                );
            }
            BytecodeArrayBuilder::CompareReference(
                BytecodeArrayBuilder::LoadTrue(BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeGenerator::builder((*this).this_),
                    result_register,
                )),
                result_register,
            );
            BreakableControlFlowBuilder::BreakIfTrue(
                loop_builder as *mut BreakableControlFlowBuilder,
                bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
            );
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(
                BytecodeGenerator::builder((*this).this_),
                result_register,
            );
            BytecodeGenerator::BuildTryCatch::<WrappedFunc>(
                (*this).this_,
                BytecodeGenerator_BuildDisposeScope_Lambda_call_Lambda_3111::<WrappedFunc> {
                    this_: (*this).this_,
                    _of: std::marker::PhantomData,
                },
                BytecodeGenerator_BuildDisposeScope_Lambda_call_Lambda_3112::<WrappedFunc> {
                    this_: (*this).this_,
                    disposable_stack_register: &raw mut disposable_stack_register,
                    _of: std::marker::PhantomData,
                },
                BytecodeGenerator::catch_prediction((*this).this_),
                std::ptr::null_mut::<TryCatchStatement>(),
            );
            LoopBuilder::BindContinueTarget(loop_builder);
        } else {
            let args =
                BytecodeRegisterAllocator::NewRegisterList(BytecodeGenerator::register_allocator((*this).this_), 5);
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                    BytecodeArrayBuilder::MoveRegister(
                        BytecodeArrayBuilder::MoveRegister(
                            BytecodeArrayBuilder::MoveRegister(
                                BytecodeArrayBuilder::MoveRegister(
                                    BytecodeGenerator::builder((*this).this_),
                                    BytecodeGenerator::current_disposables_stack((*this).this_),
                                    args.op_index(0),
                                ),
                                body_continuation_token,
                                args.op_index(1),
                            ),
                            body_continuation_result,
                            args.op_index(2),
                        ),
                        message,
                        args.op_index(3),
                    ),
                    Smi::internal_FromEnum_T_92_7a213(disposable_stack_resources_type::kAllSync),
                ),
                args.op_index(4),
            );
            BytecodeArrayBuilder::CallRuntime_RegisterList(
                BytecodeGenerator::builder((*this).this_),
                Runtime::kDisposeDisposableStack,
                args,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_BuildDisposeScope_Lambda_call_Lambda_3111<WrappedFunc> {
    pub this_: *mut BytecodeGenerator,
    pub _of: std::marker::PhantomData<WrappedFunc>,
}

impl<WrappedFunc: Copy> BytecodeGenerator_BuildDisposeScope_Lambda_call_Lambda_3111<WrappedFunc> {
    #[inline]
    pub unsafe fn call(this: *const Self) { BytecodeGenerator::BuildAwait((*this).this_, kNoSourcePosition); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_BuildDisposeScope_Lambda_call_Lambda_3112<WrappedFunc> {
    pub this_: *mut BytecodeGenerator,
    pub disposable_stack_register: *mut Register,
    pub _of: std::marker::PhantomData<WrappedFunc>,
}

impl<WrappedFunc: Copy> BytecodeGenerator_BuildDisposeScope_Lambda_call_Lambda_3112<WrappedFunc> {
    #[inline]
    pub unsafe fn call(this: *const Self, context: Register) {
        let args = BytecodeRegisterAllocator::NewRegisterList(BytecodeGenerator::register_allocator((*this).this_), 3);
        // exception
        BytecodeArrayBuilder::CallRuntime_RegisterList(
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::SetPendingMessage(BytecodeArrayBuilder::LoadTheHole(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::MoveRegister(
                            BytecodeGenerator::builder((*this).this_),
                            BytecodeGenerator::current_disposables_stack((*this).this_),
                            args.op_index(0),
                        ),
                        args.op_index(1),
                    ),
                )),
                args.op_index(2),
            ),
            Runtime::kHandleExceptionsInDisposeDisposableStack,
            args,
        );
        BytecodeArrayBuilder::StoreAccumulatorInRegister(
            BytecodeGenerator::builder((*this).this_),
            *(*this).disposable_stack_register,
        );
    }
}

impl BytecodeGenerator {
    /// Visit the body of a loop iteration.
    pub unsafe fn VisitIterationBody(this: *mut Self, stmt: *mut IterationStatement, loop_builder: *mut LoopBuilder) {
        LoopBuilder::LoopBody(loop_builder);
        rt::local!(execution_control, BytecodeGenerator_ControlScopeForIteration);
        BytecodeGenerator_ControlScopeForIteration::ctor(execution_control, this, stmt, loop_builder);
        let _execution_control = rt::guard(execution_control);
        {
            let _branch_elider = rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(
                BytecodeGenerator_ControlScopeForIteration::merge_elider(execution_control),
            ));
            Self::Visit(this, (*stmt).body() as *mut AstNode);
        }
        BytecodeGenerator_HoleCheckElisionMergeScope::Merge(BytecodeGenerator_ControlScopeForIteration::merge_elider(
            execution_control,
        ));
        LoopBuilder::BindContinueTarget(loop_builder);
    }

    pub unsafe fn VisitIterationBodyInHoleCheckElisionScope(
        this: *mut Self,
        stmt: *mut IterationStatement,
        loop_builder: *mut LoopBuilder,
    ) {
        let _elider = rt::scoped(BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(this));
        Self::VisitIterationBody(this, stmt, loop_builder);
    }

    pub unsafe fn VisitDoWhileStatement(this: *mut Self, stmt: *mut DoWhileStatement) {
        rt::local!(loop_builder, LoopBuilder);
        LoopBuilder::ctor(
            loop_builder,
            Self::builder(this),
            (*this).block_coverage_builder_,
            &raw mut (*stmt).base.base.base.base,
            Self::feedback_spec(this),
        );
        let _loop_builder = rt::guard(loop_builder);
        if Expression::ToBooleanIsFalse(DoWhileStatement::cond(stmt)) {
            // Since we know that the condition is false, we don't create a loop.
            // Therefore, we don't create a LoopScope (and thus we don't create a header
            // and a JumpToHeader). However, we still need to iterate once through the
            // body.
            Self::VisitIterationBodyInHoleCheckElisionScope(this, stmt as *mut IterationStatement, loop_builder);
        } else if Expression::ToBooleanIsTrue(DoWhileStatement::cond(stmt)) {
            rt::local!(loop_scope, BytecodeGenerator_LoopScope);
            BytecodeGenerator_LoopScope::ctor(loop_scope, this, loop_builder);
            let _loop_scope = rt::guard(loop_scope);
            Self::VisitIterationBodyInHoleCheckElisionScope(this, stmt as *mut IterationStatement, loop_builder);
        } else {
            rt::local!(loop_scope, BytecodeGenerator_LoopScope);
            BytecodeGenerator_LoopScope::ctor(loop_scope, this, loop_builder);
            let _loop_scope_2 = rt::guard(loop_scope);
            Self::VisitIterationBodyInHoleCheckElisionScope(this, stmt as *mut IterationStatement, loop_builder);
            BytecodeArrayBuilder::SetExpressionAsStatementPosition(
                Self::builder(this),
                DoWhileStatement::cond(stmt),
                true,
            );
            rt::local!(loop_backbranch, BytecodeLabels);
            BytecodeLabels::ctor(loop_backbranch, Self::zone(this));
            let _loop_backbranch = rt::guard(loop_backbranch);
            if !BytecodeLabels::empty(BreakableControlFlowBuilder::break_labels(
                loop_builder as *mut BreakableControlFlowBuilder,
            )) {
                // The test may be conditionally executed if there was a break statement
                // inside the loop body, and therefore requires its own elision scope.
                let _elider = rt::scoped(BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(this));
                Self::VisitForTest(
                    this,
                    DoWhileStatement::cond(stmt),
                    loop_backbranch,
                    BreakableControlFlowBuilder::break_labels(loop_builder as *mut BreakableControlFlowBuilder),
                    bytecode_generator_test_fallthrough::kThen,
                );
            } else {
                Self::VisitForTest(
                    this,
                    DoWhileStatement::cond(stmt),
                    loop_backbranch,
                    BreakableControlFlowBuilder::break_labels(loop_builder as *mut BreakableControlFlowBuilder),
                    bytecode_generator_test_fallthrough::kThen,
                );
            }
            BytecodeLabels::Bind(loop_backbranch, Self::builder(this));
        }
    }

    pub unsafe fn VisitWhileStatement(this: *mut Self, stmt: *mut WhileStatement) {
        rt::local!(loop_builder, LoopBuilder);
        LoopBuilder::ctor(
            loop_builder,
            Self::builder(this),
            (*this).block_coverage_builder_,
            &raw mut (*stmt).base.base.base.base,
            Self::feedback_spec(this),
        );
        let _loop_builder = rt::guard(loop_builder);
        if Expression::ToBooleanIsFalse(WhileStatement::cond(stmt)) {
            // If the condition is false there is no need to generate the loop.
            return;
        }
        rt::local!(loop_scope, BytecodeGenerator_LoopScope);
        BytecodeGenerator_LoopScope::ctor(loop_scope, this, loop_builder);
        let _loop_scope = rt::guard(loop_scope);
        if !Expression::ToBooleanIsTrue(WhileStatement::cond(stmt)) {
            BytecodeArrayBuilder::SetExpressionAsStatementPosition(
                Self::builder(this),
                WhileStatement::cond(stmt),
                true,
            );
            rt::local!(loop_body, BytecodeLabels);
            BytecodeLabels::ctor(loop_body, Self::zone(this));
            let _loop_body = rt::guard(loop_body);
            Self::VisitForTest(
                this,
                WhileStatement::cond(stmt),
                loop_body,
                BreakableControlFlowBuilder::break_labels(loop_builder as *mut BreakableControlFlowBuilder),
                bytecode_generator_test_fallthrough::kThen,
            );
            BytecodeLabels::Bind(loop_body, Self::builder(this));
        }
        Self::VisitIterationBodyInHoleCheckElisionScope(this, stmt as *mut IterationStatement, loop_builder);
    }

    pub unsafe fn VisitForStatement(this: *mut Self, stmt: *mut ForStatement) {
        if !ForStatement::init(stmt).is_null() {
            Self::Visit(this, ForStatement::init(stmt) as *mut AstNode);
        }
        rt::local!(loop_builder, LoopBuilder);
        LoopBuilder::ctor(
            loop_builder,
            Self::builder(this),
            (*this).block_coverage_builder_,
            &raw mut (*stmt).base.base.base.base,
            Self::feedback_spec(this),
        );
        let _loop_builder = rt::guard(loop_builder);
        if !ForStatement::cond(stmt).is_null() && Expression::ToBooleanIsFalse(ForStatement::cond(stmt)) {
            // If the condition is known to be false there is no need to generate
            // body, next or condition blocks. Init block should be generated.
            return;
        }
        rt::local!(loop_scope, BytecodeGenerator_LoopScope);
        BytecodeGenerator_LoopScope::ctor(loop_scope, this, loop_builder);
        let _loop_scope = rt::guard(loop_scope);
        if !ForStatement::cond(stmt).is_null() && !Expression::ToBooleanIsTrue(ForStatement::cond(stmt)) {
            BytecodeArrayBuilder::SetExpressionAsStatementPosition(Self::builder(this), ForStatement::cond(stmt), true);
            rt::local!(loop_body, BytecodeLabels);
            BytecodeLabels::ctor(loop_body, Self::zone(this));
            let _loop_body = rt::guard(loop_body);
            Self::VisitForTest(
                this,
                ForStatement::cond(stmt),
                loop_body,
                BreakableControlFlowBuilder::break_labels(loop_builder as *mut BreakableControlFlowBuilder),
                bytecode_generator_test_fallthrough::kThen,
            );
            BytecodeLabels::Bind(loop_body, Self::builder(this));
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
        let _elider = rt::scoped(BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(this));
        Self::VisitIterationBody(this, stmt as *mut IterationStatement, loop_builder);
        if !ForStatement::next(stmt).is_null() {
            BytecodeArrayBuilder::SetStatementPosition_Statement_ptr(
                Self::builder(this),
                ForStatement::next(stmt),
                true,
            );
            Self::Visit(this, ForStatement::next(stmt) as *mut AstNode);
        }
    }

    pub unsafe fn VisitForInStatement(this: *mut Self, stmt: *mut ForInStatement) {
        if Expression::IsNullLiteral(ForEachStatement::subject(stmt as *const ForEachStatement))
            || Expression::IsUndefinedLiteral(ForEachStatement::subject(stmt as *const ForEachStatement))
        {
            // ForIn generates lots of code, skip if it wouldn't produce any effects.
            return;
        }
        let mut subject_undefined_label = BytecodeLabel::new();
        let slot = FeedbackVectorSpec::AddForInSlot(Self::feedback_spec(this));
        // Prepare the state for executing ForIn.
        BytecodeArrayBuilder::SetExpressionAsStatementPosition(
            Self::builder(this),
            ForEachStatement::subject(stmt as *const ForEachStatement),
            true,
        );
        {
            let _current_scope = rt::scoped(BytecodeGenerator_CurrentScope::new(
                this,
                ForEachStatement::subject_scope(stmt as *const ForEachStatement),
            ));
            Self::VisitForAccumulatorValue(this, ForEachStatement::subject(stmt as *const ForEachStatement));
        }
        BytecodeArrayBuilder::JumpIfUndefinedOrNull(Self::builder(this), &raw mut subject_undefined_label);
        let receiver = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::ToObject(Self::builder(this), receiver);
        // Used as kRegTriple and kRegPair in ForInPrepare and ForInNext.
        let mut triple = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 3);
        let cache_length = triple.op_index(2);
        BytecodeArrayBuilder::ForInEnumerate(Self::builder(this), receiver);
        BytecodeArrayBuilder::ForInPrepare(Self::builder(this), triple, Self::feedback_index(this, slot));
        // Set up loop counter
        let index = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(Self::builder(this), Smi::zero());
        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), index);
        // The loop
        {
            rt::local!(loop_builder, LoopBuilder);
            LoopBuilder::ctor(
                loop_builder,
                Self::builder(this),
                (*this).block_coverage_builder_,
                &raw mut (*stmt).base.base.base.base.base,
                Self::feedback_spec(this),
            );
            let _loop_builder = rt::guard(loop_builder);
            rt::local!(loop_scope, BytecodeGenerator_LoopScope);
            BytecodeGenerator_LoopScope::ctor(loop_scope, this, loop_builder);
            let _loop_scope = rt::guard(loop_scope);
            let _elider = rt::scoped(BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(this));
            BytecodeArrayBuilder::SetExpressionAsStatementPosition(
                Self::builder(this),
                ForEachStatement::each(stmt as *const ForEachStatement),
                /* is_breakable= */ false,
            );
            BreakableControlFlowBuilder::BreakIfForInDone(
                loop_builder as *mut BreakableControlFlowBuilder,
                index,
                cache_length,
            );
            BytecodeArrayBuilder::ForInNext(
                Self::builder(this),
                receiver,
                index,
                RegisterList::Truncate(&raw mut triple, 2),
                Self::feedback_index(this, slot),
            );
            LoopBuilder::ContinueIfUndefined(loop_builder);
            // Assign accumulator value to the 'each' target.
            {
                rt::local!(scope, BytecodeGenerator_EffectResultScope);
                BytecodeGenerator_EffectResultScope::ctor(scope, this);
                let _scope = rt::guard(scope);
                // Make sure to preserve the accumulator across the PrepareAssignmentLhs
                // call.
                BytecodeArrayBuilder::SetExpressionAsStatementPosition(
                    Self::builder(this),
                    ForEachStatement::each(stmt as *const ForEachStatement),
                    true,
                );
                let lhs_data = Self::PrepareAssignmentLhs(
                    this,
                    ForEachStatement::each(stmt as *const ForEachStatement),
                    bytecode_generator_accumulator_preserving_mode::kPreserve,
                );
                BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                    Self::builder(this),
                    ForEachStatement::each(stmt as *const ForEachStatement),
                );
                Self::BuildAssignment(this, &raw const lhs_data, Token::kAssign, lookup_hoisting_mode::kNormal);
            }
            {
                let cache_type = triple.op_index(0);
                rt::local!(scope, BytecodeGenerator_ForInScope);
                BytecodeGenerator_ForInScope::ctor(scope, this, stmt, index, cache_type);
                let _scope_2 = rt::guard(scope);
                Self::VisitIterationBody(this, &raw mut (*stmt).base.base, loop_builder);
                BytecodeArrayBuilder::ForInStep(Self::builder(this), index);
            }
        }
        BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut subject_undefined_label);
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
    pub unsafe fn VisitForOfStatement(this: *mut Self, mut stmt: *mut ForOfStatement) {
        rt::local!(effect_scope, BytecodeGenerator_EffectResultScope);
        BytecodeGenerator_EffectResultScope::ctor(effect_scope, this);
        let _effect_scope = rt::guard(effect_scope);
        BytecodeArrayBuilder::SetExpressionAsStatementPosition(
            Self::builder(this),
            ForEachStatement::subject(stmt as *const ForEachStatement),
            true,
        );
        {
            let _current_scope = rt::scoped(BytecodeGenerator_CurrentScope::new(
                this,
                ForEachStatement::subject_scope(stmt as *const ForEachStatement),
            ));
            Self::VisitForAccumulatorValue(this, ForEachStatement::subject(stmt as *const ForEachStatement));
        }
        // Store the iterator in a dedicated register so that it can be closed on
        // exit, and the 'done' value in a dedicated register so that it can be
        // changed and accessed independently of the iteration result.
        let mut iterator = Self::BuildGetIteratorRecord(this, ForOfStatement::type_(stmt));
        let mut next_result = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let mut done = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::LoadFalse(Self::builder(this));
        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), done);
        // Try block.
        // Finally block.
        Self::interpreter_BuildTryFinally_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryFinallyStateme_b499f(
            this,
            BytecodeGenerator_VisitForOfStatement_Lambda_3375 {
                this_: this,
                stmt: &raw mut stmt,
                done: &raw mut done,
                iterator: &raw mut iterator,
                next_result: &raw mut next_result,
            },
            BytecodeGenerator_VisitForOfStatement_Lambda_3441 {
                this_: this,
                iterator: &raw mut iterator,
                done: &raw mut done,
            },
            Self::catch_prediction(this),
            std::ptr::null_mut::<TryFinallyStatement>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_VisitForOfStatement_Lambda_3375 {
    pub this_: *mut BytecodeGenerator,
    pub stmt: *mut *mut ForOfStatement,
    pub done: *mut Register,
    pub iterator: *mut BytecodeGenerator_IteratorRecord,
    pub next_result: *mut Register,
}

impl BytecodeGenerator_VisitForOfStatement_Lambda_3375 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::local!(loop_builder, LoopBuilder);
        LoopBuilder::ctor(
            loop_builder,
            BytecodeGenerator::builder((*this).this_),
            (*(*this).this_).block_coverage_builder_,
            &raw mut (**(*this).stmt).base.base.base.base.base,
            BytecodeGenerator::feedback_spec((*this).this_),
        );
        let _loop_builder = rt::guard(loop_builder);
        rt::local!(loop_scope, BytecodeGenerator_LoopScope);
        BytecodeGenerator_LoopScope::ctor(loop_scope, (*this).this_, loop_builder);
        let _loop_scope = rt::guard(loop_scope);
        // This doesn't need a HoleCheckElisionScope because BuildTryFinally
        // already makes one for try blocks.

        BytecodeArrayBuilder::StoreAccumulatorInRegister(
            BytecodeArrayBuilder::LoadTrue(BytecodeGenerator::builder((*this).this_)),
            *(*this).done,
        );
        {
            let _allocation_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new((*this).this_));
            // Call the iterator's .next() method. Break from the loop if the
            // `done` property is truthy, otherwise load the value from the
            // iterator result and append the argument.
            BytecodeArrayBuilder::SetExpressionAsStatementPosition(
                BytecodeGenerator::builder((*this).this_),
                ForEachStatement::each(*(*this).stmt as *const ForEachStatement),
                /* is_breakable */ false,
            );
            if (*v8_flags.p()).for_of_optimization.to_bool() && (*(*this).iterator).type_() != iterator_type::kAsync {
                let call_slot = FeedbackVectorSpec::AddCallICSlot(BytecodeGenerator::feedback_spec((*this).this_));
                FeedbackVectorSpec::AddLoadICSlot(BytecodeGenerator::feedback_spec((*this).this_)); // iterated_object_slot
                FeedbackVectorSpec::AddLoadICSlot(BytecodeGenerator::feedback_spec((*this).this_)); // value_slot
                FeedbackVectorSpec::AddLoadICSlot(BytecodeGenerator::feedback_spec((*this).this_)); // done_slot
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::ForOfNext(
                        BytecodeGenerator::builder((*this).this_),
                        (*(*this).iterator).object(),
                        (*(*this).iterator).next(),
                        BytecodeGenerator::feedback_index((*this).this_, call_slot),
                    ),
                    *(*this).next_result,
                );
                // TODO(marja): Consider adding a BreakIfHole helper.
                BytecodeArrayBuilder::CompareReference(
                    BytecodeArrayBuilder::LoadTheHole(BytecodeGenerator::builder((*this).this_)),
                    *(*this).next_result,
                );
                BreakableControlFlowBuilder::BreakIfTrue(
                    loop_builder as *mut BreakableControlFlowBuilder,
                    bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
                );
            } else {
                BytecodeGenerator::BuildIteratorNext((*this).this_, (*this).iterator, *(*this).next_result);
                BytecodeArrayBuilder::LoadNamedProperty(
                    BytecodeGenerator::builder((*this).this_),
                    *(*this).next_result,
                    AstStringConstants::done_string(BytecodeGenerator::ast_string_constants((*this).this_)),
                    BytecodeGenerator::feedback_index(
                        (*this).this_,
                        FeedbackVectorSpec::AddLoadICSlot(BytecodeGenerator::feedback_spec((*this).this_)),
                    ),
                );
                BreakableControlFlowBuilder::BreakIfTrue(
                    loop_builder as *mut BreakableControlFlowBuilder,
                    bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
                );
                // value = value.value
                BytecodeArrayBuilder::LoadNamedProperty(
                    BytecodeGenerator::builder((*this).this_),
                    *(*this).next_result,
                    AstStringConstants::value_string(BytecodeGenerator::ast_string_constants((*this).this_)),
                    BytecodeGenerator::feedback_index(
                        (*this).this_,
                        FeedbackVectorSpec::AddLoadICSlot(BytecodeGenerator::feedback_spec((*this).this_)),
                    ),
                );
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeGenerator::builder((*this).this_),
                    *(*this).next_result,
                );
            }
            // done = false, before the assignment to each happens, so that done
            // is false if the assignment throws.

            // TODO(marja): consider removing "done" completely and passing
            // next_result directly to BuildFinalizeIteration.
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::LoadFalse(BytecodeGenerator::builder((*this).this_)),
                *(*this).done,
            );
            // Assign to the 'each' target.
            BytecodeArrayBuilder::SetExpressionAsStatementPosition(
                BytecodeGenerator::builder((*this).this_),
                ForEachStatement::each(*(*this).stmt as *const ForEachStatement),
                true,
            );
            let lhs_data = BytecodeGenerator::PrepareAssignmentLhs(
                (*this).this_,
                ForEachStatement::each(*(*this).stmt as *const ForEachStatement),
                bytecode_generator_accumulator_preserving_mode::kNone,
            );
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(
                BytecodeGenerator::builder((*this).this_),
                *(*this).next_result,
            );
            BytecodeGenerator::BuildAssignment(
                (*this).this_,
                &raw const lhs_data,
                Token::kAssign,
                lookup_hoisting_mode::kNormal,
            );
        }
        BytecodeGenerator::VisitIterationBody((*this).this_, &raw mut (**(*this).stmt).base.base, loop_builder);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_VisitForOfStatement_Lambda_3441 {
    /// Finish the iteration in the finally block.
    pub this_: *mut BytecodeGenerator,
    pub iterator: *mut BytecodeGenerator_IteratorRecord,
    pub done: *mut Register,
}

impl BytecodeGenerator_VisitForOfStatement_Lambda_3441 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        iteration_continuation_token: Register,
        iteration_continuation_result: Register,
        message: Register,
    ) {
        // Finish the iteration in the finally block.
        BytecodeGenerator::BuildFinalizeIteration(
            (*this).this_,
            *(*this).iterator,
            *(*this).done,
            iteration_continuation_token,
        );
    }
}

impl BytecodeGenerator {
    pub unsafe fn VisitTryCatchStatement(this: *mut Self, mut stmt: *mut TryCatchStatement) {
        // Update catch prediction tracking. The updated catch_prediction value lasts
        // until the end of the try_block in the AST node, and does not apply to the
        // catch_block.
        let mut outer_catch_prediction = Self::catch_prediction(this);
        Self::set_catch_prediction(this, TryCatchStatement::GetCatchPrediction(stmt, outer_catch_prediction));
        // Try body.
        // Catch body.
        Self::interpreter_BuildTryCatch_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryCatchStatement_34dc0(
            this,
            BytecodeGenerator_VisitTryCatchStatement_Lambda_3458 {
                this_: this,
                stmt: &raw mut stmt,
                outer_catch_prediction: &raw mut outer_catch_prediction,
            },
            BytecodeGenerator_VisitTryCatchStatement_Lambda_3463 {
                stmt: &raw mut stmt,
                this_: this,
                outer_catch_prediction: &raw mut outer_catch_prediction,
            },
            Self::catch_prediction(this),
            stmt,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_VisitTryCatchStatement_Lambda_3458 {
    pub this_: *mut BytecodeGenerator,
    pub stmt: *mut *mut TryCatchStatement,
    pub outer_catch_prediction: *mut HandlerTable_CatchPrediction,
}

impl BytecodeGenerator_VisitTryCatchStatement_Lambda_3458 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeGenerator::Visit((*this).this_, &raw mut (*(**(*this).stmt).base.try_block()).base.base.base);
        BytecodeGenerator::set_catch_prediction((*this).this_, *(*this).outer_catch_prediction);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_VisitTryCatchStatement_Lambda_3463 {
    pub stmt: *mut *mut TryCatchStatement,
    /// Create a catch scope that binds the exception.
    pub this_: *mut BytecodeGenerator,
    pub outer_catch_prediction: *mut HandlerTable_CatchPrediction,
}

impl BytecodeGenerator_VisitTryCatchStatement_Lambda_3463 {
    #[inline]
    pub unsafe fn call(this: *const Self, context: Register) {
        if !TryCatchStatement::scope(*(*this).stmt).is_null() {
            // Create a catch scope that binds the exception.
            BytecodeGenerator::BuildNewLocalCatchContext((*this).this_, TryCatchStatement::scope(*(*this).stmt));
            BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeGenerator::builder((*this).this_), context);
        }
        // If requested, clear message object as we enter the catch block.
        if TryCatchStatement::ShouldClearException(*(*this).stmt, *(*this).outer_catch_prediction) {
            BytecodeArrayBuilder::SetPendingMessage(BytecodeArrayBuilder::LoadTheHole(BytecodeGenerator::builder(
                (*this).this_,
            )));
        }
        // Load the catch context into the accumulator.
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(BytecodeGenerator::builder((*this).this_), context);
        // Evaluate the catch-block.
        if !TryCatchStatement::scope(*(*this).stmt).is_null() {
            BytecodeGenerator::VisitInScope(
                (*this).this_,
                &raw mut (*TryCatchStatement::catch_block(*(*this).stmt)).base.base,
                TryCatchStatement::scope(*(*this).stmt),
            );
        } else {
            BytecodeGenerator::VisitBlock((*this).this_, TryCatchStatement::catch_block(*(*this).stmt));
        }
    }
}

impl BytecodeGenerator {
    pub unsafe fn VisitTryFinallyStatement(this: *mut Self, mut stmt: *mut TryFinallyStatement) {
        // Try block.
        // Finally block.
        Self::interpreter_BuildTryFinally_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryFinallyStateme_62d9e(
            this,
            BytecodeGenerator_VisitTryFinallyStatement_Lambda_3491 { this_: this, stmt: &raw mut stmt },
            BytecodeGenerator_VisitTryFinallyStatement_Lambda_3493 { this_: this, stmt: &raw mut stmt },
            Self::catch_prediction(this),
            stmt,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_VisitTryFinallyStatement_Lambda_3491 {
    pub this_: *mut BytecodeGenerator,
    pub stmt: *mut *mut TryFinallyStatement,
}

impl BytecodeGenerator_VisitTryFinallyStatement_Lambda_3491 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeGenerator::Visit((*this).this_, &raw mut (*(**(*this).stmt).base.try_block()).base.base.base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_VisitTryFinallyStatement_Lambda_3493 {
    pub this_: *mut BytecodeGenerator,
    pub stmt: *mut *mut TryFinallyStatement,
}

impl BytecodeGenerator_VisitTryFinallyStatement_Lambda_3493 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        body_continuation_token: Register,
        body_continuation_result: Register,
        message: Register,
    ) {
        BytecodeGenerator::Visit(
            (*this).this_,
            &raw mut (*TryFinallyStatement::finally_block(*(*this).stmt)).base.base.base,
        );
    }
}

impl BytecodeGenerator {
    pub unsafe fn VisitDebuggerStatement(this: *mut Self, stmt: *mut DebuggerStatement) {
        BytecodeArrayBuilder::SetStatementPosition_Statement_ptr(Self::builder(this), stmt as *mut Statement, true);
        BytecodeArrayBuilder::Debugger(Self::builder(this));
    }

    pub unsafe fn VisitFunctionLiteral(this: *mut Self, expr: *mut FunctionLiteral) {
        let _cmp = CmpLTImpl_i32_i32(
            FunctionLiteral::function_literal_id(UnoptimizedCompilationInfo::literal((*this).info_)),
            FunctionLiteral::function_literal_id(expr),
        );
        rt::check!(_cmp, V8_Fatal, c"info_->literal()->function_literal_id() < expr->function_literal_id()");
        let _cmp = base_CmpEQImpl_T_T_424_ff5e1::<Scope>(
            Scope::outer_scope(FunctionLiteral::scope(expr) as *const Scope),
            Self::current_scope(this),
        );
        rt::check!(_cmp, V8_Fatal, c"expr->scope()->outer_scope() == current_scope()");
        let flags = CreateClosureFlags::Encode(Scope::is_function_scope(Self::closure_scope(this) as *const Scope));
        let entry = BytecodeArrayBuilder::AllocateDeferredConstantPoolEntry(Self::builder(this));
        BytecodeArrayBuilder::CreateClosure(
            Self::builder(this),
            entry,
            Self::GetNewClosureSlot(this, expr),
            flags as i32,
        );
        ZoneVector_pair_FunctionLiteral_ptr_usize::internal_push_back_T_687cb(
            &raw mut (*this).function_literals_,
            &mut __Cr_make_pair_T_T_525_9be21::<*mut FunctionLiteral, usize>(expr, entry),
        );
        Self::AddToEagerLiteralsIfEager(this, expr);
    }

    pub unsafe fn AddToEagerLiteralsIfEager(this: *mut Self, literal: *mut FunctionLiteral) {
        // Only parallel compile when there's a script (not the case for source
        // position collection).
        if !(*this).script_.base.is_null() && FunctionLiteral::should_parallel_compile(literal) {
            // If we should normally be eagerly compiling this function, we must be here
            // because of post_parallel_compile_tasks_for_eager_toplevel.
            // There exists a lazy compile dispatcher.
            // There exists a cloneable character stream.
            rt::local!(scope, UnparkedScopeIfOnBackground);
            UnparkedScopeIfOnBackground::ctor_LocalIsolate_ptr(scope, (*this).local_isolate_);
            let _scope = rt::guard(scope);
            // If there doesn't already exist a SharedFunctionInfo for this function,
            // then create one and enqueue it. Otherwise, we're reparsing (e.g. for the
            // debugger, source position collection, call printing, recompile after
            // flushing, etc.) and don't want to over-compile.
            let shared_info = Compiler::GetSharedFunctionInfo_LocalIsolate(
                literal,
                DirectHandle::<Script>::internal_new_T_674_f08ef((*this).script_),
                (*this).local_isolate_,
            );
            if !SharedFunctionInfo::is_compiled(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                LazyCompileDispatcher::Enqueue(
                    UnoptimizedCompilationInfo::dispatcher(Self::info(this)),
                    (*this).local_isolate_,
                    indirect_handle_LocalIsolate_ptr::<SharedFunctionInfo>(shared_info, (*this).local_isolate_),
                    {
                        let this_1 = UnoptimizedCompilationInfo::character_stream(Self::info(this));
                        ((**(this_1 as *const *const Utf16CharacterStream_vtable)).Clone_)(this_1)
                    },
                );
            }
        } else if !(*this).eager_inner_literals_.is_null() && FunctionLiteral::ShouldEagerCompile(literal) {
            vector_FunctionLiteral_ptr::__Cr_push_back_T_7444b((*this).eager_inner_literals_, literal);
        }
    }

    pub unsafe fn BuildClassLiteral(this: *mut Self, expr: *mut ClassLiteral, name: Register) {
        let class_boilerplate_entry = BytecodeArrayBuilder::AllocateDeferredConstantPoolEntry(Self::builder(this));
        ZoneVector_pair_ClassLiteral_ptr_usize::internal_push_back_T_687cb(
            &raw mut (*this).class_literals_,
            &mut __Cr_make_pair_T_T_525_9be21::<*mut ClassLiteral, usize>(expr, class_boilerplate_entry),
        );
        Self::VisitDeclarations(this, Scope::declarations(ClassLiteral::scope(expr) as *mut Scope));
        let class_constructor = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        // Create the class brand symbol and store it on the context during class
        // evaluation. This will be stored in the instance later in the constructor.
        // We do this early so that invalid access to private methods or accessors
        // in computed property keys throw.
        if !ClassScope::brand(ClassLiteral::scope(expr)).is_null() {
            let brand = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            let class_name: *const AstRawString = if !ClassScope::class_variable(ClassLiteral::scope(expr)).is_null() {
                Variable::raw_name(ClassScope::class_variable(ClassLiteral::scope(expr)))
            } else {
                AstStringConstants::anonymous_string(Self::ast_string_constants(this))
            };
            BytecodeArrayBuilder::CallRuntime_Register(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(Self::builder(this), class_name),
                    brand,
                ),
                Runtime::kCreatePrivateBrandSymbol,
                brand,
            );
            BytecodeRegisterAllocator::ReleaseRegister(Self::register_allocator(this), brand);
            Self::BuildVariableAssignment(
                this,
                ClassScope::brand(ClassLiteral::scope(expr)),
                Token::kInit,
                hole_check_mode::kElided,
                lookup_hoisting_mode::kNormal,
            );
        }
        rt::local!(private_accessors, AccessorTable<ClassLiteralProperty>);
        AccessorTable::<ClassLiteralProperty>::ctor(private_accessors, Self::zone(this));
        let _private_accessors = rt::guard(private_accessors);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length(ClassLiteral::private_members(expr)) {
            let property = *ZoneList::<*mut ClassLiteralProperty>::at(ClassLiteral::private_members(expr), i);
            match ClassLiteralProperty::kind(property) {
                ClassLiteralProperty::FIELD => {
                    // Initialize the private field variables early.
                    // Create the private name symbols for fields during class
                    // evaluation and store them on the context. These will be
                    // used as keys later during instance or static initialization.
                    let _private_name_register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                    let private_name = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                    Self::VisitForRegisterValue_Register(this, (*property).base.key(), private_name);
                    BytecodeArrayBuilder::CallRuntime_Register(
                        BytecodeArrayBuilder::StoreAccumulatorInRegister(
                            BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                                Self::builder(this),
                                Literal::AsRawPropertyName(AstNode::AsLiteral((*property).base.key() as *mut AstNode)),
                            ),
                            private_name,
                        ),
                        Runtime::kCreatePrivateNameSymbol,
                        private_name,
                    );
                    Self::BuildVariableAssignment(
                        this,
                        ClassLiteralProperty::private_name_var(property),
                        Token::kInit,
                        hole_check_mode::kElided,
                        lookup_hoisting_mode::kNormal,
                    );
                }
                ClassLiteralProperty::METHOD => {
                    let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                    Self::VisitForAccumulatorValue(this, (*property).base.value());
                    Self::BuildVariableAssignment(
                        this,
                        ClassLiteralProperty::private_name_var(property),
                        Token::kInit,
                        hole_check_mode::kElided,
                        lookup_hoisting_mode::kNormal,
                    );
                }
                // Collect private accessors into a table to merge the creation of
                // those closures later.
                ClassLiteralProperty::GETTER => {
                    let key = AstNode::AsLiteral((*property).base.key() as *mut AstNode);
                    (*AccessorTable::<ClassLiteralProperty>::LookupOrInsert(private_accessors, key)).getter = property;
                }
                ClassLiteralProperty::SETTER => {
                    let key = AstNode::AsLiteral((*property).base.key() as *mut AstNode);
                    (*AccessorTable::<ClassLiteralProperty>::LookupOrInsert(private_accessors, key)).setter = property;
                }
                ClassLiteralProperty::AUTO_ACCESSOR => {
                    let key = AstNode::AsLiteral((*property).base.key() as *mut AstNode);
                    let _private_name_register_scope_2 =
                        rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                    let accessor_storage_private_name =
                        BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                    let accessor_storage_private_name_var =
                        VariableProxy::var(AutoAccessorInfo::accessor_storage_name_proxy(
                            ClassLiteralProperty::auto_accessor_info(property),
                        ));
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
                    BytecodeArrayBuilder::CallRuntime_Register(
                        BytecodeArrayBuilder::StoreAccumulatorInRegister(
                            BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                                Self::builder(this),
                                Variable::raw_name(accessor_storage_private_name_var),
                            ),
                            accessor_storage_private_name,
                        ),
                        Runtime::kCreatePrivateNameSymbol,
                        accessor_storage_private_name,
                    );
                    Self::BuildVariableAssignment(
                        this,
                        accessor_storage_private_name_var,
                        Token::kInit,
                        hole_check_mode::kElided,
                        lookup_hoisting_mode::kNormal,
                    );
                    let accessor_pair = AccessorTable::<ClassLiteralProperty>::LookupOrInsert(private_accessors, key);
                    (*accessor_pair).getter = property;
                    (*accessor_pair).setter = property;
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            i = i.wrapping_add(1);
        }
        // Define private accessors early, using only a single call to the runtime for
        // each pair of corresponding getters and setters, in the order the first
        // component is declared.
        let range_1 = AccessorTable::<ClassLiteralProperty>::ordered_accessors(private_accessors);
        for accessors in rt::values(vector_27de::begin_const(range_1).__i_, vector_27de::end_const(range_1).__i_) {
            let _inner_register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
            let accessors_reg = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
            let getter = (*accessors.second).getter;
            let setter = (*accessors.second).setter;
            let accessor_pair_var: *mut Variable =
                if !getter.is_null() && ClassLiteralProperty::kind(getter) == ClassLiteralProperty::AUTO_ACCESSOR {
                    let auto_accessor_info = ClassLiteralProperty::auto_accessor_info(getter);
                    Self::VisitForRegisterValue_Register(
                        this,
                        AutoAccessorInfo::generated_getter(auto_accessor_info) as *mut Expression,
                        accessors_reg.op_index(0),
                    );
                    Self::VisitForRegisterValue_Register(
                        this,
                        AutoAccessorInfo::generated_setter(auto_accessor_info) as *mut Expression,
                        accessors_reg.op_index(1),
                    );
                    VariableProxy::var(AutoAccessorInfo::property_private_name_proxy(auto_accessor_info))
                } else {
                    Self::VisitLiteralAccessor(this, getter as *mut LiteralProperty, accessors_reg.op_index(0));
                    Self::VisitLiteralAccessor(this, setter as *mut LiteralProperty, accessors_reg.op_index(1));
                    if !getter.is_null() {
                        ClassLiteralProperty::private_name_var(getter)
                    } else {
                        ClassLiteralProperty::private_name_var(setter)
                    }
                };
            BytecodeArrayBuilder::CallRuntime_RegisterList(
                Self::builder(this),
                Runtime::kCreatePrivateAccessors,
                accessors_reg,
            );
            Self::BuildVariableAssignment(
                this,
                accessor_pair_var,
                Token::kInit,
                hole_check_mode::kElided,
                lookup_hoisting_mode::kNormal,
            );
        }
        {
            let _register_scope_2 = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
            let mut args = BytecodeRegisterAllocator::NewGrowableRegisterList(Self::register_allocator(this));
            let class_boilerplate =
                BytecodeRegisterAllocator::GrowRegisterList(Self::register_allocator(this), &raw mut args);
            let class_constructor_in_args =
                BytecodeRegisterAllocator::GrowRegisterList(Self::register_allocator(this), &raw mut args);
            let super_class =
                BytecodeRegisterAllocator::GrowRegisterList(Self::register_allocator(this), &raw mut args);
            {
                let _heritage = rt::scoped(ClassScope_HeritageParsingScope::new(ClassLiteral::scope(expr)));
                Self::VisitForAccumulatorValueOrTheHole(this, ClassLiteral::extends(expr));
            }
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), super_class);
            Self::VisitFunctionLiteral(this, ClassLiteral::constructor(expr));
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::LoadConstantPoolEntry(
                    BytecodeArrayBuilder::MoveRegister(
                        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), class_constructor),
                        class_constructor,
                        class_constructor_in_args,
                    ),
                    class_boilerplate_entry,
                ),
                class_boilerplate,
            );
            // Create computed names and method values nodes to store into the literal.
            let mut i: i32 = 0;
            while i < ZoneList::<*mut ClassLiteralProperty>::length(ClassLiteral::public_members(expr)) {
                'next: {
                    let property = *ZoneList::<*mut ClassLiteralProperty>::at(ClassLiteral::public_members(expr), i);
                    if (*property).base.is_computed_name() {
                        let key =
                            BytecodeRegisterAllocator::GrowRegisterList(Self::register_allocator(this), &raw mut args);
                        BytecodeArrayBuilder::SetExpressionAsStatementPosition(
                            Self::builder(this),
                            (*property).base.key(),
                            true,
                        );
                        Self::BuildLoadPropertyKey(this, property as *mut LiteralProperty, key);
                        if ClassLiteralProperty::is_static(property) {
                            // The static prototype property is read only. We handle the non
                            // computed property name case in the parser. Since this is the only
                            // case where we need to check for an own read only property we
                            // special case this so we do not need to do this for every property.

                            let mut done = BytecodeLabel::new();
                            BytecodeArrayBuilder::Bind(
                                BytecodeArrayBuilder::CallRuntime(
                                    BytecodeArrayBuilder::JumpIfFalse(
                                        BytecodeArrayBuilder::CompareOperation(
                                            BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                                                Self::builder(this),
                                                AstStringConstants::prototype_string(Self::ast_string_constants(this)),
                                            ),
                                            Token::kEqStrict,
                                            key,
                                            kFeedbackIsEmbedded,
                                        ),
                                        bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
                                        &raw mut done,
                                    ),
                                    Runtime::kThrowStaticPrototypeError,
                                ),
                                &raw mut done,
                            );
                        }
                        if ClassLiteralProperty::kind(property) == ClassLiteralProperty::FIELD {
                            // Initialize field's name variable with the computed name.
                            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), key);
                            Self::BuildVariableAssignment(
                                this,
                                ClassLiteralProperty::computed_name_var(property),
                                Token::kInit,
                                hole_check_mode::kElided,
                                lookup_hoisting_mode::kNormal,
                            );
                        }
                    }
                    if ClassLiteralProperty::kind(property) == ClassLiteralProperty::FIELD {
                        // We don't compute field's value here, but instead do it in the
                        // initializer function.
                        break 'next;
                    }
                    if ClassLiteralProperty::kind(property) == ClassLiteralProperty::AUTO_ACCESSOR {
                        {
                            let _private_name_register_scope_3 =
                                rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                            let name_register = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                            let accessor_storage_private_name_var =
                                VariableProxy::var(AutoAccessorInfo::accessor_storage_name_proxy(
                                    ClassLiteralProperty::auto_accessor_info(property),
                                ));
                            BytecodeArrayBuilder::CallRuntime_Register(
                                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                                    BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                                        Self::builder(this),
                                        Variable::raw_name(accessor_storage_private_name_var),
                                    ),
                                    name_register,
                                ),
                                Runtime::kCreatePrivateNameSymbol,
                                name_register,
                            );
                            Self::BuildVariableAssignment(
                                this,
                                accessor_storage_private_name_var,
                                Token::kInit,
                                hole_check_mode::kElided,
                                lookup_hoisting_mode::kNormal,
                            );
                        }
                        let getter =
                            BytecodeRegisterAllocator::GrowRegisterList(Self::register_allocator(this), &raw mut args);
                        let setter =
                            BytecodeRegisterAllocator::GrowRegisterList(Self::register_allocator(this), &raw mut args);
                        let auto_accessor_info = ClassLiteralProperty::auto_accessor_info(property);
                        Self::VisitForRegisterValue_Register(
                            this,
                            AutoAccessorInfo::generated_getter(auto_accessor_info) as *mut Expression,
                            getter,
                        );
                        Self::VisitForRegisterValue_Register(
                            this,
                            AutoAccessorInfo::generated_setter(auto_accessor_info) as *mut Expression,
                            setter,
                        );
                        break 'next;
                    }
                    let value =
                        BytecodeRegisterAllocator::GrowRegisterList(Self::register_allocator(this), &raw mut args);
                    Self::VisitForRegisterValue_Register(this, (*property).base.value(), value);
                }
                i = i.wrapping_add(1);
            }
            BytecodeArrayBuilder::CallRuntime_RegisterList(Self::builder(this), Runtime::kDefineClass, args);
        }
        // Assign to the home object variable. Accumulator already contains the
        // prototype.
        let home_object_variable = ClassLiteral::home_object(expr);
        if !home_object_variable.is_null() {
            Self::BuildVariableAssignment(
                this,
                home_object_variable,
                Token::kInit,
                hole_check_mode::kElided,
                lookup_hoisting_mode::kNormal,
            );
        }
        let static_home_object_variable = ClassLiteral::static_home_object(expr);
        if !static_home_object_variable.is_null() {
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), class_constructor);
            Self::BuildVariableAssignment(
                this,
                static_home_object_variable,
                Token::kInit,
                hole_check_mode::kElided,
                lookup_hoisting_mode::kNormal,
            );
        }
        // Assign to class variable.
        let class_variable = ClassScope::class_variable(ClassLiteral::scope(expr));
        if !class_variable.is_null() && Variable::is_used(class_variable) {
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), class_constructor);
            Self::BuildVariableAssignment(
                this,
                class_variable,
                Token::kInit,
                hole_check_mode::kElided,
                lookup_hoisting_mode::kNormal,
            );
        }
        if !ClassLiteral::instance_members_initializer_function(expr).is_null() {
            Self::VisitForAccumulatorValue(
                this,
                ClassLiteral::instance_members_initializer_function(expr) as *mut Expression,
            );
            let slot = FeedbackVectorSpec::AddStoreICSlot(Self::feedback_spec(this), Self::language_mode(this));
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(
                BytecodeArrayBuilder::StoreClassFieldsInitializer(
                    Self::builder(this),
                    class_constructor,
                    Self::feedback_index(this, slot),
                ),
                class_constructor,
            );
        }
        if !ClassLiteral::static_initializer(expr).is_null() {
            // TODO(gsathya): This can be optimized away to be a part of the
            // class boilerplate in the future. The name argument can be
            // passed to the DefineClass runtime function and have it set
            // there.
            // TODO(v8:13451): Alternatively, port SetFunctionName to an ic so that we
            // can replace the runtime call to a dedicate bytecode here.
            if name.is_valid() {
                let _inner_register_scope_2 = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                let mut args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
                BytecodeArrayBuilder::CallRuntime_RegisterList(
                    BytecodeArrayBuilder::MoveRegister(
                        BytecodeArrayBuilder::MoveRegister(Self::builder(this), class_constructor, args.op_index(0)),
                        name,
                        args.op_index(1),
                    ),
                    Runtime::kSetFunctionName,
                    args,
                );
            }
            let _inner_register_scope_3 = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
            let mut args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 1);
            let initializer =
                Self::VisitForRegisterValue(this, ClassLiteral::static_initializer(expr) as *mut Expression);
            BytecodeArrayBuilder::CallProperty(
                BytecodeArrayBuilder::MoveRegister(Self::builder(this), class_constructor, args.op_index(0)),
                initializer,
                args,
                Self::feedback_index(this, FeedbackVectorSpec::AddCallICSlot(Self::feedback_spec(this))),
            );
        }
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), class_constructor);
    }

    pub unsafe fn VisitClassLiteral(this: *mut Self, expr: *mut ClassLiteral) {
        Self::VisitClassLiteral_Register(this, expr, Register::invalid_value());
    }

    pub unsafe fn VisitClassLiteral_Register(this: *mut Self, expr: *mut ClassLiteral, name: Register) {
        let _current_scope =
            rt::scoped(BytecodeGenerator_CurrentScope::new(this, ClassLiteral::scope(expr) as *mut Scope));
        if Scope::NeedsContext(ClassLiteral::scope(expr) as *const Scope) {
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
            let mut source_info = BytecodeArrayBuilder::MaybePopSourcePosition(
                Self::builder(this),
                Scope::start_position(ClassLiteral::scope(expr) as *const Scope),
            );
            Self::BuildNewLocalBlockContext(this, ClassLiteral::scope(expr) as *mut Scope);
            rt::local!(scope, BytecodeGenerator_ContextScope);
            BytecodeGenerator_ContextScope::ctor(
                scope,
                this,
                ClassLiteral::scope(expr) as *mut Scope,
                Register::new(Register::kInvalidIndex),
            );
            let _scope = rt::guard(scope);
            if source_info.__Cr_to_bool_const_b2e93() {
                BytecodeArrayBuilder::PushSourcePosition(Self::builder(this), &mut {
                    *__Cr_optional_15d95::<BytecodeSourceInfo>::__Cr_op_deref_67575(&raw mut source_info)
                });
            }
            Self::BuildClassLiteral(this, expr, name);
        } else {
            Self::BuildClassLiteral(this, expr, name);
        }
    }

    pub unsafe fn BuildClassProperty(this: *mut Self, property: *mut ClassLiteralProperty) {
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        let mut key = Register::new(Register::kInvalidIndex);
        // Private methods are not initialized in BuildClassProperty.
        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), (*property).base.key());
        let is_literal_store = Expression::IsPropertyName((*property).base.key())
            && !(*property).base.is_computed_name()
            && !ClassLiteralProperty::is_private(property)
            && !ClassLiteralProperty::is_auto_accessor(property);
        if !is_literal_store {
            key = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            if ClassLiteralProperty::is_auto_accessor(property) {
                let var = VariableProxy::var(AutoAccessorInfo::accessor_storage_name_proxy(
                    ClassLiteralProperty::auto_accessor_info(property),
                ));
                Self::BuildVariableLoad(this, var, hole_check_mode::kElided, typeof_mode::kNotInside);
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), key);
            } else if (*property).base.is_computed_name() {
                let var = ClassLiteralProperty::computed_name_var(property);
                // The computed name is already evaluated and stored in a variable at
                // class definition time.
                Self::BuildVariableLoad(this, var, hole_check_mode::kElided, typeof_mode::kNotInside);
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), key);
            } else if ClassLiteralProperty::is_private(property) {
                let private_name_var = ClassLiteralProperty::private_name_var(property);
                Self::BuildVariableLoad(this, private_name_var, hole_check_mode::kElided, typeof_mode::kNotInside);
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), key);
            } else {
                Self::VisitForRegisterValue_Register(this, (*property).base.key(), key);
            }
        }
        BytecodeArrayBuilder::SetExpressionAsStatementPosition(Self::builder(this), (*property).base.value(), true);
        if is_literal_store {
            Self::VisitForAccumulatorValue(this, (*property).base.value());
            let slot = FeedbackVectorSpec::AddDefineNamedOwnICSlot(Self::feedback_spec(this));
            BytecodeArrayBuilder::DefineNamedOwnProperty(
                Self::builder(this),
                BytecodeArrayBuilder::Receiver(Self::builder(this)),
                Literal::AsRawPropertyName(AstNode::AsLiteral((*property).base.key() as *mut AstNode)),
                Self::feedback_index(this, slot),
            );
        } else {
            let mut flags = <Flags<i32>>::base_new_T_a7beb(define_keyed_own_property_flag::kNoFlags);
            if LiteralProperty::NeedsSetFunctionName(property as *const LiteralProperty) {
                // Static class fields require the name property to be set on
                // the class, meaning we can't wait until the
                // DefineKeyedOwnProperty call later to set the name.
                if (*(*property).base.value()).base.IsClassLiteral()
                    && !ClassLiteral::static_initializer(AstNode::AsClassLiteral(
                        (*property).base.value() as *mut AstNode
                    ))
                    .is_null()
                {
                    Self::VisitClassLiteral_Register(
                        this,
                        AstNode::AsClassLiteral((*property).base.value() as *mut AstNode),
                        key,
                    );
                } else {
                    Self::VisitForAccumulatorValue(this, (*property).base.value());
                    <Flags<i32>>::base_op_or_assign_T_4c4fb(
                        &raw mut flags,
                        define_keyed_own_property_flag::kSetFunctionName,
                    );
                }
            } else {
                Self::VisitForAccumulatorValue(this, (*property).base.value());
            }
            let slot = FeedbackVectorSpec::AddDefineKeyedOwnICSlot(Self::feedback_spec(this));
            BytecodeArrayBuilder::DefineKeyedOwnProperty(
                Self::builder(this),
                BytecodeArrayBuilder::Receiver(Self::builder(this)),
                key,
                flags,
                Self::feedback_index(this, slot),
            );
        }
    }

    pub unsafe fn VisitInitializeClassMembersStatement(this: *mut Self, stmt: *mut InitializeClassMembersStatement) {
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length((*stmt).fields()) {
            Self::BuildClassProperty(this, *ZoneList::<*mut ClassLiteralProperty>::at((*stmt).fields(), i));
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn VisitInitializeClassStaticElementsStatement(
        this: *mut Self,
        stmt: *mut InitializeClassStaticElementsStatement,
    ) {
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralStaticElement>::length((*stmt).elements()) {
            let element = *ZoneList::<*mut ClassLiteralStaticElement>::at((*stmt).elements(), i);
            match (*element).kind() {
                ClassLiteralStaticElement::PROPERTY => {
                    Self::BuildClassProperty(this, (*element).property());
                }
                ClassLiteralStaticElement::STATIC_BLOCK => {
                    Self::VisitBlock(this, (*element).static_block());
                }
                _ => {}
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn VisitAutoAccessorGetterBody(this: *mut Self, stmt: *mut AutoAccessorGetterBody) {
        Self::BuildVariableLoad(
            this,
            VariableProxy::var((*stmt).name_proxy()),
            hole_check_mode::kElided,
            typeof_mode::kNotInside,
        );
        BytecodeArrayBuilder::LoadKeyedProperty(
            Self::builder(this),
            BytecodeArrayBuilder::Receiver(Self::builder(this)),
            Self::feedback_index(this, FeedbackVectorSpec::AddKeyedLoadICSlot(Self::feedback_spec(this))),
        );
        Self::BuildReturn(this, (*stmt).base.base.position());
    }

    pub unsafe fn VisitAutoAccessorSetterBody(this: *mut Self, stmt: *mut AutoAccessorSetterBody) {
        let key = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let value = BytecodeArrayBuilder::Parameter(Self::builder(this), 0);
        let slot = FeedbackVectorSpec::AddKeyedStoreICSlot(Self::feedback_spec(this), Self::language_mode(this));
        Self::BuildVariableLoad(
            this,
            VariableProxy::var((*stmt).name_proxy()),
            hole_check_mode::kElided,
            typeof_mode::kNotInside,
        );
        BytecodeArrayBuilder::SetKeyedProperty(
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), key),
                value,
            ),
            BytecodeArrayBuilder::Receiver(Self::builder(this)),
            key,
            Self::feedback_index(this, slot),
            Self::language_mode(this),
        );
    }

    pub unsafe fn BuildInvalidPropertyAccess(this: *mut Self, tmpl: MessageTemplate, property: *mut Property) {
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        let name = VariableProxy::raw_name(AstNode::AsVariableProxy(Property::key(property) as *mut AstNode));
        let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
        BytecodeArrayBuilder::Throw(BytecodeArrayBuilder::CallRuntime_RegisterList(
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                            Self::builder(this),
                            Smi::internal_FromEnum_T_92_7a213(tmpl),
                        ),
                        args.op_index(0),
                    ),
                    name,
                ),
                args.op_index(1),
            ),
            Runtime::kNewTypeError,
            args,
        ));
    }

    pub unsafe fn BuildPrivateBrandInitialization(this: *mut Self, receiver: Register, brand: *mut Variable) {
        Self::BuildVariableLoad(this, brand, hole_check_mode::kElided, typeof_mode::kNotInside);
        let depth =
            BytecodeGenerator_ContextScope::ContextChainDepth(Self::execution_context(this), Variable::scope(brand));
        let class_context = BytecodeGenerator_ContextScope::Previous(Self::execution_context(this), depth);
        if !class_context.is_null() {
            let brand_reg = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            let slot = FeedbackVectorSpec::AddDefineKeyedOwnICSlot(Self::feedback_spec(this));
            BytecodeArrayBuilder::DefineKeyedOwnProperty(
                BytecodeArrayBuilder::LoadAccumulatorWithRegister(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), brand_reg),
                    BytecodeGenerator_ContextScope::reg(class_context),
                ),
                receiver,
                brand_reg,
                <Flags<i32>>::base_new_T_a7beb(define_keyed_own_property_flag::kNoFlags),
                Self::feedback_index(this, slot),
            );
        } else {
            // We are in the slow case where super() is called from a nested
            // arrow function or an eval(), so the class scope context isn't
            // tracked in a context register in the stack, and we have to
            // walk the context chain from the runtime to find it.
            let brand_args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 4);
            BytecodeArrayBuilder::CallRuntime_RegisterList(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                        BytecodeArrayBuilder::MoveRegister(
                            BytecodeArrayBuilder::MoveRegister(
                                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                                    Self::builder(this),
                                    brand_args.op_index(1),
                                ),
                                receiver,
                                brand_args.op_index(0),
                            ),
                            BytecodeGenerator_ContextScope::reg(Self::execution_context(this)),
                            brand_args.op_index(2),
                        ),
                        Smi::FromInt(depth),
                    ),
                    brand_args.op_index(3),
                ),
                Runtime::kAddPrivateBrand,
                brand_args,
            );
        }
    }

    pub unsafe fn BuildInstanceMemberInitialization(this: *mut Self, constructor: Register, instance: Register) {
        let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 1);
        let initializer = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let slot = FeedbackVectorSpec::AddLoadICSlot(Self::feedback_spec(this));
        let mut done = BytecodeLabel::new();
        // TODO(gsathya): This jump can be elided for the base
        // constructor and derived constructor. This is only required
        // when called from an arrow function.
        BytecodeArrayBuilder::Bind(
            BytecodeArrayBuilder::CallProperty(
                BytecodeArrayBuilder::MoveRegister(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::JumpIfUndefined(
                            BytecodeArrayBuilder::LoadClassFieldsInitializer(
                                Self::builder(this),
                                constructor,
                                Self::feedback_index(this, slot),
                            ),
                            &raw mut done,
                        ),
                        initializer,
                    ),
                    instance,
                    args.op_index(0),
                ),
                initializer,
                args,
                Self::feedback_index(this, FeedbackVectorSpec::AddCallICSlot(Self::feedback_spec(this))),
            ),
            &raw mut done,
        );
    }

    pub unsafe fn VisitNativeFunctionLiteral(this: *mut Self, expr: *mut NativeFunctionLiteral) {
        let entry = BytecodeArrayBuilder::AllocateDeferredConstantPoolEntry(Self::builder(this));
        // Native functions don't use argument adaption and so have the special
        // kDontAdaptArgumentsSentinel as their parameter count.
        let index =
            FeedbackVectorSpec::AddCreateClosureParameterCount(Self::feedback_spec(this), kDontAdaptArgumentsSentinel);
        let flags = CreateClosureFlags::Encode(false);
        BytecodeArrayBuilder::CreateClosure(Self::builder(this), entry, index, flags as i32);
        ZoneVector_b0f7::internal_push_back_T_687cb(
            &raw mut (*this).native_function_literals_,
            &mut __Cr_make_pair_T_T_525_9be21::<*mut NativeFunctionLiteral, usize>(expr, entry),
        );
    }

    pub unsafe fn VisitConditionalChain(this: *mut Self, expr: *mut ConditionalChain) {
        rt::local!(conditional_builder, ConditionalChainControlFlowBuilder);
        ConditionalChainControlFlowBuilder::ctor(
            conditional_builder,
            Self::builder(this),
            (*this).block_coverage_builder_,
            &raw mut (*expr).base.base,
            ConditionalChain::conditional_chain_length(expr),
        );
        let _conditional_builder = rt::guard(conditional_builder);
        let mut merge_elider = BytecodeGenerator_HoleCheckElisionMergeScope::new(this);
        {
            let mut should_visit_else_expression = true;
            let _elider = rt::scoped(BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(this));
            let mut i: usize = 0;
            while i < ConditionalChain::conditional_chain_length(expr) {
                if Expression::ToBooleanIsTrue(ConditionalChain::condition_at(expr, i)) {
                    // Generate then block unconditionally as always true.
                    should_visit_else_expression = false;
                    let _branch =
                        rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(&raw mut merge_elider));
                    ConditionalChainControlFlowBuilder::ThenAt(conditional_builder, i);
                    Self::VisitForAccumulatorValue(this, ConditionalChain::then_expression_at(expr, i));
                    break;
                } else if Expression::ToBooleanIsFalse(ConditionalChain::condition_at(expr, i)) {
                    // Generate else block unconditionally by skipping the then block.
                    let _branch_2 =
                        rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(&raw mut merge_elider));
                    ConditionalChainControlFlowBuilder::ElseAt(conditional_builder, i);
                } else {
                    Self::VisitForTest(
                        this,
                        ConditionalChain::condition_at(expr, i),
                        ConditionalChainControlFlowBuilder::then_labels_at(conditional_builder, i),
                        ConditionalChainControlFlowBuilder::else_labels_at(conditional_builder, i),
                        bytecode_generator_test_fallthrough::kThen,
                    );
                    {
                        let _branch_3 =
                            rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(&raw mut merge_elider));
                        ConditionalChainControlFlowBuilder::ThenAt(conditional_builder, i);
                        Self::VisitForAccumulatorValue(this, ConditionalChain::then_expression_at(expr, i));
                    }
                    ConditionalChainControlFlowBuilder::JumpToEnd(conditional_builder);
                    {
                        let _branch_4 =
                            rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(&raw mut merge_elider));
                        ConditionalChainControlFlowBuilder::ElseAt(conditional_builder, i);
                    }
                }
                i = i.wrapping_add(1);
            }
            if should_visit_else_expression {
                Self::VisitForAccumulatorValue(this, ConditionalChain::else_expression(expr));
            }
        }
        BytecodeGenerator_HoleCheckElisionMergeScope::Merge(&raw mut merge_elider);
    }

    pub unsafe fn VisitConditional(this: *mut Self, expr: *mut Conditional) {
        rt::local!(conditional_builder, ConditionalControlFlowBuilder);
        ConditionalControlFlowBuilder::ctor(
            conditional_builder,
            Self::builder(this),
            (*this).block_coverage_builder_,
            &raw mut (*expr).base.base,
        );
        let _conditional_builder = rt::guard(conditional_builder);
        if Expression::ToBooleanIsTrue(Conditional::condition(expr)) {
            // Generate then block unconditionally as always true.
            ConditionalControlFlowBuilder::Then(conditional_builder);
            Self::VisitForAccumulatorValue(this, Conditional::then_expression(expr));
        } else if Expression::ToBooleanIsFalse(Conditional::condition(expr)) {
            // Generate else block unconditionally if it exists.
            ConditionalControlFlowBuilder::Else(conditional_builder);
            Self::VisitForAccumulatorValue(this, Conditional::else_expression(expr));
        } else {
            Self::VisitForTest(
                this,
                Conditional::condition(expr),
                ConditionalControlFlowBuilder::then_labels(conditional_builder),
                ConditionalControlFlowBuilder::else_labels(conditional_builder),
                bytecode_generator_test_fallthrough::kThen,
            );
            let mut merge_elider = BytecodeGenerator_HoleCheckElisionMergeScope::new(this);
            ConditionalControlFlowBuilder::Then(conditional_builder);
            {
                let _branch_elider =
                    rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(&raw mut merge_elider));
                Self::VisitForAccumulatorValue(this, Conditional::then_expression(expr));
            }
            ConditionalControlFlowBuilder::JumpToEnd(conditional_builder);
            ConditionalControlFlowBuilder::Else(conditional_builder);
            {
                let _branch_elider_2 =
                    rt::scoped(BytecodeGenerator_HoleCheckElisionMergeScope_Branch::new(&raw mut merge_elider));
                Self::VisitForAccumulatorValue(this, Conditional::else_expression(expr));
            }
            BytecodeGenerator_HoleCheckElisionMergeScope::Merge(&raw mut merge_elider);
        }
    }

    pub unsafe fn VisitLiteral(this: *mut Self, expr: *mut Literal) {
        if BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this)) {
            return;
        }
        match (*expr).type_() {
            Literal::kSmi => {
                BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(Self::builder(this), (*expr).AsSmiLiteral());
            }
            Literal::kHeapNumber => {
                BytecodeArrayBuilder::LoadLiteral(Self::builder(this), (*expr).AsNumber());
            }
            Literal::kUndefined => {
                BytecodeArrayBuilder::LoadUndefined(Self::builder(this));
            }
            Literal::kBoolean => {
                BytecodeArrayBuilder::LoadBoolean(Self::builder(this), Literal::ToBooleanIsTrue(expr));
                BytecodeGenerator_ExpressionResultScope::SetResultIsBoolean(Self::execution_result(this));
            }
            Literal::kNull => {
                BytecodeArrayBuilder::LoadNull(Self::builder(this));
            }
            Literal::kTheHole => {
                BytecodeArrayBuilder::LoadTheHole(Self::builder(this));
            }
            Literal::kString => {
                BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(Self::builder(this), Literal::AsRawString(expr));
                BytecodeGenerator_ExpressionResultScope::SetResultIsInternalizedString(Self::execution_result(this));
            }
            Literal::kConsString => {
                BytecodeArrayBuilder::LoadLiteral_AstConsString_ptr(Self::builder(this), Literal::AsConsString(expr));
            }
            Literal::kBigInt => {
                BytecodeArrayBuilder::LoadLiteral_AstBigInt(Self::builder(this), (*expr).AsBigInt());
            }
            _ => {}
        }
    }

    pub unsafe fn VisitRegExpLiteral(this: *mut Self, expr: *mut RegExpLiteral) {
        // Materialize a regular expression literal.
        BytecodeArrayBuilder::CreateRegExpLiteral(
            Self::builder(this),
            RegExpLiteral::raw_pattern(expr),
            Self::feedback_index(this, FeedbackVectorSpec::AddLiteralSlot(Self::feedback_spec(this))),
            RegExpLiteral::flags(expr),
        );
    }

    pub unsafe fn BuildCreateObjectLiteral(this: *mut Self, literal: Register, flags: u8, entry: usize) {
        // TODO(cbruni): Directly generate runtime call for literals we cannot
        // optimize once the CreateShallowObjectLiteral stub is in sync with the TF
        // optimizations.
        let literal_index = Self::feedback_index(this, FeedbackVectorSpec::AddLiteralSlot(Self::feedback_spec(this)));
        BytecodeArrayBuilder::StoreAccumulatorInRegister(
            BytecodeArrayBuilder::CreateObjectLiteral(Self::builder(this), entry, literal_index, flags as i32),
            literal,
        );
    }

    pub unsafe fn VisitObjectLiteral(this: *mut Self, expr: *mut ObjectLiteral) {
        ObjectLiteralBoilerplateBuilder::InitDepthAndFlags(ObjectLiteral::builder(expr));
        // Fast path for the empty object literal which doesn't need an
        // AllocationSite.
        if ObjectLiteralBoilerplateBuilder::IsEmptyObjectLiteral(ObjectLiteral::builder(expr)) {
            BytecodeArrayBuilder::CreateEmptyObjectLiteral(Self::builder(this));
            return;
        }
        let home_object = ObjectLiteral::home_object(expr);
        if !home_object.is_null() {}
        rt::local!(object_literal_context_scope, BytecodeGenerator_MultipleEntryBlockContextScope);
        BytecodeGenerator_MultipleEntryBlockContextScope::ctor(
            object_literal_context_scope,
            this,
            if !home_object.is_null() { Variable::scope(home_object) } else { std::ptr::null_mut::<Scope>() },
        );
        let _object_literal_context_scope = rt::guard(object_literal_context_scope);
        // Deep-copy the literal boilerplate.
        let flags = CreateObjectLiteralFlags::Encode(
            ObjectLiteralBoilerplateBuilder::ComputeFlags(ObjectLiteral::builder(expr)),
            ObjectLiteralBoilerplateBuilder::IsFastCloningSupported(ObjectLiteral::builder(expr)),
        );
        let literal = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        // Create literal object.
        let mut property_index: i32 = 0;
        let clone_object_spread = ObjectLiteralProperty::kind(*ZoneList::<*mut ObjectLiteralProperty>::first(
            ObjectLiteral::properties(expr),
        )) == ObjectLiteralProperty::SPREAD;
        if clone_object_spread {
            // Avoid the slow path for spreads in the following common cases:
            //   1) `let obj = { ...source }`
            //   2) `let obj = { ...source, override: 1 }`
            //   3) `let obj = { ...source, ...overrides }`
            let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
            let property =
                (**ZoneList::<*mut ObjectLiteralProperty>::first(ObjectLiteral::properties(expr))).base.value();
            let from_value = Self::VisitForRegisterValue(this, property);
            let clone_index =
                Self::feedback_index(this, FeedbackVectorSpec::AddCloneObjectSlot(Self::feedback_spec(this)));
            BytecodeArrayBuilder::CloneObject(Self::builder(this), from_value, flags as i32, clone_index);
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), literal);
            property_index = property_index.wrapping_add(1);
        } else {
            // If constant properties is an empty fixed array, use a cached empty fixed
            // array to ensure it's only added to the constant pool once.
            let entry: usize;
            if ObjectLiteralBoilerplateBuilder::properties_count(ObjectLiteral::builder(expr)) == 0 {
                entry = BytecodeArrayBuilder::EmptyObjectBoilerplateDescriptionConstantPoolEntry(Self::builder(this));
            } else {
                entry = BytecodeArrayBuilder::AllocateDeferredConstantPoolEntry(Self::builder(this));
                ZoneVector_04d5::internal_push_back_T_687cb(
                    &raw mut (*this).object_literals_,
                    &mut __Cr_make_pair_T_T_525_9be21::<*mut ObjectLiteralBoilerplateBuilder, usize>(
                        ObjectLiteral::builder(expr),
                        entry,
                    ),
                );
            }
            Self::BuildCreateObjectLiteral(this, literal, flags, entry);
        }
        // Store computed values into the literal.
        rt::local!(accessor_table, AccessorTable<ObjectLiteralProperty>);
        AccessorTable::<ObjectLiteralProperty>::ctor(accessor_table, Self::zone(this));
        let _accessor_table = rt::guard(accessor_table);
        'outer: while property_index < ZoneList::<*mut ObjectLiteralProperty>::length(ObjectLiteral::properties(expr)) {
            'next: {
                let property =
                    *ZoneList::<*mut ObjectLiteralProperty>::at(ObjectLiteral::properties(expr), property_index);
                if (*property).base.is_computed_name() {
                    break 'outer;
                }
                if !clone_object_spread && ObjectLiteralProperty::IsCompileTimeValue(property) {
                    break 'next;
                }
                let _inner_register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                let key = AstNode::AsLiteral((*property).base.key() as *mut AstNode);
                let on_1 = ObjectLiteralProperty::kind(property);
                match on_1 {
                    ObjectLiteralProperty::SPREAD => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    ObjectLiteralProperty::CONSTANT
                    | ObjectLiteralProperty::MATERIALIZED_LITERAL
                    | ObjectLiteralProperty::COMPUTED => {
                        matches!(on_1, ObjectLiteralProperty::CONSTANT | ObjectLiteralProperty::MATERIALIZED_LITERAL);
                        // It is safe to use [[Put]] here because the boilerplate already
                        // contains computed properties with an uninitialized value.
                        let mut key_reg = Register::new(Register::kInvalidIndex);
                        if !Expression::IsStringLiteral(key as *const Expression) {
                            key_reg = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                            BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                                Self::builder(this),
                                (*property).base.key(),
                            );
                            Self::VisitForRegisterValue_Register(this, (*property).base.key(), key_reg);
                        }
                        BytecodeGenerator_MultipleEntryBlockContextScope::SetEnteredIf(
                            object_literal_context_scope,
                            Expression::IsConciseMethodDefinition((*property).base.value()),
                        );
                        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                            Self::builder(this),
                            (*property).base.value(),
                        );
                        if ObjectLiteralProperty::emit_store(property) {
                            Self::VisitForAccumulatorValue(this, (*property).base.value());
                            if Expression::IsStringLiteral(key as *const Expression) {
                                let slot = FeedbackVectorSpec::AddDefineNamedOwnICSlot(Self::feedback_spec(this));
                                // DefineNamedOwnPropertyInLiteral (AccessMode::kStoreInLiteral /
                                // StoreICMode::kDefineNamedOwnInLiteral) may initialize or
                                // overwrite a PropertyConstness::kConst field on the freshly
                                // created, unescaped literal object without invalidating constness:
                                // - For boilerplate literals (!clone_object_spread), compile-time
                                //   values were skipped above and duplicate keys were deduplicated
                                //   by CalculateEmitStore, so the boilerplate slot is guaranteed to
                                //   hold uninitialized_value / UninitializedHeapNumber.
                                // - For object spread literals (clone_object_spread), the literal
                                //   was created by CloneObject (not an inlined boilerplate), and
                                //   since we are before any computed property names and only emit a
                                //   store for the last duplicate key, no prior value of this
                                //   property on the fresh literal can have been observed or cached.
                                BytecodeArrayBuilder::DefineNamedOwnPropertyInLiteral(
                                    Self::builder(this),
                                    literal,
                                    Literal::AsRawPropertyName(key),
                                    Self::feedback_index(this, slot),
                                );
                            } else {
                                let slot = FeedbackVectorSpec::AddDefineKeyedOwnICSlot(Self::feedback_spec(this));
                                BytecodeArrayBuilder::DefineKeyedOwnProperty(
                                    Self::builder(this),
                                    literal,
                                    key_reg,
                                    <Flags<i32>>::base_new_T_a7beb(define_keyed_own_property_flag::kNoFlags),
                                    Self::feedback_index(this, slot),
                                );
                            }
                        } else {
                            Self::VisitForEffect(this, (*property).base.value());
                        }
                    }
                    ObjectLiteralProperty::PROTOTYPE => 'switch: {
                        // __proto__:null is handled by CreateObjectLiteral.
                        if ObjectLiteralProperty::IsNullPrototype(property) {
                            break 'switch;
                        }
                        let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
                        BytecodeArrayBuilder::MoveRegister(Self::builder(this), literal, args.op_index(0));
                        BytecodeGenerator_MultipleEntryBlockContextScope::SetEnteredIf(
                            object_literal_context_scope,
                            false,
                        );
                        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                            Self::builder(this),
                            (*property).base.value(),
                        );
                        Self::VisitForRegisterValue_Register(this, (*property).base.value(), args.op_index(1));
                        BytecodeArrayBuilder::CallRuntime_RegisterList(
                            Self::builder(this),
                            Runtime::kInternalSetPrototype,
                            args,
                        );
                    }
                    ObjectLiteralProperty::GETTER => {
                        if ObjectLiteralProperty::emit_store(property) {
                            (*AccessorTable::<ObjectLiteralProperty>::LookupOrInsert(accessor_table, key)).getter =
                                property;
                        }
                    }
                    ObjectLiteralProperty::SETTER => {
                        if ObjectLiteralProperty::emit_store(property) {
                            (*AccessorTable::<ObjectLiteralProperty>::LookupOrInsert(accessor_table, key)).setter =
                                property;
                        }
                    }
                    _ => {}
                }
            }
            property_index = property_index.wrapping_add(1);
        }
        // Define accessors, using only a single call to the runtime for each pair
        // of corresponding getters and setters.
        BytecodeGenerator_MultipleEntryBlockContextScope::SetEnteredIf(object_literal_context_scope, true);
        let range_1 = AccessorTable::<ObjectLiteralProperty>::ordered_accessors(accessor_table);
        for accessors in rt::values(vector_108e::begin_const(range_1).__i_, vector_108e::end_const(range_1).__i_) {
            let _inner_register_scope_2 = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
            let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 5);
            BytecodeArrayBuilder::MoveRegister(Self::builder(this), literal, args.op_index(0));
            Self::VisitForRegisterValue_Register(this, accessors.first as *mut Expression, args.op_index(1));
            Self::VisitLiteralAccessor(this, (*accessors.second).getter as *mut LiteralProperty, args.op_index(2));
            Self::VisitLiteralAccessor(this, (*accessors.second).setter as *mut LiteralProperty, args.op_index(3));
            BytecodeArrayBuilder::CallRuntime_RegisterList(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(Self::builder(this), Smi::FromInt(NONE as i32)),
                    args.op_index(4),
                ),
                Runtime::kDefineAccessorPropertyUnchecked,
                args,
            );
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
        while property_index < ZoneList::<*mut ObjectLiteralProperty>::length(ObjectLiteral::properties(expr)) {
            'next: {
                let property =
                    *ZoneList::<*mut ObjectLiteralProperty>::at(ObjectLiteral::properties(expr), property_index);
                let _inner_register_scope_3 = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                let should_be_in_object_literal_scope = Expression::IsConciseMethodDefinition((*property).base.value())
                    || Expression::IsAccessorFunctionDefinition((*property).base.value());
                if ObjectLiteralProperty::IsPrototype(property) {
                    // __proto__:null is handled by CreateObjectLiteral.
                    if ObjectLiteralProperty::IsNullPrototype(property) {
                        break 'next;
                    }
                    let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
                    BytecodeArrayBuilder::MoveRegister(Self::builder(this), literal, args.op_index(0));
                    BytecodeGenerator_MultipleEntryBlockContextScope::SetEnteredIf(object_literal_context_scope, false);
                    BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                        Self::builder(this),
                        (*property).base.value(),
                    );
                    Self::VisitForRegisterValue_Register(this, (*property).base.value(), args.op_index(1));
                    BytecodeArrayBuilder::CallRuntime_RegisterList(
                        Self::builder(this),
                        Runtime::kInternalSetPrototype,
                        args,
                    );
                    break 'next;
                }
                match ObjectLiteralProperty::kind(property) {
                    ObjectLiteralProperty::CONSTANT
                    | ObjectLiteralProperty::COMPUTED
                    | ObjectLiteralProperty::MATERIALIZED_LITERAL => {
                        // Computed property keys don't belong to the object literal scope (even
                        // if they're syntactically inside it).
                        if (*property).base.is_computed_name() {
                            BytecodeGenerator_MultipleEntryBlockContextScope::SetEnteredIf(
                                object_literal_context_scope,
                                false,
                            );
                        }
                        let key = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                        Self::BuildLoadPropertyKey(this, property as *mut LiteralProperty, key);
                        BytecodeGenerator_MultipleEntryBlockContextScope::SetEnteredIf(
                            object_literal_context_scope,
                            should_be_in_object_literal_scope,
                        );
                        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                            Self::builder(this),
                            (*property).base.value(),
                        );
                        let mut data_property_flags =
                            <Flags<i32>>::base_new_T_a7beb(define_keyed_own_property_in_literal_flag::kNoFlags);
                        if LiteralProperty::NeedsSetFunctionName(property as *const LiteralProperty) {
                            // Static class fields require the name property to be set on
                            // the class, meaning we can't wait until the
                            // DefineKeyedOwnPropertyInLiteral call later to set the name.
                            if (*(*property).base.value()).base.IsClassLiteral()
                                && !ClassLiteral::static_initializer(AstNode::AsClassLiteral(
                                    (*property).base.value() as *mut AstNode
                                ))
                                .is_null()
                            {
                                Self::VisitClassLiteral_Register(
                                    this,
                                    AstNode::AsClassLiteral((*property).base.value() as *mut AstNode),
                                    key,
                                );
                            } else {
                                <Flags<i32>>::base_op_or_assign_T_4c4fb(
                                    &raw mut data_property_flags,
                                    define_keyed_own_property_in_literal_flag::kSetFunctionName,
                                );
                                Self::VisitForAccumulatorValue(this, (*property).base.value());
                            }
                        } else {
                            Self::VisitForAccumulatorValue(this, (*property).base.value());
                        }
                        let slot =
                            FeedbackVectorSpec::AddDefineKeyedOwnPropertyInLiteralICSlot(Self::feedback_spec(this));
                        BytecodeArrayBuilder::DefineKeyedOwnPropertyInLiteral(
                            Self::builder(this),
                            literal,
                            key,
                            data_property_flags,
                            Self::feedback_index(this, slot),
                        );
                    }
                    ObjectLiteralProperty::GETTER | ObjectLiteralProperty::SETTER => {
                        // Computed property keys don't belong to the object literal scope (even
                        // if they're syntactically inside it).
                        if (*property).base.is_computed_name() {
                            BytecodeGenerator_MultipleEntryBlockContextScope::SetEnteredIf(
                                object_literal_context_scope,
                                false,
                            );
                        }
                        let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 4);
                        BytecodeArrayBuilder::MoveRegister(Self::builder(this), literal, args.op_index(0));
                        Self::BuildLoadPropertyKey(this, property as *mut LiteralProperty, args.op_index(1));
                        BytecodeGenerator_MultipleEntryBlockContextScope::SetEnteredIf(
                            object_literal_context_scope,
                            true,
                        );
                        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                            Self::builder(this),
                            (*property).base.value(),
                        );
                        Self::VisitForRegisterValue_Register(this, (*property).base.value(), args.op_index(2));
                        BytecodeArrayBuilder::StoreAccumulatorInRegister(
                            BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                                Self::builder(this),
                                Smi::FromInt(NONE as i32),
                            ),
                            args.op_index(3),
                        );
                        let function_id: Runtime_FunctionId =
                            if ObjectLiteralProperty::kind(property) == ObjectLiteralProperty::GETTER {
                                Runtime::kDefineGetterPropertyUnchecked
                            } else {
                                Runtime::kDefineSetterPropertyUnchecked
                            };
                        BytecodeArrayBuilder::CallRuntime_RegisterList(Self::builder(this), function_id, args);
                    }
                    ObjectLiteralProperty::SPREAD => {
                        // TODO(olivf, chrome:1204540) This can be slower than the Babel
                        // translation. Should we compile this to a copying loop in bytecode?
                        let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
                        BytecodeArrayBuilder::MoveRegister(Self::builder(this), literal, args.op_index(0));
                        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                            Self::builder(this),
                            (*property).base.value(),
                        );
                        BytecodeGenerator_MultipleEntryBlockContextScope::SetEnteredIf(
                            object_literal_context_scope,
                            false,
                        );
                        Self::VisitForRegisterValue_Register(this, (*property).base.value(), args.op_index(1));
                        BytecodeArrayBuilder::CallRuntime_RegisterList(
                            Self::builder(this),
                            Runtime::kInlineCopyDataProperties,
                            args,
                        );
                    }
                    ObjectLiteralProperty::PROTOTYPE => {
                        // Handled specially above.
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    _ => {}
                }
            }
            property_index = property_index.wrapping_add(1);
        }
        if !home_object.is_null() {
            BytecodeGenerator_MultipleEntryBlockContextScope::SetEnteredIf(object_literal_context_scope, true);
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), literal);
            Self::BuildVariableAssignment(
                this,
                home_object,
                Token::kInit,
                hole_check_mode::kElided,
                lookup_hoisting_mode::kNormal,
            );
        }
        // Make sure to exit the scope before materialising the value into the
        // accumulator, to prevent the context scope from clobbering it.
        BytecodeGenerator_MultipleEntryBlockContextScope::SetEnteredIf(object_literal_context_scope, false);
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), literal);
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
    pub unsafe fn BuildFillArrayWithIterator(
        this: *mut Self,
        iterator: BytecodeGenerator_IteratorRecord,
        array: Register,
        index: Register,
        value: Register,
        next_value_slot: FeedbackSlot,
        next_done_slot: FeedbackSlot,
        element_slot: FeedbackSlot,
    ) {
        rt::local!(loop_builder, LoopBuilder);
        LoopBuilder::ctor(
            loop_builder,
            Self::builder(this),
            std::ptr::null_mut::<BlockCoverageBuilder>(),
            std::ptr::null_mut::<AstNode>(),
            Self::feedback_spec(this),
        );
        let _loop_builder = rt::guard(loop_builder);
        rt::local!(loop_scope, BytecodeGenerator_LoopScope);
        BytecodeGenerator_LoopScope::ctor(loop_scope, this, loop_builder);
        let _loop_scope = rt::guard(loop_scope);
        // Call the iterator's .next() method. Break from the loop if the `done`
        // property is truthy, otherwise load the value from the iterator result and
        // append the argument.
        Self::BuildIteratorNext(this, &raw const iterator, value);
        BytecodeArrayBuilder::LoadNamedProperty(
            Self::builder(this),
            value,
            AstStringConstants::done_string(Self::ast_string_constants(this)),
            Self::feedback_index(this, FeedbackVectorSpec::AddLoadICSlot(Self::feedback_spec(this))),
        );
        BreakableControlFlowBuilder::BreakIfTrue(
            loop_builder as *mut BreakableControlFlowBuilder,
            bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
        );
        LoopBuilder::LoopBody(loop_builder);
        // value = value.value
        // array[index] = value
        // index++
        BytecodeArrayBuilder::StoreAccumulatorInRegister(
            BytecodeArrayBuilder::UnaryOperation(
                BytecodeArrayBuilder::LoadAccumulatorWithRegister(
                    BytecodeArrayBuilder::StoreInArrayLiteral(
                        BytecodeArrayBuilder::LoadNamedProperty(
                            Self::builder(this),
                            value,
                            AstStringConstants::value_string(Self::ast_string_constants(this)),
                            Self::feedback_index(this, next_value_slot),
                        ),
                        array,
                        index,
                        Self::feedback_index(this, element_slot),
                    ),
                    index,
                ),
                Token::kInc,
                kFeedbackIsEmbedded,
            ),
            index,
        );
        LoopBuilder::BindContinueTarget(loop_builder);
    }

    /// Create Array literals. |expr| can be nullptr, but if provided,
    /// a boilerplate will be used to create an initial array for elements
    /// before the first spread.
    pub unsafe fn BuildCreateArrayLiteral(
        this: *mut Self,
        elements: *const ZoneList<*mut Expression>,
        expr: *mut ArrayLiteral,
    ) {
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        // Make this the first register allocated so that it has a chance of aliasing
        // the next register allocated after returning from this function.
        let array = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let index = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let mut element_slot =
            SharedFeedbackSlot::new(Self::feedback_spec(this), feedback_slot_kind::kStoreInArrayLiteral);
        let mut current = ZoneList::<*mut Expression>::begin_const(elements);
        let end = ZoneList::<*mut Expression>::end_const(elements);
        let is_empty = ZoneList::<*mut Expression>::is_empty(elements);
        if !is_empty && (**current).base.IsSpread() {
            // If we have a leading spread, use CreateArrayFromIterable to create
            // an array from it and then add the remaining components to that array.
            Self::VisitForAccumulatorValue(this, *current);
            BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                Self::builder(this),
                Spread::expression(AstNode::AsSpread(*current as *mut AstNode)),
            );
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::CreateArrayFromIterable(Self::builder(this)),
                array,
            );
            current = current.add(1);
            if current != end {
                // If there are remaining elements, prepare the index register that is
                // used for adding those elements. The next index is the length of the
                // newly created array.
                let length = AstStringConstants::length_string(Self::ast_string_constants(this));
                let length_load_slot =
                    Self::feedback_index(this, FeedbackVectorSpec::AddLoadICSlot(Self::feedback_spec(this)));
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::LoadNamedProperty(Self::builder(this), array, length, length_load_slot),
                    index,
                );
            }
        } else {
            // There are some elements before the first (if any) spread, and we can
            // use a boilerplate when creating the initial array from those elements.

            // First, allocate a constant pool entry for the boilerplate that will
            // be created during finalization, and will contain all the constant
            // elements before the first spread. This also handle the empty array case
            // and one-shot optimization.

            let array_literal_builder: *mut ArrayLiteralBoilerplateBuilder;
            if !expr.is_null() {
                array_literal_builder = ArrayLiteral::builder(expr);
            } else {
                // get first_spread_index
                let mut first_spread_index: i32 = -1;
                let mut iter = ZoneList::<*mut Expression>::begin_const(elements);
                while iter != ZoneList::<*mut Expression>::end_const(elements) {
                    if (**iter).base.IsSpread() {
                        first_spread_index =
                            rt::ptr_diff(iter, ZoneList::<*mut Expression>::begin_const(elements)) as i32;
                        break;
                    }
                    iter = iter.add(1);
                }
                array_literal_builder = Zone::internal_New_T_102_41a51::<ArrayLiteralBoilerplateBuilder>(
                    Self::zone(this),
                    ArrayLiteralBoilerplateBuilder::new(elements, first_spread_index),
                );
                ArrayLiteralBoilerplateBuilder::InitDepthAndFlags(array_literal_builder);
            }
            let flags = CreateArrayLiteralFlags::Encode(
                ArrayLiteralBoilerplateBuilder::IsFastCloningSupported(array_literal_builder),
                ArrayLiteralBoilerplateBuilder::ComputeFlags(array_literal_builder),
            );
            if is_empty {
                // Empty array literal fast-path.
                let literal_index =
                    Self::feedback_index(this, FeedbackVectorSpec::AddLiteralSlot(Self::feedback_spec(this)));
                BytecodeArrayBuilder::CreateEmptyArrayLiteral(Self::builder(this), literal_index);
            } else {
                // Create array literal from boilerplate.
                let entry = BytecodeArrayBuilder::AllocateDeferredConstantPoolEntry(Self::builder(this));
                ZoneVector_011a::internal_push_back_T_687cb(
                    &raw mut (*this).array_literals_,
                    &mut __Cr_make_pair_T_T_525_9be21::<*mut ArrayLiteralBoilerplateBuilder, usize>(
                        array_literal_builder,
                        entry,
                    ),
                );
                let literal_index =
                    Self::feedback_index(this, FeedbackVectorSpec::AddLiteralSlot(Self::feedback_spec(this)));
                BytecodeArrayBuilder::CreateArrayLiteral(Self::builder(this), entry, literal_index, flags as i32);
            }
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), array);
            let first_spread_or_end: *const *mut Expression =
                if ArrayLiteralBoilerplateBuilder::first_spread_index(array_literal_builder) >= 0 {
                    current.offset(ArrayLiteralBoilerplateBuilder::first_spread_index(array_literal_builder) as isize)
                } else {
                    end
                };
            // Insert the missing non-constant elements, up until the first spread
            // index, into the initial array (the remaining elements will be inserted
            // below).
            let mut array_index: i32 = 0;
            while current != first_spread_or_end {
                'next: {
                    let subexpr = *current;
                    // Skip the constants.
                    if Expression::IsCompileTimeValue(subexpr) {
                        break 'next;
                    }
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(Self::builder(this), Smi::FromInt(array_index)),
                        index,
                    );
                    Self::VisitForAccumulatorValue(this, subexpr);
                    BytecodeArrayBuilder::StoreInArrayLiteral(
                        Self::builder(this),
                        array,
                        index,
                        Self::feedback_index(this, SharedFeedbackSlot::Get(&raw mut element_slot)),
                    );
                }
                current = current.add(1);
                array_index = array_index.wrapping_add(1);
            }
            if current != end {
                // If there are remaining elements, prepare the index register
                // to store the next element, which comes from the first spread.
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(Self::builder(this), Smi::FromInt(array_index)),
                    index,
                );
            }
        }
        // Now build insertions for the remaining elements from current to end.
        let mut length_slot = SharedFeedbackSlot::new(
            Self::feedback_spec(this),
            FeedbackVectorSpec::GetStoreICSlot(Self::feedback_spec(this), language_mode::kStrict),
        );
        while current != end {
            let subexpr = *current;
            if (*subexpr).base.IsSpread() {
                let _scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                    Self::builder(this),
                    Spread::expression(AstNode::AsSpread(subexpr as *mut AstNode)),
                );
                Self::VisitForAccumulatorValue(this, Spread::expression(AstNode::AsSpread(subexpr as *mut AstNode)));
                BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                    Self::builder(this),
                    Spread::expression(AstNode::AsSpread(subexpr as *mut AstNode)),
                );
                let iterator = Self::BuildGetIteratorRecord(this, iterator_type::kNormal);
                let value = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                let next_value_load_slot = FeedbackVectorSpec::AddLoadICSlot(Self::feedback_spec(this));
                let next_done_load_slot = FeedbackVectorSpec::AddLoadICSlot(Self::feedback_spec(this));
                let real_element_slot = SharedFeedbackSlot::Get(&raw mut element_slot);
                Self::BuildFillArrayWithIterator(
                    this,
                    iterator,
                    array,
                    index,
                    value,
                    next_value_load_slot,
                    next_done_load_slot,
                    real_element_slot,
                );
            } else if !Expression::IsTheHoleLiteral(subexpr) {
                // literal[index++] = subexpr
                Self::VisitForAccumulatorValue(this, subexpr);
                BytecodeArrayBuilder::LoadAccumulatorWithRegister(
                    BytecodeArrayBuilder::StoreInArrayLiteral(
                        Self::builder(this),
                        array,
                        index,
                        Self::feedback_index(this, SharedFeedbackSlot::Get(&raw mut element_slot)),
                    ),
                    index,
                );
                // Only increase the index if we are not the last element.
                if current.add(1) != end {
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::UnaryOperation(Self::builder(this), Token::kInc, kFeedbackIsEmbedded),
                        index,
                    );
                }
            } else {
                // literal.length = ++index
                // length_slot is only used when there are holes.
                let length = AstStringConstants::length_string(Self::ast_string_constants(this));
                BytecodeArrayBuilder::SetNamedProperty_AstRawString_ptr(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::UnaryOperation(
                            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), index),
                            Token::kInc,
                            kFeedbackIsEmbedded,
                        ),
                        index,
                    ),
                    array,
                    length,
                    Self::feedback_index(this, SharedFeedbackSlot::Get(&raw mut length_slot)),
                    language_mode::kStrict,
                );
            }
            current = current.add(1);
        }
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), array);
    }

    pub unsafe fn VisitArrayLiteral(this: *mut Self, expr: *mut ArrayLiteral) {
        ArrayLiteralBoilerplateBuilder::InitDepthAndFlags(ArrayLiteral::builder(expr));
        Self::BuildCreateArrayLiteral(this, ArrayLiteral::values(expr), expr);
    }

    pub unsafe fn VisitVariableProxy(this: *mut Self, proxy: *mut VariableProxy) {
        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), proxy as *mut Expression);
        Self::BuildVariableLoad(
            this,
            VariableProxy::var(proxy),
            VariableProxy::hole_check_mode(proxy),
            typeof_mode::kNotInside,
        );
    }

    pub unsafe fn IsVariableInRegister(this: *mut Self, var: *mut Variable, reg: Register) -> bool {
        let optimizer = BytecodeArrayBuilder::GetRegisterOptimizer(Self::builder(this));
        if !optimizer.is_null() {
            return BytecodeRegisterOptimizer::IsVariableInRegister(optimizer, var, reg);
        }
        false
    }

    pub unsafe fn SetVariableInRegister(this: *mut Self, var: *mut Variable, reg: Register) {
        let optimizer = BytecodeArrayBuilder::GetRegisterOptimizer(Self::builder(this));
        if !optimizer.is_null() {
            BytecodeRegisterOptimizer::SetVariableInRegister(optimizer, var, reg);
        }
    }

    pub unsafe fn GetPotentialVariableInAccumulator(this: *mut Self) -> *mut Variable {
        let optimizer = BytecodeArrayBuilder::GetRegisterOptimizer(Self::builder(this));
        if !optimizer.is_null() {
            return BytecodeRegisterOptimizer::GetPotentialVariableInAccumulator(optimizer);
        }
        std::ptr::null_mut::<Variable>()
    }

    pub unsafe fn BuildVariableLoad(
        this: *mut Self,
        variable: *mut Variable,
        hole_check_mode: HoleCheckMode,
        typeof_mode: TypeofMode,
    ) {
        match Variable::location(variable) {
            LOCAL => {
                let source = BytecodeArrayBuilder::Local(Self::builder(this), Variable::index(variable));
                // We need to load the variable into the accumulator, even when in a
                // VisitForRegisterScope, in order to avoid register aliasing if
                // subsequent expressions assign to the same variable.
                BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), source);
                if Self::VariableNeedsHoleCheckInCurrentBlock(this, variable, hole_check_mode) {
                    Self::BuildThrowIfTdzHole(this, variable);
                }
            }
            PARAMETER => {
                let source: Register = if Variable::IsReceiver(variable) {
                    BytecodeArrayBuilder::Receiver(Self::builder(this))
                } else {
                    BytecodeArrayBuilder::Parameter(Self::builder(this), Variable::index(variable))
                };
                // We need to load the variable into the accumulator, even when in a
                // VisitForRegisterScope, in order to avoid register aliasing if
                // subsequent expressions assign to the same variable.
                BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), source);
                if Self::VariableNeedsHoleCheckInCurrentBlock(this, variable, hole_check_mode) {
                    Self::BuildThrowIfTdzHole(this, variable);
                }
            }
            UNALLOCATED => {
                // The global identifier "undefined" is immutable. Everything
                // else could be reassigned. For performance, we do a pointer comparison
                // rather than checking if the raw_name is really "undefined".
                if Variable::raw_name(variable)
                    == AstStringConstants::undefined_string(Self::ast_string_constants(this))
                {
                    BytecodeArrayBuilder::LoadUndefined(Self::builder(this));
                } else {
                    let slot = Self::GetCachedLoadGlobalICSlot(this, typeof_mode, variable);
                    BytecodeArrayBuilder::LoadGlobal(
                        Self::builder(this),
                        Variable::raw_name(variable),
                        Self::feedback_index(this, slot),
                        typeof_mode,
                    );
                }
            }
            CONTEXT => {
                let mut depth = BytecodeGenerator_ContextScope::ContextChainDepth(
                    Self::execution_context(this),
                    Variable::scope(variable),
                );
                let context = BytecodeGenerator_ContextScope::Previous(Self::execution_context(this), depth);
                let context_reg: Register;
                if !context.is_null() {
                    context_reg = BytecodeGenerator_ContextScope::reg(context);
                    depth = 0;
                } else {
                    context_reg = BytecodeGenerator_ContextScope::reg(Self::execution_context(this));
                }
                let is_immutable = Variable::maybe_assigned(variable) == kNotAssigned;
                let acc = Register::virtual_accumulator();
                if is_immutable && Self::IsVariableInRegister(this, variable, acc) {
                    return;
                }
                BytecodeArrayBuilder::LoadContextSlot(Self::builder(this), context_reg, variable, depth);
                if Self::VariableNeedsHoleCheckInCurrentBlock(this, variable, hole_check_mode) {
                    Self::BuildThrowIfTdzHole(this, variable);
                }
                if is_immutable {
                    Self::SetVariableInRegister(this, variable, acc);
                }
            }
            LOOKUP => {
                match Variable::mode(variable) {
                    variable_mode::kDynamicLocal => {
                        let local_variable = Variable::local_if_not_shadowed(variable);
                        let mut depth = BytecodeGenerator_ContextScope::ContextChainDepth(
                            Self::execution_context(this),
                            Variable::scope(local_variable),
                        );
                        let context_mode: ContextMode = if Scope::has_context_cells(Variable::scope(local_variable)) {
                            context_mode::kHasContextCells
                        } else {
                            context_mode::kNoContextCells
                        };
                        BytecodeArrayBuilder::LoadLookupContextSlot(
                            Self::builder(this),
                            Variable::raw_name(variable),
                            typeof_mode,
                            context_mode,
                            Variable::index(local_variable),
                            depth,
                        );
                        if Self::VariableNeedsHoleCheckInCurrentBlock(this, local_variable, hole_check_mode) {
                            Self::BuildThrowIfTdzHole(this, local_variable);
                        }
                    }
                    variable_mode::kDynamicGlobal => {
                        let mut depth = Scope::ContextChainLengthUntilOutermostSloppyEval(Self::current_scope(this));
                        // TODO(1008414): Add back caching here when bug is fixed properly.
                        let slot = FeedbackVectorSpec::AddLoadGlobalICSlot(Self::feedback_spec(this), typeof_mode);
                        BytecodeArrayBuilder::LoadLookupGlobalSlot(
                            Self::builder(this),
                            Variable::raw_name(variable),
                            typeof_mode,
                            Self::feedback_index(this, slot),
                            depth,
                        );
                    }
                    _ => {
                        // Normally, private names should not be looked up dynamically,
                        // but we make an exception in debug-evaluate, in that case the
                        // lookup will be done in %HasPrivateMember(), %SetPrivateMember(),
                        // and %GetPrivateMember() calls, not here.
                        BytecodeArrayBuilder::LoadLookupSlot(
                            Self::builder(this),
                            Variable::raw_name(variable),
                            typeof_mode,
                        );
                    }
                }
            }
            MODULE => {
                let mut depth = BytecodeGenerator_ContextScope::ContextChainDepth(
                    Self::execution_context(this),
                    Variable::scope(variable),
                );
                BytecodeArrayBuilder::LoadModuleVariable(Self::builder(this), Variable::index(variable), depth);
                if Self::VariableNeedsHoleCheckInCurrentBlock(this, variable, hole_check_mode) {
                    Self::BuildThrowIfTdzHole(this, variable);
                }
            }
            REPL_GLOBAL => {
                let slot = Self::GetCachedLoadGlobalICSlot(this, typeof_mode, variable);
                BytecodeArrayBuilder::LoadGlobal(
                    Self::builder(this),
                    Variable::raw_name(variable),
                    Self::feedback_index(this, slot),
                    typeof_mode,
                );
            }
            _ => {}
        }
    }

    pub unsafe fn BuildVariableLoadForAccumulatorValue(
        this: *mut Self,
        variable: *mut Variable,
        hole_check_mode: HoleCheckMode,
        typeof_mode: TypeofMode,
    ) {
        rt::local!(accumulator_result, BytecodeGenerator_ValueResultScope);
        BytecodeGenerator_ValueResultScope::ctor(accumulator_result, this);
        let _accumulator_result = rt::guard(accumulator_result);
        Self::BuildVariableLoad(this, variable, hole_check_mode, typeof_mode);
    }

    pub unsafe fn BuildReturn(this: *mut Self, source_position: i32) {
        if (*v8_flags.p()).trace.to_bool() {
            let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
            let result = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            // Runtime returns {result} value, preserving accumulator.
            BytecodeArrayBuilder::CallRuntime_Register(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), result),
                Runtime::kTraceExit,
                result,
            );
        }
        BytecodeArrayBuilder::SetStatementPosition(Self::builder(this), source_position, true);
        BytecodeArrayBuilder::Return(Self::builder(this));
    }

    pub unsafe fn BuildAsyncReturn(this: *mut Self, source_position: i32) {
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        if IsAsyncGeneratorFunction(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(this)))) {
            let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 3);
            // generator
            // value
            // done
            BytecodeArrayBuilder::CallRuntime_RegisterList(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::LoadTrue(BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::MoveRegister(
                            Self::builder(this),
                            Self::generator_object(this),
                            args.op_index(0),
                        ),
                        args.op_index(1),
                    )),
                    args.op_index(2),
                ),
                Runtime::kInlineAsyncGeneratorResolve,
                args,
            );
        } else {
            let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
            // generator
            // value
            BytecodeArrayBuilder::CallRuntime_RegisterList(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::MoveRegister(
                        Self::builder(this),
                        Self::generator_object(this),
                        args.op_index(0),
                    ),
                    args.op_index(1),
                ),
                Runtime::kInlineAsyncFunctionResolve,
                args,
            );
        }
        Self::BuildReturn(this, source_position);
    }

    pub unsafe fn BuildReThrow(this: *mut Self) { BytecodeArrayBuilder::ReThrow(Self::builder(this)); }

    pub unsafe fn RememberHoleCheckInCurrentBlock(this: *mut Self, variable: *mut Variable) {
        if !(*v8_flags.p()).ignition_elide_redundant_tdz_checks.to_bool() {
            return;
        }
        // The first N-1 variables that need hole checks may be cached in a bitmap to
        // elide subsequent hole checks in the same basic block, where N is
        // Variable::kHoleCheckBitmapBits.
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
        Variable::RememberHoleCheckInBitmap(
            variable,
            &raw mut (*this).hole_check_bitmap_,
            &raw mut (*this).vars_in_hole_check_bitmap_,
        );
    }

    pub unsafe fn BuildThrowIfTdzHole(this: *mut Self, variable: *mut Variable) {
        if Variable::is_this(variable) {
            BytecodeArrayBuilder::ThrowSuperNotCalledIfTdzHole(Self::builder(this));
        } else {
            BytecodeArrayBuilder::ThrowReferenceErrorIfTdzHole(Self::builder(this), Variable::raw_name(variable));
        }
        Self::RememberHoleCheckInCurrentBlock(this, variable);
    }

    pub unsafe fn VariableNeedsHoleCheckInCurrentBlock(
        this: *mut Self,
        variable: *mut Variable,
        hole_check_mode: HoleCheckMode,
    ) -> bool {
        hole_check_mode == hole_check_mode::kRequired
            && !Variable::HasRememberedHoleCheck(variable, (*this).hole_check_bitmap_)
    }

    pub unsafe fn VariableNeedsHoleCheckInCurrentBlockForAssignment(
        this: *mut Self,
        variable: *mut Variable,
        op: Token_Value,
        hole_check_mode: HoleCheckMode,
    ) -> bool {
        Self::VariableNeedsHoleCheckInCurrentBlock(this, variable, hole_check_mode)
            || (Variable::is_this(variable) && Variable::mode(variable) == variable_mode::kConst && op == Token::kInit)
    }

    pub unsafe fn BuildHoleCheckForVariableAssignment(this: *mut Self, variable: *mut Variable, op: Token_Value) {
        if Variable::is_this(variable) {
            // Perform an initialization check for 'this'. 'this' variable is the
            // only variable able to trigger bind operations outside the TDZ
            // via 'super' calls.
            //
            // Do not remember the hole check because this bytecode throws if 'this' is
            // *not* the hole, i.e. the opposite of the TDZ hole check.
            BytecodeArrayBuilder::ThrowSuperAlreadyCalledIfNotTdzHole(Self::builder(this));
        } else {
            // Perform an initialization check for let/const declared variables.
            // E.g. let x = (x = 20); is not allowed.
            Self::BuildThrowIfTdzHole(this, variable);
        }
    }

    pub unsafe fn AddDisposableValue(this: *mut Self, mode: VariableMode) {
        if mode == variable_mode::kUsing {
            let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
            BytecodeArrayBuilder::CallRuntime_RegisterList(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::MoveRegister(
                        Self::builder(this),
                        Self::current_disposables_stack(this),
                        args.op_index(0),
                    ),
                    args.op_index(1),
                ),
                Runtime::kAddDisposableValue,
                args,
            );
        } else if mode == variable_mode::kAwaitUsing {
            let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
            BytecodeArrayBuilder::CallRuntime_RegisterList(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::MoveRegister(
                        Self::builder(this),
                        Self::current_disposables_stack(this),
                        args.op_index(0),
                    ),
                    args.op_index(1),
                ),
                Runtime::kAddAsyncDisposableValue,
                args,
            );
        }
    }

    pub unsafe fn BuildVariableAssignment(
        this: *mut Self,
        variable: *mut Variable,
        op: Token_Value,
        hole_check_mode: HoleCheckMode,
        lookup_hoisting_mode: LookupHoistingMode,
    ) {
        let mode = Variable::mode(variable);
        let _assignment_register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        match Variable::location(variable) {
            PARAMETER | LOCAL => {
                let destination: Register = if PARAMETER == Variable::location(variable) {
                    if Variable::IsReceiver(variable) {
                        BytecodeArrayBuilder::Receiver(Self::builder(this))
                    } else {
                        BytecodeArrayBuilder::Parameter(Self::builder(this), Variable::index(variable))
                    }
                } else {
                    BytecodeArrayBuilder::Local(Self::builder(this), Variable::index(variable))
                };
                if Self::VariableNeedsHoleCheckInCurrentBlockForAssignment(this, variable, op, hole_check_mode) {
                    // Load destination to check for hole.
                    let value_temp = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                    BytecodeArrayBuilder::LoadAccumulatorWithRegister(
                        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), value_temp),
                        destination,
                    );
                    Self::BuildHoleCheckForVariableAssignment(this, variable, op);
                    BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), value_temp);
                }
                if (mode != variable_mode::kConst
                    && mode != variable_mode::kUsing
                    && mode != variable_mode::kAwaitUsing)
                    || op == Token::kInit
                {
                    if op == Token::kInit {
                        if Variable::HasHoleCheckUseInSameClosureScope(variable) {
                            // After initializing a variable it won't be the hole anymore, so
                            // elide subsequent checks.
                            Self::RememberHoleCheckInCurrentBlock(this, variable);
                        }
                        Self::AddDisposableValue(this, mode);
                    }
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), destination);
                } else if Variable::throw_on_const_assignment(variable, Self::language_mode(this))
                    && mode == variable_mode::kConst
                {
                    BytecodeArrayBuilder::CallRuntime(Self::builder(this), Runtime::kThrowConstAssignError);
                } else if Variable::throw_on_const_assignment(variable, Self::language_mode(this))
                    && mode == variable_mode::kUsing
                {
                    BytecodeArrayBuilder::CallRuntime(Self::builder(this), Runtime::kThrowUsingAssignError);
                } else if Variable::throw_on_const_assignment(variable, Self::language_mode(this))
                    && mode == variable_mode::kAwaitUsing
                {
                    BytecodeArrayBuilder::CallRuntime(Self::builder(this), Runtime::kThrowAwaitUsingAssignError);
                }
            }
            UNALLOCATED => {
                Self::BuildStoreGlobal(this, variable);
            }
            CONTEXT => {
                let mut depth = BytecodeGenerator_ContextScope::ContextChainDepth(
                    Self::execution_context(this),
                    Variable::scope(variable),
                );
                let context = BytecodeGenerator_ContextScope::Previous(Self::execution_context(this), depth);
                let context_reg: Register;
                if !context.is_null() {
                    context_reg = BytecodeGenerator_ContextScope::reg(context);
                    depth = 0;
                } else {
                    context_reg = BytecodeGenerator_ContextScope::reg(Self::execution_context(this));
                }
                if Self::VariableNeedsHoleCheckInCurrentBlockForAssignment(this, variable, op, hole_check_mode) {
                    // Load destination to check for hole.
                    let value_temp = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                    BytecodeArrayBuilder::LoadContextSlot(
                        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), value_temp),
                        context_reg,
                        variable,
                        depth,
                    );
                    Self::BuildHoleCheckForVariableAssignment(this, variable, op);
                    BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), value_temp);
                }
                if (mode != variable_mode::kConst
                    && mode != variable_mode::kUsing
                    && mode != variable_mode::kAwaitUsing)
                    || op == Token::kInit
                {
                    if op == Token::kInit {
                        if Variable::HasHoleCheckUseInSameClosureScope(variable) {
                            // After initializing a variable it won't be the hole anymore, so
                            // elide subsequent checks.
                            Self::RememberHoleCheckInCurrentBlock(this, variable);
                        }
                        Self::AddDisposableValue(this, mode);
                    }
                    BytecodeArrayBuilder::StoreContextSlot(Self::builder(this), context_reg, variable, depth);
                } else if Variable::throw_on_const_assignment(variable, Self::language_mode(this)) {
                    if mode == variable_mode::kUsing {
                        BytecodeArrayBuilder::CallRuntime(Self::builder(this), Runtime::kThrowUsingAssignError);
                    } else if mode == variable_mode::kAwaitUsing {
                        BytecodeArrayBuilder::CallRuntime(Self::builder(this), Runtime::kThrowAwaitUsingAssignError);
                    } else {
                        BytecodeArrayBuilder::CallRuntime(Self::builder(this), Runtime::kThrowConstAssignError);
                    }
                }
            }
            LOOKUP => {
                BytecodeArrayBuilder::StoreLookupSlot(
                    Self::builder(this),
                    Variable::raw_name(variable),
                    Self::language_mode(this),
                    lookup_hoisting_mode,
                );
            }
            MODULE => 'switch: {
                if IsImmutableLexicalVariableMode(mode) && op != Token::kInit {
                    if mode == variable_mode::kUsing {
                        BytecodeArrayBuilder::CallRuntime(Self::builder(this), Runtime::kThrowUsingAssignError);
                    } else if mode == variable_mode::kAwaitUsing {
                        BytecodeArrayBuilder::CallRuntime(Self::builder(this), Runtime::kThrowAwaitUsingAssignError);
                    } else {
                        BytecodeArrayBuilder::CallRuntime(Self::builder(this), Runtime::kThrowConstAssignError);
                    }
                    break 'switch;
                }
                // If we don't throw above, we know that we're dealing with an
                // export because imports are const and we do not generate initializing
                // assignments for them.
                let mut depth = BytecodeGenerator_ContextScope::ContextChainDepth(
                    Self::execution_context(this),
                    Variable::scope(variable),
                );
                if Self::VariableNeedsHoleCheckInCurrentBlockForAssignment(this, variable, op, hole_check_mode) {
                    let value_temp = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                    BytecodeArrayBuilder::LoadModuleVariable(
                        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), value_temp),
                        Variable::index(variable),
                        depth,
                    );
                    Self::BuildHoleCheckForVariableAssignment(this, variable, op);
                    BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), value_temp);
                }
                if op == Token::kInit {
                    if Variable::HasHoleCheckUseInSameClosureScope(variable) {
                        // After initializing a variable it won't be the hole anymore, so
                        // elide subsequent checks.
                        Self::RememberHoleCheckInCurrentBlock(this, variable);
                    }
                    Self::AddDisposableValue(this, mode);
                }
                BytecodeArrayBuilder::StoreModuleVariable(Self::builder(this), Variable::index(variable), depth);
            }
            REPL_GLOBAL => {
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
                if op == Token::kInit {
                    let store_args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                                Self::builder(this),
                                store_args.op_index(1),
                            ),
                            Variable::raw_name(variable),
                        ),
                        store_args.op_index(0),
                    );
                    BytecodeArrayBuilder::CallRuntime_RegisterList(
                        Self::builder(this),
                        Runtime::kStoreGlobalNoHoleCheckForReplLetOrConst,
                        store_args,
                    );
                } else if mode == variable_mode::kConst {
                    BytecodeArrayBuilder::CallRuntime(Self::builder(this), Runtime::kThrowConstAssignError);
                } else if mode == variable_mode::kUsing {
                    BytecodeArrayBuilder::CallRuntime(Self::builder(this), Runtime::kThrowUsingAssignError);
                } else if mode == variable_mode::kAwaitUsing {
                    BytecodeArrayBuilder::CallRuntime(Self::builder(this), Runtime::kThrowAwaitUsingAssignError);
                } else {
                    Self::BuildStoreGlobal(this, variable);
                }
            }
            _ => {}
        }
    }

    pub unsafe fn BuildLoadNamedProperty(
        this: *mut Self,
        object_expr: *const Expression,
        object: Register,
        name: *const AstRawString,
    ) {
        let slot = Self::GetCachedLoadICSlot(this, object_expr, name);
        BytecodeArrayBuilder::LoadNamedProperty(Self::builder(this), object, name, Self::feedback_index(this, slot));
    }

    pub unsafe fn BuildSetNamedProperty(
        this: *mut Self,
        object_expr: *const Expression,
        object: Register,
        name: *const AstRawString,
    ) {
        let mut value = Register::new(Register::kInvalidIndex);
        if !BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this)) {
            value = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), value);
        }
        let slot = Self::GetCachedStoreICSlot(this, object_expr, name);
        BytecodeArrayBuilder::SetNamedProperty_AstRawString_ptr(
            Self::builder(this),
            object,
            name,
            Self::feedback_index(this, slot),
            Self::language_mode(this),
        );
        if !BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this)) {
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), value);
        }
    }

    pub unsafe fn BuildStoreGlobal(this: *mut Self, variable: *mut Variable) {
        let mut value = Register::new(Register::kInvalidIndex);
        if !BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this)) {
            value = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), value);
        }
        let slot = Self::GetCachedStoreGlobalICSlot(this, Self::language_mode(this), variable);
        BytecodeArrayBuilder::StoreGlobal(
            Self::builder(this),
            Variable::raw_name(variable),
            Self::feedback_index(this, slot),
        );
        if !BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this)) {
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), value);
        }
    }

    pub unsafe fn BuildLoadKeyedProperty(this: *mut Self, object: Register, slot: FeedbackSlot) {
        if (*v8_flags.p()).enable_enumerated_keyed_access_bytecode.to_bool()
            && !Self::current_for_in_scope(this).is_null()
        {
            let key = Self::GetPotentialVariableInAccumulator(this);
            if !key.is_null() {
                let scope = BytecodeGenerator_ForInScope::GetForInScope(Self::current_for_in_scope(this), key);
                if !scope.is_null() {
                    let enum_index = BytecodeGenerator_ForInScope::enum_index(scope);
                    let cache_type = BytecodeGenerator_ForInScope::cache_type(scope);
                    BytecodeArrayBuilder::LoadEnumeratedKeyedProperty(
                        Self::builder(this),
                        object,
                        enum_index,
                        cache_type,
                        Self::feedback_index(this, slot),
                    );
                    return;
                }
            }
        }
        BytecodeArrayBuilder::LoadKeyedProperty(Self::builder(this), object, Self::feedback_index(this, slot));
    }
}

impl BytecodeGenerator_AssignmentLhsData {
    pub unsafe fn NonProperty(expr: *mut Expression) -> Self {
        Self::new(
            NON_PROPERTY,
            expr,
            RegisterList::new(),
            Register::new(Register::kInvalidIndex),
            Register::new(Register::kInvalidIndex),
            std::ptr::null_mut::<Expression>(),
            std::ptr::null::<AstRawString>(),
            false,
            0,
            0,
        )
    }

    pub unsafe fn NamedProperty(object_expr: *mut Expression, object: Register, name: *const AstRawString) -> Self {
        Self::new(
            NAMED_PROPERTY,
            std::ptr::null_mut::<Expression>(),
            RegisterList::new(),
            object,
            Register::new(Register::kInvalidIndex),
            object_expr,
            name,
            false,
            0,
            0,
        )
    }

    pub unsafe fn KeyedProperty(object: Register, key: Register) -> Self {
        Self::new(
            KEYED_PROPERTY,
            std::ptr::null_mut::<Expression>(),
            RegisterList::new(),
            object,
            key,
            std::ptr::null_mut::<Expression>(),
            std::ptr::null::<AstRawString>(),
            false,
            0,
            0,
        )
    }

    pub unsafe fn NamedSuperProperty(super_property_args: RegisterList) -> Self {
        Self::new(
            NAMED_SUPER_PROPERTY,
            std::ptr::null_mut::<Expression>(),
            super_property_args,
            Register::new(Register::kInvalidIndex),
            Register::new(Register::kInvalidIndex),
            std::ptr::null_mut::<Expression>(),
            std::ptr::null::<AstRawString>(),
            false,
            0,
            0,
        )
    }

    pub unsafe fn PrivateMethodOrAccessor(
        type_: AssignType,
        property: *mut Property,
        object: Register,
        key: Register,
    ) -> Self {
        Self::new(
            type_,
            property as *mut Expression,
            RegisterList::new(),
            object,
            key,
            std::ptr::null_mut::<Expression>(),
            std::ptr::null::<AstRawString>(),
            false,
            0,
            0,
        )
    }

    pub unsafe fn PrivateDebugEvaluate(type_: AssignType, property: *mut Property, object: Register) -> Self {
        Self::new(
            type_,
            property as *mut Expression,
            RegisterList::new(),
            object,
            Register::new(Register::kInvalidIndex),
            std::ptr::null_mut::<Expression>(),
            std::ptr::null::<AstRawString>(),
            false,
            0,
            0,
        )
    }

    pub unsafe fn KeyedSuperProperty(super_property_args: RegisterList) -> Self {
        Self::new(
            KEYED_SUPER_PROPERTY,
            std::ptr::null_mut::<Expression>(),
            super_property_args,
            Register::new(Register::kInvalidIndex),
            Register::new(Register::kInvalidIndex),
            std::ptr::null_mut::<Expression>(),
            std::ptr::null::<AstRawString>(),
            false,
            0,
            0,
        )
    }

    pub unsafe fn PrivateField(object: Register, slot_index: i32, depth: i32) -> Self {
        // Changed from AstRawString*
        Self::new(
            KEYED_PROPERTY,
            std::ptr::null_mut::<Expression>(),
            RegisterList::new(),
            object,
            Register::new(Register::kInvalidIndex),
            std::ptr::null_mut::<Expression>(),
            std::ptr::null::<AstRawString>(),
            true,
            slot_index,
            depth,
        )
    }
}

impl BytecodeGenerator {
    pub unsafe fn PrepareAssignmentLhs(
        this: *mut Self,
        lhs: *mut Expression,
        accumulator_preserving_mode: BytecodeGenerator_AccumulatorPreservingMode,
    ) -> BytecodeGenerator_AssignmentLhsData {
        // Left-hand side can only be a property, a global or a variable slot.
        let property = AstNode::AsProperty(lhs as *mut AstNode);
        let assign_type = Property::GetAssignType(property);
        // Evaluate LHS expression.
        match assign_type {
            NON_PROPERTY => return BytecodeGenerator_AssignmentLhsData::NonProperty(lhs),
            NAMED_PROPERTY => {
                let _scope =
                    rt::scoped(BytecodeGenerator_AccumulatorPreservingScope::new(this, accumulator_preserving_mode));
                let object = Self::VisitForRegisterValue(this, Property::obj(property));
                let name = Literal::AsRawPropertyName(AstNode::AsLiteral(Property::key(property) as *mut AstNode));
                return BytecodeGenerator_AssignmentLhsData::NamedProperty(Property::obj(property), object, name);
            }
            KEYED_PROPERTY => {
                let _scope_2 =
                    rt::scoped(BytecodeGenerator_AccumulatorPreservingScope::new(this, accumulator_preserving_mode));
                let object = Self::VisitForRegisterValue(this, Property::obj(property));
                if (*v8_flags.p()).private_field_bytecodes.to_bool() && Property::IsPrivateReference(property) {
                    let var = VariableProxy::var(AstNode::AsVariableProxy(Property::key(property) as *mut AstNode));
                    let depth = BytecodeGenerator_ContextScope::ContextChainDepth(
                        Self::execution_context(this),
                        Variable::scope(var),
                    );
                    return BytecodeGenerator_AssignmentLhsData::PrivateField(object, Variable::index(var), depth);
                }
                let key = Self::VisitForRegisterValue(this, Property::key(property));
                return BytecodeGenerator_AssignmentLhsData::KeyedProperty(object, key);
            }
            PRIVATE_METHOD | PRIVATE_GETTER_ONLY | PRIVATE_SETTER_ONLY | PRIVATE_GETTER_AND_SETTER => {
                let _scope_3 =
                    rt::scoped(BytecodeGenerator_AccumulatorPreservingScope::new(this, accumulator_preserving_mode));
                let object = Self::VisitForRegisterValue(this, Property::obj(property));
                let key = Self::VisitForRegisterValue(this, Property::key(property));
                return BytecodeGenerator_AssignmentLhsData::PrivateMethodOrAccessor(
                    assign_type,
                    property,
                    object,
                    key,
                );
            }
            PRIVATE_DEBUG_DYNAMIC => {
                let _scope_4 =
                    rt::scoped(BytecodeGenerator_AccumulatorPreservingScope::new(this, accumulator_preserving_mode));
                let object = Self::VisitForRegisterValue(this, Property::obj(property));
                // Do not visit the key here, instead we will look them up at run time.
                return BytecodeGenerator_AssignmentLhsData::PrivateDebugEvaluate(assign_type, property, object);
            }
            NAMED_SUPER_PROPERTY => {
                let _scope_5 =
                    rt::scoped(BytecodeGenerator_AccumulatorPreservingScope::new(this, accumulator_preserving_mode));
                let super_property_args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 4);
                Self::BuildThisVariableLoad(this);
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), super_property_args.op_index(0));
                Self::BuildVariableLoad(
                    this,
                    VariableProxy::var(
                        (*AstNode::AsSuperPropertyReference(Property::obj(property) as *mut AstNode)).home_object(),
                    ),
                    hole_check_mode::kElided,
                    typeof_mode::kNotInside,
                );
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), super_property_args.op_index(1));
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                        Self::builder(this),
                        Literal::AsRawPropertyName(AstNode::AsLiteral(Property::key(property) as *mut AstNode)),
                    ),
                    super_property_args.op_index(2),
                );
                return BytecodeGenerator_AssignmentLhsData::NamedSuperProperty(super_property_args);
            }
            KEYED_SUPER_PROPERTY => {
                let _scope_6 =
                    rt::scoped(BytecodeGenerator_AccumulatorPreservingScope::new(this, accumulator_preserving_mode));
                let super_property_args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 4);
                Self::BuildThisVariableLoad(this);
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), super_property_args.op_index(0));
                Self::BuildVariableLoad(
                    this,
                    VariableProxy::var(
                        (*AstNode::AsSuperPropertyReference(Property::obj(property) as *mut AstNode)).home_object(),
                    ),
                    hole_check_mode::kElided,
                    typeof_mode::kNotInside,
                );
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), super_property_args.op_index(1));
                Self::VisitForRegisterValue_Register(this, Property::key(property), super_property_args.op_index(2));
                return BytecodeGenerator_AssignmentLhsData::KeyedSuperProperty(super_property_args);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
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
    ///       if (!%IsObject(return_val)) throw TypeError
    ///     }
    ///   } catch (e) {
    ///     if (iteration_continuation != RETHROW)
    ///       rethrow e
    ///   }
    /// }
    ///
    /// For async iterators, iterator.close() becomes await iterator.close().
    pub unsafe fn BuildFinalizeIteration(
        this: *mut Self,
        mut iterator: BytecodeGenerator_IteratorRecord,
        done: Register,
        mut iteration_continuation_token: Register,
    ) {
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        rt::local!(iterator_is_done, BytecodeLabels);
        BytecodeLabels::ctor(iterator_is_done, Self::zone(this));
        let _iterator_is_done = rt::guard(iterator_is_done);
        // if (!done) {
        BytecodeArrayBuilder::JumpIfTrue(
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), done),
            bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
            BytecodeLabels::New(iterator_is_done),
        );
        {
            let _inner_register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
            // try {
            //   let method = iterator.return
            //   if (method !== null && method !== undefined) {
            //     let return_val = method.call(iterator)
            //     if (!%IsObject(return_val)) throw TypeError
            //   }
            // }
            // catch (e) {
            //   if (iteration_continuation != RETHROW)
            //     rethrow e
            // }
            Self::interpreter_BuildTryCatch_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryCatchStatement_1f538(
                this,
                BytecodeGenerator_BuildFinalizeIteration_Lambda_5416 {
                    this_: this,
                    iterator: &raw mut iterator,
                    iterator_is_done,
                },
                BytecodeGenerator_BuildFinalizeIteration_Lambda_5448 {
                    this_: this,
                    iteration_continuation_token: &raw mut iteration_continuation_token,
                },
                Self::catch_prediction(this),
                std::ptr::null_mut::<TryCatchStatement>(),
            );
        }
        BytecodeLabels::Bind(iterator_is_done, Self::builder(this));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_BuildFinalizeIteration_Lambda_5416 {
    pub this_: *mut BytecodeGenerator,
    pub iterator: *mut BytecodeGenerator_IteratorRecord,
    pub iterator_is_done: *mut BytecodeLabels,
}

impl BytecodeGenerator_BuildFinalizeIteration_Lambda_5416 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let method = BytecodeRegisterAllocator::NewRegister(BytecodeGenerator::register_allocator((*this).this_));
        BytecodeArrayBuilder::StoreAccumulatorInRegister(
            BytecodeArrayBuilder::JumpIfUndefinedOrNull(
                BytecodeArrayBuilder::LoadNamedProperty(
                    BytecodeGenerator::builder((*this).this_),
                    (*(*this).iterator).object(),
                    AstStringConstants::return_string(BytecodeGenerator::ast_string_constants((*this).this_)),
                    BytecodeGenerator::feedback_index(
                        (*this).this_,
                        FeedbackVectorSpec::AddLoadICSlot(BytecodeGenerator::feedback_spec((*this).this_)),
                    ),
                ),
                BytecodeLabels::New((*this).iterator_is_done),
            ),
            method,
        );
        let args = RegisterList::new_Register((*(*this).iterator).object());
        BytecodeArrayBuilder::CallProperty(
            BytecodeGenerator::builder((*this).this_),
            method,
            args,
            BytecodeGenerator::feedback_index(
                (*this).this_,
                FeedbackVectorSpec::AddCallICSlot(BytecodeGenerator::feedback_spec((*this).this_)),
            ),
        );
        if (*(*this).iterator).type_() == iterator_type::kAsync {
            BytecodeGenerator::BuildAwait((*this).this_, kNoSourcePosition);
        }
        BytecodeArrayBuilder::JumpIfJSReceiver(
            BytecodeGenerator::builder((*this).this_),
            BytecodeLabels::New((*this).iterator_is_done),
        );
        {
            // Throw this exception inside the try block so that it is
            // suppressed by the iteration continuation if necessary.
            let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new((*this).this_));
            let return_result =
                BytecodeRegisterAllocator::NewRegister(BytecodeGenerator::register_allocator((*this).this_));
            BytecodeArrayBuilder::CallRuntime_Register(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeGenerator::builder((*this).this_),
                    return_result,
                ),
                Runtime::kThrowIteratorResultNotAnObject,
                return_result,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_BuildFinalizeIteration_Lambda_5448 {
    pub this_: *mut BytecodeGenerator,
    pub iteration_continuation_token: *mut Register,
}

impl BytecodeGenerator_BuildFinalizeIteration_Lambda_5448 {
    #[inline]
    pub unsafe fn call(this: *const Self, context: Register) {
        // Reuse context register to store the exception.
        let close_exception = context;
        BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeGenerator::builder((*this).this_), close_exception);
        let mut suppress_close_exception = BytecodeLabel::new();
        BytecodeArrayBuilder::Bind(
            BytecodeArrayBuilder::ReThrow(BytecodeArrayBuilder::LoadAccumulatorWithRegister(
                BytecodeArrayBuilder::JumpIfTrue(
                    BytecodeArrayBuilder::CompareReference(
                        BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                            BytecodeGenerator::builder((*this).this_),
                            Smi::FromInt(try_finally_continuation_token::kRethrowToken),
                        ),
                        *(*this).iteration_continuation_token,
                    ),
                    bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
                    &raw mut suppress_close_exception,
                ),
                close_exception,
            )),
            &raw mut suppress_close_exception,
        );
    }
}

impl BytecodeGenerator {
    /// Get the default value of a destructuring target. Will mutate the
    /// destructuring target expression if there is a default value.
    ///
    /// For
    ///   a = b
    /// in
    ///   let {a = b} = c
    /// returns b and mutates the input into a.
    pub unsafe fn GetDestructuringDefaultValue(this: *mut Self, target: *mut *mut Expression) -> *mut Expression {
        let mut default_value: *mut Expression = std::ptr::null_mut::<Expression>();
        if (**target).base.IsAssignment() {
            let default_init = AstNode::AsAssignment(*target as *mut AstNode);
            default_value = Assignment::value(default_init);
            *target = Assignment::target(default_init);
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
    pub unsafe fn BuildDestructuringArrayAssignment(
        this: *mut Self,
        mut pattern: *mut ArrayLiteral,
        mut op: Token_Value,
        mut lookup_hoisting_mode: LookupHoistingMode,
    ) {
        // A pattern can use the fast destructuring bytecode if the feature flag is
        // enabled and all targets are simple variable assignments without defaults,
        // holes, spreads, or property assignments that could trigger observable side
        // effects.
        let mut can_use_destructure_bytecode = (*v8_flags.p()).array_destructure_bytecode.to_bool();
        if can_use_destructure_bytecode {
            let range_1 = ArrayLiteral::values(pattern);
            for target in rt::values(
                ZoneList::<*mut Expression>::begin_const(range_1),
                ZoneList::<*mut Expression>::end_const(range_1),
            ) {
                if !(*target).base.IsVariableProxy() {
                    can_use_destructure_bytecode = false;
                    break;
                }
            }
        }
        if can_use_destructure_bytecode {
            let _allocation_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
            let mut rhs = Register::new(Register::kInvalidIndex);
            if !BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this)) {
                rhs = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), rhs);
            }
            let count = ZoneList::<*mut Expression>::length(ArrayLiteral::values(pattern));
            // TODO(leszeks): If all the targets are registers that all happen to be
            // sequential (likely with sequential local variables like in `let [x,y] =
            // a`), write into those directly instead of allocating a temporary
            // RegisterList.
            let outputs = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), count);
            if count > 0 {
                let first_target = *ZoneList::<*mut Expression>::at(ArrayLiteral::values(pattern), 0);
                BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), first_target);
            }
            BytecodeArrayBuilder::ArrayDestructure(Self::builder(this), outputs, count);
            for i in 0..count {
                let target = *ZoneList::<*mut Expression>::at(ArrayLiteral::values(pattern), i);
                BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), target);
                let lhs_data =
                    Self::PrepareAssignmentLhs(this, target, bytecode_generator_accumulator_preserving_mode::kNone);
                BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), outputs.op_index(i as usize));
                Self::BuildAssignment(this, &raw const lhs_data, op, lookup_hoisting_mode);
            }
            if !BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this)) {
                BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), rhs);
            }
            return;
        }
        let _scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        let value = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), value);
        // Store the iterator in a dedicated register so that it can be closed on
        // exit, and the 'done' value in a dedicated register so that it can be
        // changed and accessed independently of the iteration result.
        let mut iterator = Self::BuildGetIteratorRecord(this, iterator_type::kNormal);
        let mut done = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::LoadFalse(Self::builder(this));
        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), done);
        // Try block.
        // Finally block.
        Self::interpreter_BuildTryFinally_Lambda_Lambda_Lambda_Lambda_CatchPrediction_TryFinallyStateme_3853a(
            this,
            BytecodeGenerator_BuildDestructuringArrayAssignment_Lambda_5592 {
                this_: this,
                pattern: &raw mut pattern,
                done: &raw mut done,
                iterator: &raw mut iterator,
                op: &raw mut op,
                lookup_hoisting_mode: &raw mut lookup_hoisting_mode,
            },
            BytecodeGenerator_BuildDestructuringArrayAssignment_Lambda_5716 {
                this_: this,
                iterator: &raw mut iterator,
                done: &raw mut done,
            },
            HandlerTable::UNCAUGHT,
            std::ptr::null_mut::<TryFinallyStatement>(),
        );
        if !BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this)) {
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), value);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_BuildDestructuringArrayAssignment_Lambda_5592 {
    pub this_: *mut BytecodeGenerator,
    pub pattern: *mut *mut ArrayLiteral,
    pub done: *mut Register,
    pub iterator: *mut BytecodeGenerator_IteratorRecord,
    pub op: *mut Token_Value,
    pub lookup_hoisting_mode: *mut LookupHoistingMode,
}

impl BytecodeGenerator_BuildDestructuringArrayAssignment_Lambda_5592 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let next_result = BytecodeRegisterAllocator::NewRegister(BytecodeGenerator::register_allocator((*this).this_));
        let next_value_load_slot = FeedbackVectorSpec::AddLoadICSlot(BytecodeGenerator::feedback_spec((*this).this_));
        let next_done_load_slot = FeedbackVectorSpec::AddLoadICSlot(BytecodeGenerator::feedback_spec((*this).this_));
        let mut spread: *mut Spread = std::ptr::null_mut::<Spread>();
        let range_1 = ArrayLiteral::values(*(*this).pattern);
        for mut target in rt::values(
            ZoneList::<*mut Expression>::begin_const(range_1),
            ZoneList::<*mut Expression>::end_const(range_1),
        ) {
            if (*target).base.IsSpread() {
                spread = AstNode::AsSpread(target as *mut AstNode);
                break;
            }
            let default_value = BytecodeGenerator::GetDestructuringDefaultValue((*this).this_, &raw mut target);
            BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                BytecodeGenerator::builder((*this).this_),
                target,
            );
            let lhs_data = BytecodeGenerator::PrepareAssignmentLhs(
                (*this).this_,
                target,
                bytecode_generator_accumulator_preserving_mode::kNone,
            );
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
            rt::local!(is_done, BytecodeLabels);
            BytecodeLabels::ctor(is_done, BytecodeGenerator::zone((*this).this_));
            let _is_done = rt::guard(is_done);
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(BytecodeGenerator::builder((*this).this_), *(*this).done);
            BytecodeArrayBuilder::JumpIfTrue(
                BytecodeGenerator::builder((*this).this_),
                bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
                BytecodeLabels::New(is_done),
            );
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::LoadTrue(BytecodeGenerator::builder((*this).this_)),
                *(*this).done,
            );
            BytecodeGenerator::BuildIteratorNext((*this).this_, (*this).iterator, next_result);
            BytecodeArrayBuilder::JumpIfTrue(
                BytecodeArrayBuilder::LoadNamedProperty(
                    BytecodeGenerator::builder((*this).this_),
                    next_result,
                    AstStringConstants::done_string(BytecodeGenerator::ast_string_constants((*this).this_)),
                    BytecodeGenerator::feedback_index((*this).this_, next_done_load_slot),
                ),
                bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
                BytecodeLabels::New(is_done),
            );
            // Only do the assignment if this is not a hole (i.e. 'elided').
            if !Expression::IsTheHoleLiteral(target) {
                BytecodeArrayBuilder::LoadAccumulatorWithRegister(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::LoadFalse(BytecodeArrayBuilder::StoreAccumulatorInRegister(
                            BytecodeArrayBuilder::LoadNamedProperty(
                                BytecodeGenerator::builder((*this).this_),
                                next_result,
                                AstStringConstants::value_string(BytecodeGenerator::ast_string_constants(
                                    (*this).this_,
                                )),
                                BytecodeGenerator::feedback_index((*this).this_, next_value_load_slot),
                            ),
                            next_result,
                        )),
                        *(*this).done,
                    ),
                    next_result,
                );
                // [<pattern> = <init>] = <value>
                //   becomes (roughly)
                // temp = <value>.next();
                // <pattern> = temp === undefined ? <init> : temp;
                let mut do_assignment = BytecodeLabel::new();
                if !default_value.is_null() {
                    BytecodeArrayBuilder::JumpIfNotUndefined(
                        BytecodeGenerator::builder((*this).this_),
                        &raw mut do_assignment,
                    );
                    // Since done == true => temp == undefined, jump directly to using
                    // the default value for that case.
                    BytecodeLabels::Bind(is_done, BytecodeGenerator::builder((*this).this_));
                    BytecodeGenerator::VisitInHoleCheckElisionScopeForAccumulatorValue((*this).this_, default_value);
                } else {
                    BytecodeArrayBuilder::Jump(BytecodeGenerator::builder((*this).this_), &raw mut do_assignment);
                    BytecodeLabels::Bind(is_done, BytecodeGenerator::builder((*this).this_));
                    BytecodeArrayBuilder::LoadUndefined(BytecodeGenerator::builder((*this).this_));
                }
                BytecodeArrayBuilder::Bind(BytecodeGenerator::builder((*this).this_), &raw mut do_assignment);
                BytecodeGenerator::BuildAssignment(
                    (*this).this_,
                    &raw const lhs_data,
                    *(*this).op,
                    *(*this).lookup_hoisting_mode,
                );
            } else {
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::LoadFalse(BytecodeGenerator::builder((*this).this_)),
                    *(*this).done,
                );
                BytecodeLabels::Bind(is_done, BytecodeGenerator::builder((*this).this_));
            }
        }
        if !spread.is_null() {
            let _scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new((*this).this_));
            let mut is_done = BytecodeLabel::new();
            // A spread is turned into a loop over the remainer of the iterator.
            let mut target = Spread::expression(spread);
            BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                BytecodeGenerator::builder((*this).this_),
                spread as *mut Expression,
            );
            let lhs_data = BytecodeGenerator::PrepareAssignmentLhs(
                (*this).this_,
                target,
                bytecode_generator_accumulator_preserving_mode::kNone,
            );
            // var array = [];
            let array = BytecodeRegisterAllocator::NewRegister(BytecodeGenerator::register_allocator((*this).this_));
            BytecodeArrayBuilder::CreateEmptyArrayLiteral(
                BytecodeGenerator::builder((*this).this_),
                BytecodeGenerator::feedback_index(
                    (*this).this_,
                    FeedbackVectorSpec::AddLiteralSlot(BytecodeGenerator::feedback_spec((*this).this_)),
                ),
            );
            BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeGenerator::builder((*this).this_), array);
            // If done, jump to assigning empty array
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(BytecodeGenerator::builder((*this).this_), *(*this).done);
            BytecodeArrayBuilder::JumpIfTrue(
                BytecodeGenerator::builder((*this).this_),
                bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
                &raw mut is_done,
            );
            // var index = 0;
            let index = BytecodeRegisterAllocator::NewRegister(BytecodeGenerator::register_allocator((*this).this_));
            BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeGenerator::builder((*this).this_), Smi::zero());
            BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeGenerator::builder((*this).this_), index);
            // Set done to true, since it's guaranteed to be true by the time the
            // array fill completes.
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::LoadTrue(BytecodeGenerator::builder((*this).this_)),
                *(*this).done,
            );
            // Fill the array with the iterator.
            let element_slot =
                FeedbackVectorSpec::AddStoreInArrayLiteralICSlot(BytecodeGenerator::feedback_spec((*this).this_));
            BytecodeGenerator::BuildFillArrayWithIterator(
                (*this).this_,
                *(*this).iterator,
                array,
                index,
                next_result,
                next_value_load_slot,
                next_done_load_slot,
                element_slot,
            );
            BytecodeArrayBuilder::Bind(BytecodeGenerator::builder((*this).this_), &raw mut is_done);
            // Assign the array to the LHS.
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(BytecodeGenerator::builder((*this).this_), array);
            BytecodeGenerator::BuildAssignment(
                (*this).this_,
                &raw const lhs_data,
                *(*this).op,
                *(*this).lookup_hoisting_mode,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_BuildDestructuringArrayAssignment_Lambda_5716 {
    /// Finish the iteration in the finally block.
    pub this_: *mut BytecodeGenerator,
    pub iterator: *mut BytecodeGenerator_IteratorRecord,
    pub done: *mut Register,
}

impl BytecodeGenerator_BuildDestructuringArrayAssignment_Lambda_5716 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        iteration_continuation_token: Register,
        iteration_continuation_result: Register,
        message: Register,
    ) {
        // Finish the iteration in the finally block.
        BytecodeGenerator::BuildFinalizeIteration(
            (*this).this_,
            *(*this).iterator,
            *(*this).done,
            iteration_continuation_token,
        );
    }
}

impl BytecodeGenerator {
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
    /// %CopyDataPropertiesWithExcludedPropertiesOnStack.call(rest_runtime_callargs);
    pub unsafe fn BuildDestructuringObjectAssignment(
        this: *mut Self,
        pattern: *mut ObjectLiteral,
        op: Token_Value,
        lookup_hoisting_mode: LookupHoistingMode,
    ) {
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        // Store the assignment value in a register.
        let mut rest_runtime_callargs = RegisterList::new();
        let value: Register = if ObjectLiteralBoilerplateBuilder::has_rest_property(ObjectLiteral::builder(pattern)) {
            rest_runtime_callargs = BytecodeRegisterAllocator::NewRegisterList(
                Self::register_allocator(this),
                ZoneList::<*mut ObjectLiteralProperty>::length(ObjectLiteral::properties(pattern)),
            );
            rest_runtime_callargs.op_index(0)
        } else {
            BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this))
        };
        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), value);
        // if (value === null || value === undefined)
        //   throw new TypeError(kNonCoercible);
        //
        // Since the first property access on null/undefined will also trigger a
        // TypeError, we can elide this check. The exception is when there are no
        // properties and no rest property (this is an empty literal), or when there
        // is only a rest property (as it uses CloneObject, which does not throw on
        // null/undefined), or when the first property is a computed name and
        // accessing it can have side effects.
        //
        // TODO(leszeks): Also eliminate this check if the value is known to be
        // non-null (e.g. an object literal).
        let is_empty_pattern = ZoneList::<*mut ObjectLiteralProperty>::is_empty(ObjectLiteral::properties(pattern));
        let is_only_rest_property = ZoneList::<*mut ObjectLiteralProperty>::length(ObjectLiteral::properties(pattern))
            == 1
            && ObjectLiteralProperty::kind(*ZoneList::<*mut ObjectLiteralProperty>::at(
                ObjectLiteral::properties(pattern),
                0,
            )) == ObjectLiteralProperty::SPREAD;
        let is_first_property_computed_name = !is_empty_pattern
            && (**ZoneList::<*mut ObjectLiteralProperty>::at(ObjectLiteral::properties(pattern), 0))
                .base
                .is_computed_name()
            && ObjectLiteralProperty::kind(*ZoneList::<*mut ObjectLiteralProperty>::at(
                ObjectLiteral::properties(pattern),
                0,
            )) != ObjectLiteralProperty::SPREAD;
        if is_empty_pattern || is_only_rest_property || is_first_property_computed_name {
            let mut is_null_or_undefined = BytecodeLabel::new();
            let mut not_null_or_undefined = BytecodeLabel::new();
            BytecodeArrayBuilder::Jump(
                BytecodeArrayBuilder::JumpIfUndefinedOrNull(Self::builder(this), &raw mut is_null_or_undefined),
                &raw mut not_null_or_undefined,
            );
            BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut is_null_or_undefined);
            BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                Self::builder(this),
                &raw mut (*pattern).base.base.base,
            );
            BytecodeArrayBuilder::CallRuntime_Register(
                Self::builder(this),
                Runtime::kThrowPatternAssignmentNonCoercible,
                value,
            );
            BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut not_null_or_undefined);
        }
        let mut i: i32 = 0;
        let range_1 = ObjectLiteral::properties(pattern);
        for pattern_property in rt::values(
            ZoneList::<*mut ObjectLiteralProperty>::begin(range_1),
            ZoneList::<*mut ObjectLiteralProperty>::end(range_1),
        ) {
            let _inner_register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
            // The key of the pattern becomes the key into the RHS value, and the value
            // of the pattern becomes the target of the assignment.
            //
            // e.g. { a: b } = o becomes b = o.a
            let pattern_key = (*pattern_property).base.key();
            let mut target = (*pattern_property).base.value();
            let default_value = Self::GetDestructuringDefaultValue(this, &raw mut target);
            BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), target);
            // Calculate this property's key into the assignment RHS value, additionally
            // storing the key for rest_runtime_callargs if needed.
            //
            // The RHS is accessed using the key either by LoadNamedProperty (if
            // value_name is valid) or by LoadKeyedProperty (otherwise).
            let mut value_name: *const AstRawString = std::ptr::null::<AstRawString>();
            let mut value_key = Register::new(Register::kInvalidIndex);
            if ObjectLiteralProperty::kind(pattern_property) != ObjectLiteralProperty::SPREAD {
                if Expression::IsPropertyName(pattern_key) {
                    value_name = Literal::AsRawPropertyName(AstNode::AsLiteral(pattern_key as *mut AstNode));
                }
                if ObjectLiteralBoilerplateBuilder::has_rest_property(ObjectLiteral::builder(pattern))
                    || value_name.is_null()
                {
                    if ObjectLiteralBoilerplateBuilder::has_rest_property(ObjectLiteral::builder(pattern)) {
                        value_key = rest_runtime_callargs.op_index(i.wrapping_add(1) as usize);
                    } else {
                        value_key = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                    }
                    if (*pattern_property).base.is_computed_name() {
                        // { [a()]: b().x } = c
                        // becomes
                        // var tmp = a()
                        // b().x = c[tmp]
                        Self::VisitForAccumulatorValue(this, pattern_key);
                        BytecodeArrayBuilder::StoreAccumulatorInRegister(
                            BytecodeArrayBuilder::ToName(Self::builder(this)),
                            value_key,
                        );
                    } else {
                        // We only need the key for non-computed properties when it is numeric
                        // or is being saved for the rest_runtime_callargs.
                        Self::VisitForRegisterValue_Register(this, pattern_key, value_key);
                    }
                }
            }
            let lhs_data =
                Self::PrepareAssignmentLhs(this, target, bytecode_generator_accumulator_preserving_mode::kNone);
            // Get the value from the RHS.
            if ObjectLiteralProperty::kind(pattern_property) == ObjectLiteralProperty::SPREAD {
                if ZoneList::<*mut ObjectLiteralProperty>::length(ObjectLiteral::properties(pattern)) == 1 {
                    // If there is only the rest property, we have no excluded properties.
                    // We can use the CloneObject bytecode instead of the more expensive
                    // CopyDataPropertiesWithExcludedPropertiesOnStack runtime call.
                    // E.g. for `let { ...rest } = obj;`.
                    let flags = CreateObjectLiteralFlags::Encode(0, false) as i32;
                    let clone_index =
                        Self::feedback_index(this, FeedbackVectorSpec::AddCloneObjectSlot(Self::feedback_spec(this)));
                    BytecodeArrayBuilder::CloneObject(Self::builder(this), value, flags, clone_index);
                } else {
                    BytecodeArrayBuilder::CallRuntime_RegisterList(
                        Self::builder(this),
                        Runtime::kInlineCopyDataPropertiesWithExcludedPropertiesOnStack,
                        rest_runtime_callargs,
                    );
                }
            } else if !value_name.is_null() {
                BytecodeArrayBuilder::LoadNamedProperty(
                    Self::builder(this),
                    value,
                    value_name,
                    Self::feedback_index(this, FeedbackVectorSpec::AddLoadICSlot(Self::feedback_spec(this))),
                );
            } else {
                BytecodeArrayBuilder::LoadKeyedProperty(
                    BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), value_key),
                    value,
                    Self::feedback_index(this, FeedbackVectorSpec::AddKeyedLoadICSlot(Self::feedback_spec(this))),
                );
            }
            // {<pattern> = <init>} = <value>
            //   becomes
            // temp = <value>;
            // <pattern> = temp === undefined ? <init> : temp;
            if !default_value.is_null() {
                let mut value_not_undefined = BytecodeLabel::new();
                BytecodeArrayBuilder::JumpIfNotUndefined(Self::builder(this), &raw mut value_not_undefined);
                Self::VisitInHoleCheckElisionScopeForAccumulatorValue(this, default_value);
                BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut value_not_undefined);
            }
            Self::BuildAssignment(this, &raw const lhs_data, op, lookup_hoisting_mode);
            i = i.wrapping_add(1);
        }
        if !BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this)) {
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), value);
        }
    }

    pub unsafe fn BuildAssignment(
        this: *mut Self,
        lhs_data: *const BytecodeGenerator_AssignmentLhsData,
        op: Token_Value,
        lookup_hoisting_mode: LookupHoistingMode,
    ) {
        // Assign the value to the LHS.
        match BytecodeGenerator_AssignmentLhsData::assign_type(lhs_data) {
            NON_PROPERTY => {
                let pattern_as_object =
                    AstNode::AsObjectLiteral(BytecodeGenerator_AssignmentLhsData::expr(lhs_data) as *mut AstNode);
                if !pattern_as_object.is_null() {
                    // Split object literals into destructuring.
                    Self::BuildDestructuringObjectAssignment(this, pattern_as_object, op, lookup_hoisting_mode);
                } else {
                    let pattern_as_array =
                        AstNode::AsArrayLiteral(BytecodeGenerator_AssignmentLhsData::expr(lhs_data) as *mut AstNode);
                    if !pattern_as_array.is_null() {
                        // Split object literals into destructuring.
                        Self::BuildDestructuringArrayAssignment(this, pattern_as_array, op, lookup_hoisting_mode);
                    } else {
                        let proxy = AstNode::AsVariableProxy(
                            BytecodeGenerator_AssignmentLhsData::expr(lhs_data) as *mut AstNode
                        );
                        Self::BuildVariableAssignment(
                            this,
                            VariableProxy::var(proxy),
                            op,
                            VariableProxy::hole_check_mode(proxy),
                            lookup_hoisting_mode,
                        );
                    }
                }
            }
            NAMED_PROPERTY => {
                Self::BuildSetNamedProperty(
                    this,
                    BytecodeGenerator_AssignmentLhsData::object_expr(lhs_data),
                    BytecodeGenerator_AssignmentLhsData::object(lhs_data),
                    BytecodeGenerator_AssignmentLhsData::name(lhs_data),
                );
            }
            KEYED_PROPERTY => {
                let slot =
                    FeedbackVectorSpec::AddKeyedStoreICSlot(Self::feedback_spec(this), Self::language_mode(this));
                let mut value = Register::new(Register::kInvalidIndex);
                if !BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this)) {
                    value = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), value);
                }
                if (*v8_flags.p()).private_field_bytecodes.to_bool()
                    && BytecodeGenerator_AssignmentLhsData::is_private_field(lhs_data)
                {
                    let mut depth = BytecodeGenerator_AssignmentLhsData::depth(lhs_data);
                    let context = BytecodeGenerator_ContextScope::Previous(Self::execution_context(this), depth);
                    let context_reg: Register;
                    if !context.is_null() {
                        context_reg = BytecodeGenerator_ContextScope::reg(context);
                        depth = 0;
                    } else {
                        context_reg = BytecodeGenerator_ContextScope::reg(Self::execution_context(this));
                    }
                    BytecodeArrayBuilder::SetPrivateField(
                        Self::builder(this),
                        context_reg,
                        BytecodeGenerator_AssignmentLhsData::slot_index(lhs_data),
                        depth,
                        BytecodeGenerator_AssignmentLhsData::object(lhs_data),
                        Self::feedback_index(this, slot),
                    );
                } else {
                    BytecodeArrayBuilder::SetKeyedProperty(
                        Self::builder(this),
                        BytecodeGenerator_AssignmentLhsData::object(lhs_data),
                        BytecodeGenerator_AssignmentLhsData::key(lhs_data),
                        Self::feedback_index(this, slot),
                        Self::language_mode(this),
                    );
                }
                if !BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this)) {
                    BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), value);
                }
            }
            NAMED_SUPER_PROPERTY => {
                BytecodeArrayBuilder::CallRuntime_RegisterList(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        Self::builder(this),
                        BytecodeGenerator_AssignmentLhsData::super_property_args(lhs_data).op_index(3),
                    ),
                    Runtime::kStoreToSuper,
                    BytecodeGenerator_AssignmentLhsData::super_property_args(lhs_data),
                );
            }
            KEYED_SUPER_PROPERTY => {
                BytecodeArrayBuilder::CallRuntime_RegisterList(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        Self::builder(this),
                        BytecodeGenerator_AssignmentLhsData::super_property_args(lhs_data).op_index(3),
                    ),
                    Runtime::kStoreKeyedToSuper,
                    BytecodeGenerator_AssignmentLhsData::super_property_args(lhs_data),
                );
            }
            PRIVATE_METHOD => {
                let property = AstNode::AsProperty(BytecodeGenerator_AssignmentLhsData::expr(lhs_data) as *mut AstNode);
                Self::BuildPrivateBrandCheck(this, property, BytecodeGenerator_AssignmentLhsData::object(lhs_data));
                Self::BuildInvalidPropertyAccess(
                    this,
                    message_template::kInvalidPrivateMethodWrite,
                    AstNode::AsProperty(BytecodeGenerator_AssignmentLhsData::expr(lhs_data) as *mut AstNode),
                );
            }
            PRIVATE_GETTER_ONLY => {
                let property = AstNode::AsProperty(BytecodeGenerator_AssignmentLhsData::expr(lhs_data) as *mut AstNode);
                Self::BuildPrivateBrandCheck(this, property, BytecodeGenerator_AssignmentLhsData::object(lhs_data));
                Self::BuildInvalidPropertyAccess(
                    this,
                    message_template::kInvalidPrivateSetterAccess,
                    AstNode::AsProperty(BytecodeGenerator_AssignmentLhsData::expr(lhs_data) as *mut AstNode),
                );
            }
            PRIVATE_SETTER_ONLY | PRIVATE_GETTER_AND_SETTER => {
                let mut value = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), value);
                let property = AstNode::AsProperty(BytecodeGenerator_AssignmentLhsData::expr(lhs_data) as *mut AstNode);
                Self::BuildPrivateBrandCheck(this, property, BytecodeGenerator_AssignmentLhsData::object(lhs_data));
                Self::BuildPrivateSetterAccess(
                    this,
                    BytecodeGenerator_AssignmentLhsData::object(lhs_data),
                    BytecodeGenerator_AssignmentLhsData::key(lhs_data),
                    value,
                );
                if !BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this)) {
                    BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), value);
                }
            }
            PRIVATE_DEBUG_DYNAMIC => {
                let mut value = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), value);
                let property = AstNode::AsProperty(BytecodeGenerator_AssignmentLhsData::expr(lhs_data) as *mut AstNode);
                Self::BuildPrivateDebugDynamicSet(
                    this,
                    property,
                    BytecodeGenerator_AssignmentLhsData::object(lhs_data),
                    value,
                );
                if !BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this)) {
                    BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), value);
                }
            }
            _ => {}
        }
    }

    pub unsafe fn VisitAssignment(this: *mut Self, expr: *mut Assignment) {
        let lhs_data = Self::PrepareAssignmentLhs(
            this,
            Assignment::target(expr),
            bytecode_generator_accumulator_preserving_mode::kNone,
        );
        Self::VisitForAccumulatorValue(this, Assignment::value(expr));
        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), expr as *mut Expression);
        Self::BuildAssignment(this, &raw const lhs_data, Assignment::op(expr), Assignment::lookup_hoisting_mode(expr));
    }

    pub unsafe fn VisitCompoundAssignment(this: *mut Self, expr: *mut CompoundAssignment) {
        let lhs_data = Self::PrepareAssignmentLhs(
            this,
            Assignment::target(expr as *const Assignment),
            bytecode_generator_accumulator_preserving_mode::kNone,
        );
        // Evaluate the value and potentially handle compound assignments by loading
        // the left-hand side value and performing a binary operation.
        match BytecodeGenerator_AssignmentLhsData::assign_type(&raw const lhs_data) {
            NON_PROPERTY => {
                let proxy = AstNode::AsVariableProxy(Assignment::target(expr as *const Assignment) as *mut AstNode);
                Self::BuildVariableLoad(
                    this,
                    VariableProxy::var(proxy),
                    VariableProxy::hole_check_mode(proxy),
                    typeof_mode::kNotInside,
                );
            }
            NAMED_PROPERTY => {
                Self::BuildLoadNamedProperty(
                    this,
                    BytecodeGenerator_AssignmentLhsData::object_expr(&raw const lhs_data),
                    BytecodeGenerator_AssignmentLhsData::object(&raw const lhs_data),
                    BytecodeGenerator_AssignmentLhsData::name(&raw const lhs_data),
                );
            }
            KEYED_PROPERTY => 'switch: {
                let slot = FeedbackVectorSpec::AddKeyedLoadICSlot(Self::feedback_spec(this));
                if (*v8_flags.p()).private_field_bytecodes.to_bool()
                    && BytecodeGenerator_AssignmentLhsData::is_private_field(&raw const lhs_data)
                {
                    let mut depth = BytecodeGenerator_AssignmentLhsData::depth(&raw const lhs_data);
                    let context = BytecodeGenerator_ContextScope::Previous(Self::execution_context(this), depth);
                    let context_reg: Register;
                    if !context.is_null() {
                        context_reg = BytecodeGenerator_ContextScope::reg(context);
                        depth = 0;
                    } else {
                        context_reg = BytecodeGenerator_ContextScope::reg(Self::execution_context(this));
                    }
                    BytecodeArrayBuilder::GetPrivateField(
                        Self::builder(this),
                        context_reg,
                        BytecodeGenerator_AssignmentLhsData::slot_index(&raw const lhs_data),
                        depth,
                        BytecodeGenerator_AssignmentLhsData::object(&raw const lhs_data),
                        Self::feedback_index(this, slot),
                    );
                    break 'switch;
                }
                BytecodeArrayBuilder::LoadAccumulatorWithRegister(
                    Self::builder(this),
                    BytecodeGenerator_AssignmentLhsData::key(&raw const lhs_data),
                );
                Self::BuildLoadKeyedProperty(
                    this,
                    BytecodeGenerator_AssignmentLhsData::object(&raw const lhs_data),
                    slot,
                );
            }
            NAMED_SUPER_PROPERTY => {
                BytecodeArrayBuilder::CallRuntime_RegisterList(
                    Self::builder(this),
                    Runtime::kLoadFromSuper,
                    RegisterList::Truncate(
                        &mut BytecodeGenerator_AssignmentLhsData::super_property_args(&raw const lhs_data),
                        3,
                    ),
                );
            }
            KEYED_SUPER_PROPERTY => {
                BytecodeArrayBuilder::CallRuntime_RegisterList(
                    Self::builder(this),
                    Runtime::kLoadKeyedFromSuper,
                    RegisterList::Truncate(
                        &mut BytecodeGenerator_AssignmentLhsData::super_property_args(&raw const lhs_data),
                        3,
                    ),
                );
            }
            // BuildAssignment() will throw an error about the private method being
            // read-only.
            PRIVATE_METHOD => {
                let property =
                    AstNode::AsProperty(BytecodeGenerator_AssignmentLhsData::expr(&raw const lhs_data) as *mut AstNode);
                Self::BuildPrivateBrandCheck(
                    this,
                    property,
                    BytecodeGenerator_AssignmentLhsData::object(&raw const lhs_data),
                );
                BytecodeArrayBuilder::LoadAccumulatorWithRegister(
                    Self::builder(this),
                    BytecodeGenerator_AssignmentLhsData::key(&raw const lhs_data),
                );
            }
            // For read-only properties, BuildAssignment() will throw an error about
            // the missing setter.
            PRIVATE_GETTER_ONLY | PRIVATE_GETTER_AND_SETTER => {
                let property =
                    AstNode::AsProperty(BytecodeGenerator_AssignmentLhsData::expr(&raw const lhs_data) as *mut AstNode);
                Self::BuildPrivateBrandCheck(
                    this,
                    property,
                    BytecodeGenerator_AssignmentLhsData::object(&raw const lhs_data),
                );
                Self::BuildPrivateGetterAccess(
                    this,
                    BytecodeGenerator_AssignmentLhsData::object(&raw const lhs_data),
                    BytecodeGenerator_AssignmentLhsData::key(&raw const lhs_data),
                );
            }
            PRIVATE_SETTER_ONLY => {
                // The property access is invalid, but if the brand check fails too, we
                // need to return the error from the brand check.
                let property =
                    AstNode::AsProperty(BytecodeGenerator_AssignmentLhsData::expr(&raw const lhs_data) as *mut AstNode);
                Self::BuildPrivateBrandCheck(
                    this,
                    property,
                    BytecodeGenerator_AssignmentLhsData::object(&raw const lhs_data),
                );
                Self::BuildInvalidPropertyAccess(
                    this,
                    message_template::kInvalidPrivateGetterAccess,
                    AstNode::AsProperty(BytecodeGenerator_AssignmentLhsData::expr(&raw const lhs_data) as *mut AstNode),
                );
            }
            PRIVATE_DEBUG_DYNAMIC => {
                let property =
                    AstNode::AsProperty(BytecodeGenerator_AssignmentLhsData::expr(&raw const lhs_data) as *mut AstNode);
                Self::BuildPrivateDebugDynamicGet(
                    this,
                    property,
                    BytecodeGenerator_AssignmentLhsData::object(&raw const lhs_data),
                );
            }
            _ => {}
        }
        let binop = CompoundAssignment::binary_operation(expr);
        let mut short_circuit = BytecodeLabel::new();
        if BinaryOperation::op(binop) == Token::kNullish {
            let mut nullish = BytecodeLabel::new();
            BytecodeArrayBuilder::Bind(
                BytecodeArrayBuilder::Jump(
                    BytecodeArrayBuilder::JumpIfUndefinedOrNull(Self::builder(this), &raw mut nullish),
                    &raw mut short_circuit,
                ),
                &raw mut nullish,
            );
            Self::VisitInHoleCheckElisionScopeForAccumulatorValue(this, Assignment::value(expr as *const Assignment));
        } else if BinaryOperation::op(binop) == Token::kOr {
            BytecodeArrayBuilder::JumpIfTrue(
                Self::builder(this),
                bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
                &raw mut short_circuit,
            );
            Self::VisitInHoleCheckElisionScopeForAccumulatorValue(this, Assignment::value(expr as *const Assignment));
        } else if BinaryOperation::op(binop) == Token::kAnd {
            BytecodeArrayBuilder::JumpIfFalse(
                Self::builder(this),
                bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
                &raw mut short_circuit,
            );
            Self::VisitInHoleCheckElisionScopeForAccumulatorValue(this, Assignment::value(expr as *const Assignment));
        } else if Expression::IsSmiLiteral(Assignment::value(expr as *const Assignment)) {
            BytecodeArrayBuilder::BinaryOperationSmiLiteral(
                Self::builder(this),
                BinaryOperation::op(binop),
                (*AstNode::AsLiteral(Assignment::value(expr as *const Assignment) as *mut AstNode)).AsSmiLiteral(),
                kFeedbackIsEmbedded,
            );
        } else {
            let old_value = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), old_value);
            Self::VisitForAccumulatorValue(this, Assignment::value(expr as *const Assignment));
            BytecodeArrayBuilder::BinaryOperation(
                Self::builder(this),
                BinaryOperation::op(binop),
                old_value,
                kFeedbackIsEmbedded,
            );
        }
        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), &raw mut (*expr).base.base);
        Self::BuildAssignment(
            this,
            &raw const lhs_data,
            Assignment::op(expr as *const Assignment),
            Assignment::lookup_hoisting_mode(expr as *const Assignment),
        );
        BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut short_circuit);
    }

    /// Suspends the generator to resume at the next suspend_id, with output stored
    /// in the accumulator. When the generator is resumed, the sent value is loaded
    /// in the accumulator.
    pub unsafe fn BuildSuspendPoint(this: *mut Self, position: i32) {
        // Because we eliminate jump targets in dead code, we also eliminate resumes
        // when the suspend is not emitted because otherwise the below call to Bind
        // would start a new basic block and the code would be considered alive.
        if BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            return;
        }
        let suspend_id = (*this).suspend_count_;
        (*this).suspend_count_ = suspend_id.wrapping_add(1);
        let registers = BytecodeRegisterAllocator::AllLiveRegisters(Self::register_allocator(this));
        // Save context, registers, and state. This bytecode then returns the value
        // in the accumulator.
        BytecodeArrayBuilder::SetExpressionPosition(Self::builder(this), position);
        BytecodeArrayBuilder::SuspendGenerator(
            Self::builder(this),
            Self::generator_object(this),
            registers,
            suspend_id,
        );
        // Upon resume, we continue here.
        BytecodeArrayBuilder::Bind_BytecodeJumpTable_ptr(
            Self::builder(this),
            (*this).generator_jump_table_,
            suspend_id,
        );
        // Clobbers all registers and sets the accumulator to the
        // [[input_or_debug_pos]] slot of the generator object.
        BytecodeArrayBuilder::ResumeGenerator(Self::builder(this), Self::generator_object(this), registers);
    }

    pub unsafe fn VisitYield(this: *mut Self, expr: *mut Yield) {
        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), &raw mut (*expr).base.base);
        Self::VisitForAccumulatorValue(this, (*expr).base.expression());
        if BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
            return;
        }
        let is_async = IsAsyncGeneratorFunction(Self::function_kind(this));
        // If this is not the first yield
        if (*this).suspend_count_ > 0 {
            if is_async {
                // AsyncGenerator yields (with the exception of the initial yield)
                // delegate work to the AsyncGeneratorYieldWithAwait stub, which Awaits
                // the operand and on success, wraps the value in an IteratorResult.
                //
                // In the spec the Await is a separate operation, but they are combined
                // here to reduce bytecode size.
                let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
                // generator
                // value
                BytecodeArrayBuilder::CallRuntime_RegisterList(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::MoveRegister(
                            Self::builder(this),
                            Self::generator_object(this),
                            args.op_index(0),
                        ),
                        args.op_index(1),
                    ),
                    Runtime::kInlineAsyncGeneratorYieldWithAwait,
                    args,
                );
            } else {
                // Generator yields (with the exception of the initial yield) wrap the
                // value into IteratorResult.
                let _register_scope_2 = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
                // value
                // generator
                BytecodeArrayBuilder::CallRuntime_RegisterList(
                    BytecodeArrayBuilder::MoveRegister(
                        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), args.op_index(0)),
                        Self::generator_object(this),
                        args.op_index(1),
                    ),
                    Runtime::kInlineGeneratorYieldResult,
                    args,
                );
            }
        }
        Self::BuildSuspendPoint(this, (*expr).base.base.base.position());
        // At this point, the generator has been resumed, with the received value in
        // the accumulator.

        // TODO(caitp): remove once yield* desugaring for async generators is handled
        // in BytecodeGenerator.
        if (*expr).base.on_abrupt_resume() == Suspend::kNoControl {
            return;
        }
        let input = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::CallRuntime_Register(
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), input),
            Runtime::kInlineGeneratorGetResumeMode,
            Self::generator_object(this),
        );
        // Now dispatch on resume mode. kNextAllocSkipped is never observed here;
        // every resume path overwrites resume_mode_ first.
        const { assert!(JSGeneratorObject::kNext as i32 + 1 == JSGeneratorObject::kNextTrySkipAlloc as i32) };
        const { assert!(JSGeneratorObject::kNextTrySkipAlloc as i32 + 1 == JSGeneratorObject::kReturn as i32) };
        const { assert!(JSGeneratorObject::kReturn as i32 + 1 == JSGeneratorObject::kThrow as i32) };
        const { assert!(JSGeneratorObject::kThrow as i32 + 1 == JSGeneratorObject::kRethrow as i32) };
        let jump_table = BytecodeArrayBuilder::AllocateJumpTable(
            Self::builder(this),
            if is_async { 4 } else { 3 },
            JSGeneratorObject::kNext as i32,
        );
        BytecodeArrayBuilder::SwitchOnSmiNoFeedback(Self::builder(this), jump_table);
        if is_async {
            // Resume with rethrow (switch fallthrough).
            // This case is only necessary in async generators.
            BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), &raw mut (*expr).base.base);
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), input);
            BytecodeArrayBuilder::ReThrow(Self::builder(this));
            // Add label for kThrow (next case).
            BytecodeArrayBuilder::Bind_BytecodeJumpTable_ptr(
                Self::builder(this),
                jump_table,
                JSGeneratorObject::kThrow as i32,
            );
        }
        // Resume with throw (switch fallthrough in sync case).
        // TODO(leszeks): Add a debug-only check that the accumulator is
        // JSGeneratorObject::kThrow.
        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), &raw mut (*expr).base.base);
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), input);
        BytecodeArrayBuilder::Throw(Self::builder(this));
        // Resume with return.
        BytecodeArrayBuilder::Bind_BytecodeJumpTable_ptr(
            Self::builder(this),
            jump_table,
            JSGeneratorObject::kReturn as i32,
        );
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), input);
        if is_async {
            BytecodeGenerator_ControlScope::AsyncReturnAccumulator(Self::execution_control(this), kNoSourcePosition);
        } else {
            BytecodeGenerator_ControlScope::ReturnAccumulator(Self::execution_control(this), kNoSourcePosition);
        }
        // Resume with next.
        BytecodeArrayBuilder::Bind_BytecodeJumpTable_ptr(
            Self::builder(this),
            jump_table,
            JSGeneratorObject::kNext as i32,
        );
        BytecodeArrayBuilder::Bind_BytecodeJumpTable_ptr(
            Self::builder(this),
            jump_table,
            JSGeneratorObject::kNextTrySkipAlloc as i32,
        );
        Self::BuildIncrementBlockCoverageCounterIfEnabled_AstNode_ptr(
            this,
            &raw mut (*expr).base.base.base,
            source_range_kind::kContinuation,
        );
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), input);
    }

    /// Desugaring of (yield* iterable)
    ///
    ///   do {
    ///     const kNext = 0;
    ///     const kReturn = 1;
    ///     const kThrow = 2;
    ///
    ///     let output; // uninitialized
    ///
    ///     let iteratorRecord = GetIterator(iterable);
    ///     let iterator = iteratorRecord.[[Iterator]];
    ///     let next = iteratorRecord.[[NextMethod]];
    ///     let input = undefined;
    ///     let resumeMode = kNext;
    ///
    ///     while (true) {
    ///       // From the generator to the iterator:
    ///       // Forward input according to resumeMode and obtain output.
    ///       switch (resumeMode) {
    ///         case kNext:
    ///           output = next.[[Call]](iterator, « »);;
    ///           break;
    ///         case kReturn:
    ///           let iteratorReturn = iterator.return;
    ///           if (IS_NULL_OR_UNDEFINED(iteratorReturn)) {
    ///             if (IS_ASYNC_GENERATOR) input = await input;
    ///             return input;
    ///           }
    ///           output = iteratorReturn.[[Call]](iterator, «input»);
    ///           break;
    ///         case kThrow:
    ///           let iteratorThrow = iterator.throw;
    ///           if (IS_NULL_OR_UNDEFINED(iteratorThrow)) {
    ///             let iteratorReturn = iterator.return;
    ///             if (!IS_NULL_OR_UNDEFINED(iteratorReturn)) {
    ///               output = iteratorReturn.[[Call]](iterator, « »);
    ///               if (IS_ASYNC_GENERATOR) output = await output;
    ///               if (!IS_RECEIVER(output)) %ThrowIterResultNotAnObject(output);
    ///             }
    ///             throw MakeTypeError(kThrowMethodMissing);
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
    ///       resumeMode = %GeneratorGetResumeMode();
    ///     }
    ///
    ///     if (resumeMode === kReturn) {
    ///       return output.value;
    ///     }
    ///     output.value
    ///   }
    pub unsafe fn VisitYieldStar(this: *mut Self, expr: *mut YieldStar) {
        let output = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let resume_mode = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let iterator_type: IteratorType = if IsAsyncGeneratorFunction(Self::function_kind(this)) {
            iterator_type::kAsync
        } else {
            iterator_type::kNormal
        };
        {
            let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
            let iterator_and_input = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
            Self::VisitForAccumulatorValue(this, (*expr).base.expression());
            if BytecodeArrayBuilder::RemainderOfBlockIsDead(Self::builder(this)) {
                return;
            }
            // next method
            let iterator = Self::BuildGetIteratorRecord_Register(
                this,
                BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this)),
                iterator_and_input.op_index(0),
                iterator_type,
            );
            let input = iterator_and_input.op_index(1);
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::LoadUndefined(Self::builder(this)),
                input,
            );
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                    Self::builder(this),
                    Smi::FromInt(JSGeneratorObject::kNext as i32),
                ),
                resume_mode,
            );
            {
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

                rt::local!(loop_builder, LoopBuilder);
                LoopBuilder::ctor(
                    loop_builder,
                    Self::builder(this),
                    std::ptr::null_mut::<BlockCoverageBuilder>(),
                    std::ptr::null_mut::<AstNode>(),
                    Self::feedback_spec(this),
                );
                let _loop_builder = rt::guard(loop_builder);
                rt::local!(loop_scope, BytecodeGenerator_LoopScope);
                BytecodeGenerator_LoopScope::ctor(loop_scope, this, loop_builder);
                let _loop_scope = rt::guard(loop_scope);
                {
                    rt::local!(after_switch, BytecodeLabels);
                    BytecodeLabels::ctor(after_switch, Self::zone(this));
                    let _after_switch = rt::guard(after_switch);
                    // The table is based at kReturn, so every mode below it (the whole
                    // kNext family) falls through to the default case below.
                    let switch_jump_table = BytecodeArrayBuilder::AllocateJumpTable(
                        Self::builder(this),
                        2,
                        JSGeneratorObject::kReturn as i32,
                    );
                    BytecodeArrayBuilder::SwitchOnSmiNoFeedback(
                        BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), resume_mode),
                        switch_jump_table,
                    );
                    // Fallthrough to default case.
                    // TODO(ignition): Add debug code to check that {resume_mode} really is
                    // {JSGeneratorObject::kNext} or
                    // {JSGeneratorObject::kNextTrySkipAlloc} in this case.
                    const { assert!((JSGeneratorObject::kNext as i32) < JSGeneratorObject::kReturn as i32) };
                    const { assert!((JSGeneratorObject::kNextTrySkipAlloc as i32) < JSGeneratorObject::kReturn as i32) };
                    let slot = FeedbackVectorSpec::AddCallICSlot(Self::feedback_spec(this));
                    BytecodeArrayBuilder::CallProperty(
                        Self::builder(this),
                        iterator.next(),
                        iterator_and_input,
                        Self::feedback_index(this, slot),
                    );
                    BytecodeArrayBuilder::Jump(Self::builder(this), BytecodeLabels::New(after_switch));
                    const { assert!(JSGeneratorObject::kReturn as i32 + 1 == JSGeneratorObject::kThrow as i32) };
                    BytecodeArrayBuilder::Bind_BytecodeJumpTable_ptr(
                        Self::builder(this),
                        switch_jump_table,
                        JSGeneratorObject::kReturn as i32,
                    );
                    {
                        let return_string = AstStringConstants::return_string(Self::ast_string_constants(this));
                        rt::local!(no_return_method, BytecodeLabels);
                        BytecodeLabels::ctor(no_return_method, Self::zone(this));
                        let _no_return_method = rt::guard(no_return_method);
                        Self::BuildCallIteratorMethod(
                            this,
                            iterator.object(),
                            return_string,
                            iterator_and_input,
                            BytecodeLabels::New(after_switch),
                            no_return_method,
                        );
                        BytecodeLabels::Bind(no_return_method, Self::builder(this));
                        BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), input);
                        if iterator_type == iterator_type::kAsync {
                            // Await input.
                            Self::BuildAwait(this, (*expr).base.base.base.position());
                            BytecodeGenerator_ControlScope::AsyncReturnAccumulator(
                                Self::execution_control(this),
                                kNoSourcePosition,
                            );
                        } else {
                            BytecodeGenerator_ControlScope::ReturnAccumulator(
                                Self::execution_control(this),
                                kNoSourcePosition,
                            );
                        }
                    }
                    BytecodeArrayBuilder::Bind_BytecodeJumpTable_ptr(
                        Self::builder(this),
                        switch_jump_table,
                        JSGeneratorObject::kThrow as i32,
                    );
                    {
                        let throw_string = AstStringConstants::throw_string(Self::ast_string_constants(this));
                        rt::local!(no_throw_method, BytecodeLabels);
                        BytecodeLabels::ctor(no_throw_method, Self::zone(this));
                        let _no_throw_method = rt::guard(no_throw_method);
                        Self::BuildCallIteratorMethod(
                            this,
                            iterator.object(),
                            throw_string,
                            iterator_and_input,
                            BytecodeLabels::New(after_switch),
                            no_throw_method,
                        );
                        // If there is no "throw" method, perform IteratorClose, and finally
                        // throw a TypeError.
                        BytecodeLabels::Bind(no_throw_method, Self::builder(this));
                        Self::BuildIteratorClose(this, &raw const iterator, &raw mut (*expr).base.base);
                        BytecodeArrayBuilder::CallRuntime(Self::builder(this), Runtime::kThrowThrowMethodMissing);
                    }
                    BytecodeLabels::Bind(after_switch, Self::builder(this));
                }
                if iterator_type == iterator_type::kAsync {
                    // Await the result of the method invocation.
                    Self::BuildAwait(this, (*expr).base.base.base.position());
                }
                // Check that output is an object.
                let mut check_if_done = BytecodeLabel::new();
                BytecodeArrayBuilder::CallRuntime_Register(
                    BytecodeArrayBuilder::JumpIfJSReceiver(
                        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), output),
                        &raw mut check_if_done,
                    ),
                    Runtime::kThrowIteratorResultNotAnObject,
                    output,
                );
                BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut check_if_done);
                // Break once output.done is true.
                BytecodeArrayBuilder::LoadNamedProperty(
                    Self::builder(this),
                    output,
                    AstStringConstants::done_string(Self::ast_string_constants(this)),
                    Self::feedback_index(this, FeedbackVectorSpec::AddLoadICSlot(Self::feedback_spec(this))),
                );
                BreakableControlFlowBuilder::BreakIfTrue(
                    loop_builder as *mut BreakableControlFlowBuilder,
                    bytecode_array_builder_to_boolean_mode::kConvertToBoolean,
                );
                // Suspend the current generator.
                if iterator_type == iterator_type::kNormal {
                    BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), output);
                } else {
                    let _inner_register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                    // If generatorKind is async, perform
                    // AsyncGeneratorResolve(output.value, /* done = */ false), which will
                    // resolve the current AsyncGeneratorRequest's promise with
                    // output.value.
                    BytecodeArrayBuilder::LoadNamedProperty(
                        Self::builder(this),
                        output,
                        AstStringConstants::value_string(Self::ast_string_constants(this)),
                        Self::feedback_index(this, FeedbackVectorSpec::AddLoadICSlot(Self::feedback_spec(this))),
                    );
                    let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 3);
                    // generator
                    // value
                    // done
                    BytecodeArrayBuilder::CallRuntime_RegisterList(
                        BytecodeArrayBuilder::StoreAccumulatorInRegister(
                            BytecodeArrayBuilder::LoadFalse(BytecodeArrayBuilder::StoreAccumulatorInRegister(
                                BytecodeArrayBuilder::MoveRegister(
                                    Self::builder(this),
                                    Self::generator_object(this),
                                    args.op_index(0),
                                ),
                                args.op_index(1),
                            )),
                            args.op_index(2),
                        ),
                        Runtime::kInlineAsyncGeneratorResolve,
                        args,
                    );
                }
                Self::BuildSuspendPoint(this, (*expr).base.base.base.position());
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), input);
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::CallRuntime_Register(
                        Self::builder(this),
                        Runtime::kInlineGeneratorGetResumeMode,
                        Self::generator_object(this),
                    ),
                    resume_mode,
                );
                LoopBuilder::BindContinueTarget(loop_builder);
            }
        }
        // Decide if we trigger a return or if the yield* expression should just
        // produce a value.
        let mut completion_is_output_value = BytecodeLabel::new();
        let output_value = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(
            BytecodeArrayBuilder::JumpIfFalse(
                BytecodeArrayBuilder::CompareReference(
                    BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                        BytecodeArrayBuilder::StoreAccumulatorInRegister(
                            BytecodeArrayBuilder::LoadNamedProperty(
                                Self::builder(this),
                                output,
                                AstStringConstants::value_string(Self::ast_string_constants(this)),
                                Self::feedback_index(
                                    this,
                                    FeedbackVectorSpec::AddLoadICSlot(Self::feedback_spec(this)),
                                ),
                            ),
                            output_value,
                        ),
                        Smi::FromInt(JSGeneratorObject::kReturn as i32),
                    ),
                    resume_mode,
                ),
                bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
                &raw mut completion_is_output_value,
            ),
            output_value,
        );
        if iterator_type == iterator_type::kAsync {
            BytecodeGenerator_ControlScope::AsyncReturnAccumulator(Self::execution_control(this), kNoSourcePosition);
        } else {
            BytecodeGenerator_ControlScope::ReturnAccumulator(Self::execution_control(this), kNoSourcePosition);
        }
        BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut completion_is_output_value);
        Self::BuildIncrementBlockCoverageCounterIfEnabled_AstNode_ptr(
            this,
            &raw mut (*expr).base.base.base,
            source_range_kind::kContinuation,
        );
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), output_value);
    }

    pub unsafe fn BuildAwait(this: *mut Self, position: i32) {
        // Rather than HandlerTable::UNCAUGHT, async functions use
        // HandlerTable::ASYNC_AWAIT to communicate that top-level exceptions are
        // transformed into promise rejections. This is necessary to prevent emitting
        // multiple debug events for the same uncaught exception. There is no point
        // in the body of an async function where catch prediction is
        // HandlerTable::UNCAUGHT.
        {
            // Await(operand) and suspend.
            let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
            let await_intrinsic_id: Runtime_FunctionId = if IsAsyncGeneratorFunction(Self::function_kind(this)) {
                Runtime::kInlineAsyncGeneratorAwait
            } else {
                Runtime::kInlineAsyncFunctionAwait
            };
            let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
            BytecodeArrayBuilder::CallRuntime_RegisterList(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::MoveRegister(
                        Self::builder(this),
                        Self::generator_object(this),
                        args.op_index(0),
                    ),
                    args.op_index(1),
                ),
                await_intrinsic_id,
                args,
            );
        }
        Self::BuildSuspendPoint(this, position);
        let input = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let resume_mode = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        // Now dispatch on resume mode. The skip-allocation handshake is only set on
        // JS_GENERATOR_OBJECT_TYPE receivers, which never await.
        let mut resume_next = BytecodeLabel::new();
        BytecodeArrayBuilder::JumpIfTrue(
            BytecodeArrayBuilder::CompareReference(
                BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::CallRuntime_Register(
                            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), input),
                            Runtime::kInlineGeneratorGetResumeMode,
                            Self::generator_object(this),
                        ),
                        resume_mode,
                    ),
                    Smi::FromInt(JSGeneratorObject::kNext as i32),
                ),
                resume_mode,
            ),
            bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
            &raw mut resume_next,
        );
        // Resume with "throw" completion (rethrow the received value).
        // TODO(leszeks): Add a debug-only check that the accumulator is
        // JSGeneratorObject::kThrow.
        BytecodeArrayBuilder::ReThrow(BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), input));
        // Resume with next.
        BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut resume_next);
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), input);
    }

    pub unsafe fn VisitAwait(this: *mut Self, expr: *mut Await) {
        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), &raw mut (*expr).base.base);
        Self::VisitForAccumulatorValue(this, (*expr).base.expression());
        Self::BuildAwait(this, (*expr).base.base.base.position());
        Self::BuildIncrementBlockCoverageCounterIfEnabled_AstNode_ptr(
            this,
            &raw mut (*expr).base.base.base,
            source_range_kind::kContinuation,
        );
    }

    pub unsafe fn VisitThrow(this: *mut Self, expr: *mut Throw) {
        Self::AllocateBlockCoverageSlotIfEnabled(this, &raw mut (*expr).base.base, source_range_kind::kContinuation);
        Self::VisitForAccumulatorValue(this, (*expr).exception());
        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), expr as *mut Expression);
        BytecodeArrayBuilder::Throw(Self::builder(this));
    }

    pub unsafe fn VisitPropertyLoad(this: *mut Self, obj: Register, property: *mut Property) {
        if Property::is_optional_chain_link(property) {
            let right_range = Self::AllocateBlockCoverageSlotIfEnabled(
                this,
                &raw mut (*property).base.base,
                source_range_kind::kRight,
            );
            BytecodeArrayBuilder::JumpIfUndefinedOrNull(
                BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), obj),
                BytecodeLabels::New((*this).optional_chaining_null_labels_),
            );
            Self::BuildIncrementBlockCoverageCounterIfEnabled(this, right_range);
        }
        let property_kind = Property::GetAssignType(property);
        match property_kind {
            NON_PROPERTY => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            NAMED_PROPERTY => {
                BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                    Self::builder(this),
                    property as *mut Expression,
                );
                let name = Literal::AsRawPropertyName(AstNode::AsLiteral(Property::key(property) as *mut AstNode));
                Self::BuildLoadNamedProperty(this, Property::obj(property), obj, name);
            }
            KEYED_PROPERTY => 'switch: {
                if (*v8_flags.p()).private_field_bytecodes.to_bool() && Property::IsPrivateReference(property) {
                    BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                        Self::builder(this),
                        property as *mut Expression,
                    );
                    let var = VariableProxy::var(AstNode::AsVariableProxy(Property::key(property) as *mut AstNode));
                    let mut depth = BytecodeGenerator_ContextScope::ContextChainDepth(
                        Self::execution_context(this),
                        Variable::scope(var),
                    );
                    let context = BytecodeGenerator_ContextScope::Previous(Self::execution_context(this), depth);
                    let context_reg: Register;
                    if !context.is_null() {
                        context_reg = BytecodeGenerator_ContextScope::reg(context);
                        depth = 0;
                    } else {
                        context_reg = BytecodeGenerator_ContextScope::reg(Self::execution_context(this));
                    }
                    BytecodeArrayBuilder::GetPrivateField(
                        Self::builder(this),
                        context_reg,
                        Variable::index(var),
                        depth,
                        obj,
                        Self::feedback_index(this, FeedbackVectorSpec::AddKeyedLoadICSlot(Self::feedback_spec(this))),
                    );
                    break 'switch;
                }
                Self::VisitForAccumulatorValueAsPropertyKey(this, Property::key(property));
                BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                    Self::builder(this),
                    property as *mut Expression,
                );
                Self::BuildLoadKeyedProperty(
                    this,
                    obj,
                    FeedbackVectorSpec::AddKeyedLoadICSlot(Self::feedback_spec(this)),
                );
            }
            NAMED_SUPER_PROPERTY => {
                Self::VisitNamedSuperPropertyLoad(this, property, Register::invalid_value());
            }
            KEYED_SUPER_PROPERTY => {
                Self::VisitKeyedSuperPropertyLoad(this, property, Register::invalid_value());
            }
            PRIVATE_SETTER_ONLY => {
                Self::BuildPrivateBrandCheck(this, property, obj);
                Self::BuildInvalidPropertyAccess(this, message_template::kInvalidPrivateGetterAccess, property);
            }
            PRIVATE_GETTER_ONLY | PRIVATE_GETTER_AND_SETTER => {
                let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                let key = Self::VisitForRegisterValue(this, Property::key(property));
                Self::BuildPrivateBrandCheck(this, property, obj);
                Self::BuildPrivateGetterAccess(this, obj, key);
            }
            PRIVATE_METHOD => {
                Self::BuildPrivateBrandCheck(this, property, obj);
                // In the case of private methods, property->key() is the function to be
                // loaded (stored in a context slot), so load this directly.
                Self::VisitForAccumulatorValue(this, Property::key(property));
            }
            PRIVATE_DEBUG_DYNAMIC => {
                Self::BuildPrivateDebugDynamicGet(this, property, obj);
            }
            _ => {}
        }
    }

    pub unsafe fn BuildPrivateDebugDynamicGet(this: *mut Self, property: *mut Property, obj: Register) {
        let _scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
        let private_name = VariableProxy::var(AstNode::AsVariableProxy(Property::key(property) as *mut AstNode));
        BytecodeArrayBuilder::CallRuntime_RegisterList(
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                    BytecodeArrayBuilder::MoveRegister(Self::builder(this), obj, args.op_index(0)),
                    Variable::raw_name(private_name),
                ),
                args.op_index(1),
            ),
            Runtime::kGetPrivateMember,
            args,
        );
    }

    pub unsafe fn BuildPrivateDebugDynamicSet(
        this: *mut Self,
        property: *mut Property,
        obj: Register,
        value: Register,
    ) {
        let _scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 3);
        let private_name = VariableProxy::var(AstNode::AsVariableProxy(Property::key(property) as *mut AstNode));
        BytecodeArrayBuilder::CallRuntime_RegisterList(
            BytecodeArrayBuilder::MoveRegister(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                        BytecodeArrayBuilder::MoveRegister(Self::builder(this), obj, args.op_index(0)),
                        Variable::raw_name(private_name),
                    ),
                    args.op_index(1),
                ),
                value,
                args.op_index(2),
            ),
            Runtime::kSetPrivateMember,
            args,
        );
    }

    pub unsafe fn BuildPrivateDebugDynamicIn(
        this: *mut Self,
        private_name: *mut Variable,
        object_expression: *mut Expression,
    ) {
        Self::VisitForAccumulatorValue(this, object_expression);
        let _scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), object_expression);
        BytecodeArrayBuilder::CallRuntime_RegisterList(
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), args.op_index(0)),
                    Variable::raw_name(private_name),
                ),
                args.op_index(1),
            ),
            Runtime::kHasPrivateMember,
            args,
        );
        BytecodeGenerator_ExpressionResultScope::SetResultIsBoolean(Self::execution_result(this));
    }

    pub unsafe fn BuildPrivateGetterAccess(this: *mut Self, object: Register, accessor_pair: Register) {
        let _scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        let accessor = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 1);
        BytecodeArrayBuilder::CallProperty(
            BytecodeArrayBuilder::MoveRegister(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::CallRuntime_Register(
                        Self::builder(this),
                        Runtime::kLoadPrivateGetter,
                        accessor_pair,
                    ),
                    accessor,
                ),
                object,
                args.op_index(0),
            ),
            accessor,
            args,
            Self::feedback_index(this, FeedbackVectorSpec::AddCallICSlot(Self::feedback_spec(this))),
        );
    }

    pub unsafe fn BuildPrivateSetterAccess(
        this: *mut Self,
        object: Register,
        accessor_pair: Register,
        value: Register,
    ) {
        let _scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        let accessor = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
        BytecodeArrayBuilder::CallProperty(
            BytecodeArrayBuilder::MoveRegister(
                BytecodeArrayBuilder::MoveRegister(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::CallRuntime_Register(
                            Self::builder(this),
                            Runtime::kLoadPrivateSetter,
                            accessor_pair,
                        ),
                        accessor,
                    ),
                    object,
                    args.op_index(0),
                ),
                value,
                args.op_index(1),
            ),
            accessor,
            args,
            Self::feedback_index(this, FeedbackVectorSpec::AddCallICSlot(Self::feedback_spec(this))),
        );
    }

    pub unsafe fn BuildPrivateMethodIn(
        this: *mut Self,
        private_name: *mut Variable,
        object_expression: *mut Expression,
    ) {
        let scope = Scope::AsClassScope(Variable::scope(private_name));
        if Variable::is_static(private_name) {
            // For static private methods, "#privatemethod in ..." only returns true for
            // the class constructor.
            if ClassScope::class_variable(scope).is_null() {
                // Can only happen via the debugger. See comment in
                // BuildPrivateBrandCheck.
                let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
                BytecodeArrayBuilder::Throw(BytecodeArrayBuilder::CallRuntime_RegisterList(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                                BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                                    Self::builder(this),
                                    Smi::internal_FromEnum_T_92_7a213(
                                        message_template::kInvalidUnusedPrivateStaticMethodAccessedByDebugger,
                                    ),
                                ),
                                args.op_index(0),
                            ),
                            Variable::raw_name(private_name),
                        ),
                        args.op_index(1),
                    ),
                    Runtime::kNewError,
                    args,
                ));
            } else {
                Self::VisitForAccumulatorValue(this, object_expression);
                let object = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), object);
                let mut is_object = BytecodeLabel::new();
                BytecodeArrayBuilder::JumpIfJSReceiver(Self::builder(this), &raw mut is_object);
                let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 3);
                BytecodeArrayBuilder::Throw(BytecodeArrayBuilder::CallRuntime_RegisterList(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                                BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                                        Self::builder(this),
                                        args.op_index(2),
                                    ),
                                    Smi::internal_FromEnum_T_92_7a213(message_template::kInvalidInOperatorUse),
                                ),
                                args.op_index(0),
                            ),
                            Variable::raw_name(private_name),
                        ),
                        args.op_index(1),
                    ),
                    Runtime::kNewTypeError,
                    args,
                ));
                BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut is_object);
                Self::BuildVariableLoadForAccumulatorValue(
                    this,
                    ClassScope::class_variable(scope),
                    hole_check_mode::kElided,
                    typeof_mode::kNotInside,
                );
                BytecodeArrayBuilder::CompareReference(Self::builder(this), object);
            }
        } else {
            Self::BuildVariableLoadForAccumulatorValue(
                this,
                ClassScope::brand(scope),
                hole_check_mode::kElided,
                typeof_mode::kNotInside,
            );
            let brand = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), brand);
            Self::VisitForAccumulatorValue(this, object_expression);
            BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), object_expression);
            let slot = FeedbackVectorSpec::AddKeyedHasICSlot(Self::feedback_spec(this));
            BytecodeArrayBuilder::CompareOperation(
                Self::builder(this),
                Token::kIn,
                brand,
                Self::feedback_index(this, slot),
            );
            BytecodeGenerator_ExpressionResultScope::SetResultIsBoolean(Self::execution_result(this));
        }
    }

    pub unsafe fn BuildPrivateBrandCheck(this: *mut Self, property: *mut Property, object: Register) {
        let private_name = VariableProxy::var(AstNode::AsVariableProxy(Property::key(property) as *mut AstNode));
        let scope = Scope::AsClassScope(Variable::scope(private_name));
        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), property as *mut Expression);
        if Variable::is_static(private_name) {
            // For static private methods, the only valid receiver is the class.
            // Load the class constructor.
            if ClassScope::class_variable(scope).is_null() {
                // If the static private method has not been used used in source
                // code (either explicitly or through the presence of eval), but is
                // accessed by the debugger at runtime, reference to the class variable
                // is not available since it was not be context-allocated. Therefore we
                // can't build a branch check, and throw an ReferenceError as if the
                // method was optimized away.
                // TODO(joyee): get a reference to the class constructor through
                // something other than scope->class_variable() in this scenario.
                let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
                BytecodeArrayBuilder::Throw(BytecodeArrayBuilder::CallRuntime_RegisterList(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                                BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                                    Self::builder(this),
                                    Smi::internal_FromEnum_T_92_7a213(
                                        message_template::kInvalidUnusedPrivateStaticMethodAccessedByDebugger,
                                    ),
                                ),
                                args.op_index(0),
                            ),
                            Variable::raw_name(private_name),
                        ),
                        args.op_index(1),
                    ),
                    Runtime::kNewError,
                    args,
                ));
            } else {
                Self::BuildVariableLoadForAccumulatorValue(
                    this,
                    ClassScope::class_variable(scope),
                    hole_check_mode::kElided,
                    typeof_mode::kNotInside,
                );
                let mut return_check = BytecodeLabel::new();
                BytecodeArrayBuilder::JumpIfTrue(
                    BytecodeArrayBuilder::CompareReference(Self::builder(this), object),
                    bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
                    &raw mut return_check,
                );
                let name = Variable::raw_name(ClassScope::class_variable(scope));
                let _register_scope_2 = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
                BytecodeArrayBuilder::Throw(BytecodeArrayBuilder::CallRuntime_RegisterList(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                                BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                                    Self::builder(this),
                                    Smi::internal_FromEnum_T_92_7a213(message_template::kInvalidPrivateBrandStatic),
                                ),
                                args.op_index(0),
                            ),
                            name,
                        ),
                        args.op_index(1),
                    ),
                    Runtime::kNewTypeError,
                    args,
                ));
                BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut return_check);
            }
        } else {
            Self::BuildVariableLoadForAccumulatorValue(
                this,
                ClassScope::brand(scope),
                hole_check_mode::kElided,
                typeof_mode::kNotInside,
            );
            BytecodeArrayBuilder::LoadKeyedProperty(
                Self::builder(this),
                object,
                Self::feedback_index(this, FeedbackVectorSpec::AddKeyedLoadICSlot(Self::feedback_spec(this))),
            );
        }
    }

    pub unsafe fn VisitPropertyLoadForRegister(
        this: *mut Self,
        obj: Register,
        expr: *mut Property,
        destination: Register,
    ) {
        rt::local!(result_scope, BytecodeGenerator_ValueResultScope);
        BytecodeGenerator_ValueResultScope::ctor(result_scope, this);
        let _result_scope = rt::guard(result_scope);
        Self::VisitPropertyLoad(this, obj, expr);
        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), destination);
    }

    /// Visit a named super property load. The optional
    /// |opt_receiver_out| register will have the receiver stored to it
    /// if it's a valid register. The loaded value is placed in the
    /// accumulator.
    pub unsafe fn VisitNamedSuperPropertyLoad(this: *mut Self, property: *mut Property, opt_receiver_out: Register) {
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        if (*v8_flags.p()).super_ic.to_bool() {
            let receiver = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            Self::BuildThisVariableLoad(this);
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), receiver);
            Self::BuildVariableLoad(
                this,
                VariableProxy::var(
                    (*AstNode::AsSuperPropertyReference(Property::obj(property) as *mut AstNode)).home_object(),
                ),
                hole_check_mode::kElided,
                typeof_mode::kNotInside,
            );
            BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                Self::builder(this),
                property as *mut Expression,
            );
            let name = Literal::AsRawPropertyName(AstNode::AsLiteral(Property::key(property) as *mut AstNode));
            let slot = Self::GetCachedLoadSuperICSlot(this, name);
            BytecodeArrayBuilder::LoadNamedPropertyFromSuper(
                Self::builder(this),
                receiver,
                name,
                Self::feedback_index(this, slot),
            );
            if opt_receiver_out.is_valid() {
                BytecodeArrayBuilder::MoveRegister(Self::builder(this), receiver, opt_receiver_out);
            }
        } else {
            let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 3);
            Self::BuildThisVariableLoad(this);
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), args.op_index(0));
            Self::BuildVariableLoad(
                this,
                VariableProxy::var(
                    (*AstNode::AsSuperPropertyReference(Property::obj(property) as *mut AstNode)).home_object(),
                ),
                hole_check_mode::kElided,
                typeof_mode::kNotInside,
            );
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), args.op_index(1));
            BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                Self::builder(this),
                property as *mut Expression,
            );
            BytecodeArrayBuilder::CallRuntime_RegisterList(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                        Self::builder(this),
                        Literal::AsRawPropertyName(AstNode::AsLiteral(Property::key(property) as *mut AstNode)),
                    ),
                    args.op_index(2),
                ),
                Runtime::kLoadFromSuper,
                args,
            );
            if opt_receiver_out.is_valid() {
                BytecodeArrayBuilder::MoveRegister(Self::builder(this), args.op_index(0), opt_receiver_out);
            }
        }
    }

    /// Visit a keyed super property load. The optional
    /// |opt_receiver_out| register will have the receiver stored to it
    /// if it's a valid register. The loaded value is placed in the
    /// accumulator.
    pub unsafe fn VisitKeyedSuperPropertyLoad(this: *mut Self, property: *mut Property, opt_receiver_out: Register) {
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 3);
        Self::BuildThisVariableLoad(this);
        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), args.op_index(0));
        Self::BuildVariableLoad(
            this,
            VariableProxy::var(
                (*AstNode::AsSuperPropertyReference(Property::obj(property) as *mut AstNode)).home_object(),
            ),
            hole_check_mode::kElided,
            typeof_mode::kNotInside,
        );
        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), args.op_index(1));
        Self::VisitForRegisterValue_Register(this, Property::key(property), args.op_index(2));
        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), property as *mut Expression);
        BytecodeArrayBuilder::CallRuntime_RegisterList(Self::builder(this), Runtime::kLoadKeyedFromSuper, args);
        if opt_receiver_out.is_valid() {
            BytecodeArrayBuilder::MoveRegister(Self::builder(this), args.op_index(0), opt_receiver_out);
        }
    }

    pub unsafe fn BuildOptionalChain_Lambda(
        this: *mut Self,
        expression_func: BytecodeGenerator_VisitOptionalChain_Lambda,
    ) {
        Self::interpreter_BuildOptionalChain_Lambda_Lambda_Lambda_Lambda_6913_c2f1f(
            this,
            expression_func,
            BytecodeGenerator_BuildOptionalChain_Lambda_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_BuildOptionalChain_Lambda_Lambda {
    pub this_: *mut BytecodeGenerator,
}

impl BytecodeGenerator_BuildOptionalChain_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeArrayBuilder::LoadUndefined(BytecodeGenerator::builder((*this).this_));
    }
}

impl BytecodeGenerator {
    pub unsafe fn interpreter_BuildOptionalChain_Lambda_Lambda_Lambda_Lambda_6913_c2f1f(
        this: *mut Self,
        expression_func: BytecodeGenerator_VisitOptionalChain_Lambda,
        else_func: BytecodeGenerator_BuildOptionalChain_Lambda_Lambda,
    ) {
        let mut done = BytecodeLabel::new();
        rt::local!(label_scope, BytecodeGenerator_OptionalChainNullLabelScope);
        BytecodeGenerator_OptionalChainNullLabelScope::ctor(label_scope, this);
        let _label_scope = rt::guard(label_scope);
        BytecodeGenerator_VisitOptionalChain_Lambda::call(&raw const expression_func);
        BytecodeArrayBuilder::Jump(Self::builder(this), &raw mut done);
        BytecodeLabels::Bind(BytecodeGenerator_OptionalChainNullLabelScope::labels(label_scope), Self::builder(this));
        BytecodeGenerator_BuildOptionalChain_Lambda_Lambda::call(&raw const else_func);
        BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut done);
    }

    pub unsafe fn interpreter_BuildOptionalChain_Lambda_Lambda_Lambda_Lambda_6913_e7103(
        this: *mut Self,
        expression_func: BytecodeGenerator_VisitCall_Lambda_7072,
        else_func: BytecodeGenerator_VisitCall_Lambda_7076,
    ) {
        let mut done = BytecodeLabel::new();
        rt::local!(label_scope, BytecodeGenerator_OptionalChainNullLabelScope);
        BytecodeGenerator_OptionalChainNullLabelScope::ctor(label_scope, this);
        let _label_scope = rt::guard(label_scope);
        BytecodeGenerator_VisitCall_Lambda_7072::call(&raw const expression_func);
        BytecodeArrayBuilder::Jump(Self::builder(this), &raw mut done);
        BytecodeLabels::Bind(BytecodeGenerator_OptionalChainNullLabelScope::labels(label_scope), Self::builder(this));
        BytecodeGenerator_VisitCall_Lambda_7076::call(&raw const else_func);
        BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut done);
    }

    pub unsafe fn VisitOptionalChain(this: *mut Self, mut expr: *mut OptionalChain) {
        Self::BuildOptionalChain_Lambda(
            this,
            BytecodeGenerator_VisitOptionalChain_Lambda { this_: this, expr: &raw mut expr },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_VisitOptionalChain_Lambda {
    pub this_: *mut BytecodeGenerator,
    pub expr: *mut *mut OptionalChain,
}

impl BytecodeGenerator_VisitOptionalChain_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeGenerator::VisitForAccumulatorValue((*this).this_, (**(*this).expr).expression());
    }
}

impl BytecodeGenerator {
    pub unsafe fn VisitProperty(this: *mut Self, expr: *mut Property) {
        let property_kind = Property::GetAssignType(expr);
        if property_kind != NAMED_SUPER_PROPERTY && property_kind != KEYED_SUPER_PROPERTY {
            let obj = Self::VisitForRegisterValue(this, Property::obj(expr));
            Self::VisitPropertyLoad(this, obj, expr);
        } else {
            Self::VisitPropertyLoad(this, Register::invalid_value(), expr);
        }
    }

    /// Visit the arguments expressions in |args| and store them in |args_regs|,
    /// growing |args_regs| for each argument visited.
    pub unsafe fn VisitArguments(this: *mut Self, args: *const ZoneList<*mut Expression>, arg_regs: *mut RegisterList) {
        // Visit arguments.
        BytecodeArrayBuilder::UpdateMaxArguments(Self::builder(this), ZoneList::<*mut Expression>::length(args));
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(args) {
            Self::VisitAndPushIntoRegisterList(this, *ZoneList::<*mut Expression>::at(args, i), arg_regs);
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn VisitCall(this: *mut Self, mut expr: *mut Call) {
        let callee_expr = CallBase::expression(expr as *const CallBase);
        let call_type = Call::GetCallType(expr);
        if call_type == Call::SUPER_CALL {
            Self::VisitCallSuper(this, expr);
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
        let spread_position = CallBase::spread_position(expr as *const CallBase);
        let eval_with_final_spread = spread_position == CallBase::kHasFinalSpread
            && Call::is_possibly_eval(expr)
            && ZoneList::<*mut Expression>::length(CallBase::arguments(expr as *const CallBase)) > 0;
        let use_reflect_apply = spread_position == CallBase::kHasNonFinalSpread || eval_with_final_spread;
        // Grow the args list as we visit receiver / arguments to avoid allocating all
        // the registers up-front. Otherwise these registers are unavailable during
        // receiver / argument visiting and we can end up with memory leaks due to
        // registers keeping objects alive.
        let mut args = BytecodeRegisterAllocator::NewGrowableRegisterList(Self::register_allocator(this));
        // The callee is the first register in args for ease of calling %reflect_apply
        // if we have a non-final spread. For all other cases it is popped from args
        // before emitting the call below.
        let callee = BytecodeRegisterAllocator::GrowRegisterList(Self::register_allocator(this), &raw mut args);
        let mut implicit_undefined_receiver = false;
        // TODO(petermarshall): We have a lot of call bytecodes that are very similar,
        // see if we can reduce the number by adding a separate argument which
        // specifies the call type (e.g., property, spread, tailcall, etc.).

        // Prepare the callee and the receiver to the function call. This depends on
        // the semantics of the underlying call type.
        match call_type {
            Call::NAMED_PROPERTY_CALL | Call::KEYED_PROPERTY_CALL | Call::PRIVATE_CALL => {
                let mut property = AstNode::AsProperty(callee_expr as *mut AstNode);
                Self::VisitAndPushIntoRegisterList(this, Property::obj(property), &raw mut args);
                Self::VisitPropertyLoadForRegister(this, args.last_register(), property, callee);
            }
            Call::GLOBAL_CALL => {
                // Receiver is undefined for global calls.
                if spread_position == CallBase::kNoSpread {
                    implicit_undefined_receiver = true;
                } else {
                    // TODO(leszeks): There's no special bytecode for tail calls or spread
                    // calls with an undefined receiver, so just push undefined ourselves.
                    Self::BuildPushUndefinedIntoRegisterList(this, &raw mut args);
                }
                // Load callee as a global variable.
                let proxy = AstNode::AsVariableProxy(callee_expr as *mut AstNode);
                Self::BuildVariableLoadForAccumulatorValue(
                    this,
                    VariableProxy::var(proxy),
                    VariableProxy::hole_check_mode(proxy),
                    typeof_mode::kNotInside,
                );
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), callee);
            }
            Call::WITH_CALL => {
                let receiver =
                    BytecodeRegisterAllocator::GrowRegisterList(Self::register_allocator(this), &raw mut args);
                {
                    let _inner_register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                    let name = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                    // Call %LoadLookupSlotForCall to get the callee and receiver.
                    let result_pair = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
                    let variable = VariableProxy::var(AstNode::AsVariableProxy(callee_expr as *mut AstNode));
                    BytecodeArrayBuilder::MoveRegister(
                        BytecodeArrayBuilder::MoveRegister(
                            BytecodeArrayBuilder::CallRuntimeForPair(
                                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                                    BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                                        Self::builder(this),
                                        Variable::raw_name(variable),
                                    ),
                                    name,
                                ),
                                Runtime::kLoadLookupSlotForCall,
                                name,
                                result_pair,
                            ),
                            result_pair.op_index(0),
                            callee,
                        ),
                        result_pair.op_index(1),
                        receiver,
                    );
                }
            }
            Call::OTHER_CALL => {
                // Receiver is undefined for other calls.
                if spread_position == CallBase::kNoSpread {
                    implicit_undefined_receiver = true;
                } else {
                    // TODO(leszeks): There's no special bytecode for tail calls or spread
                    // calls with an undefined receiver, so just push undefined ourselves.
                    Self::BuildPushUndefinedIntoRegisterList(this, &raw mut args);
                }
                Self::VisitForRegisterValue_Register(this, callee_expr, callee);
            }
            Call::NAMED_SUPER_PROPERTY_CALL => {
                let receiver =
                    BytecodeRegisterAllocator::GrowRegisterList(Self::register_allocator(this), &raw mut args);
                let mut property = AstNode::AsProperty(callee_expr as *mut AstNode);
                Self::VisitNamedSuperPropertyLoad(this, property, receiver);
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), callee);
            }
            Call::KEYED_SUPER_PROPERTY_CALL => {
                let receiver =
                    BytecodeRegisterAllocator::GrowRegisterList(Self::register_allocator(this), &raw mut args);
                let mut property = AstNode::AsProperty(callee_expr as *mut AstNode);
                Self::VisitKeyedSuperPropertyLoad(this, property, receiver);
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), callee);
            }
            Call::NAMED_OPTIONAL_CHAIN_PROPERTY_CALL
            | Call::KEYED_OPTIONAL_CHAIN_PROPERTY_CALL
            | Call::PRIVATE_OPTIONAL_CHAIN_CALL => {
                let chain = AstNode::AsOptionalChain(callee_expr as *mut AstNode);
                let mut property = AstNode::AsProperty((*chain).expression() as *mut AstNode);
                Self::interpreter_BuildOptionalChain_Lambda_Lambda_Lambda_Lambda_6913_e7103(
                    this,
                    BytecodeGenerator_VisitCall_Lambda_7072 {
                        this_: this,
                        property: &raw mut property,
                        args: &raw mut args,
                    },
                    BytecodeGenerator_VisitCall_Lambda_7076 { this_: this, args: &raw mut args },
                );
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), callee);
            }
            Call::SUPER_CALL => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        if Call::is_optional_chain_link(expr) {
            let right_range = Self::AllocateBlockCoverageSlotIfEnabled(
                this,
                &raw mut (*expr).base.base.base,
                source_range_kind::kRight,
            );
            BytecodeArrayBuilder::JumpIfUndefinedOrNull(
                BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), callee),
                BytecodeLabels::New((*this).optional_chaining_null_labels_),
            );
            Self::BuildIncrementBlockCoverageCounterIfEnabled(this, right_range);
        }
        let mut receiver_arg_count: i32 = -1;
        if use_reflect_apply {
            // If we're building %reflect_apply, build the array literal and put it in
            // the 3rd argument.
            Self::BuildCreateArrayLiteral(
                this,
                CallBase::arguments(expr as *const CallBase),
                std::ptr::null_mut::<ArrayLiteral>(),
            );
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                Self::builder(this),
                BytecodeRegisterAllocator::GrowRegisterList(Self::register_allocator(this), &raw mut args),
            );
        } else {
            // If we're not building %reflect_apply and don't need to build an array
            // literal, pop the callee and evaluate all arguments to the function call
            // and store in sequential args registers.
            args = args.PopLeft();
            Self::VisitArguments(this, CallBase::arguments(expr as *const CallBase), &raw mut args);
            receiver_arg_count = if implicit_undefined_receiver { 0 } else { 1 };
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                receiver_arg_count
                    .wrapping_add(ZoneList::<*mut Expression>::length(CallBase::arguments(expr as *const CallBase))),
                args.register_count(),
            );
            rt::check!(_cmp, V8_Fatal, c"receiver_arg_count + expr->arguments()->length() == args.register_count()");
        }
        // Resolve callee for a potential direct eval call. This block will mutate the
        // callee value.
        if Call::is_possibly_eval(expr)
            && ZoneList::<*mut Expression>::length(CallBase::arguments(expr as *const CallBase)) > 0
        {
            let _inner_register_scope_2 = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
            let runtime_call_args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 6);
            // Set up arguments for ResolvePossiblyDirectEval by copying callee, source
            // strings and function closure, and loading language and
            // position.

            // Move the first arg.
            if use_reflect_apply {
                let feedback_slot_index =
                    Self::feedback_index(this, FeedbackVectorSpec::AddKeyedLoadICSlot(Self::feedback_spec(this)));
                let args_array = args.op_index(2);
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::LoadKeyedProperty(
                        BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(Self::builder(this), Smi::FromInt(0)),
                        args_array,
                        feedback_slot_index,
                    ),
                    runtime_call_args.op_index(1),
                );
            } else {
                BytecodeArrayBuilder::MoveRegister(
                    Self::builder(this),
                    args.op_index(receiver_arg_count as usize),
                    runtime_call_args.op_index(1),
                );
            }
            let mut scope_with_context = Self::current_scope(this);
            let mut private_name_lookup_skips_outer_class = false;
            if !Scope::NeedsContext(scope_with_context) {
                private_name_lookup_skips_outer_class =
                    Scope::private_name_lookup_skips_outer_class(scope_with_context);
                scope_with_context = Scope::GetOuterScopeWithContext(scope_with_context);
            } else if Scope::is_class_scope(scope_with_context) {
                private_name_lookup_skips_outer_class =
                    ClassScope::IsParsingHeritage(Scope::AsClassScope(scope_with_context));
            }
            if !scope_with_context.is_null()
                && Scope::IsOuterScopeUpToClosureScopeOf(scope_with_context, Self::current_scope(this))
            {
                ZoneVector_pair_Call_ptr_Scope_ptr::emplace_back_T(
                    &raw mut (*this).eval_calls_,
                    &raw mut expr,
                    &raw mut scope_with_context,
                );
            }
            let eval_flags = ResolveEvalFlags::Encode(Self::language_mode(this), private_name_lookup_skips_outer_class);
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                                BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                                    BytecodeArrayBuilder::MoveRegister(
                                        BytecodeArrayBuilder::MoveRegister(
                                            Self::builder(this),
                                            callee,
                                            runtime_call_args.op_index(0),
                                        ),
                                        Register::function_closure(),
                                        runtime_call_args.op_index(2),
                                    ),
                                    Smi::FromInt(eval_flags),
                                ),
                                runtime_call_args.op_index(3),
                            ),
                            Smi::FromInt(Call::eval_scope_info_index(expr) as i32),
                        ),
                        runtime_call_args.op_index(4),
                    ),
                    Smi::FromInt((*expr).base.base.base.position()),
                ),
                runtime_call_args.op_index(5),
            );
            // Call ResolvePossiblyDirectEval and modify the callee.
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::CallRuntime_RegisterList(
                    Self::builder(this),
                    Runtime::kResolvePossiblyDirectEval,
                    runtime_call_args,
                ),
                callee,
            );
        }
        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), &raw mut (*expr).base.base);
        if use_reflect_apply {
            BytecodeArrayBuilder::CallJSRuntime(Self::builder(this), Context::REFLECT_APPLY_INDEX as i32, args);
        } else if spread_position == CallBase::kHasFinalSpread {
            BytecodeArrayBuilder::CallWithSpread(
                Self::builder(this),
                callee,
                args,
                Self::feedback_index(this, FeedbackVectorSpec::AddCallICSlot(Self::feedback_spec(this))),
            );
        } else if call_type == Call::NAMED_PROPERTY_CALL || call_type == Call::KEYED_PROPERTY_CALL {
            BytecodeArrayBuilder::CallProperty(
                Self::builder(this),
                callee,
                args,
                Self::feedback_index(this, FeedbackVectorSpec::AddCallICSlot(Self::feedback_spec(this))),
            );
        } else if implicit_undefined_receiver {
            BytecodeArrayBuilder::CallUndefinedReceiver(
                Self::builder(this),
                callee,
                args,
                Self::feedback_index(this, FeedbackVectorSpec::AddCallICSlot(Self::feedback_spec(this))),
            );
        } else {
            BytecodeArrayBuilder::CallAnyReceiver(
                Self::builder(this),
                callee,
                args,
                Self::feedback_index(this, FeedbackVectorSpec::AddCallICSlot(Self::feedback_spec(this))),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_VisitCall_Lambda_7072 {
    pub this_: *mut BytecodeGenerator,
    pub property: *mut *mut Property,
    pub args: *mut RegisterList,
}

impl BytecodeGenerator_VisitCall_Lambda_7072 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeGenerator::VisitAndPushIntoRegisterList((*this).this_, Property::obj(*(*this).property), (*this).args);
        BytecodeGenerator::VisitPropertyLoad((*this).this_, (*(*this).args).last_register(), *(*this).property);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_VisitCall_Lambda_7076 {
    pub this_: *mut BytecodeGenerator,
    pub args: *mut RegisterList,
}

impl BytecodeGenerator_VisitCall_Lambda_7076 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeArrayBuilder::StoreAccumulatorInRegister(
            BytecodeArrayBuilder::LoadUndefined(BytecodeGenerator::builder((*this).this_)),
            (*(*this).args).last_register(),
        );
    }
}

impl BytecodeGenerator {
    pub unsafe fn VisitCallSuper(this: *mut Self, expr: *mut Call) {
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        let super_ = AstNode::AsSuperCallReference(CallBase::expression(expr as *const CallBase) as *mut AstNode);
        let args = CallBase::arguments(expr as *const CallBase);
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
        let spread_position = CallBase::spread_position(expr as *const CallBase);
        // Prepare the constructor to the super call.
        let this_function =
            Self::VisitForRegisterValue(this, SuperCallReference::this_function_var(super_) as *mut Expression);
        // This register will initially hold the constructor, then afterward it will
        // hold the instance -- the lifetimes of the two don't need to overlap, and
        // this way FindNonDefaultConstructorOrConstruct can choose to write either
        // the instance or the constructor into the same register.
        let constructor_then_instance = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let mut super_ctor_call_done = BytecodeLabel::new();
        if spread_position == CallBase::kHasNonFinalSpread {
            let _inner_register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
            let mut construct_args = RegisterList::new_Register(constructor_then_instance);
            let constructor = &raw const constructor_then_instance;
            // Generate the array containing all arguments.
            Self::BuildCreateArrayLiteral(this, args, std::ptr::null_mut::<ArrayLiteral>());
            let args_array =
                BytecodeRegisterAllocator::GrowRegisterList(Self::register_allocator(this), &raw mut construct_args);
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), args_array);
            let new_target =
                BytecodeRegisterAllocator::GrowRegisterList(Self::register_allocator(this), &raw mut construct_args);
            Self::VisitForRegisterValue_Register(
                this,
                SuperCallReference::new_target_var(super_) as *mut Expression,
                new_target,
            );
            Self::BuildGetAndCheckSuperConstructor(
                this,
                this_function,
                new_target,
                *constructor,
                &raw mut super_ctor_call_done,
            );
            // Now pass that array to %reflect_construct.
            BytecodeArrayBuilder::CallJSRuntime(
                Self::builder(this),
                Context::REFLECT_CONSTRUCT_INDEX as i32,
                construct_args,
            );
        } else {
            let _inner_register_scope_2 = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
            let mut args_regs = BytecodeRegisterAllocator::NewGrowableRegisterList(Self::register_allocator(this));
            Self::VisitArguments(this, args, &raw mut args_regs);
            // The new target is loaded into the new_target register from the
            // {new.target} variable.
            let new_target = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            Self::VisitForRegisterValue_Register(
                this,
                SuperCallReference::new_target_var(super_) as *mut Expression,
                new_target,
            );
            let constructor = &raw const constructor_then_instance;
            Self::BuildGetAndCheckSuperConstructor(
                this,
                this_function,
                new_target,
                *constructor,
                &raw mut super_ctor_call_done,
            );
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), new_target);
            BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), &raw mut (*expr).base.base);
            let feedback_slot_index =
                Self::feedback_index(this, FeedbackVectorSpec::AddCallICSlot(Self::feedback_spec(this)));
            if spread_position == CallBase::kHasFinalSpread {
                BytecodeArrayBuilder::ConstructWithSpread(
                    Self::builder(this),
                    *constructor,
                    args_regs,
                    feedback_slot_index,
                );
            } else {
                // Call construct.
                // TODO(turbofan): For now we do gather feedback on super constructor
                // calls, utilizing the existing machinery to inline the actual call
                // target and the JSCreate for the implicit receiver allocation. This
                // is not an ideal solution for super constructor calls, but it gets
                // the job done for now. In the long run we might want to revisit this
                // and come up with a better way.
                BytecodeArrayBuilder::Construct(Self::builder(this), *constructor, args_regs, feedback_slot_index);
            }
        }
        // From here onwards, constructor_then_instance will hold the instance.
        let instance = &raw const constructor_then_instance;
        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), *instance);
        BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut super_ctor_call_done);
        Self::BuildInstanceInitializationAfterSuperCall(this, this_function, *instance);
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), *instance);
    }

    pub unsafe fn BuildInstanceInitializationAfterSuperCall(
        this: *mut Self,
        this_function: Register,
        instance: Register,
    ) {
        // Explicit calls to the super constructor using super() perform an
        // implicit binding assignment to the 'this' variable.
        //
        // Default constructors don't need have to do the assignment because
        // 'this' isn't accessed in default constructors.
        if !IsDefaultConstructor(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(this)))) {
            let var = DeclarationScope::receiver(Scope::GetReceiverScope(Self::closure_scope(this) as *mut Scope));
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), instance);
            Self::BuildVariableAssignment(
                this,
                var,
                Token::kInit,
                hole_check_mode::kRequired,
                lookup_hoisting_mode::kNormal,
            );
        }
        // The constructor scope always needs ScopeInfo, so we are certain that
        // the first constructor scope found in the outer scope chain is the
        // scope that we are looking for for this super() call.
        // Note that this doesn't necessarily mean that the constructor needs
        // a context, if it doesn't this would get handled specially in
        // BuildPrivateBrandInitialization().
        let constructor_scope =
            Scope::GetConstructorScope(UnoptimizedCompilationInfo::scope(Self::info(this)) as *mut Scope);
        // We can rely on the class_scope_has_private_brand bit to tell if the
        // constructor needs private brand initialization, and if that's
        // the case we are certain that its outer class scope requires a context to
        // keep the brand variable, so we can just get the brand variable
        // from the outer scope.
        if DeclarationScope::class_scope_has_private_brand(constructor_scope) {
            let class_scope = Scope::AsClassScope(Scope::outer_scope(constructor_scope as *const Scope));
            let brand = ClassScope::brand(class_scope);
            Self::BuildPrivateBrandInitialization(this, instance, brand);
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
        if FunctionLiteral::requires_instance_members_initializer(UnoptimizedCompilationInfo::literal(Self::info(this)))
            || !IsDerivedConstructor(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(this))))
        {
            Self::BuildInstanceMemberInitialization(this, this_function, instance);
        }
    }

    pub unsafe fn BuildGetAndCheckSuperConstructor(
        this: *mut Self,
        this_function: Register,
        new_target: Register,
        constructor: Register,
        super_ctor_call_done: *mut BytecodeLabel,
    ) {
        let omit_super_ctor = (*v8_flags.p()).omit_default_ctors.to_bool()
            && IsDerivedConstructor(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(this))));
        if omit_super_ctor {
            Self::BuildSuperCallOptimization(this, this_function, new_target, constructor, super_ctor_call_done);
        } else {
            BytecodeArrayBuilder::GetSuperConstructor(
                BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), this_function),
                constructor,
            );
        }
        // Check if the constructor is in fact a constructor.
        BytecodeArrayBuilder::ThrowIfNotSuperConstructor(Self::builder(this), constructor);
    }

    pub unsafe fn BuildSuperCallOptimization(
        this: *mut Self,
        this_function: Register,
        new_target: Register,
        constructor_then_instance: Register,
        super_ctor_call_done: *mut BytecodeLabel,
    ) {
        let output = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
        BytecodeArrayBuilder::FindNonDefaultConstructorOrConstruct(
            Self::builder(this),
            this_function,
            new_target,
            output,
        );
        BytecodeArrayBuilder::MoveRegister(Self::builder(this), output.op_index(1), constructor_then_instance);
        BytecodeArrayBuilder::JumpIfTrue(
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), output.op_index(0)),
            bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
            super_ctor_call_done,
        );
    }

    pub unsafe fn VisitCallNew(this: *mut Self, expr: *mut CallNew) {
        let mut args = BytecodeRegisterAllocator::NewGrowableRegisterList(Self::register_allocator(this));
        // Load the constructor. It's in the first register in args for ease of
        // calling %reflect_construct if we have a non-final spread. For all other
        // cases it is popped before emitting the construct below.
        Self::VisitAndPushIntoRegisterList(this, CallBase::expression(expr as *const CallBase), &raw mut args);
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
        let spread_position = CallBase::spread_position(expr as *const CallBase);
        if spread_position == CallBase::kHasNonFinalSpread {
            Self::BuildCreateArrayLiteral(
                this,
                CallBase::arguments(expr as *const CallBase),
                std::ptr::null_mut::<ArrayLiteral>(),
            );
            BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), &raw mut (*expr).base.base);
            BytecodeArrayBuilder::CallJSRuntime(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    Self::builder(this),
                    BytecodeRegisterAllocator::GrowRegisterList(Self::register_allocator(this), &raw mut args),
                ),
                Context::REFLECT_CONSTRUCT_INDEX as i32,
                args,
            );
            return;
        }
        let constructor = args.first_register();
        args = args.PopLeft();
        Self::VisitArguments(this, CallBase::arguments(expr as *const CallBase), &raw mut args);
        // The accumulator holds new target which is the same as the
        // constructor for CallNew.
        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), &raw mut (*expr).base.base);
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), constructor);
        let feedback_slot_index =
            Self::feedback_index(this, FeedbackVectorSpec::AddCallICSlot(Self::feedback_spec(this)));
        if spread_position == CallBase::kHasFinalSpread {
            BytecodeArrayBuilder::ConstructWithSpread(Self::builder(this), constructor, args, feedback_slot_index);
        } else {
            BytecodeArrayBuilder::Construct(Self::builder(this), constructor, args, feedback_slot_index);
        }
    }

    pub unsafe fn VisitSuperCallForwardArgs(this: *mut Self, expr: *mut SuperCallForwardArgs) {
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        let super_ = (*expr).expression();
        let this_function =
            Self::VisitForRegisterValue(this, SuperCallReference::this_function_var(super_) as *mut Expression);
        let new_target =
            Self::VisitForRegisterValue(this, SuperCallReference::new_target_var(super_) as *mut Expression);
        // This register initially holds the constructor, then the instance.
        let constructor_then_instance = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let mut super_ctor_call_done = BytecodeLabel::new();
        let constructor = &raw const constructor_then_instance;
        Self::BuildGetAndCheckSuperConstructor(
            this,
            this_function,
            new_target,
            *constructor,
            &raw mut super_ctor_call_done,
        );
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), new_target);
        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), expr as *mut Expression);
        let feedback_slot_index =
            Self::feedback_index(this, FeedbackVectorSpec::AddCallICSlot(Self::feedback_spec(this)));
        BytecodeArrayBuilder::ConstructForwardAllArgs(Self::builder(this), *constructor, feedback_slot_index);
        // From here onwards, constructor_then_instance holds the instance.
        let instance = &raw const constructor_then_instance;
        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), *instance);
        BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut super_ctor_call_done);
        Self::BuildInstanceInitializationAfterSuperCall(this, this_function, *instance);
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), *instance);
    }

    pub unsafe fn VisitCallRuntime(this: *mut Self, expr: *mut CallRuntime) {
        // Evaluate all arguments to the runtime call.
        let mut args = BytecodeRegisterAllocator::NewGrowableRegisterList(Self::register_allocator(this));
        Self::VisitArguments(this, CallRuntime::arguments(expr), &raw mut args);
        let function_id = (*CallRuntime::function(expr)).function_id;
        BytecodeArrayBuilder::CallRuntime_RegisterList(Self::builder(this), function_id, args);
    }

    /// Dispatched from VisitUnaryOperation.
    pub unsafe fn VisitVoid(this: *mut Self, expr: *mut UnaryOperation) {
        Self::VisitForEffect(this, (*expr).expression());
        BytecodeArrayBuilder::LoadUndefined(Self::builder(this));
    }

    /// Visits a typeof expression for the value on which to perform the typeof.
    pub unsafe fn VisitForTypeOfValue(this: *mut Self, expr: *mut Expression) {
        if (*expr).base.IsVariableProxy() {
            // Typeof does not throw a reference error on global variables, hence we
            // perform a non-contextual load in case the operand is a variable proxy.
            let proxy = AstNode::AsVariableProxy(expr as *mut AstNode);
            Self::BuildVariableLoadForAccumulatorValue(
                this,
                VariableProxy::var(proxy),
                VariableProxy::hole_check_mode(proxy),
                typeof_mode::kInside,
            );
        } else {
            Self::VisitForAccumulatorValue(this, expr);
        }
    }

    pub unsafe fn VisitTypeOf(this: *mut Self, expr: *mut UnaryOperation) {
        Self::VisitForTypeOfValue(this, (*expr).expression());
        BytecodeArrayBuilder::TypeOf(
            Self::builder(this),
            Self::feedback_index(this, FeedbackVectorSpec::AddTypeOfSlot(Self::feedback_spec(this))),
        );
        BytecodeGenerator_ExpressionResultScope::SetResultIsInternalizedString(Self::execution_result(this));
    }

    pub unsafe fn VisitNot(this: *mut Self, expr: *mut UnaryOperation) {
        if BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this)) {
            Self::VisitForEffect(this, (*expr).expression());
        } else if BytecodeGenerator_ExpressionResultScope::IsTest(Self::execution_result(this)) {
            // No actual logical negation happening, we just swap the control flow, by
            // swapping the target labels and the fallthrough branch, and visit in the
            // same test result context.
            let test_result = BytecodeGenerator_ExpressionResultScope::AsTest(Self::execution_result(this));
            BytecodeGenerator_TestResultScope::InvertControlFlow(test_result);
            Self::VisitInSameTestExecutionScope(this, (*expr).expression());
        } else {
            let unary_op = AstNode::AsUnaryOperation((*expr).expression() as *mut AstNode);
            if !unary_op.is_null() && (*unary_op).op() == Token::kNot {
                // Shortcut repeated nots, to capture the `!!foo` pattern for converting
                // expressions to booleans.
                let type_hint = Self::VisitForAccumulatorValue(this, (*unary_op).expression());
                BytecodeArrayBuilder::ToBoolean(Self::builder(this), Self::ToBooleanModeFromTypeHint(type_hint));
            } else {
                let type_hint = Self::VisitForAccumulatorValue(this, (*expr).expression());
                BytecodeArrayBuilder::LogicalNot(Self::builder(this), Self::ToBooleanModeFromTypeHint(type_hint));
            }
            // Always returns a boolean value.
            BytecodeGenerator_ExpressionResultScope::SetResultIsBoolean(Self::execution_result(this));
        }
    }

    pub unsafe fn VisitUnaryOperation(this: *mut Self, expr: *mut UnaryOperation) {
        match (*expr).op() {
            Token::kNot => {
                Self::VisitNot(this, expr);
            }
            Token::kTypeOf => {
                Self::VisitTypeOf(this, expr);
            }
            Token::kVoid => {
                Self::VisitVoid(this, expr);
            }
            Token::kDelete => {
                Self::VisitDelete(this, expr);
            }
            Token::kAdd => {
                Self::VisitForAccumulatorValue(this, (*expr).expression());
                BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                    Self::builder(this),
                    expr as *mut Expression,
                );
                BytecodeArrayBuilder::UnaryOperation(
                    Self::builder(this),
                    (*expr).op(),
                    Self::feedback_index(this, FeedbackVectorSpec::AddBinaryOpICSlot(Self::feedback_spec(this))),
                );
            }
            Token::kSub | Token::kBitNot => {
                Self::VisitForAccumulatorValue(this, (*expr).expression());
                BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                    Self::builder(this),
                    expr as *mut Expression,
                );
                BytecodeArrayBuilder::UnaryOperation(Self::builder(this), (*expr).op(), kFeedbackIsEmbedded);
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn VisitDelete(this: *mut Self, unary: *mut UnaryOperation) {
        let expr = (*unary).expression();
        if (*expr).base.IsProperty() {
            // Delete of an object property is allowed both in sloppy
            // and strict modes.
            let property = AstNode::AsProperty(expr as *mut AstNode);
            if Property::IsSuperAccess(property) {
                // Delete of super access is not allowed.
                Self::BuildThisVariableLoad(this);
                Self::VisitForEffect(this, Property::key(property));
                BytecodeArrayBuilder::CallRuntime(Self::builder(this), Runtime::kThrowUnsupportedSuperError);
            } else {
                let object = Self::VisitForRegisterValue(this, Property::obj(property));
                Self::VisitForAccumulatorValue(this, Property::key(property));
                BytecodeArrayBuilder::Delete(Self::builder(this), object, Self::language_mode(this));
            }
        } else if (*expr).base.IsOptionalChain() {
            let expr_inner = (*AstNode::AsOptionalChain(expr as *mut AstNode)).expression();
            if (*expr_inner).base.IsProperty() {
                let property = AstNode::AsProperty(expr_inner as *mut AstNode);
                let mut done = BytecodeLabel::new();
                rt::local!(label_scope, BytecodeGenerator_OptionalChainNullLabelScope);
                BytecodeGenerator_OptionalChainNullLabelScope::ctor(label_scope, this);
                let _label_scope = rt::guard(label_scope);
                Self::VisitForAccumulatorValue(this, Property::obj(property));
                if Property::is_optional_chain_link(property) {
                    let right_range = Self::AllocateBlockCoverageSlotIfEnabled(
                        this,
                        &raw mut (*property).base.base,
                        source_range_kind::kRight,
                    );
                    BytecodeArrayBuilder::JumpIfUndefinedOrNull(
                        Self::builder(this),
                        BytecodeLabels::New(BytecodeGenerator_OptionalChainNullLabelScope::labels(label_scope)),
                    );
                    Self::BuildIncrementBlockCoverageCounterIfEnabled(this, right_range);
                }
                let object = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), object);
                if Property::is_optional_chain_link(property) {
                    Self::VisitInHoleCheckElisionScopeForAccumulatorValue(this, Property::key(property));
                } else {
                    Self::VisitForAccumulatorValue(this, Property::key(property));
                }
                BytecodeArrayBuilder::Delete(Self::builder(this), object, Self::language_mode(this));
                BytecodeArrayBuilder::Jump(Self::builder(this), &raw mut done);
                BytecodeLabels::Bind(
                    BytecodeGenerator_OptionalChainNullLabelScope::labels(label_scope),
                    Self::builder(this),
                );
                BytecodeArrayBuilder::LoadTrue(Self::builder(this));
                BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut done);
            } else {
                Self::VisitForEffect(this, expr);
                BytecodeArrayBuilder::LoadTrue(Self::builder(this));
            }
        } else if (*expr).base.IsVariableProxy()
            && !VariableProxy::is_new_target(AstNode::AsVariableProxy(expr as *mut AstNode))
        {
            // Delete of an unqualified identifier is allowed in sloppy mode but is
            // not allowed in strict mode.
            let variable = VariableProxy::var(AstNode::AsVariableProxy(expr as *mut AstNode));
            match Variable::location(variable) {
                PARAMETER | LOCAL | CONTEXT | REPL_GLOBAL => {
                    // Deleting local var/let/const, context variables, and arguments
                    // does not have any effect.
                    BytecodeArrayBuilder::LoadFalse(Self::builder(this));
                }
                // TODO(adamk): Falling through to the runtime results in correct
                // behavior, but does unnecessary context-walking (since scope
                // analysis has already proven that the variable doesn't exist in
                // any non-global scope). Consider adding a DeleteGlobal bytecode
                // that knows how to deal with ScriptContexts as well as global
                // object properties.
                UNALLOCATED | LOOKUP => {
                    let name_reg = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                    BytecodeArrayBuilder::CallRuntime_Register(
                        BytecodeArrayBuilder::StoreAccumulatorInRegister(
                            BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                                Self::builder(this),
                                Variable::raw_name(variable),
                            ),
                            name_reg,
                        ),
                        Runtime::kDeleteLookupSlot,
                        name_reg,
                    );
                }
                MODULE => {
                    // Modules are always in strict mode and unqualified identifiers are not
                    // allowed in strict mode.
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        } else {
            // Delete of an unresolvable reference, new.target, and this returns true.
            Self::VisitForEffect(this, expr);
            BytecodeArrayBuilder::LoadTrue(Self::builder(this));
        }
    }

    pub unsafe fn VisitCountOperation(this: *mut Self, expr: *mut CountOperation) {
        // Left-hand side can only be a property, a global or a variable slot.
        let property = AstNode::AsProperty((*expr).expression() as *mut AstNode);
        let assign_type = Property::GetAssignType(property);
        let is_postfix =
            (*expr).is_postfix() && !BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this));
        // Evaluate LHS expression and get old value.
        let mut object = Register::new(Register::kInvalidIndex);
        let mut key = Register::new(Register::kInvalidIndex);
        let mut old_value = Register::new(Register::kInvalidIndex);
        let mut super_property_args = RegisterList::new();
        let mut name = std::ptr::null::<AstRawString>();
        match assign_type {
            NON_PROPERTY => {
                let proxy = AstNode::AsVariableProxy((*expr).expression() as *mut AstNode);
                Self::BuildVariableLoadForAccumulatorValue(
                    this,
                    VariableProxy::var(proxy),
                    VariableProxy::hole_check_mode(proxy),
                    typeof_mode::kNotInside,
                );
            }
            NAMED_PROPERTY => {
                object = Self::VisitForRegisterValue(this, Property::obj(property));
                name = Literal::AsRawPropertyName(AstNode::AsLiteral(Property::key(property) as *mut AstNode));
                BytecodeArrayBuilder::LoadNamedProperty(
                    Self::builder(this),
                    object,
                    name,
                    Self::feedback_index(this, Self::GetCachedLoadICSlot(this, Property::obj(property), name)),
                );
            }
            KEYED_PROPERTY => 'switch: {
                object = Self::VisitForRegisterValue(this, Property::obj(property));
                if (*v8_flags.p()).private_field_bytecodes.to_bool() && Property::IsPrivateReference(property) {
                    let var = VariableProxy::var(AstNode::AsVariableProxy(Property::key(property) as *mut AstNode));
                    let mut depth = BytecodeGenerator_ContextScope::ContextChainDepth(
                        Self::execution_context(this),
                        Variable::scope(var),
                    );
                    let context = BytecodeGenerator_ContextScope::Previous(Self::execution_context(this), depth);
                    let context_reg: Register;
                    if !context.is_null() {
                        context_reg = BytecodeGenerator_ContextScope::reg(context);
                        depth = 0;
                    } else {
                        context_reg = BytecodeGenerator_ContextScope::reg(Self::execution_context(this));
                    }
                    BytecodeArrayBuilder::GetPrivateField(
                        Self::builder(this),
                        context_reg,
                        Variable::index(var),
                        depth,
                        object,
                        Self::feedback_index(this, FeedbackVectorSpec::AddKeyedLoadICSlot(Self::feedback_spec(this))),
                    );
                    break 'switch;
                }
                // Use visit for accumulator here since we need the key in the accumulator
                // for the LoadKeyedProperty.
                key = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                Self::VisitForAccumulatorValue(this, Property::key(property));
                BytecodeArrayBuilder::LoadKeyedProperty(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), key),
                    object,
                    Self::feedback_index(this, FeedbackVectorSpec::AddKeyedLoadICSlot(Self::feedback_spec(this))),
                );
            }
            NAMED_SUPER_PROPERTY => {
                super_property_args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 4);
                let load_super_args = RegisterList::Truncate(&raw mut super_property_args, 3);
                Self::BuildThisVariableLoad(this);
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), load_super_args.op_index(0));
                Self::BuildVariableLoad(
                    this,
                    VariableProxy::var(
                        (*AstNode::AsSuperPropertyReference(Property::obj(property) as *mut AstNode)).home_object(),
                    ),
                    hole_check_mode::kElided,
                    typeof_mode::kNotInside,
                );
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), load_super_args.op_index(1));
                BytecodeArrayBuilder::CallRuntime_RegisterList(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                            Self::builder(this),
                            Literal::AsRawPropertyName(AstNode::AsLiteral(Property::key(property) as *mut AstNode)),
                        ),
                        load_super_args.op_index(2),
                    ),
                    Runtime::kLoadFromSuper,
                    load_super_args,
                );
            }
            KEYED_SUPER_PROPERTY => {
                super_property_args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 4);
                let load_super_args = RegisterList::Truncate(&raw mut super_property_args, 3);
                Self::BuildThisVariableLoad(this);
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), load_super_args.op_index(0));
                Self::BuildVariableLoad(
                    this,
                    VariableProxy::var(
                        (*AstNode::AsSuperPropertyReference(Property::obj(property) as *mut AstNode)).home_object(),
                    ),
                    hole_check_mode::kElided,
                    typeof_mode::kNotInside,
                );
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), load_super_args.op_index(1));
                Self::VisitForRegisterValue_Register(this, Property::key(property), load_super_args.op_index(2));
                BytecodeArrayBuilder::CallRuntime_RegisterList(
                    Self::builder(this),
                    Runtime::kLoadKeyedFromSuper,
                    load_super_args,
                );
            }
            PRIVATE_METHOD => {
                object = Self::VisitForRegisterValue(this, Property::obj(property));
                Self::BuildPrivateBrandCheck(this, property, object);
                Self::BuildInvalidPropertyAccess(this, message_template::kInvalidPrivateMethodWrite, property);
                return;
            }
            PRIVATE_GETTER_ONLY => {
                object = Self::VisitForRegisterValue(this, Property::obj(property));
                Self::BuildPrivateBrandCheck(this, property, object);
                Self::BuildInvalidPropertyAccess(this, message_template::kInvalidPrivateSetterAccess, property);
                return;
            }
            PRIVATE_SETTER_ONLY => {
                object = Self::VisitForRegisterValue(this, Property::obj(property));
                Self::BuildPrivateBrandCheck(this, property, object);
                Self::BuildInvalidPropertyAccess(this, message_template::kInvalidPrivateGetterAccess, property);
                return;
            }
            PRIVATE_GETTER_AND_SETTER => {
                object = Self::VisitForRegisterValue(this, Property::obj(property));
                key = Self::VisitForRegisterValue(this, Property::key(property));
                Self::BuildPrivateBrandCheck(this, property, object);
                Self::BuildPrivateGetterAccess(this, object, key);
            }
            PRIVATE_DEBUG_DYNAMIC => {
                object = Self::VisitForRegisterValue(this, Property::obj(property));
                Self::BuildPrivateDebugDynamicGet(this, property, object);
            }
            _ => {}
        }
        if is_postfix {
            // Save result for postfix expressions.
            let count_slot = FeedbackVectorSpec::AddBinaryOpICSlot(Self::feedback_spec(this));
            old_value = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            // Convert old value into a number before saving it.
            // TODO(ignition): Think about adding proper PostInc/PostDec bytecodes
            // instead of this ToNumeric + Inc/Dec dance.
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::ToNumeric(Self::builder(this), Self::feedback_index(this, count_slot)),
                old_value,
            );
        }
        // Perform +1/-1 operation.
        BytecodeArrayBuilder::UnaryOperation(Self::builder(this), (*expr).op(), kFeedbackIsEmbedded);
        // Store the value.
        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), expr as *mut Expression);
        match assign_type {
            NON_PROPERTY => {
                let proxy = AstNode::AsVariableProxy((*expr).expression() as *mut AstNode);
                Self::BuildVariableAssignment(
                    this,
                    VariableProxy::var(proxy),
                    (*expr).op(),
                    VariableProxy::hole_check_mode(proxy),
                    lookup_hoisting_mode::kNormal,
                );
            }
            NAMED_PROPERTY => {
                let slot = Self::GetCachedStoreICSlot(this, Property::obj(property), name);
                let mut value = Register::new(Register::kInvalidIndex);
                if !BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this)) {
                    value = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), value);
                }
                BytecodeArrayBuilder::SetNamedProperty_AstRawString_ptr(
                    Self::builder(this),
                    object,
                    name,
                    Self::feedback_index(this, slot),
                    Self::language_mode(this),
                );
                if !BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this)) {
                    BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), value);
                }
            }
            KEYED_PROPERTY => {
                let slot =
                    FeedbackVectorSpec::AddKeyedStoreICSlot(Self::feedback_spec(this), Self::language_mode(this));
                let mut value = Register::new(Register::kInvalidIndex);
                if !BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this)) {
                    value = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), value);
                }
                if (*v8_flags.p()).private_field_bytecodes.to_bool() && Property::IsPrivateReference(property) {
                    let var = VariableProxy::var(AstNode::AsVariableProxy(Property::key(property) as *mut AstNode));
                    let mut depth = BytecodeGenerator_ContextScope::ContextChainDepth(
                        Self::execution_context(this),
                        Variable::scope(var),
                    );
                    let context = BytecodeGenerator_ContextScope::Previous(Self::execution_context(this), depth);
                    let context_reg: Register;
                    if !context.is_null() {
                        context_reg = BytecodeGenerator_ContextScope::reg(context);
                        depth = 0;
                    } else {
                        context_reg = BytecodeGenerator_ContextScope::reg(Self::execution_context(this));
                    }
                    BytecodeArrayBuilder::SetPrivateField(
                        Self::builder(this),
                        context_reg,
                        Variable::index(var),
                        depth,
                        object,
                        Self::feedback_index(this, slot),
                    );
                } else {
                    BytecodeArrayBuilder::SetKeyedProperty(
                        Self::builder(this),
                        object,
                        key,
                        Self::feedback_index(this, slot),
                        Self::language_mode(this),
                    );
                }
                if !BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this)) {
                    BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), value);
                }
            }
            NAMED_SUPER_PROPERTY => {
                BytecodeArrayBuilder::CallRuntime_RegisterList(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        Self::builder(this),
                        super_property_args.op_index(3),
                    ),
                    Runtime::kStoreToSuper,
                    super_property_args,
                );
            }
            KEYED_SUPER_PROPERTY => {
                BytecodeArrayBuilder::CallRuntime_RegisterList(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(
                        Self::builder(this),
                        super_property_args.op_index(3),
                    ),
                    Runtime::kStoreKeyedToSuper,
                    super_property_args,
                );
            }
            PRIVATE_SETTER_ONLY | PRIVATE_GETTER_ONLY | PRIVATE_METHOD => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            PRIVATE_GETTER_AND_SETTER => {
                let mut value = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), value);
                Self::BuildPrivateSetterAccess(this, object, key, value);
                if !BytecodeGenerator_ExpressionResultScope::IsEffect(Self::execution_result(this)) {
                    BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), value);
                }
            }
            PRIVATE_DEBUG_DYNAMIC => {
                let mut value = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), value);
                Self::BuildPrivateDebugDynamicSet(this, property, object, value);
            }
            _ => {}
        }
        // Restore old value for postfix expressions.
        if is_postfix {
            BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), old_value);
        }
    }

    pub unsafe fn VisitBinaryOperation(this: *mut Self, binop: *mut BinaryOperation) {
        match BinaryOperation::op(binop) {
            Token::kComma => {
                Self::VisitCommaExpression(this, binop);
            }
            Token::kOr => {
                Self::VisitLogicalOrExpression(this, binop);
            }
            Token::kAnd => {
                Self::VisitLogicalAndExpression(this, binop);
            }
            Token::kNullish => {
                Self::VisitNullishExpression(this, binop);
            }
            _ => {
                Self::VisitArithmeticExpression(this, binop);
            }
        }
    }

    pub unsafe fn VisitNaryOperation(this: *mut Self, expr: *mut NaryOperation) {
        match NaryOperation::op(expr) {
            Token::kComma => {
                Self::VisitNaryCommaExpression(this, expr);
            }
            Token::kOr => {
                Self::VisitNaryLogicalOrExpression(this, expr);
            }
            Token::kAnd => {
                Self::VisitNaryLogicalAndExpression(this, expr);
            }
            Token::kNullish => {
                Self::VisitNaryNullishExpression(this, expr);
            }
            _ => {
                Self::VisitNaryArithmeticExpression(this, expr);
            }
        }
    }

    pub unsafe fn BuildLiteralCompareNil(this: *mut Self, op: Token_Value, nil: BytecodeArrayBuilder_NilValue) {
        if BytecodeGenerator_ExpressionResultScope::IsTest(Self::execution_result(this)) {
            let test_result = BytecodeGenerator_ExpressionResultScope::AsTest(Self::execution_result(this));
            match BytecodeGenerator_TestResultScope::fallthrough(test_result) {
                bytecode_generator_test_fallthrough::kThen => {
                    BytecodeArrayBuilder::JumpIfNotNil(
                        Self::builder(this),
                        BytecodeGenerator_TestResultScope::NewElseLabel(test_result),
                        op,
                        nil,
                    );
                }
                bytecode_generator_test_fallthrough::kElse => {
                    BytecodeArrayBuilder::JumpIfNil(
                        Self::builder(this),
                        BytecodeGenerator_TestResultScope::NewThenLabel(test_result),
                        op,
                        nil,
                    );
                }
                bytecode_generator_test_fallthrough::kNone => {
                    BytecodeArrayBuilder::Jump(
                        BytecodeArrayBuilder::JumpIfNil(
                            Self::builder(this),
                            BytecodeGenerator_TestResultScope::NewThenLabel(test_result),
                            op,
                            nil,
                        ),
                        BytecodeGenerator_TestResultScope::NewElseLabel(test_result),
                    );
                }
                _ => {}
            }
            BytecodeGenerator_TestResultScope::SetResultConsumedByTest(test_result);
        } else {
            BytecodeArrayBuilder::CompareNil(Self::builder(this), op, nil);
        }
    }

    pub unsafe fn BuildLiteralStrictCompareBoolean(this: *mut Self, literal: *mut Literal) {
        let result = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), result);
        BytecodeArrayBuilder::LoadBoolean(Self::builder(this), (*literal).AsBooleanLiteral());
        BytecodeArrayBuilder::CompareReference(Self::builder(this), result);
    }

    pub unsafe fn IsLocalVariableWithInternalizedStringHint(this: *mut Self, expr: *mut Expression) -> bool {
        let proxy = AstNode::AsVariableProxy(expr as *mut AstNode);
        !proxy.is_null()
            && VariableProxy::is_resolved(proxy)
            && Variable::IsStackLocal(VariableProxy::var(proxy))
            && Self::GetTypeHintForLocalVariable(this, VariableProxy::var(proxy)) == Self::kInternalizedString
    }
}

pub unsafe fn IsTypeof(expr: *mut Expression) -> bool {
    let maybe_unary = AstNode::AsUnaryOperation(expr as *mut AstNode);
    !maybe_unary.is_null() && (*maybe_unary).op() == Token::kTypeOf
}

pub unsafe fn IsCharU(str_: *const AstRawString) -> bool {
    AstRawString::length(str_) == 1 && AstRawString::FirstCharacter(str_) == b'u' as u16
}

pub unsafe fn IsLiteralCompareTypeof(
    expr: *mut CompareOperation,
    sub_expr: *mut *mut Expression,
    flag: *mut TestTypeOfFlags_LiteralFlag,
    negate: *mut bool,
    ast_constants: *const AstStringConstants,
) -> bool {
    // Note: The parser normalizes `typeof x !== 'string'` to
    // `!(typeof x === 'string')` at the AST level, so we only see Eq/EqStrict
    // here, never NotEq/NotEqStrict. The wrapping Not is handled by VisitNot,
    // which applies InvertControlFlow in test context.
    // See ParseBinaryContinuation in parser-base.h.
    if IsTypeof(CompareOperation::left(expr)) && Expression::IsStringLiteral(CompareOperation::right(expr)) {
        let right_lit = AstNode::AsLiteral(CompareOperation::right(expr) as *mut AstNode);
        if Token::IsEqualityOp(CompareOperation::op(expr)) {
            // typeof(x) === 'string'
            *flag = TestTypeOfFlags::GetFlagForLiteral(ast_constants, right_lit);
            *negate = false;
        } else if CompareOperation::op(expr) == Token::kGreaterThan && IsCharU(Literal::AsRawString(right_lit)) {
            // typeof(x) > 'u'
            // Minifier may convert `typeof(x) === 'undefined'` to this form,
            // since `undefined` is the only valid value that is greater than 'u'.
            // Check the test OnlyUndefinedGreaterThanU in bytecodes-unittest.cc
            *flag = test_type_of_flags_literal_flag::kUndefined;
            *negate = false;
        } else if CompareOperation::op(expr) == Token::kLessThan && IsCharU(Literal::AsRawString(right_lit)) {
            // typeof(x) < 'u'
            // Minifier may convert `typeof(x) !== 'undefined'` to this form,
            // since `undefined` is the only valid value that is greater than 'u'.
            *flag = test_type_of_flags_literal_flag::kUndefined;
            *negate = true;
        } else {
            return false;
        }
        *sub_expr = (*AstNode::AsUnaryOperation(CompareOperation::left(expr) as *mut AstNode)).expression();
        return true;
    }
    if IsTypeof(CompareOperation::right(expr)) && Expression::IsStringLiteral(CompareOperation::left(expr)) {
        let left_lit = AstNode::AsLiteral(CompareOperation::left(expr) as *mut AstNode);
        if Token::IsEqualityOp(CompareOperation::op(expr)) {
            // 'string' === typeof(x)
            *flag = TestTypeOfFlags::GetFlagForLiteral(ast_constants, left_lit);
            *negate = false;
        } else if CompareOperation::op(expr) == Token::kLessThan && IsCharU(Literal::AsRawString(left_lit)) {
            // 'u' < typeof(x)
            *flag = test_type_of_flags_literal_flag::kUndefined;
            *negate = false;
        } else if CompareOperation::op(expr) == Token::kGreaterThan && IsCharU(Literal::AsRawString(left_lit)) {
            // 'u' > typeof(x)
            *flag = test_type_of_flags_literal_flag::kUndefined;
            *negate = true;
        } else {
            return false;
        }
        *sub_expr = (*AstNode::AsUnaryOperation(CompareOperation::right(expr) as *mut AstNode)).expression();
        return true;
    }
    false
}

impl BytecodeGenerator {
    pub unsafe fn VisitCompareOperation(this: *mut Self, expr: *mut CompareOperation) {
        let mut sub_expr = std::ptr::null_mut::<Expression>();
        let mut literal = std::ptr::null_mut::<Literal>();
        let mut flag: TestTypeOfFlags_LiteralFlag = 0;
        let mut negate = false;
        if IsLiteralCompareTypeof(
            expr,
            &raw mut sub_expr,
            &raw mut flag,
            &raw mut negate,
            Self::ast_string_constants(this),
        ) {
            // Emit a fast literal comparison for expressions of the form:
            // typeof(x) === 'string'.
            Self::VisitForTypeOfValue(this, sub_expr);
            BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), expr as *mut Expression);
            if flag == test_type_of_flags_literal_flag::kOther {
                BytecodeArrayBuilder::LoadFalse(Self::builder(this));
            } else {
                BytecodeArrayBuilder::CompareTypeOf(Self::builder(this), flag);
                if negate {
                    if BytecodeGenerator_ExpressionResultScope::IsTest(Self::execution_result(this)) {
                        BytecodeGenerator_TestResultScope::InvertControlFlow(
                            BytecodeGenerator_ExpressionResultScope::AsTest(Self::execution_result(this)),
                        );
                    } else {
                        BytecodeArrayBuilder::LogicalNot(
                            Self::builder(this),
                            bytecode_array_builder_to_boolean_mode::kAlreadyBoolean,
                        );
                    }
                }
            }
        } else if CompareOperation::IsLiteralStrictCompareBoolean(expr, &raw mut sub_expr, &raw mut literal) {
            Self::VisitForAccumulatorValue(this, sub_expr);
            BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), expr as *mut Expression);
            Self::BuildLiteralStrictCompareBoolean(this, literal);
        } else if CompareOperation::IsLiteralCompareUndefined(expr, &raw mut sub_expr) {
            Self::VisitForAccumulatorValue(this, sub_expr);
            BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), expr as *mut Expression);
            Self::BuildLiteralCompareNil(this, CompareOperation::op(expr), BytecodeArrayBuilder::kUndefinedValue);
        } else if CompareOperation::IsLiteralCompareNull(expr, &raw mut sub_expr) {
            Self::VisitForAccumulatorValue(this, sub_expr);
            BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), expr as *mut Expression);
            Self::BuildLiteralCompareNil(this, CompareOperation::op(expr), BytecodeArrayBuilder::kNullValue);
        } else if CompareOperation::IsLiteralCompareEqualVariable(expr, &raw mut sub_expr, &raw mut literal)
            && Self::IsLocalVariableWithInternalizedStringHint(this, sub_expr)
        {
            BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(Self::builder(this), Literal::AsRawString(literal));
            BytecodeArrayBuilder::CompareReference(
                Self::builder(this),
                Self::GetRegisterForLocalVariable(
                    this,
                    VariableProxy::var(AstNode::AsVariableProxy(sub_expr as *mut AstNode)),
                ),
            );
        } else {
            if CompareOperation::op(expr) == Token::kIn && Expression::IsPrivateName(CompareOperation::left(expr)) {
                let var = VariableProxy::var(AstNode::AsVariableProxy(CompareOperation::left(expr) as *mut AstNode));
                if IsPrivateMethodOrAccessorVariableMode(Variable::mode(var)) {
                    Self::BuildPrivateMethodIn(this, var, CompareOperation::right(expr));
                    return;
                }
                if Variable::mode(var) == variable_mode::kDynamic {
                    Self::BuildPrivateDebugDynamicIn(this, var, CompareOperation::right(expr));
                    return;
                }
                // For private fields, the code below does the right thing.
            }
            let lhs = Self::VisitForRegisterValue(this, CompareOperation::left(expr));
            Self::VisitForAccumulatorValue(this, CompareOperation::right(expr));
            BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), expr as *mut Expression);
            let mut slot = FeedbackSlot::new();
            if CompareOperation::op(expr) == Token::kIn {
                slot = FeedbackVectorSpec::AddKeyedHasICSlot(Self::feedback_spec(this));
            } else if CompareOperation::op(expr) == Token::kInstanceOf {
                slot = FeedbackVectorSpec::AddInstanceOfSlot(Self::feedback_spec(this));
            }
            // feedback is embedded for other compare operations

            BytecodeArrayBuilder::CompareOperation(
                Self::builder(this),
                CompareOperation::op(expr),
                lhs,
                if slot.IsInvalid() { kFeedbackIsEmbedded } else { Self::feedback_index(this, slot) },
            );
        }
        // Always returns a boolean value.
        BytecodeGenerator_ExpressionResultScope::SetResultIsBoolean(Self::execution_result(this));
    }

    /// Dispatched from VisitBinaryOperation.
    pub unsafe fn VisitArithmeticExpression(this: *mut Self, expr: *mut BinaryOperation) {
        let mut slot = FeedbackSlot::new();
        // We special-case string concatenation when the result is used as a property
        // key. In this case, we know it will eventually be internalized and it's
        // better to do so early.
        //
        // For now, we handle only the specialized situation in which one side is a
        // string constant.
        // TODO(jgruber): Generalize. ConsString literals, property-key but no
        // string-literal, string-literal but no property-key.
        let maybe_emit_specialized_string_add = BinaryOperation::op(expr) == Token::kAdd
            && BytecodeGenerator_ExpressionResultScope::IsValueAsPropertyKey(Self::execution_result(this))
            && (*v8_flags.p()).cache_property_key_string_adds.to_bool();
        let mut emit_add_string_constant_internalize = false;
        let mut as_variant = add_string_constant_and_internalize_variant::kLhsIsStringConstant;
        if maybe_emit_specialized_string_add {
            // Is lhs a string constant?
            emit_add_string_constant_internalize = (*BinaryOperation::left(expr)).base.IsLiteral()
                && (*AstNode::AsLiteral(BinaryOperation::left(expr) as *mut AstNode)).IsRawString();
            if !emit_add_string_constant_internalize {
                // Is rhs a string constant?
                emit_add_string_constant_internalize = (*BinaryOperation::right(expr)).base.IsLiteral()
                    && (*AstNode::AsLiteral(BinaryOperation::right(expr) as *mut AstNode)).IsRawString();
                if emit_add_string_constant_internalize {
                    as_variant = add_string_constant_and_internalize_variant::kRhsIsStringConstant;
                }
            }
        }
        let mut subexpr = std::ptr::null_mut::<Expression>();
        let mut literal = Tagged_Smi::new();
        if BinaryOperation::IsSmiLiteralOperation(expr, &raw mut subexpr, &raw mut literal) {
            let type_hint = Self::VisitForAccumulatorValue(this, subexpr);
            BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), expr as *mut Expression);
            BytecodeArrayBuilder::BinaryOperationSmiLiteral(
                Self::builder(this),
                BinaryOperation::op(expr),
                literal,
                kFeedbackIsEmbedded,
            );
            if BinaryOperation::op(expr) == Token::kAdd && Self::IsStringTypeHint(type_hint) {
                BytecodeGenerator_ExpressionResultScope::SetResultIsString(Self::execution_result(this));
            }
        } else {
            let lhs_type = Self::VisitForAccumulatorValue(this, BinaryOperation::left(expr));
            let lhs = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), lhs);
            let rhs_type = Self::VisitForAccumulatorValue(this, BinaryOperation::right(expr));
            if BinaryOperation::op(expr) == Token::kAdd
                && (Self::IsStringTypeHint(lhs_type) || Self::IsStringTypeHint(rhs_type))
            {
                BytecodeGenerator_ExpressionResultScope::SetResultIsString(Self::execution_result(this));
            }
            if emit_add_string_constant_internalize {
                slot = FeedbackVectorSpec::AddStringAddAndInternalizeICSlot(Self::feedback_spec(this));
                // Subtle: Stack overflows can cause the AST to be visited only
                // partially. Visitation is eventually aborted and the resulting
                // bytecode discarded.
                BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                    Self::builder(this),
                    expr as *mut Expression,
                );
                BytecodeArrayBuilder::Add_StringConstant_Internalize(
                    Self::builder(this),
                    BinaryOperation::op(expr),
                    lhs,
                    Self::feedback_index(this, slot),
                    as_variant,
                );
            } else {
                BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(
                    Self::builder(this),
                    expr as *mut Expression,
                );
                BytecodeArrayBuilder::BinaryOperation(
                    Self::builder(this),
                    BinaryOperation::op(expr),
                    lhs,
                    kFeedbackIsEmbedded,
                );
            }
        }
    }

    /// Dispatched from VisitNaryOperation.
    pub unsafe fn VisitNaryArithmeticExpression(this: *mut Self, expr: *mut NaryOperation) {
        // TODO(leszeks): Add support for lhs smi in commutative ops.
        let mut type_hint = Self::VisitForAccumulatorValue(this, NaryOperation::first(expr));
        let mut i: usize = 0;
        while i < NaryOperation::subsequent_length(expr) {
            {
                let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                if Expression::IsSmiLiteral(NaryOperation::subsequent(expr, i)) {
                    BytecodeArrayBuilder::SetExpressionPosition(
                        Self::builder(this),
                        NaryOperation::subsequent_op_position(expr, i),
                    );
                    BytecodeArrayBuilder::BinaryOperationSmiLiteral(
                        Self::builder(this),
                        NaryOperation::op(expr),
                        (*AstNode::AsLiteral(NaryOperation::subsequent(expr, i) as *mut AstNode)).AsSmiLiteral(),
                        kFeedbackIsEmbedded,
                    );
                } else {
                    let lhs = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), lhs);
                    let rhs_hint = Self::VisitForAccumulatorValue(this, NaryOperation::subsequent(expr, i));
                    if Self::IsStringTypeHint(rhs_hint) {
                        type_hint = Self::kString;
                    }
                    BytecodeArrayBuilder::SetExpressionPosition(
                        Self::builder(this),
                        NaryOperation::subsequent_op_position(expr, i),
                    );
                    BytecodeArrayBuilder::BinaryOperation(
                        Self::builder(this),
                        NaryOperation::op(expr),
                        lhs,
                        kFeedbackIsEmbedded,
                    );
                }
            }
            i = i.wrapping_add(1);
        }
        if Self::IsStringTypeHint(type_hint) && NaryOperation::op(expr) == Token::kAdd {
            // If any operand of an ADD is a String, a String is produced.
            BytecodeGenerator_ExpressionResultScope::SetResultIsString(Self::execution_result(this));
        }
    }

    /// Note: the actual spreading is performed by the surrounding expression's
    /// visitor.
    pub unsafe fn VisitSpread(this: *mut Self, expr: *mut Spread) {
        Self::Visit(this, Spread::expression(expr) as *mut AstNode);
    }

    pub unsafe fn VisitEmptyParentheses(this: *mut Self, expr: *mut EmptyParentheses) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitImportCallExpression(this: *mut Self, expr: *mut ImportCallExpression) {
        let register_count: i32 = if !ImportCallExpression::import_options(expr).is_null() { 4 } else { 3 };
        // args is a list of [ function_closure, specifier, phase, import_options ].
        let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), register_count);
        BytecodeArrayBuilder::MoveRegister(Self::builder(this), Register::function_closure(), args.op_index(0));
        Self::VisitForRegisterValue_Register(this, ImportCallExpression::specifier(expr), args.op_index(1));
        BytecodeArrayBuilder::StoreAccumulatorInRegister(
            BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(
                Self::builder(this),
                Smi::FromInt(ImportCallExpression::phase(expr)),
            ),
            args.op_index(2),
        );
        if !ImportCallExpression::import_options(expr).is_null() {
            Self::VisitForRegisterValue_Register(this, ImportCallExpression::import_options(expr), args.op_index(3));
        }
        BytecodeArrayBuilder::CallRuntime_RegisterList(Self::builder(this), Runtime::kDynamicImportCall, args);
    }

    pub unsafe fn BuildGetIterator(this: *mut Self, hint: IteratorType) {
        if hint == iterator_type::kAsync {
            let _scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
            let obj = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            let method = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            // Set method to GetMethod(obj, @@asyncIterator)
            BytecodeArrayBuilder::LoadAsyncIteratorProperty(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), obj),
                obj,
                Self::feedback_index(this, FeedbackVectorSpec::AddLoadICSlot(Self::feedback_spec(this))),
            );
            let mut async_iterator_undefined = BytecodeLabel::new();
            let mut done = BytecodeLabel::new();
            BytecodeArrayBuilder::JumpIfUndefinedOrNull(Self::builder(this), &raw mut async_iterator_undefined);
            // Let iterator be Call(method, obj)
            BytecodeArrayBuilder::CallProperty(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), method),
                method,
                RegisterList::new_Register(obj),
                Self::feedback_index(this, FeedbackVectorSpec::AddCallICSlot(Self::feedback_spec(this))),
            );
            // If Type(iterator) is not Object, throw a TypeError exception.
            BytecodeArrayBuilder::JumpIfJSReceiver(Self::builder(this), &raw mut done);
            BytecodeArrayBuilder::CallRuntime(Self::builder(this), Runtime::kThrowSymbolAsyncIteratorInvalid);
            BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut async_iterator_undefined);
            // If method is undefined,
            //     Let syncMethod be GetMethod(obj, @@iterator)
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::LoadIteratorProperty(
                    Self::builder(this),
                    obj,
                    Self::feedback_index(this, FeedbackVectorSpec::AddLoadICSlot(Self::feedback_spec(this))),
                ),
                method,
            );
            //     Let syncIterator be Call(syncMethod, obj)
            BytecodeArrayBuilder::CallProperty(
                Self::builder(this),
                method,
                RegisterList::new_Register(obj),
                Self::feedback_index(this, FeedbackVectorSpec::AddCallICSlot(Self::feedback_spec(this))),
            );
            // Return CreateAsyncFromSyncIterator(syncIterator)
            // alias `method` register as it's no longer used
            let sync_iter = method;
            BytecodeArrayBuilder::CallRuntime_Register(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), sync_iter),
                Runtime::kInlineCreateAsyncFromSyncIterator,
                sync_iter,
            );
            BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut done);
        } else {
            {
                let _scope_2 = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
                let obj = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
                let load_feedback_index =
                    Self::feedback_index(this, FeedbackVectorSpec::AddLoadICSlot(Self::feedback_spec(this)));
                let call_feedback_index =
                    Self::feedback_index(this, FeedbackVectorSpec::AddCallICSlot(Self::feedback_spec(this)));
                // Let method be GetMethod(obj, @@iterator) and
                // iterator be Call(method, obj). If iterator is
                // not JSReceiver, then throw TypeError.
                BytecodeArrayBuilder::GetIterator(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), obj),
                    obj,
                    load_feedback_index,
                    call_feedback_index,
                );
            }
        }
    }

    /// Create an IteratorRecord with pre-allocated registers holding the next
    /// method and iterator object.
    /// Returns an IteratorRecord which is valid for the lifetime of the current
    /// register_allocation_scope.
    pub unsafe fn BuildGetIteratorRecord_Register(
        this: *mut Self,
        next: Register,
        object: Register,
        hint: IteratorType,
    ) -> BytecodeGenerator_IteratorRecord {
        Self::BuildGetIterator(this, hint);
        BytecodeArrayBuilder::StoreAccumulatorInRegister(
            BytecodeArrayBuilder::LoadNamedProperty(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), object),
                object,
                AstStringConstants::next_string(Self::ast_string_constants(this)),
                Self::feedback_index(this, FeedbackVectorSpec::AddLoadICSlot(Self::feedback_spec(this))),
            ),
            next,
        );
        BytecodeGenerator_IteratorRecord::new(object, next, hint)
    }

    /// Create an IteratorRecord allocating new registers to hold the next method
    /// and iterator object.
    pub unsafe fn BuildGetIteratorRecord(this: *mut Self, hint: IteratorType) -> BytecodeGenerator_IteratorRecord {
        let next = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let object = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        Self::BuildGetIteratorRecord_Register(this, next, object, hint)
    }

    pub unsafe fn BuildIteratorNext(
        this: *mut Self,
        iterator: *const BytecodeGenerator_IteratorRecord,
        next_result: Register,
    ) {
        BytecodeArrayBuilder::CallProperty(
            Self::builder(this),
            (*iterator).next(),
            RegisterList::new_Register((*iterator).object()),
            Self::feedback_index(this, FeedbackVectorSpec::AddCallICSlot(Self::feedback_spec(this))),
        );
        // TODO(408061015): Optimize AsyncArrayIterators by splitting the optimized
        // bytecode to get the next result, await the result, and then get value and
        // done.
        if (*iterator).type_() == iterator_type::kAsync {
            Self::BuildAwait(this, kNoSourcePosition);
        }
        let mut is_object = BytecodeLabel::new();
        BytecodeArrayBuilder::Bind(
            BytecodeArrayBuilder::CallRuntime_Register(
                BytecodeArrayBuilder::JumpIfJSReceiver(
                    BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), next_result),
                    &raw mut is_object,
                ),
                Runtime::kThrowIteratorResultNotAnObject,
                next_result,
            ),
            &raw mut is_object,
        );
    }

    pub unsafe fn BuildCallIteratorMethod(
        this: *mut Self,
        iterator: Register,
        method_name: *const AstRawString,
        receiver_and_args: RegisterList,
        if_called: *mut BytecodeLabel,
        if_notcalled: *mut BytecodeLabels,
    ) {
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        let method = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let slot = FeedbackVectorSpec::AddLoadICSlot(Self::feedback_spec(this));
        BytecodeArrayBuilder::Jump(
            BytecodeArrayBuilder::CallProperty(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::JumpIfUndefinedOrNull(
                        BytecodeArrayBuilder::LoadNamedProperty(
                            Self::builder(this),
                            iterator,
                            method_name,
                            Self::feedback_index(this, slot),
                        ),
                        BytecodeLabels::New(if_notcalled),
                    ),
                    method,
                ),
                method,
                receiver_and_args,
                Self::feedback_index(this, FeedbackVectorSpec::AddCallICSlot(Self::feedback_spec(this))),
            ),
            if_called,
        );
    }

    pub unsafe fn BuildIteratorClose(
        this: *mut Self,
        iterator: *const BytecodeGenerator_IteratorRecord,
        expr: *mut Expression,
    ) {
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        rt::local!(done, BytecodeLabels);
        BytecodeLabels::ctor(done, Self::zone(this));
        let _done = rt::guard(done);
        let mut if_called = BytecodeLabel::new();
        let args = RegisterList::new_Register((*iterator).object());
        Self::BuildCallIteratorMethod(
            this,
            (*iterator).object(),
            AstStringConstants::return_string(Self::ast_string_constants(this)),
            args,
            &raw mut if_called,
            done,
        );
        BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut if_called);
        if (*iterator).type_() == iterator_type::kAsync {
            Self::BuildAwait(this, (*expr).base.position());
        }
        BytecodeArrayBuilder::JumpIfJSReceiver(Self::builder(this), BytecodeLabels::New(done));
        {
            let _inner_register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
            let return_result = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            BytecodeArrayBuilder::CallRuntime_Register(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), return_result),
                Runtime::kThrowIteratorResultNotAnObject,
                return_result,
            );
        }
        BytecodeLabels::Bind(done, Self::builder(this));
    }

    pub unsafe fn VisitGetTemplateObject(this: *mut Self, expr: *mut GetTemplateObject) {
        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), expr as *mut Expression);
        let entry = BytecodeArrayBuilder::AllocateDeferredConstantPoolEntry(Self::builder(this));
        ZoneVector_pair_GetTemplateObject_ptr_usize::internal_push_back_T_687cb(
            &raw mut (*this).template_objects_,
            &mut __Cr_make_pair_T_T_525_9be21::<*mut GetTemplateObject, usize>(expr, entry),
        );
        let literal_slot = FeedbackVectorSpec::AddLiteralSlot(Self::feedback_spec(this));
        BytecodeArrayBuilder::GetTemplateObject(Self::builder(this), entry, Self::feedback_index(this, literal_slot));
    }

    pub unsafe fn VisitTemplateLiteral(this: *mut Self, expr: *mut TemplateLiteral) {
        let parts = TemplateLiteral::string_parts(expr);
        let substitutions = TemplateLiteral::substitutions(expr);
        // Template strings with no substitutions are turned into StringLiterals.
        // Generate string concatenation.
        let last_part = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        let mut last_part_valid = false;
        BytecodeArrayBuilder::SetExpressionPosition_Expression_ptr(Self::builder(this), expr as *mut Expression);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(substitutions) {
            if i != 0 {
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), last_part);
                last_part_valid = true;
            }
            if !AstRawString::IsEmpty(*ZoneList::<*const AstRawString>::op_index(parts, i)) {
                BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                    Self::builder(this),
                    *ZoneList::<*const AstRawString>::op_index(parts, i),
                );
                if last_part_valid {
                    BytecodeArrayBuilder::BinaryOperation(
                        Self::builder(this),
                        Token::kAdd,
                        last_part,
                        kFeedbackIsEmbedded,
                    );
                }
                BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), last_part);
                last_part_valid = true;
            }
            let type_hint =
                Self::VisitForAccumulatorValue(this, *ZoneList::<*mut Expression>::op_index(substitutions, i));
            if !Self::IsStringTypeHint(type_hint) {
                BytecodeArrayBuilder::ToString(Self::builder(this));
            }
            if last_part_valid {
                BytecodeArrayBuilder::BinaryOperation(Self::builder(this), Token::kAdd, last_part, kFeedbackIsEmbedded);
            }
            last_part_valid = false;
            i = i.wrapping_add(1);
        }
        if !AstRawString::IsEmpty(*ZoneList::<*const AstRawString>::last(parts)) {
            BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), last_part);
            BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                Self::builder(this),
                *ZoneList::<*const AstRawString>::last(parts),
            );
            BytecodeArrayBuilder::BinaryOperation(Self::builder(this), Token::kAdd, last_part, kFeedbackIsEmbedded);
        }
    }

    pub unsafe fn BuildThisVariableLoad(this: *mut Self) {
        let receiver_scope = Scope::GetReceiverScope(Self::closure_scope(this) as *mut Scope);
        let var = DeclarationScope::receiver(receiver_scope);
        // TODO(littledan): implement 'this' hole check elimination.
        let hole_check_mode: HoleCheckMode = if IsDerivedConstructor(DeclarationScope::function_kind(receiver_scope)) {
            hole_check_mode::kRequired
        } else {
            hole_check_mode::kElided
        };
        Self::BuildVariableLoad(this, var, hole_check_mode, typeof_mode::kNotInside);
    }

    pub unsafe fn VisitThisExpression(this: *mut Self, expr: *mut ThisExpression) { Self::BuildThisVariableLoad(this); }

    pub unsafe fn VisitSuperCallReference(this: *mut Self, expr: *mut SuperCallReference) {
        // Handled by VisitCall().
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitSuperPropertyReference(this: *mut Self, expr: *mut SuperPropertyReference) {
        // Handled by VisitAssignment(), VisitCall(), VisitDelete() and
        // VisitPropertyLoad().
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitCommaExpression(this: *mut Self, binop: *mut BinaryOperation) {
        Self::VisitForEffect(this, BinaryOperation::left(binop));
        BytecodeArrayBuilder::SetExpressionAsStatementPosition(
            Self::builder(this),
            BinaryOperation::right(binop),
            true,
        );
        Self::Visit(this, BinaryOperation::right(binop) as *mut AstNode);
    }

    pub unsafe fn VisitNaryCommaExpression(this: *mut Self, expr: *mut NaryOperation) {
        Self::VisitForEffect(this, NaryOperation::first(expr));
        let mut i: usize = 0;
        while i < NaryOperation::subsequent_length(expr).wrapping_sub(1) {
            BytecodeArrayBuilder::SetExpressionAsStatementPosition(
                Self::builder(this),
                NaryOperation::subsequent(expr, i),
                true,
            );
            Self::VisitForEffect(this, NaryOperation::subsequent(expr, i));
            i = i.wrapping_add(1);
        }
        BytecodeArrayBuilder::SetExpressionAsStatementPosition(
            Self::builder(this),
            NaryOperation::subsequent(expr, NaryOperation::subsequent_length(expr).wrapping_sub(1)),
            true,
        );
        Self::Visit(
            this,
            NaryOperation::subsequent(expr, NaryOperation::subsequent_length(expr).wrapping_sub(1)) as *mut AstNode,
        );
    }

    /// Visit a (non-RHS) test for a logical op, which falls through if the test
    /// fails or jumps to the appropriate labels if it succeeds.
    pub unsafe fn VisitLogicalTestSubExpression(
        this: *mut Self,
        token: Token_Value,
        expr: *mut Expression,
        then_labels: *mut BytecodeLabels,
        else_labels: *mut BytecodeLabels,
        coverage_slot: i32,
    ) {
        rt::local!(test_next, BytecodeLabels);
        BytecodeLabels::ctor(test_next, Self::zone(this));
        let _test_next = rt::guard(test_next);
        if token == Token::kOr {
            Self::VisitForTest(this, expr, then_labels, test_next, bytecode_generator_test_fallthrough::kElse);
        } else if token == Token::kAnd {
            Self::VisitForTest(this, expr, test_next, else_labels, bytecode_generator_test_fallthrough::kThen);
        } else {
            Self::VisitForNullishTest(this, expr, then_labels, test_next, else_labels);
        }
        BytecodeLabels::Bind(test_next, Self::builder(this));
        Self::BuildIncrementBlockCoverageCounterIfEnabled(this, coverage_slot);
    }

    /// Visit a logical OR/AND within a test context, rewiring the jumps based
    /// on the expression values.
    pub unsafe fn VisitLogicalTest(
        this: *mut Self,
        token: Token_Value,
        left: *mut Expression,
        right: *mut Expression,
        right_coverage_slot: i32,
    ) {
        let test_result = BytecodeGenerator_ExpressionResultScope::AsTest(Self::execution_result(this));
        let then_labels = BytecodeGenerator_TestResultScope::then_labels(test_result);
        let else_labels = BytecodeGenerator_TestResultScope::else_labels(test_result);
        let fallthrough = BytecodeGenerator_TestResultScope::fallthrough(test_result);
        Self::VisitLogicalTestSubExpression(this, token, left, then_labels, else_labels, right_coverage_slot);
        // The last test has the same then, else and fallthrough as the parent test.
        let _elider = rt::scoped(BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(this));
        Self::VisitForTest(this, right, then_labels, else_labels, fallthrough);
    }

    pub unsafe fn VisitNaryLogicalTest(
        this: *mut Self,
        token: Token_Value,
        expr: *mut NaryOperation,
        coverage_slots: *const BytecodeGenerator_NaryCodeCoverageSlots,
    ) {
        let test_result = BytecodeGenerator_ExpressionResultScope::AsTest(Self::execution_result(this));
        let then_labels = BytecodeGenerator_TestResultScope::then_labels(test_result);
        let else_labels = BytecodeGenerator_TestResultScope::else_labels(test_result);
        let fallthrough = BytecodeGenerator_TestResultScope::fallthrough(test_result);
        Self::VisitLogicalTestSubExpression(
            this,
            token,
            NaryOperation::first(expr),
            then_labels,
            else_labels,
            BytecodeGenerator_NaryCodeCoverageSlots::GetSlotFor(coverage_slots, 0),
        );
        let _elider = rt::scoped(BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(this));
        let mut i: usize = 0;
        while i < NaryOperation::subsequent_length(expr).wrapping_sub(1) {
            Self::VisitLogicalTestSubExpression(
                this,
                token,
                NaryOperation::subsequent(expr, i),
                then_labels,
                else_labels,
                BytecodeGenerator_NaryCodeCoverageSlots::GetSlotFor(coverage_slots, i.wrapping_add(1)),
            );
            i = i.wrapping_add(1);
        }
        // The last test has the same then, else and fallthrough as the parent test.
        Self::VisitForTest(
            this,
            NaryOperation::subsequent(expr, NaryOperation::subsequent_length(expr).wrapping_sub(1)),
            then_labels,
            else_labels,
            fallthrough,
        );
    }

    /// Helpers for binary and nary logical op value expressions.
    pub unsafe fn VisitLogicalOrSubExpression(
        this: *mut Self,
        expr: *mut Expression,
        end_labels: *mut BytecodeLabels,
        coverage_slot: i32,
    ) -> bool {
        if Expression::ToBooleanIsTrue(expr) {
            Self::VisitForAccumulatorValue(this, expr);
            BytecodeLabels::Bind(end_labels, Self::builder(this));
            return true;
        } else if !Expression::ToBooleanIsFalse(expr) {
            let type_hint = Self::VisitForAccumulatorValue(this, expr);
            BytecodeArrayBuilder::JumpIfTrue(
                Self::builder(this),
                Self::ToBooleanModeFromTypeHint(type_hint),
                BytecodeLabels::New(end_labels),
            );
        }
        Self::BuildIncrementBlockCoverageCounterIfEnabled(this, coverage_slot);
        false
    }

    pub unsafe fn VisitLogicalAndSubExpression(
        this: *mut Self,
        expr: *mut Expression,
        end_labels: *mut BytecodeLabels,
        coverage_slot: i32,
    ) -> bool {
        if Expression::ToBooleanIsFalse(expr) {
            Self::VisitForAccumulatorValue(this, expr);
            BytecodeLabels::Bind(end_labels, Self::builder(this));
            return true;
        } else if !Expression::ToBooleanIsTrue(expr) {
            let type_hint = Self::VisitForAccumulatorValue(this, expr);
            BytecodeArrayBuilder::JumpIfFalse(
                Self::builder(this),
                Self::ToBooleanModeFromTypeHint(type_hint),
                BytecodeLabels::New(end_labels),
            );
        }
        Self::BuildIncrementBlockCoverageCounterIfEnabled(this, coverage_slot);
        false
    }

    /// Helper for binary and nary nullish op value expressions.
    pub unsafe fn VisitNullishSubExpression(
        this: *mut Self,
        expr: *mut Expression,
        end_labels: *mut BytecodeLabels,
        coverage_slot: i32,
    ) -> bool {
        if Expression::IsLiteralButNotNullOrUndefined(expr) {
            Self::VisitForAccumulatorValue(this, expr);
            BytecodeLabels::Bind(end_labels, Self::builder(this));
            return true;
        } else if !Expression::IsNullOrUndefinedLiteral(expr) {
            Self::VisitForAccumulatorValue(this, expr);
            let mut is_null_or_undefined = BytecodeLabel::new();
            BytecodeArrayBuilder::Jump(
                BytecodeArrayBuilder::JumpIfUndefinedOrNull(Self::builder(this), &raw mut is_null_or_undefined),
                BytecodeLabels::New(end_labels),
            );
            BytecodeArrayBuilder::Bind(Self::builder(this), &raw mut is_null_or_undefined);
        }
        Self::BuildIncrementBlockCoverageCounterIfEnabled(this, coverage_slot);
        false
    }

    pub unsafe fn VisitLogicalOrExpression(this: *mut Self, binop: *mut BinaryOperation) {
        let left = BinaryOperation::left(binop);
        let right = BinaryOperation::right(binop);
        let right_coverage_slot =
            Self::AllocateBlockCoverageSlotIfEnabled(this, &raw mut (*binop).base.base, source_range_kind::kRight);
        if BytecodeGenerator_ExpressionResultScope::IsTest(Self::execution_result(this)) {
            let test_result = BytecodeGenerator_ExpressionResultScope::AsTest(Self::execution_result(this));
            if Expression::ToBooleanIsTrue(left) {
                BytecodeArrayBuilder::Jump(
                    Self::builder(this),
                    BytecodeGenerator_TestResultScope::NewThenLabel(test_result),
                );
            } else if Expression::ToBooleanIsFalse(left) && Expression::ToBooleanIsFalse(right) {
                Self::BuildIncrementBlockCoverageCounterIfEnabled(this, right_coverage_slot);
                BytecodeArrayBuilder::Jump(
                    Self::builder(this),
                    BytecodeGenerator_TestResultScope::NewElseLabel(test_result),
                );
            } else {
                Self::VisitLogicalTest(this, Token::kOr, left, right, right_coverage_slot);
            }
            BytecodeGenerator_TestResultScope::SetResultConsumedByTest(test_result);
        } else {
            rt::local!(end_labels, BytecodeLabels);
            BytecodeLabels::ctor(end_labels, Self::zone(this));
            let _end_labels = rt::guard(end_labels);
            if Self::VisitLogicalOrSubExpression(this, left, end_labels, right_coverage_slot) {
                return;
            }
            Self::VisitInHoleCheckElisionScopeForAccumulatorValue(this, right);
            BytecodeLabels::Bind(end_labels, Self::builder(this));
        }
    }

    pub unsafe fn VisitNaryLogicalOrExpression(this: *mut Self, expr: *mut NaryOperation) {
        let first = NaryOperation::first(expr);
        rt::local!(coverage_slots, BytecodeGenerator_NaryCodeCoverageSlots);
        BytecodeGenerator_NaryCodeCoverageSlots::ctor(coverage_slots, this, expr);
        let _coverage_slots = rt::guard(coverage_slots);
        if BytecodeGenerator_ExpressionResultScope::IsTest(Self::execution_result(this)) {
            let test_result = BytecodeGenerator_ExpressionResultScope::AsTest(Self::execution_result(this));
            if Expression::ToBooleanIsTrue(first) {
                BytecodeArrayBuilder::Jump(
                    Self::builder(this),
                    BytecodeGenerator_TestResultScope::NewThenLabel(test_result),
                );
            } else {
                Self::VisitNaryLogicalTest(this, Token::kOr, expr, coverage_slots);
            }
            BytecodeGenerator_TestResultScope::SetResultConsumedByTest(test_result);
        } else {
            rt::local!(end_labels, BytecodeLabels);
            BytecodeLabels::ctor(end_labels, Self::zone(this));
            let _end_labels = rt::guard(end_labels);
            if Self::VisitLogicalOrSubExpression(
                this,
                first,
                end_labels,
                BytecodeGenerator_NaryCodeCoverageSlots::GetSlotFor(coverage_slots, 0),
            ) {
                return;
            }
            let _elider = rt::scoped(BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(this));
            let mut i: usize = 0;
            while i < NaryOperation::subsequent_length(expr).wrapping_sub(1) {
                if Self::VisitLogicalOrSubExpression(
                    this,
                    NaryOperation::subsequent(expr, i),
                    end_labels,
                    BytecodeGenerator_NaryCodeCoverageSlots::GetSlotFor(coverage_slots, i.wrapping_add(1)),
                ) {
                    return;
                }
                i = i.wrapping_add(1);
            }
            // We have to visit the last value even if it's true, because we need its
            // actual value.
            Self::VisitForAccumulatorValue(
                this,
                NaryOperation::subsequent(expr, NaryOperation::subsequent_length(expr).wrapping_sub(1)),
            );
            BytecodeLabels::Bind(end_labels, Self::builder(this));
        }
    }

    pub unsafe fn VisitLogicalAndExpression(this: *mut Self, binop: *mut BinaryOperation) {
        let left = BinaryOperation::left(binop);
        let right = BinaryOperation::right(binop);
        let right_coverage_slot =
            Self::AllocateBlockCoverageSlotIfEnabled(this, &raw mut (*binop).base.base, source_range_kind::kRight);
        if BytecodeGenerator_ExpressionResultScope::IsTest(Self::execution_result(this)) {
            let test_result = BytecodeGenerator_ExpressionResultScope::AsTest(Self::execution_result(this));
            if Expression::ToBooleanIsFalse(left) {
                BytecodeArrayBuilder::Jump(
                    Self::builder(this),
                    BytecodeGenerator_TestResultScope::NewElseLabel(test_result),
                );
            } else if Expression::ToBooleanIsTrue(left) && Expression::ToBooleanIsTrue(right) {
                Self::BuildIncrementBlockCoverageCounterIfEnabled(this, right_coverage_slot);
                BytecodeArrayBuilder::Jump(
                    Self::builder(this),
                    BytecodeGenerator_TestResultScope::NewThenLabel(test_result),
                );
            } else {
                Self::VisitLogicalTest(this, Token::kAnd, left, right, right_coverage_slot);
            }
            BytecodeGenerator_TestResultScope::SetResultConsumedByTest(test_result);
        } else {
            rt::local!(end_labels, BytecodeLabels);
            BytecodeLabels::ctor(end_labels, Self::zone(this));
            let _end_labels = rt::guard(end_labels);
            if Self::VisitLogicalAndSubExpression(this, left, end_labels, right_coverage_slot) {
                return;
            }
            Self::VisitInHoleCheckElisionScopeForAccumulatorValue(this, right);
            BytecodeLabels::Bind(end_labels, Self::builder(this));
        }
    }

    pub unsafe fn VisitNaryLogicalAndExpression(this: *mut Self, expr: *mut NaryOperation) {
        let first = NaryOperation::first(expr);
        rt::local!(coverage_slots, BytecodeGenerator_NaryCodeCoverageSlots);
        BytecodeGenerator_NaryCodeCoverageSlots::ctor(coverage_slots, this, expr);
        let _coverage_slots = rt::guard(coverage_slots);
        if BytecodeGenerator_ExpressionResultScope::IsTest(Self::execution_result(this)) {
            let test_result = BytecodeGenerator_ExpressionResultScope::AsTest(Self::execution_result(this));
            if Expression::ToBooleanIsFalse(first) {
                BytecodeArrayBuilder::Jump(
                    Self::builder(this),
                    BytecodeGenerator_TestResultScope::NewElseLabel(test_result),
                );
            } else {
                Self::VisitNaryLogicalTest(this, Token::kAnd, expr, coverage_slots);
            }
            BytecodeGenerator_TestResultScope::SetResultConsumedByTest(test_result);
        } else {
            rt::local!(end_labels, BytecodeLabels);
            BytecodeLabels::ctor(end_labels, Self::zone(this));
            let _end_labels = rt::guard(end_labels);
            if Self::VisitLogicalAndSubExpression(
                this,
                first,
                end_labels,
                BytecodeGenerator_NaryCodeCoverageSlots::GetSlotFor(coverage_slots, 0),
            ) {
                return;
            }
            let _elider = rt::scoped(BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(this));
            let mut i: usize = 0;
            while i < NaryOperation::subsequent_length(expr).wrapping_sub(1) {
                if Self::VisitLogicalAndSubExpression(
                    this,
                    NaryOperation::subsequent(expr, i),
                    end_labels,
                    BytecodeGenerator_NaryCodeCoverageSlots::GetSlotFor(coverage_slots, i.wrapping_add(1)),
                ) {
                    return;
                }
                i = i.wrapping_add(1);
            }
            // We have to visit the last value even if it's false, because we need its
            // actual value.
            Self::VisitForAccumulatorValue(
                this,
                NaryOperation::subsequent(expr, NaryOperation::subsequent_length(expr).wrapping_sub(1)),
            );
            BytecodeLabels::Bind(end_labels, Self::builder(this));
        }
    }

    pub unsafe fn VisitNullishExpression(this: *mut Self, binop: *mut BinaryOperation) {
        let left = BinaryOperation::left(binop);
        let right = BinaryOperation::right(binop);
        let right_coverage_slot =
            Self::AllocateBlockCoverageSlotIfEnabled(this, &raw mut (*binop).base.base, source_range_kind::kRight);
        if BytecodeGenerator_ExpressionResultScope::IsTest(Self::execution_result(this)) {
            let test_result = BytecodeGenerator_ExpressionResultScope::AsTest(Self::execution_result(this));
            if Expression::IsLiteralButNotNullOrUndefined(left) && Expression::ToBooleanIsTrue(left) {
                BytecodeArrayBuilder::Jump(
                    Self::builder(this),
                    BytecodeGenerator_TestResultScope::NewThenLabel(test_result),
                );
            } else if Expression::IsNullOrUndefinedLiteral(left) && Expression::IsNullOrUndefinedLiteral(right) {
                Self::BuildIncrementBlockCoverageCounterIfEnabled(this, right_coverage_slot);
                BytecodeArrayBuilder::Jump(
                    Self::builder(this),
                    BytecodeGenerator_TestResultScope::NewElseLabel(test_result),
                );
            } else {
                Self::VisitLogicalTest(this, Token::kNullish, left, right, right_coverage_slot);
            }
            BytecodeGenerator_TestResultScope::SetResultConsumedByTest(test_result);
        } else {
            rt::local!(end_labels, BytecodeLabels);
            BytecodeLabels::ctor(end_labels, Self::zone(this));
            let _end_labels = rt::guard(end_labels);
            if Self::VisitNullishSubExpression(this, left, end_labels, right_coverage_slot) {
                return;
            }
            Self::VisitInHoleCheckElisionScopeForAccumulatorValue(this, right);
            BytecodeLabels::Bind(end_labels, Self::builder(this));
        }
    }

    pub unsafe fn VisitNaryNullishExpression(this: *mut Self, expr: *mut NaryOperation) {
        let first = NaryOperation::first(expr);
        rt::local!(coverage_slots, BytecodeGenerator_NaryCodeCoverageSlots);
        BytecodeGenerator_NaryCodeCoverageSlots::ctor(coverage_slots, this, expr);
        let _coverage_slots = rt::guard(coverage_slots);
        if BytecodeGenerator_ExpressionResultScope::IsTest(Self::execution_result(this)) {
            let test_result = BytecodeGenerator_ExpressionResultScope::AsTest(Self::execution_result(this));
            if Expression::IsLiteralButNotNullOrUndefined(first) && Expression::ToBooleanIsTrue(first) {
                BytecodeArrayBuilder::Jump(
                    Self::builder(this),
                    BytecodeGenerator_TestResultScope::NewThenLabel(test_result),
                );
            } else {
                Self::VisitNaryLogicalTest(this, Token::kNullish, expr, coverage_slots);
            }
            BytecodeGenerator_TestResultScope::SetResultConsumedByTest(test_result);
        } else {
            rt::local!(end_labels, BytecodeLabels);
            BytecodeLabels::ctor(end_labels, Self::zone(this));
            let _end_labels = rt::guard(end_labels);
            if Self::VisitNullishSubExpression(
                this,
                first,
                end_labels,
                BytecodeGenerator_NaryCodeCoverageSlots::GetSlotFor(coverage_slots, 0),
            ) {
                return;
            }
            let _elider = rt::scoped(BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(this));
            let mut i: usize = 0;
            while i < NaryOperation::subsequent_length(expr).wrapping_sub(1) {
                if Self::VisitNullishSubExpression(
                    this,
                    NaryOperation::subsequent(expr, i),
                    end_labels,
                    BytecodeGenerator_NaryCodeCoverageSlots::GetSlotFor(coverage_slots, i.wrapping_add(1)),
                ) {
                    return;
                }
                i = i.wrapping_add(1);
            }
            // We have to visit the last value even if it's nullish, because we need its
            // actual value.
            Self::VisitForAccumulatorValue(
                this,
                NaryOperation::subsequent(expr, NaryOperation::subsequent_length(expr).wrapping_sub(1)),
            );
            BytecodeLabels::Bind(end_labels, Self::builder(this));
        }
    }

    pub unsafe fn BuildNewLocalActivationContext(this: *mut Self) {
        rt::local!(value_execution_result, BytecodeGenerator_ValueResultScope);
        BytecodeGenerator_ValueResultScope::ctor(value_execution_result, this);
        let _value_execution_result = rt::guard(value_execution_result);
        let scope = Self::closure_scope(this) as *mut Scope;
        let _cmp = CmpEQImpl_Scope_ptr_DeclarationScope_ptr(Self::current_scope(this), Self::closure_scope(this));
        rt::check!(_cmp, V8_Fatal, c"current_scope() == closure_scope()");
        // Create the appropriate context.
        let slot_count = Scope::num_heap_slots(scope).wrapping_sub(Context::MIN_CONTEXT_SLOTS as i32);
        if slot_count <= ConstructorBuiltins::MaximumFunctionContextSlots() {
            match Scope::scope_type(scope) {
                EVAL_SCOPE => {
                    BytecodeArrayBuilder::CreateEvalContext(Self::builder(this), scope, slot_count);
                }
                FUNCTION_SCOPE => {
                    BytecodeArrayBuilder::CreateFunctionContext(Self::builder(this), scope, slot_count);
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        } else {
            let arg = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
            BytecodeArrayBuilder::CallRuntime_Register(
                BytecodeArrayBuilder::StoreAccumulatorInRegister(
                    BytecodeArrayBuilder::LoadLiteral_Scope_ptr(Self::builder(this), scope),
                    arg,
                ),
                Runtime::kNewFunctionContext,
                arg,
            );
            BytecodeRegisterAllocator::ReleaseRegister(Self::register_allocator(this), arg);
        }
    }

    pub unsafe fn BuildLocalActivationContextInitialization(this: *mut Self) {
        let scope = Self::closure_scope(this);
        if DeclarationScope::has_this_declaration(scope) && Variable::IsContextSlot(DeclarationScope::receiver(scope)) {
            let variable = DeclarationScope::receiver(scope);
            let receiver = BytecodeArrayBuilder::Receiver(Self::builder(this));
            // Context variable (at bottom of the context chain).
            BytecodeArrayBuilder::StoreContextSlot(
                BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), receiver),
                BytecodeGenerator_ContextScope::reg(Self::execution_context(this)),
                variable,
                0,
            );
        }
        // Copy parameters into context if necessary.
        let num_parameters = DeclarationScope::num_parameters(scope);
        for i in 0..num_parameters {
            let variable = DeclarationScope::parameter(scope, i);
            if !Variable::IsContextSlot(variable) {
                continue;
            }
            let parameter = BytecodeArrayBuilder::Parameter(Self::builder(this), i);
            // Context variable (at bottom of the context chain).
            BytecodeArrayBuilder::StoreContextSlot(
                BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), parameter),
                BytecodeGenerator_ContextScope::reg(Self::execution_context(this)),
                variable,
                0,
            );
        }
    }

    pub unsafe fn BuildNewLocalBlockContext(this: *mut Self, scope: *mut Scope) {
        rt::local!(value_execution_result, BytecodeGenerator_ValueResultScope);
        BytecodeGenerator_ValueResultScope::ctor(value_execution_result, this);
        let _value_execution_result = rt::guard(value_execution_result);
        BytecodeArrayBuilder::CreateBlockContext(Self::builder(this), scope);
    }

    pub unsafe fn BuildNewLocalWithContext(this: *mut Self, scope: *mut Scope) {
        rt::local!(value_execution_result, BytecodeGenerator_ValueResultScope);
        BytecodeGenerator_ValueResultScope::ctor(value_execution_result, this);
        let _value_execution_result = rt::guard(value_execution_result);
        let extension_object = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::ToObject(Self::builder(this), extension_object);
        BytecodeArrayBuilder::CreateWithContext(Self::builder(this), extension_object, scope);
        BytecodeRegisterAllocator::ReleaseRegister(Self::register_allocator(this), extension_object);
    }

    pub unsafe fn BuildNewLocalCatchContext(this: *mut Self, scope: *mut Scope) {
        rt::local!(value_execution_result, BytecodeGenerator_ValueResultScope);
        BytecodeGenerator_ValueResultScope::ctor(value_execution_result, this);
        let _value_execution_result = rt::guard(value_execution_result);
        let exception = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), exception);
        BytecodeArrayBuilder::CreateCatchContext(Self::builder(this), exception, scope);
        BytecodeRegisterAllocator::ReleaseRegister(Self::register_allocator(this), exception);
    }

    pub unsafe fn VisitLiteralAccessor(this: *mut Self, property: *mut LiteralProperty, value_out: Register) {
        if property.is_null() {
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::LoadNull(Self::builder(this)),
                value_out,
            );
        } else {
            Self::VisitForRegisterValue_Register(this, (*property).value(), value_out);
        }
    }

    pub unsafe fn VisitArgumentsObject(this: *mut Self, variable: *mut Variable) {
        if variable.is_null() {
            return;
        }
        // Allocate and initialize a new arguments object and assign to the
        // {arguments} variable.
        BytecodeArrayBuilder::CreateArguments(
            Self::builder(this),
            DeclarationScope::GetArgumentsType(Self::closure_scope(this)),
        );
        Self::BuildVariableAssignment(
            this,
            variable,
            Token::kAssign,
            hole_check_mode::kElided,
            lookup_hoisting_mode::kNormal,
        );
    }

    pub unsafe fn VisitRestArgumentsArray(this: *mut Self, rest: *mut Variable) {
        if rest.is_null() {
            return;
        }
        // Allocate and initialize a new rest parameter and assign to the {rest}
        // variable.
        BytecodeArrayBuilder::CreateArguments(Self::builder(this), create_arguments_type::kRestParameter);
        Self::BuildVariableAssignment(
            this,
            rest,
            Token::kAssign,
            hole_check_mode::kElided,
            lookup_hoisting_mode::kNormal,
        );
    }

    pub unsafe fn VisitThisFunctionVariable(this: *mut Self, variable: *mut Variable) {
        if variable.is_null() {
            return;
        }
        // Store the closure we were called with in the given variable.
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), Register::function_closure());
        Self::BuildVariableAssignment(
            this,
            variable,
            Token::kInit,
            hole_check_mode::kElided,
            lookup_hoisting_mode::kNormal,
        );
    }

    pub unsafe fn VisitNewTargetVariable(this: *mut Self, variable: *mut Variable) {
        if variable.is_null() {
            return;
        }
        // The generator resume trampoline abuses the new.target register
        // to pass in the generator object.  In ordinary calls, new.target is always
        // undefined because generator functions are non-constructible, so don't
        // assign anything to the new.target variable.
        if IsResumableFunction(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(this)))) {
            return;
        }
        if Variable::location(variable) == LOCAL {
            // The new.target register was already assigned by entry trampoline.
            return;
        }
        // Store the new target we were called with in the given variable.
        BytecodeArrayBuilder::LoadAccumulatorWithRegister(Self::builder(this), Self::incoming_new_target(this));
        Self::BuildVariableAssignment(
            this,
            variable,
            Token::kInit,
            hole_check_mode::kElided,
            lookup_hoisting_mode::kNormal,
        );
    }

    /// Create a generator object if necessary and initialize the
    /// {.generator_object} variable.
    pub unsafe fn BuildGeneratorObjectVariableInitialization(this: *mut Self) {
        let generator_object_var = DeclarationScope::generator_object_var(Self::closure_scope(this));
        let _register_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
        let args = BytecodeRegisterAllocator::NewRegisterList(Self::register_allocator(this), 2);
        let function_id: Runtime_FunctionId =
            if (IsAsyncFunction(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(this))))
                && !IsAsyncGeneratorFunction(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(
                    this,
                )))))
                || IsModuleWithTopLevelAwait(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(
                    this,
                ))))
            {
                Runtime::kInlineAsyncFunctionEnter
            } else {
                Runtime::kInlineCreateJSGeneratorObject
            };
        BytecodeArrayBuilder::StoreAccumulatorInRegister(
            BytecodeArrayBuilder::CallRuntime_RegisterList(
                BytecodeArrayBuilder::MoveRegister(
                    BytecodeArrayBuilder::MoveRegister(
                        Self::builder(this),
                        Register::function_closure(),
                        args.op_index(0),
                    ),
                    BytecodeArrayBuilder::Receiver(Self::builder(this)),
                    args.op_index(1),
                ),
                function_id,
                args,
            ),
            Self::generator_object(this),
        );
        if Variable::location(generator_object_var) == LOCAL {
            // The generator object register is already set to the variable's local
            // register.
        } else {
            Self::BuildVariableAssignment(
                this,
                generator_object_var,
                Token::kInit,
                hole_check_mode::kElided,
                lookup_hoisting_mode::kNormal,
            );
        }
    }

    pub unsafe fn BuildPushUndefinedIntoRegisterList(this: *mut Self, reg_list: *mut RegisterList) {
        let reg = BytecodeRegisterAllocator::GrowRegisterList(Self::register_allocator(this), reg_list);
        BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadUndefined(Self::builder(this)), reg);
    }

    pub unsafe fn BuildLoadPropertyKey(this: *mut Self, property: *mut LiteralProperty, out_reg: Register) {
        if Expression::IsStringLiteral((*property).key()) {
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::LoadLiteral_AstRawString_ptr(
                    Self::builder(this),
                    Literal::AsRawString(AstNode::AsLiteral((*property).key() as *mut AstNode)),
                ),
                out_reg,
            );
        } else {
            Self::VisitForAccumulatorValue(this, (*property).key());
            BytecodeArrayBuilder::StoreAccumulatorInRegister(
                BytecodeArrayBuilder::ToName(Self::builder(this)),
                out_reg,
            );
        }
    }

    pub unsafe fn AllocateBlockCoverageSlotIfEnabled(
        this: *mut Self,
        node: *mut AstNode,
        kind: SourceRangeKind,
    ) -> i32 {
        if (*this).block_coverage_builder_.is_null() {
            BlockCoverageBuilder::kNoCoverageArraySlot
        } else {
            BlockCoverageBuilder::AllocateBlockCoverageSlot(
                (*this).block_coverage_builder_,
                node as *mut ZoneObject,
                kind,
            )
        }
    }

    pub unsafe fn AllocateNaryBlockCoverageSlotIfEnabled(
        this: *mut Self,
        node: *mut NaryOperation,
        index: usize,
    ) -> i32 {
        if (*this).block_coverage_builder_.is_null() {
            BlockCoverageBuilder::kNoCoverageArraySlot
        } else {
            BlockCoverageBuilder::AllocateNaryBlockCoverageSlot((*this).block_coverage_builder_, node, index)
        }
    }

    pub unsafe fn AllocateConditionalChainBlockCoverageSlotIfEnabled(
        this: *mut Self,
        node: *mut ConditionalChain,
        kind: SourceRangeKind,
        index: usize,
    ) -> i32 {
        if (*this).block_coverage_builder_.is_null() {
            BlockCoverageBuilder::kNoCoverageArraySlot
        } else {
            BlockCoverageBuilder::AllocateConditionalChainBlockCoverageSlot(
                (*this).block_coverage_builder_,
                node,
                kind,
                index,
            )
        }
    }

    pub unsafe fn BuildIncrementBlockCoverageCounterIfEnabled_AstNode_ptr(
        this: *mut Self,
        node: *mut AstNode,
        kind: SourceRangeKind,
    ) {
        if (*this).block_coverage_builder_.is_null() {
            return;
        }
        BlockCoverageBuilder::IncrementBlockCounter_ZoneObject_ptr(
            (*this).block_coverage_builder_,
            node as *mut ZoneObject,
            kind,
        );
    }

    pub unsafe fn BuildIncrementBlockCoverageCounterIfEnabled(this: *mut Self, coverage_array_slot: i32) {
        if !(*this).block_coverage_builder_.is_null() {
            BlockCoverageBuilder::IncrementBlockCounter((*this).block_coverage_builder_, coverage_array_slot);
        }
    }

    /// Visitors for obtaining expression result in the accumulator, in a
    /// register, or just getting the effect. Some visitors return a TypeHint
    /// which specifies the type of the result of the visited expression.
    /// Visits the expression |expr| and places the result in the accumulator.
    pub unsafe fn VisitForAccumulatorValue(this: *mut Self, expr: *mut Expression) -> BytecodeGenerator_TypeHint {
        rt::local!(accumulator_scope, BytecodeGenerator_ValueResultScope);
        BytecodeGenerator_ValueResultScope::ctor(accumulator_scope, this);
        let _accumulator_scope = rt::guard(accumulator_scope);
        Self::VisitForAccumulatorValueImpl(this, expr, accumulator_scope)
    }

    pub unsafe fn VisitForAccumulatorValueAsPropertyKey(
        this: *mut Self,
        expr: *mut Expression,
    ) -> BytecodeGenerator_TypeHint {
        rt::local!(accumulator_scope, BytecodeGenerator_ValueResultScope);
        BytecodeGenerator_ValueResultScope::ctor_Kind(
            accumulator_scope,
            this,
            BytecodeGenerator_ExpressionResultScope::kValueAsPropertyKey,
        );
        let _accumulator_scope = rt::guard(accumulator_scope);
        Self::VisitForAccumulatorValueImpl(this, expr, accumulator_scope)
    }

    pub unsafe fn VisitForAccumulatorValueImpl(
        this: *mut Self,
        expr: *mut Expression,
        accumulator_scope: *mut BytecodeGenerator_ValueResultScope,
    ) -> BytecodeGenerator_TypeHint {
        Self::Visit(this, expr as *mut AstNode);
        // Record the type hint for the result of current expression in accumulator.
        let type_hint = BytecodeGenerator_ExpressionResultScope::type_hint(
            accumulator_scope as *const BytecodeGenerator_ExpressionResultScope,
        );
        let optimizer = BytecodeArrayBuilder::GetRegisterOptimizer(Self::builder(this));
        if !optimizer.is_null() && type_hint != Self::kUnknown {
            BytecodeRegisterOptimizer::SetTypeHintForAccumulator(optimizer, type_hint);
        }
        type_hint
    }

    pub unsafe fn VisitForAccumulatorValueOrTheHole(this: *mut Self, expr: *mut Expression) {
        if expr.is_null() {
            BytecodeArrayBuilder::LoadTheHole(Self::builder(this));
        } else {
            Self::VisitForAccumulatorValue(this, expr);
        }
    }

    /// Visits the expression |expr| and discards the result.
    pub unsafe fn VisitForEffect(this: *mut Self, expr: *mut Expression) {
        rt::local!(effect_scope, BytecodeGenerator_EffectResultScope);
        BytecodeGenerator_EffectResultScope::ctor(effect_scope, this);
        let _effect_scope = rt::guard(effect_scope);
        Self::Visit(this, expr as *mut AstNode);
    }

    /// Visits the expression |expr| and returns the register containing
    /// the expression result.
    pub unsafe fn VisitForRegisterValue(this: *mut Self, expr: *mut Expression) -> Register {
        Self::VisitForAccumulatorValue(this, expr);
        let result = BytecodeRegisterAllocator::NewRegister(Self::register_allocator(this));
        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), result);
        result
    }

    /// Visits the expression |expr| and stores the expression result in
    /// |destination|.
    #[inline(always)]
    pub unsafe fn VisitForRegisterValue_Register(this: *mut Self, expr: *mut Expression, destination: Register) {
        rt::local!(register_scope, BytecodeGenerator_ValueResultScope);
        BytecodeGenerator_ValueResultScope::ctor(register_scope, this);
        let _register_scope = rt::guard(register_scope);
        Self::Visit(this, expr as *mut AstNode);
        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), destination);
    }

    /// Visits the expression |expr| and pushes the result into a new register
    /// added to the end of |reg_list|.
    pub unsafe fn VisitAndPushIntoRegisterList(this: *mut Self, expr: *mut Expression, reg_list: *mut RegisterList) {
        {
            rt::local!(register_scope, BytecodeGenerator_ValueResultScope);
            BytecodeGenerator_ValueResultScope::ctor(register_scope, this);
            let _register_scope = rt::guard(register_scope);
            Self::Visit(this, expr as *mut AstNode);
        }
        // Grow the register list after visiting the expression to avoid reserving
        // the register across the expression evaluation, which could cause memory
        // leaks for deep expressions due to dead objects being kept alive by pointers
        // in registers.
        let destination = BytecodeRegisterAllocator::GrowRegisterList(Self::register_allocator(this), reg_list);
        BytecodeArrayBuilder::StoreAccumulatorInRegister(Self::builder(this), destination);
    }

    pub unsafe fn BuildTest(
        this: *mut Self,
        mode: BytecodeArrayBuilder_ToBooleanMode,
        then_labels: *mut BytecodeLabels,
        else_labels: *mut BytecodeLabels,
        fallthrough: BytecodeGenerator_TestFallthrough,
    ) {
        match fallthrough {
            bytecode_generator_test_fallthrough::kThen => {
                BytecodeArrayBuilder::JumpIfFalse(Self::builder(this), mode, BytecodeLabels::New(else_labels));
            }
            bytecode_generator_test_fallthrough::kElse => {
                BytecodeArrayBuilder::JumpIfTrue(Self::builder(this), mode, BytecodeLabels::New(then_labels));
            }
            bytecode_generator_test_fallthrough::kNone => {
                BytecodeArrayBuilder::JumpIfTrue(Self::builder(this), mode, BytecodeLabels::New(then_labels));
                BytecodeArrayBuilder::Jump(Self::builder(this), BytecodeLabels::New(else_labels));
            }
            _ => {}
        }
    }

    /// Visits the expression |expr| for testing its boolean value and jumping to the
    /// |then| or |other| label depending on value and short-circuit semantics
    pub unsafe fn VisitForTest(
        this: *mut Self,
        expr: *mut Expression,
        mut then_labels: *mut BytecodeLabels,
        mut else_labels: *mut BytecodeLabels,
        mut fallthrough: BytecodeGenerator_TestFallthrough,
    ) {
        let result_consumed: bool;
        let type_hint: BytecodeGenerator_TypeHint;
        {
            // To make sure that all temporary registers are returned before generating
            // jumps below, we ensure that the result scope is deleted before doing so.
            // Dead registers might be materialized otherwise.
            rt::local!(test_result, BytecodeGenerator_TestResultScope);
            BytecodeGenerator_TestResultScope::ctor(test_result, this, then_labels, else_labels, fallthrough);
            let _test_result = rt::guard(test_result);
            Self::Visit(this, expr as *mut AstNode);
            result_consumed = BytecodeGenerator_TestResultScope::result_consumed_by_test(test_result);
            type_hint = BytecodeGenerator_ExpressionResultScope::type_hint(
                test_result as *const BytecodeGenerator_ExpressionResultScope,
            );
            // Labels and fallthrough might have been mutated, so update based on
            // TestResultScope.
            then_labels = BytecodeGenerator_TestResultScope::then_labels(test_result);
            else_labels = BytecodeGenerator_TestResultScope::else_labels(test_result);
            fallthrough = BytecodeGenerator_TestResultScope::fallthrough(test_result);
        }
        if !result_consumed {
            Self::BuildTest(this, Self::ToBooleanModeFromTypeHint(type_hint), then_labels, else_labels, fallthrough);
        }
    }

    /// Visits the expression |expr| for testing its nullish value and jumping to the
    /// |then| or |other| label depending on value and short-circuit semantics
    pub unsafe fn VisitForNullishTest(
        this: *mut Self,
        expr: *mut Expression,
        then_labels: *mut BytecodeLabels,
        test_next_labels: *mut BytecodeLabels,
        else_labels: *mut BytecodeLabels,
    ) {
        // Nullish short circuits on undefined or null, otherwise we fall back to
        // BuildTest with no fallthrough.
        // TODO(joshualitt): We should do this in a TestResultScope.
        let type_hint = Self::VisitForAccumulatorValue(this, expr);
        let mode = Self::ToBooleanModeFromTypeHint(type_hint);
        // Skip the nullish shortcircuit if we already have a boolean.
        if mode != bytecode_array_builder_to_boolean_mode::kAlreadyBoolean {
            BytecodeArrayBuilder::JumpIfUndefinedOrNull(Self::builder(this), BytecodeLabels::New(test_next_labels));
        }
        Self::BuildTest(this, mode, then_labels, else_labels, bytecode_generator_test_fallthrough::kNone);
    }

    pub unsafe fn VisitInSameTestExecutionScope(this: *mut Self, expr: *mut Expression) {
        {
            let _reg_scope = rt::scoped(BytecodeGenerator_RegisterAllocationScope::new(this));
            Self::Visit(this, expr as *mut AstNode);
        }
        if !BytecodeGenerator_TestResultScope::result_consumed_by_test(BytecodeGenerator_ExpressionResultScope::AsTest(
            Self::execution_result(this),
        )) {
            let result_scope = BytecodeGenerator_ExpressionResultScope::AsTest(Self::execution_result(this));
            Self::BuildTest(
                this,
                Self::ToBooleanModeFromTypeHint(BytecodeGenerator_ExpressionResultScope::type_hint(
                    result_scope as *const BytecodeGenerator_ExpressionResultScope,
                )),
                BytecodeGenerator_TestResultScope::then_labels(result_scope),
                BytecodeGenerator_TestResultScope::else_labels(result_scope),
                BytecodeGenerator_TestResultScope::fallthrough(result_scope),
            );
            BytecodeGenerator_TestResultScope::SetResultConsumedByTest(result_scope);
        }
    }

    /// Visit a statement and switch scopes, the context is in the accumulator.
    pub unsafe fn VisitInScope(this: *mut Self, stmt: *mut Statement, scope: *mut Scope) {
        let _current_scope = rt::scoped(BytecodeGenerator_CurrentScope::new(this, scope));
        rt::local!(context_scope, BytecodeGenerator_ContextScope);
        BytecodeGenerator_ContextScope::ctor(context_scope, this, scope, Register::new(Register::kInvalidIndex));
        let _context_scope = rt::guard(context_scope);
        Self::Visit(this, stmt as *mut AstNode);
    }

    pub unsafe fn VisitInHoleCheckElisionScopeForAccumulatorValue(
        this: *mut Self,
        expr: *mut Expression,
    ) -> BytecodeGenerator_TypeHint {
        let _elider = rt::scoped(BytecodeGenerator_HoleCheckElisionScope::new_BytecodeGenerator_ptr(this));
        Self::VisitForAccumulatorValue(this, expr)
    }

    pub unsafe fn GetRegisterForLocalVariable(this: *mut Self, variable: *mut Variable) -> Register {
        BytecodeArrayBuilder::Local(Self::builder(this), Variable::index(variable))
    }

    pub unsafe fn GetTypeHintForLocalVariable(this: *mut Self, variable: *mut Variable) -> BytecodeGenerator_TypeHint {
        let optimizer = BytecodeArrayBuilder::GetRegisterOptimizer(Self::builder(this));
        if !optimizer.is_null() {
            let reg = Self::GetRegisterForLocalVariable(this, variable);
            return BytecodeRegisterOptimizer::GetTypeHint(optimizer, reg);
        }
        Self::kAny
    }

    #[inline]
    pub unsafe fn function_kind(this: *const Self) -> FunctionKind {
        FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(this)))
    }

    #[inline]
    pub unsafe fn language_mode(this: *const Self) -> LanguageMode { Scope::language_mode(Self::current_scope(this)) }

    #[inline]
    pub unsafe fn incoming_new_target(this: *const Self) -> Register {
        rt::check!(
            (*this).incoming_new_target_or_generator_.is_valid(),
            V8_Fatal,
            c"incoming_new_target_or_generator_.is_valid()"
        );
        (*this).incoming_new_target_or_generator_
    }

    #[inline]
    pub unsafe fn generator_object(this: *const Self) -> Register {
        rt::check!(
            (*this).incoming_new_target_or_generator_.is_valid(),
            V8_Fatal,
            c"incoming_new_target_or_generator_.is_valid()"
        );
        (*this).incoming_new_target_or_generator_
    }

    #[inline]
    pub unsafe fn feedback_spec(this: *mut Self) -> *mut FeedbackVectorSpec {
        UnoptimizedCompilationInfo::feedback_vector_spec(Self::info(this))
    }

    #[inline]
    pub unsafe fn feedback_index(this: *const Self, slot: FeedbackSlot) -> i32 { FeedbackVector::GetIndex(slot) }

    /// Returns a cached slot, or create and cache a new slot if one doesn't
    /// already exists.
    pub unsafe fn GetCachedLoadGlobalICSlot(
        this: *mut Self,
        typeof_mode: TypeofMode,
        variable: *mut Variable,
    ) -> FeedbackSlot {
        let slot_kind: BytecodeGenerator_FeedbackSlotCache_SlotKind = if typeof_mode == typeof_mode::kInside {
            bytecode_generator_feedback_slot_cache_slot_kind::kLoadGlobalInsideTypeof
        } else {
            bytecode_generator_feedback_slot_cache_slot_kind::kLoadGlobalNotInsideTypeof
        };
        let mut slot = FeedbackSlot::new_i32(BytecodeGenerator_FeedbackSlotCache::Get(
            Self::feedback_slot_cache(this),
            slot_kind,
            variable,
        ));
        if !slot.IsInvalid() {
            return slot;
        }
        slot = FeedbackVectorSpec::AddLoadGlobalICSlot(Self::feedback_spec(this), typeof_mode);
        BytecodeGenerator_FeedbackSlotCache::Put(
            Self::feedback_slot_cache(this),
            slot_kind,
            variable,
            Self::feedback_index(this, slot),
        );
        slot
    }

    pub unsafe fn GetCachedStoreGlobalICSlot(
        this: *mut Self,
        language_mode: LanguageMode,
        variable: *mut Variable,
    ) -> FeedbackSlot {
        let slot_kind: BytecodeGenerator_FeedbackSlotCache_SlotKind = if is_strict(language_mode) {
            bytecode_generator_feedback_slot_cache_slot_kind::kStoreGlobalStrict
        } else {
            bytecode_generator_feedback_slot_cache_slot_kind::kStoreGlobalSloppy
        };
        let mut slot = FeedbackSlot::new_i32(BytecodeGenerator_FeedbackSlotCache::Get(
            Self::feedback_slot_cache(this),
            slot_kind,
            variable,
        ));
        if !slot.IsInvalid() {
            return slot;
        }
        slot = FeedbackVectorSpec::AddStoreGlobalICSlot(Self::feedback_spec(this), language_mode);
        BytecodeGenerator_FeedbackSlotCache::Put(
            Self::feedback_slot_cache(this),
            slot_kind,
            variable,
            Self::feedback_index(this, slot),
        );
        slot
    }

    pub unsafe fn GetCachedLoadICSlot(
        this: *mut Self,
        expr: *const Expression,
        name: *const AstRawString,
    ) -> FeedbackSlot {
        if !(*v8_flags.p()).ignition_share_named_property_feedback.to_bool() {
            return FeedbackVectorSpec::AddLoadICSlot(Self::feedback_spec(this));
        }
        let slot_kind = bytecode_generator_feedback_slot_cache_slot_kind::kLoadProperty;
        if !(*expr).base.IsVariableProxy() {
            return FeedbackVectorSpec::AddLoadICSlot(Self::feedback_spec(this));
        }
        let proxy = AstNode::AsVariableProxy_const(expr as *const AstNode);
        let mut slot = FeedbackSlot::new_i32(BytecodeGenerator_FeedbackSlotCache::Get_i32(
            Self::feedback_slot_cache(this),
            slot_kind,
            Variable::index(VariableProxy::var(proxy)),
            name,
        ));
        if !slot.IsInvalid() {
            return slot;
        }
        slot = FeedbackVectorSpec::AddLoadICSlot(Self::feedback_spec(this));
        BytecodeGenerator_FeedbackSlotCache::Put_i32(
            Self::feedback_slot_cache(this),
            slot_kind,
            Variable::index(VariableProxy::var(proxy)),
            name,
            Self::feedback_index(this, slot),
        );
        slot
    }

    pub unsafe fn GetCachedLoadSuperICSlot(this: *mut Self, name: *const AstRawString) -> FeedbackSlot {
        if !(*v8_flags.p()).ignition_share_named_property_feedback.to_bool() {
            return FeedbackVectorSpec::AddLoadICSlot(Self::feedback_spec(this));
        }
        let slot_kind = bytecode_generator_feedback_slot_cache_slot_kind::kLoadSuperProperty;
        let mut slot = FeedbackSlot::new_i32(BytecodeGenerator_FeedbackSlotCache::Get_AstRawString_ptr(
            Self::feedback_slot_cache(this),
            slot_kind,
            name,
        ));
        if !slot.IsInvalid() {
            return slot;
        }
        slot = FeedbackVectorSpec::AddLoadICSlot(Self::feedback_spec(this));
        BytecodeGenerator_FeedbackSlotCache::Put_AstRawString_ptr(
            Self::feedback_slot_cache(this),
            slot_kind,
            name,
            Self::feedback_index(this, slot),
        );
        slot
    }

    pub unsafe fn GetCachedStoreICSlot(
        this: *mut Self,
        expr: *const Expression,
        name: *const AstRawString,
    ) -> FeedbackSlot {
        if !(*v8_flags.p()).ignition_share_named_property_feedback.to_bool() {
            return FeedbackVectorSpec::AddStoreICSlot(Self::feedback_spec(this), Self::language_mode(this));
        }
        let slot_kind: BytecodeGenerator_FeedbackSlotCache_SlotKind = if is_strict(Self::language_mode(this)) {
            bytecode_generator_feedback_slot_cache_slot_kind::kSetNamedStrict
        } else {
            bytecode_generator_feedback_slot_cache_slot_kind::kSetNamedSloppy
        };
        if !(*expr).base.IsVariableProxy() {
            return FeedbackVectorSpec::AddStoreICSlot(Self::feedback_spec(this), Self::language_mode(this));
        }
        let proxy = AstNode::AsVariableProxy_const(expr as *const AstNode);
        let mut slot = FeedbackSlot::new_i32(BytecodeGenerator_FeedbackSlotCache::Get_i32(
            Self::feedback_slot_cache(this),
            slot_kind,
            Variable::index(VariableProxy::var(proxy)),
            name,
        ));
        if !slot.IsInvalid() {
            return slot;
        }
        slot = FeedbackVectorSpec::AddStoreICSlot(Self::feedback_spec(this), Self::language_mode(this));
        BytecodeGenerator_FeedbackSlotCache::Put_i32(
            Self::feedback_slot_cache(this),
            slot_kind,
            Variable::index(VariableProxy::var(proxy)),
            name,
            Self::feedback_index(this, slot),
        );
        slot
    }

    pub unsafe fn GetNewClosureSlot(this: *mut Self, literal: *mut FunctionLiteral) -> i32 {
        let index = FeedbackVectorSpec::AddCreateClosureParameterCount(
            Self::feedback_spec(this),
            JSParameterCount(FunctionLiteral::parameter_count(literal)) as u16,
        );
        index
    }

    pub unsafe fn GetDummyCompareICSlot(this: *mut Self) -> FeedbackSlot {
        SharedFeedbackSlot::Get(&raw mut (*this).dummy_feedback_slot_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeAssignments {
    pub var: *mut Variable,
    pub hole_check_mode: HoleCheckMode,
    pub properties: ZoneVector_379b,
    pub duplicates: flat_hash_set_edcb,
}

impl PrototypeAssignments {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { flat_hash_set_edcb::absl_dtor_9d6e1(&raw mut (*this).duplicates); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator {
    pub stack_limit_: usize,
    pub stack_overflow_: bool,
    pub local_isolate_: *mut LocalIsolate,
    pub zone_: *mut Zone,
    pub builder_: BytecodeArrayBuilder,
    pub info_: *mut UnoptimizedCompilationInfo,
    pub ast_string_constants_: *const AstStringConstants,
    pub closure_scope_: *mut DeclarationScope,
    pub current_scope_: *mut Scope,
    /// External vector of literals to be eagerly compiled.
    pub eager_inner_literals_: *mut vector_FunctionLiteral_ptr,
    pub script_: Handle<Script>,
    pub feedback_slot_cache_: *mut BytecodeGenerator_FeedbackSlotCache,
    pub top_level_builder_: *mut BytecodeGenerator_TopLevelDeclarationsBuilder,
    pub block_coverage_builder_: *mut BlockCoverageBuilder,
    pub function_literals_: ZoneVector_pair_FunctionLiteral_ptr_usize,
    pub native_function_literals_: ZoneVector_b0f7,
    pub object_literals_: ZoneVector_04d5,
    pub array_literals_: ZoneVector_011a,
    pub class_literals_: ZoneVector_pair_ClassLiteral_ptr_usize,
    pub template_objects_: ZoneVector_pair_GetTemplateObject_ptr_usize,
    pub vars_in_hole_check_bitmap_: ZoneVector<*mut Variable>,
    pub eval_calls_: ZoneVector_pair_Call_ptr_Scope_ptr,
    pub proto_assign_seq_: ZoneVector_8bb0,
    pub execution_control_: *mut BytecodeGenerator_ControlScope,
    pub execution_context_: *mut BytecodeGenerator_ContextScope,
    pub execution_result_: *mut BytecodeGenerator_ExpressionResultScope,
    pub incoming_new_target_or_generator_: Register,
    pub current_disposables_stack_: Register,
    pub optional_chaining_null_labels_: *mut BytecodeLabels,
    /// Dummy feedback slot for compare operations, where we don't care about
    /// feedback
    pub dummy_feedback_slot_: SharedFeedbackSlot,
    pub generator_jump_table_: *mut BytecodeJumpTable,
    pub suspend_count_: i32,
    /// TODO(solanes): assess if we can move loop_depth_ into LoopScope.
    pub loop_depth_: i32,
    /// Variables for which hole checks have been emitted in the current basic
    /// block. Managed by HoleCheckElisionScope and HoleCheckElisionMergeScope.
    pub hole_check_bitmap_: usize,
    pub current_loop_scope_: *mut BytecodeGenerator_LoopScope,
    pub current_for_in_scope_: *mut BytecodeGenerator_ForInScope,
    pub catch_prediction_: HandlerTable_CatchPrediction,
}

impl BytecodeGenerator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeArrayBuilder::dtor(&raw mut (*this).builder_); }
}

pub type BytecodeGenerator_TypeHint = u8;
impl BytecodeGenerator {
    pub const kBoolean: BytecodeGenerator_TypeHint = 1 << 0;
    pub const kInternalizedString: BytecodeGenerator_TypeHint = 1 << 1;
    pub const kString: BytecodeGenerator_TypeHint = Self::kInternalizedString | (1 << 2);
    pub const kAny: BytecodeGenerator_TypeHint = Self::kBoolean | Self::kString;
    pub const kUnknown: BytecodeGenerator_TypeHint = 0xFF;

    /// Check if hint2 is same or the subtype of hint1.
    #[inline]
    pub unsafe fn IsSameOrSubTypeHint(hint1: BytecodeGenerator_TypeHint, hint2: BytecodeGenerator_TypeHint) -> bool {
        hint1 == (hint1 | hint2)
    }

    #[inline]
    pub unsafe fn IsStringTypeHint(hint: BytecodeGenerator_TypeHint) -> bool {
        Self::IsSameOrSubTypeHint(Self::kString, hint)
    }
}

pub type BytecodeGenerator_TestFallthrough = i32;
pub mod bytecode_generator_test_fallthrough {
    pub const kThen: i32 = 0;
    pub const kElse: i32 = 1;
    pub const kNone: i32 = 2;
}

pub type BytecodeGenerator_AccumulatorPreservingMode = i32;
pub mod bytecode_generator_accumulator_preserving_mode {
    pub const kNone: i32 = 0;
    pub const kPreserve: i32 = 1;
}

/// An assignment has to evaluate its LHS before its RHS, but has to assign
/// to the LHS after both evaluations are done. This class stores the data
/// computed in the LHS evaluation that has to live across the RHS
/// evaluation, and is used in the actual LHS assignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator_AssignmentLhsData {
    pub assign_type_: AssignType,
    /// Different assignment types use different fields:
    ///
    /// NON_PROPERTY: expr
    /// NAMED_PROPERTY: object_expr, object, name
    /// KEYED_PROPERTY, PRIVATE_METHOD: object, key
    /// NAMED_SUPER_PROPERTY: super_property_args
    /// KEYED_SUPER_PROPERT:  super_property_args
    /// PRIVATE_FIELD: object, name
    pub expr_: *mut Expression,
    pub super_property_args_: RegisterList,
    pub object_: Register,
    pub key_: Register,
    pub object_expr_: *mut Expression,
    pub name_: *const AstRawString,
    pub is_private_field_: bool,
    pub slot_index_: i32,
    pub depth_: i32,
}

impl BytecodeGenerator_AssignmentLhsData {
    #[inline]
    pub unsafe fn assign_type(this: *const Self) -> AssignType { (*this).assign_type_ }

    #[inline]
    pub unsafe fn is_private_field(this: *const Self) -> bool { (*this).is_private_field_ }

    #[inline]
    pub unsafe fn expr(this: *const Self) -> *mut Expression { (*this).expr_ }

    #[inline]
    pub unsafe fn object_expr(this: *const Self) -> *mut Expression { (*this).object_expr_ }

    #[inline]
    pub unsafe fn object(this: *const Self) -> Register { (*this).object_ }

    #[inline]
    pub unsafe fn key(this: *const Self) -> Register { (*this).key_ }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const AstRawString { (*this).name_ }

    #[inline]
    pub unsafe fn super_property_args(this: *const Self) -> RegisterList { (*this).super_property_args_ }

    #[inline]
    pub unsafe fn slot_index(this: *const Self) -> i32 { (*this).slot_index_ }

    #[inline]
    pub unsafe fn depth(this: *const Self) -> i32 { (*this).depth_ }

    #[inline]
    pub unsafe fn new(
        assign_type: AssignType,
        expr: *mut Expression,
        super_property_args: RegisterList,
        object: Register,
        key: Register,
        object_expr: *mut Expression,
        name: *const AstRawString,
        is_private_field: bool,
        slot_index: i32,
        depth: i32,
    ) -> Self {
        Self {
            assign_type_: assign_type,
            expr_: expr,
            super_property_args_: super_property_args,
            object_: object,
            key_: key,
            object_expr_: object_expr,
            name_: name,
            is_private_field_: is_private_field,
            slot_index_: slot_index,
            depth_: depth,
        }
    }
}

impl BytecodeGenerator {
    #[inline]
    pub unsafe fn CheckStackOverflow(this: *mut Self) -> bool {
        if (*this).stack_overflow_ {
            return true;
        }
        if GetCurrentStackPosition() < (*this).stack_limit_ {
            (*this).stack_overflow_ = true;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn HasStackOverflow(this: *const Self) -> bool { (*this).stack_overflow_ }

    #[inline]
    pub unsafe fn InitializeAstVisitor(this: *mut Self, stack_limit: usize) {
        (*this).stack_limit_ = stack_limit;
        (*this).stack_overflow_ = false;
    }

    #[inline]
    pub unsafe fn SetStackOverflow(this: *mut Self) { (*this).stack_overflow_ = true; }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, node: *mut AstNode) {
        if Self::CheckStackOverflow(this) {
            return;
        }
        Self::VisitNoStackOverflowCheck(this, node);
    }

    #[inline]
    pub unsafe fn VisitNoStackOverflowCheck(this: *mut Self, node: *mut AstNode) {
        match (*node).node_type() {
            AstNode::kVariableDeclaration => {
                Self::VisitVariableDeclaration(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut VariableDeclaration,
                );
            }
            AstNode::kFunctionDeclaration => {
                Self::VisitFunctionDeclaration(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut FunctionDeclaration,
                );
            }
            AstNode::kDoWhileStatement => {
                Self::VisitDoWhileStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut DoWhileStatement,
                );
            }
            AstNode::kWhileStatement => {
                Self::VisitWhileStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut WhileStatement,
                );
            }
            AstNode::kForStatement => {
                Self::VisitForStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ForStatement,
                );
            }
            AstNode::kForInStatement => {
                Self::VisitForInStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ForInStatement,
                );
            }
            AstNode::kForOfStatement => {
                Self::VisitForOfStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ForOfStatement,
                );
            }
            AstNode::kBlock => {
                Self::VisitBlock(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Block);
            }
            AstNode::kSwitchStatement => {
                Self::VisitSwitchStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SwitchStatement,
                );
            }
            AstNode::kExpressionStatement => {
                Self::VisitExpressionStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ExpressionStatement,
                );
            }
            AstNode::kEmptyStatement => {
                Self::VisitEmptyStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut EmptyStatement,
                );
            }
            AstNode::kSloppyBlockFunctionStatement => {
                Self::VisitSloppyBlockFunctionStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SloppyBlockFunctionStatement,
                );
            }
            AstNode::kIfStatement => {
                Self::VisitIfStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut IfStatement,
                );
            }
            AstNode::kContinueStatement => {
                Self::VisitContinueStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ContinueStatement,
                );
            }
            AstNode::kBreakStatement => {
                Self::VisitBreakStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut BreakStatement,
                );
            }
            AstNode::kReturnStatement => {
                Self::VisitReturnStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ReturnStatement,
                );
            }
            AstNode::kWithStatement => {
                Self::VisitWithStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut WithStatement,
                );
            }
            AstNode::kTryCatchStatement => {
                Self::VisitTryCatchStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut TryCatchStatement,
                );
            }
            AstNode::kTryFinallyStatement => {
                Self::VisitTryFinallyStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut TryFinallyStatement,
                );
            }
            AstNode::kDebuggerStatement => {
                Self::VisitDebuggerStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut DebuggerStatement,
                );
            }
            AstNode::kInitializeClassMembersStatement => {
                Self::VisitInitializeClassMembersStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut InitializeClassMembersStatement,
                );
            }
            AstNode::kInitializeClassStaticElementsStatement => {
                Self::VisitInitializeClassStaticElementsStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut InitializeClassStaticElementsStatement,
                );
            }
            AstNode::kAutoAccessorGetterBody => {
                Self::VisitAutoAccessorGetterBody(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut AutoAccessorGetterBody,
                );
            }
            AstNode::kAutoAccessorSetterBody => {
                Self::VisitAutoAccessorSetterBody(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut AutoAccessorSetterBody,
                );
            }
            AstNode::kRegExpLiteral => {
                Self::VisitRegExpLiteral(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut RegExpLiteral,
                );
            }
            AstNode::kObjectLiteral => {
                Self::VisitObjectLiteral(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ObjectLiteral,
                );
            }
            AstNode::kArrayLiteral => {
                Self::VisitArrayLiteral(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ArrayLiteral,
                );
            }
            AstNode::kAssignment => {
                Self::VisitAssignment(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut Assignment,
                );
            }
            AstNode::kAwait => {
                Self::VisitAwait(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Await);
            }
            AstNode::kBinaryOperation => {
                Self::VisitBinaryOperation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut BinaryOperation,
                );
            }
            AstNode::kNaryOperation => {
                Self::VisitNaryOperation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut NaryOperation,
                );
            }
            AstNode::kCall => {
                Self::VisitCall(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Call);
            }
            AstNode::kSuperCallForwardArgs => {
                Self::VisitSuperCallForwardArgs(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SuperCallForwardArgs,
                );
            }
            AstNode::kCallNew => {
                Self::VisitCallNew(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut CallNew);
            }
            AstNode::kCallRuntime => {
                Self::VisitCallRuntime(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut CallRuntime,
                );
            }
            AstNode::kClassLiteral => {
                Self::VisitClassLiteral(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ClassLiteral,
                );
            }
            AstNode::kCompareOperation => {
                Self::VisitCompareOperation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut CompareOperation,
                );
            }
            AstNode::kCompoundAssignment => {
                Self::VisitCompoundAssignment(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut CompoundAssignment,
                );
            }
            AstNode::kConditionalChain => {
                Self::VisitConditionalChain(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ConditionalChain,
                );
            }
            AstNode::kConditional => {
                Self::VisitConditional(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut Conditional,
                );
            }
            AstNode::kCountOperation => {
                Self::VisitCountOperation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut CountOperation,
                );
            }
            AstNode::kEmptyParentheses => {
                Self::VisitEmptyParentheses(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut EmptyParentheses,
                );
            }
            AstNode::kFunctionLiteral => {
                Self::VisitFunctionLiteral(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut FunctionLiteral,
                );
            }
            AstNode::kGetTemplateObject => {
                Self::VisitGetTemplateObject(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut GetTemplateObject,
                );
            }
            AstNode::kImportCallExpression => {
                Self::VisitImportCallExpression(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ImportCallExpression,
                );
            }
            AstNode::kLiteral => {
                Self::VisitLiteral(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Literal);
            }
            AstNode::kNativeFunctionLiteral => {
                Self::VisitNativeFunctionLiteral(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut NativeFunctionLiteral,
                );
            }
            AstNode::kOptionalChain => {
                Self::VisitOptionalChain(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut OptionalChain,
                );
            }
            AstNode::kProperty => {
                Self::VisitProperty(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Property);
            }
            AstNode::kSpread => {
                Self::VisitSpread(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Spread);
            }
            AstNode::kSuperCallReference => {
                Self::VisitSuperCallReference(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SuperCallReference,
                );
            }
            AstNode::kSuperPropertyReference => {
                Self::VisitSuperPropertyReference(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SuperPropertyReference,
                );
            }
            AstNode::kTemplateLiteral => {
                Self::VisitTemplateLiteral(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut TemplateLiteral,
                );
            }
            AstNode::kThisExpression => {
                Self::VisitThisExpression(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ThisExpression,
                );
            }
            AstNode::kThrow => {
                Self::VisitThrow(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Throw);
            }
            AstNode::kUnaryOperation => {
                Self::VisitUnaryOperation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut UnaryOperation,
                );
            }
            AstNode::kVariableProxy => {
                Self::VisitVariableProxy(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut VariableProxy,
                );
            }
            AstNode::kYield => {
                Self::VisitYield(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Yield);
            }
            AstNode::kYieldStar => {
                Self::VisitYieldStar(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut YieldStar);
            }
            AstNode::kFailureExpression => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn ToBooleanModeFromTypeHint(
        type_hint: BytecodeGenerator_TypeHint,
    ) -> BytecodeArrayBuilder_ToBooleanMode {
        if type_hint == Self::kBoolean {
            bytecode_array_builder_to_boolean_mode::kAlreadyBoolean
        } else {
            bytecode_array_builder_to_boolean_mode::kConvertToBoolean
        }
    }

    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut BytecodeArrayBuilder { &raw mut (*this).builder_ }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn closure_scope(this: *const Self) -> *mut DeclarationScope { (*this).closure_scope_ }

    #[inline]
    pub unsafe fn info(this: *const Self) -> *mut UnoptimizedCompilationInfo { (*this).info_ }

    #[inline]
    pub unsafe fn ast_string_constants(this: *const Self) -> *const AstStringConstants { (*this).ast_string_constants_ }

    #[inline]
    pub unsafe fn current_scope(this: *const Self) -> *mut Scope { (*this).current_scope_ }

    #[inline]
    pub unsafe fn set_current_scope(this: *mut Self, scope: *mut Scope) { (*this).current_scope_ = scope; }

    #[inline]
    pub unsafe fn execution_control(this: *const Self) -> *mut BytecodeGenerator_ControlScope {
        (*this).execution_control_
    }

    #[inline]
    pub unsafe fn set_execution_control(this: *mut Self, scope: *mut BytecodeGenerator_ControlScope) {
        (*this).execution_control_ = scope;
    }

    #[inline]
    pub unsafe fn execution_context(this: *const Self) -> *mut BytecodeGenerator_ContextScope {
        (*this).execution_context_
    }

    #[inline]
    pub unsafe fn set_execution_context(this: *mut Self, context: *mut BytecodeGenerator_ContextScope) {
        (*this).execution_context_ = context;
    }

    #[inline]
    pub unsafe fn set_execution_result(
        this: *mut Self,
        execution_result: *mut BytecodeGenerator_ExpressionResultScope,
    ) {
        (*this).execution_result_ = execution_result;
    }

    #[inline]
    pub unsafe fn execution_result(this: *const Self) -> *mut BytecodeGenerator_ExpressionResultScope {
        (*this).execution_result_
    }

    #[inline]
    pub unsafe fn register_allocator(this: *mut Self) -> *mut BytecodeRegisterAllocator {
        BytecodeArrayBuilder::register_allocator(Self::builder(this))
    }

    #[inline]
    pub unsafe fn top_level_builder(this: *mut Self) -> *mut BytecodeGenerator_TopLevelDeclarationsBuilder {
        (*this).top_level_builder_
    }

    #[inline]
    pub unsafe fn feedback_slot_cache(this: *mut Self) -> *mut BytecodeGenerator_FeedbackSlotCache {
        (*this).feedback_slot_cache_
    }

    #[inline]
    pub unsafe fn catch_prediction(this: *const Self) -> HandlerTable_CatchPrediction { (*this).catch_prediction_ }

    #[inline]
    pub unsafe fn set_catch_prediction(this: *mut Self, value: HandlerTable_CatchPrediction) {
        (*this).catch_prediction_ = value;
    }

    #[inline]
    pub unsafe fn current_loop_scope(this: *const Self) -> *mut BytecodeGenerator_LoopScope {
        (*this).current_loop_scope_
    }

    #[inline]
    pub unsafe fn set_current_loop_scope(this: *mut Self, loop_scope: *mut BytecodeGenerator_LoopScope) {
        (*this).current_loop_scope_ = loop_scope;
    }

    #[inline]
    pub unsafe fn current_for_in_scope(this: *const Self) -> *mut BytecodeGenerator_ForInScope {
        (*this).current_for_in_scope_
    }

    #[inline]
    pub unsafe fn set_current_for_in_scope(this: *mut Self, for_in_scope: *mut BytecodeGenerator_ForInScope) {
        (*this).current_for_in_scope_ = for_in_scope;
    }

    #[inline]
    pub unsafe fn current_disposables_stack(this: *const Self) -> Register {
        rt::check!((*this).current_disposables_stack_.is_valid(), V8_Fatal, c"current_disposables_stack_.is_valid()");
        (*this).current_disposables_stack_
    }

    #[inline]
    pub unsafe fn set_current_disposables_stack(this: *mut Self, disposables_stack: Register) {
        (*this).current_disposables_stack_ = disposables_stack;
    }
}
