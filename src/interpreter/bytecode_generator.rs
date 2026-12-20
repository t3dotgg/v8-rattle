// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/bytecode-generator.cc, src/interpreter/bytecode-generator.h

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::include::v8_isolate;
use crate::include::v8_callbacks::JitCodeEventCodeType;
use crate::include::v8_extension::ExtensionVtable;
use crate::include::v8_local_handle::Local;
use crate::include::v8_template::FunctionTemplate;
use crate::lib::map::{
    MapCaseClause, MapI32SlotKind, MapSourceTextModuleDescriptorEntryAstRawStringComparer, __map_const_iterator,
    eq_tree_const_iterator, ne_tree_const_iterator,
};
use crate::lib::memory::{UniquePtrPrototypeAssignments, allocator};
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseContextScope_2, OptionalMoveBaseCurrentScope, OptionalMoveBaseHoleCheckElisionScope,
    optional, optional_2,
};
use crate::lib::ostream::basic_ostream;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::tree::{
    TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry, TreeConstIteratorI32ValueTypeCaseClause,
    TreeConstIteratorSlotKind, TreeNodeCaseClause, TreeNodeI32SlotKind, TreeNodeSourceTextModuleDescriptorEntry,
};
use crate::lib::tuple::{TupleI32Void, make_tuple_12};
use crate::lib::utility::{make_pair, pair, swap_ref};
use crate::lib::vector::{
    VectorFunctionLiteral, VectorI32Allocator, VectorLiteralClassLiteralProperty, VectorLiteralObjectLiteralProperty,
    vector,
};
use crate::src::api::api::Utils;
use crate::src::ast::ast;
use crate::src::ast::ast::{
    ArrayLiteral, ArrayLiteralBoilerplateBuilder, AssignType, Assignment, AstNode, AstNodeNodeType, AstVisitor,
    AutoAccessorGetterBody, AutoAccessorInfo, AutoAccessorSetterBody, Await, BinaryOperation, Block, BreakStatement,
    BreakableStatement, BuildBoilerplateDescription, CallBase, CallNew, CallRuntime, CallType, CaseClause,
    ClassLiteral, ClassLiteralProperty, ClassLiteralPropertyKind, ClassLiteralStaticElement,
    ClassLiteralStaticElementKind, CompareOperation, CompoundAssignment, Conditional, ConditionalChain,
    ContinueStatement, CountOperation, DebuggerStatement, Declaration, DoWhileStatement, EmptyParentheses,
    EmptyStatement, Expression, ExpressionStatement, ForEachStatement, ForInStatement, ForOfStatement, ForStatement,
    FunctionDeclaration, FunctionLiteral, GetOrBuildDescription, GetTemplateObject, HoleCheckMode, IfStatement,
    ImportCallExpression, InitializeClassMembersStatement, InitializeClassStaticElementsStatement, IterationStatement,
    IteratorType, Literal, LiteralProperty, LiteralType, NaryOperation, NativeFunctionLiteral, ObjectLiteral,
    ObjectLiteralBoilerplateBuilder, ObjectLiteralProperty, ObjectLiteralPropertyKind, OnAbruptResume, OptionalChain,
    Property, RegExpLiteral, ReturnStatement, SloppyBlockFunctionStatement, Spread, SpreadPosition, Statement,
    SuperCallForwardArgs, SuperCallReference, SuperPropertyReference, SwitchStatement, TemplateLiteral, ThisExpression,
    Throw, TryCatchStatement, TryFinallyStatement, UnaryOperation, VariableDeclaration, VariableProxy, WhileStatement,
    WithStatement, Yield, YieldStar,
};
use crate::src::ast::ast_source_ranges::{Construct, SourceRangeKind};
use crate::src::ast::ast_value_factory::{AstRawString, AstStringConstants};
use crate::src::ast::modules::{SourceTextModuleDescriptor, SourceTextModuleDescriptorEntry};
use crate::src::ast::scopes::{ClassScope, DeclarationScope, HeritageParsingScope, ModuleScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::address_region;
use crate::src::base::flags::Flags;
use crate::src::base::hashmap::{TemplateHashMap, TemplateHashMapIterator};
use crate::src::base::logging::{check_eq, check_lt, cmp_eq_impl_ptr_5, cmp_eq_impl_tagged, unreachable, v8_fatal};
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::builtins::builtins_constructor::ConstructorBuiltins;
use crate::src::codegen::compiler::{Compiler, GetSharedFunctionInfo};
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
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher;
use crate::src::copies::base::iterator::iterate_without_first;
use crate::src::copies::base::logging::cmp_eq_impl_scope;
use crate::src::copies::lib::memory::make_unique_prototype_assignments;
use crate::src::execution::isolate;
use crate::src::execution::isolate::{BigintProcessor, Factory, ForSandbox, RootsTable};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_2, DirectHandle_3, Handle, Handle_2, Handle_3, IndirectHandle, New_3,
    indirect_handle_with_isolate_local_isolate,
};
use crate::src::heap::factory::{AllocateRaw, AllocationTypeForInPlaceInternalizableString};
use crate::src::heap::factory_base::{
    AllocateRawWithImmortalMap, EmptyFixedArray, EmptyString, FactoryBase, Isolate, IteratorSymbol, NanValue,
    NewFixedArray, NewHeapNumber, NewNumber, NewRawStringWithMap, NewTrustedByteArray, NewTrustedFixedArray, NullValue,
    ReadOnlyRoots, TheHoleValue, ToBoolean, UndefinedValue, UninitializedValue,
};
use crate::src::heap::parked_scope::UnparkedScopeIfOnBackground;
use crate::src::init::bootstrapper::Bootstrapper;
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
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer;
use crate::src::interpreter::bytecode_source_info::BytecodeSourceInfo;
use crate::src::interpreter::control_flow_builders::{
    BlockBuilder, BreakableControlFlowBuilder, ConditionalChainControlFlowBuilder, ConditionalControlFlowBuilder,
    LoopBuilder, SwitchBuilder, TryCatchBuilder, TryFinallyBuilder,
};
use crate::src::interpreter::prototype_assignment_sequence_builder::ProtoAssignmentSeqBuilder;
use crate::src::logging::local_logger::LocalLogger;
use crate::src::logging::log::V8FileLogger;
use crate::src::numbers::conversions;
use crate::src::numbers::conversions::StringToBigIntHelper;
use crate::src::objects::bigint::{FreshlyAllocatedBigInt, MutableBigInt, Terminate, ThrowBigintTooBig};
use crate::src::objects::bytecode_array::{BytecodeArray, BytecodeWrapper};
use crate::src::objects::contexts::ContextField;
use crate::src::objects::debug_objects::CoverageInfo;
use crate::src::objects::feedback_vector::{FeedbackSlotKind, FeedbackVector, FeedbackVectorSpec, SharedFeedbackSlot};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase, WeakFixedArray};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::function_kind::{
    FunctionKind, is_async_function, is_async_generator_function, is_base_constructor, is_default_constructor,
    is_derived_constructor, is_module_with_top_level_await, is_resumable_function,
};
use crate::src::objects::js_disposable_stack::DisposableStackResourcesType;
use crate::src::objects::js_generator::ResumeMode;
use crate::src::objects::literal_objects::{
    ArrayBoilerplateDescription, ClassBoilerplate, Make, Make_2, ObjectBoilerplateDescription,
};
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::NONE;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedMaybeObject, TaggedObject, TaggedSmi, make_weak};
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::templates::{FunctionTemplateInfo, GetOrCreateSharedFunctionInfo};
use crate::src::objects::trusted_object::{ExposedTrustedObject, InitDontPublish};
use crate::src::objects::union::UnionHeapObject;
use crate::src::parsing::scanner::Utf16CharacterStreamVtable;
use crate::src::parsing::token::{Token, TokenValue};
use crate::src::runtime::runtime::FunctionId;
use crate::src::sandbox::check::sbxcheck;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::{FeedbackSlot, get_current_stack_position};
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy, ZoneObject};
use crate::src::zone::zone_containers::{
    ZoneMapI32SlotKind, ZoneVector, ZoneVectorArrayLiteralBoilerplateBuilder, ZoneVectorAstRawString, ZoneVectorCall,
    ZoneVectorClassLiteral, ZoneVectorFunctionLiteral, ZoneVectorGetTemplateObject, ZoneVectorNativeFunctionLiteral,
    ZoneVectorObjectLiteralBoilerplateBuilder, ZoneVectorProtoAssignmentSeqBuilder,
};
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetAstRawString, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeAssignments {
    pub var: *mut Variable,
    pub hole_check_mode: HoleCheckMode,
    pub properties: ZoneVectorAstRawString,
    pub duplicates: FlatHashSetAstRawString,
}

impl PrototypeAssignments {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlatHashSetAstRawString::destroy(&raw mut (*this).duplicates); }
}

impl Destroy<(), (), (), 0, 0, 0> for PrototypeAssignments {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { PrototypeAssignments::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGenerator {
    pub stack_limit: usize,
    pub stack_overflow: bool,
    pub local_isolate: *mut LocalIsolate,
    pub zone: *mut Zone,
    pub builder: BytecodeArrayBuilder,
    pub info: *mut UnoptimizedCompilationInfo,
    pub ast_string_constants: *const AstStringConstants,
    pub closure_scope: *mut DeclarationScope,
    pub current_scope: *mut Scope,
    /// External vector of literals to be eagerly compiled.
    pub eager_inner_literals: *mut VectorFunctionLiteral,
    pub script: Handle<Script>,
    pub feedback_slot_cache: *mut FeedbackSlotCache,
    pub top_level_builder: *mut TopLevelDeclarationsBuilder,
    pub block_coverage_builder: *mut BlockCoverageBuilder,
    pub function_literals: ZoneVectorFunctionLiteral,
    pub native_function_literals: ZoneVectorNativeFunctionLiteral,
    pub object_literals: ZoneVectorObjectLiteralBoilerplateBuilder,
    pub array_literals: ZoneVectorArrayLiteralBoilerplateBuilder,
    pub class_literals: ZoneVectorClassLiteral,
    pub template_objects: ZoneVectorGetTemplateObject,
    pub vars_in_hole_check_bitmap: ZoneVector<*mut Variable>,
    pub eval_calls: ZoneVectorCall,
    pub proto_assign_seq: ZoneVectorProtoAssignmentSeqBuilder,
    pub execution_control: *mut ControlScope,
    pub execution_context: *mut BytecodeGeneratorContextScope,
    pub execution_result: *mut ExpressionResultScope,
    pub incoming_new_target_or_generator: Register,
    pub current_disposables_stack: Register,
    pub optional_chaining_null_labels: *mut BytecodeLabels,
    /// Dummy feedback slot for compare operations, where we don't care about
    /// feedback
    pub dummy_feedback_slot: SharedFeedbackSlot,
    pub generator_jump_table: *mut BytecodeJumpTable,
    pub suspend_count: i32,
    /// TODO(solanes): assess if we can move loop_depth into LoopScope.
    pub loop_depth: i32,
    /// Variables for which hole checks have been emitted in the current basic
    /// block. Managed by HoleCheckElisionScope and HoleCheckElisionMergeScope.
    pub hole_check_bitmap: usize,
    pub current_loop_scope: *mut BytecodeGeneratorLoopScope,
    pub current_for_in_scope: *mut ForInScope,
    pub catch_prediction: CatchPrediction,
}

impl BytecodeGenerator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeArrayBuilder::destroy(&raw mut (*this).builder); }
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
    pub expr: *mut Expression,
    pub super_property_args: RegisterList,
    pub object: Register,
    pub key: Register,
    pub object_expr: *mut Expression,
    pub name: *const AstRawString,
    pub is_private_field: bool,
    pub slot_index: i32,
    pub depth: i32,
}

impl AssignmentLhsData {
    #[inline]
    pub unsafe fn assign_type(this: *const Self) -> AssignType { (*this).assign_type }

    #[inline]
    pub unsafe fn is_private_field(this: *const Self) -> bool { (*this).is_private_field }

    #[inline]
    pub unsafe fn expr(this: *const Self) -> *mut Expression { (*this).expr }

    #[inline]
    pub unsafe fn object_expr(this: *const Self) -> *mut Expression { (*this).object_expr }

    #[inline]
    pub unsafe fn object(this: *const Self) -> Register { (*this).object }

    #[inline]
    pub unsafe fn key(this: *const Self) -> Register { (*this).key }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const AstRawString { (*this).name }

    #[inline]
    pub unsafe fn super_property_args(this: *const Self) -> RegisterList { (*this).super_property_args }

    #[inline]
    pub unsafe fn slot_index(this: *const Self) -> i32 { (*this).slot_index }

    #[inline]
    pub unsafe fn depth(this: *const Self) -> i32 { (*this).depth }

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
    pub unsafe fn check_stack_overflow(this: *mut Self) -> bool {
        if (*this).stack_overflow {
            return true;
        }
        if get_current_stack_position() < (*this).stack_limit {
            (*this).stack_overflow = true;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn has_stack_overflow(this: *const Self) -> bool { (*this).stack_overflow }

    #[inline]
    pub unsafe fn initialize_ast_visitor(this: *mut Self, stack_limit: usize) {
        (*this).stack_limit = stack_limit;
        (*this).stack_overflow = false;
    }

    #[inline]
    pub unsafe fn set_stack_overflow(this: *mut Self) { (*this).stack_overflow = true; }

    #[inline]
    pub unsafe fn visit(this: *mut Self, node: *mut AstNode) {
        if Self::check_stack_overflow(this) {
            return;
        }
        Self::visit_no_stack_overflow_check(this, node);
    }

    #[inline]
    pub unsafe fn visit_no_stack_overflow_check(this: *mut Self, node: *mut AstNode) {
        match (*node).node_type() {
            AstNodeNodeType::VariableDeclaration => {
                Self::visit_variable_declaration(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut VariableDeclaration,
                );
            }
            AstNodeNodeType::FunctionDeclaration => {
                Self::visit_function_declaration(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut FunctionDeclaration,
                );
            }
            AstNodeNodeType::DoWhileStatement => {
                Self::visit_do_while_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut DoWhileStatement,
                );
            }
            AstNodeNodeType::WhileStatement => {
                Self::visit_while_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut WhileStatement,
                );
            }
            AstNodeNodeType::ForStatement => {
                Self::visit_for_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ForStatement,
                );
            }
            AstNodeNodeType::ForInStatement => {
                Self::visit_for_in_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ForInStatement,
                );
            }
            AstNodeNodeType::ForOfStatement => {
                Self::visit_for_of_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ForOfStatement,
                );
            }
            AstNodeNodeType::Block => {
                Self::visit_block(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Block);
            }
            AstNodeNodeType::SwitchStatement => {
                Self::visit_switch_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SwitchStatement,
                );
            }
            AstNodeNodeType::ExpressionStatement => {
                Self::visit_expression_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ExpressionStatement,
                );
            }
            AstNodeNodeType::EmptyStatement => {
                Self::visit_empty_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut EmptyStatement,
                );
            }
            AstNodeNodeType::SloppyBlockFunctionStatement => {
                Self::visit_sloppy_block_function_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SloppyBlockFunctionStatement,
                );
            }
            AstNodeNodeType::IfStatement => {
                Self::visit_if_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut IfStatement,
                );
            }
            AstNodeNodeType::ContinueStatement => {
                Self::visit_continue_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ContinueStatement,
                );
            }
            AstNodeNodeType::BreakStatement => {
                Self::visit_break_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut BreakStatement,
                );
            }
            AstNodeNodeType::ReturnStatement => {
                Self::visit_return_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ReturnStatement,
                );
            }
            AstNodeNodeType::WithStatement => {
                Self::visit_with_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut WithStatement,
                );
            }
            AstNodeNodeType::TryCatchStatement => {
                Self::visit_try_catch_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut TryCatchStatement,
                );
            }
            AstNodeNodeType::TryFinallyStatement => {
                Self::visit_try_finally_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut TryFinallyStatement,
                );
            }
            AstNodeNodeType::DebuggerStatement => {
                Self::visit_debugger_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut DebuggerStatement,
                );
            }
            AstNodeNodeType::InitializeClassMembersStatement => {
                Self::visit_initialize_class_members_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut InitializeClassMembersStatement,
                );
            }
            AstNodeNodeType::InitializeClassStaticElementsStatement => {
                Self::visit_initialize_class_static_elements_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut InitializeClassStaticElementsStatement,
                );
            }
            AstNodeNodeType::AutoAccessorGetterBody => {
                Self::visit_auto_accessor_getter_body(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut AutoAccessorGetterBody,
                );
            }
            AstNodeNodeType::AutoAccessorSetterBody => {
                Self::visit_auto_accessor_setter_body(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut AutoAccessorSetterBody,
                );
            }
            AstNodeNodeType::RegExpLiteral => {
                Self::visit_regexp_literal(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut RegExpLiteral,
                );
            }
            AstNodeNodeType::ObjectLiteral => {
                Self::visit_object_literal(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ObjectLiteral,
                );
            }
            AstNodeNodeType::ArrayLiteral => {
                Self::visit_array_literal(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ArrayLiteral,
                );
            }
            AstNodeNodeType::Assignment => {
                Self::visit_assignment(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut Assignment,
                );
            }
            AstNodeNodeType::Await => {
                Self::visit_await(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Await);
            }
            AstNodeNodeType::BinaryOperation => {
                Self::visit_binary_operation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut BinaryOperation,
                );
            }
            AstNodeNodeType::NaryOperation => {
                Self::visit_nary_operation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut NaryOperation,
                );
            }
            AstNodeNodeType::Call => {
                Self::visit_call(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut ast::Call);
            }
            AstNodeNodeType::SuperCallForwardArgs => {
                Self::visit_super_call_forward_args(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SuperCallForwardArgs,
                );
            }
            AstNodeNodeType::CallNew => {
                Self::visit_call_new(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut CallNew);
            }
            AstNodeNodeType::CallRuntime => {
                Self::visit_call_runtime(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut CallRuntime,
                );
            }
            AstNodeNodeType::ClassLiteral => {
                Self::visit_class_literal(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ClassLiteral,
                );
            }
            AstNodeNodeType::CompareOperation => {
                Self::visit_compare_operation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut CompareOperation,
                );
            }
            AstNodeNodeType::CompoundAssignment => {
                Self::visit_compound_assignment(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut CompoundAssignment,
                );
            }
            AstNodeNodeType::ConditionalChain => {
                Self::visit_conditional_chain(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ConditionalChain,
                );
            }
            AstNodeNodeType::Conditional => {
                Self::visit_conditional(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut Conditional,
                );
            }
            AstNodeNodeType::CountOperation => {
                Self::visit_count_operation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut CountOperation,
                );
            }
            AstNodeNodeType::EmptyParentheses => {
                Self::visit_empty_parentheses(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut EmptyParentheses,
                );
            }
            AstNodeNodeType::FunctionLiteral => {
                Self::visit_function_literal(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut FunctionLiteral,
                );
            }
            AstNodeNodeType::GetTemplateObject => {
                Self::visit_get_template_object(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut GetTemplateObject,
                );
            }
            AstNodeNodeType::ImportCallExpression => {
                Self::visit_import_call_expression(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ImportCallExpression,
                );
            }
            AstNodeNodeType::Literal => {
                Self::visit_literal(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Literal);
            }
            AstNodeNodeType::NativeFunctionLiteral => {
                Self::visit_native_function_literal(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut NativeFunctionLiteral,
                );
            }
            AstNodeNodeType::OptionalChain => {
                Self::visit_optional_chain(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut OptionalChain,
                );
            }
            AstNodeNodeType::Property => {
                Self::visit_property(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Property);
            }
            AstNodeNodeType::Spread => {
                Self::visit_spread(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Spread);
            }
            AstNodeNodeType::SuperCallReference => {
                Self::visit_super_call_reference(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SuperCallReference,
                );
            }
            AstNodeNodeType::SuperPropertyReference => {
                Self::visit_super_property_reference(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SuperPropertyReference,
                );
            }
            AstNodeNodeType::TemplateLiteral => {
                Self::visit_template_literal(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut TemplateLiteral,
                );
            }
            AstNodeNodeType::ThisExpression => {
                Self::visit_this_expression(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ThisExpression,
                );
            }
            AstNodeNodeType::Throw => {
                Self::visit_throw(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Throw);
            }
            AstNodeNodeType::UnaryOperation => {
                Self::visit_unary_operation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut UnaryOperation,
                );
            }
            AstNodeNodeType::VariableProxy => {
                Self::visit_variable_proxy(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut VariableProxy,
                );
            }
            AstNodeNodeType::Yield => {
                Self::visit_yield(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Yield);
            }
            AstNodeNodeType::YieldStar => {
                Self::visit_yield_star(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut YieldStar,
                );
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
    pub unsafe fn builder(this: *mut Self) -> *mut BytecodeArrayBuilder { &raw mut (*this).builder }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn closure_scope(this: *const Self) -> *mut DeclarationScope { (*this).closure_scope }

    #[inline]
    pub unsafe fn info(this: *const Self) -> *mut UnoptimizedCompilationInfo { (*this).info }

    #[inline]
    pub unsafe fn ast_string_constants(this: *const Self) -> *const AstStringConstants { (*this).ast_string_constants }

    #[inline]
    pub unsafe fn current_scope(this: *const Self) -> *mut Scope { (*this).current_scope }

    #[inline]
    pub unsafe fn set_current_scope(this: *mut Self, scope: *mut Scope) { (*this).current_scope = scope; }

    #[inline]
    pub unsafe fn execution_control(this: *const Self) -> *mut ControlScope { (*this).execution_control }

    #[inline]
    pub unsafe fn set_execution_control(this: *mut Self, scope: *mut ControlScope) {
        (*this).execution_control = scope;
    }

    #[inline]
    pub unsafe fn execution_context(this: *const Self) -> *mut BytecodeGeneratorContextScope {
        (*this).execution_context
    }

    #[inline]
    pub unsafe fn set_execution_context(this: *mut Self, context: *mut BytecodeGeneratorContextScope) {
        (*this).execution_context = context;
    }

    #[inline]
    pub unsafe fn set_execution_result(this: *mut Self, execution_result: *mut ExpressionResultScope) {
        (*this).execution_result = execution_result;
    }

    #[inline]
    pub unsafe fn execution_result(this: *const Self) -> *mut ExpressionResultScope { (*this).execution_result }

    #[inline]
    pub unsafe fn register_allocator(this: *mut Self) -> *mut BytecodeRegisterAllocator {
        BytecodeArrayBuilder::register_allocator(Self::builder(this))
    }

    #[inline]
    pub unsafe fn top_level_builder(this: *mut Self) -> *mut TopLevelDeclarationsBuilder { (*this).top_level_builder }

    #[inline]
    pub unsafe fn feedback_slot_cache(this: *mut Self) -> *mut FeedbackSlotCache { (*this).feedback_slot_cache }

    #[inline]
    pub unsafe fn catch_prediction(this: *const Self) -> CatchPrediction { (*this).catch_prediction }

    #[inline]
    pub unsafe fn set_catch_prediction(this: *mut Self, value: CatchPrediction) { (*this).catch_prediction = value; }

    #[inline]
    pub unsafe fn current_loop_scope(this: *const Self) -> *mut BytecodeGeneratorLoopScope {
        (*this).current_loop_scope
    }

    #[inline]
    pub unsafe fn set_current_loop_scope(this: *mut Self, loop_scope: *mut BytecodeGeneratorLoopScope) {
        (*this).current_loop_scope = loop_scope;
    }

    #[inline]
    pub unsafe fn current_for_in_scope(this: *const Self) -> *mut ForInScope { (*this).current_for_in_scope }

    #[inline]
    pub unsafe fn set_current_for_in_scope(this: *mut Self, for_in_scope: *mut ForInScope) {
        (*this).current_for_in_scope = for_in_scope;
    }

    #[inline]
    pub unsafe fn current_disposables_stack(this: *const Self) -> Register {
        sbxcheck!((*this).current_disposables_stack.is_valid(), c"current_disposables_stack_.is_valid()");
        (*this).current_disposables_stack
    }

    #[inline]
    pub unsafe fn set_current_disposables_stack(this: *mut Self, disposables_stack: Register) {
        (*this).current_disposables_stack = disposables_stack;
    }
}

/// Scoped class tracking context objects created by the visitor. Represents
/// mutations of the context chain within the function body, allowing pushing and
/// popping of the current {context_register} during visitation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorContextScope {
    pub generator: *mut BytecodeGenerator,
    pub scope: *mut Scope,
    pub outer: *mut BytecodeGeneratorContextScope,
    pub register: Register,
    pub depth: i32,
}

impl BytecodeGeneratorContextScope {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        generator: *mut BytecodeGenerator,
        scope: *mut Scope,
        mut outer_context_reg: Register,
    ) {
        (*this).generator = generator;
        (*this).scope = scope;
        (*this).outer = BytecodeGenerator::execution_context((*this).generator);
        (*this).register = Register::current_context();
        (*this).depth = 0;
        if !(*this).outer.is_null() {
            (*this).depth = (*(*this).outer).depth.wrapping_add(1);
            // Push the outer context into a new context register.
            if !outer_context_reg.is_valid() {
                outer_context_reg =
                    BytecodeRegisterAllocator::new_register(BytecodeGenerator::register_allocator((*this).generator));
            }
            Self::set_register((*this).outer, outer_context_reg);
            BytecodeArrayBuilder::push_context(BytecodeGenerator::builder((*this).generator), outer_context_reg);
        }
        BytecodeGenerator::set_execution_context((*this).generator, this);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).outer.is_null() {
            BytecodeArrayBuilder::pop_context(BytecodeGenerator::builder((*this).generator), Self::reg((*this).outer));
            Self::set_register((*this).outer, (*this).register);
        }
        BytecodeGenerator::set_execution_context((*this).generator, (*this).outer);
    }

    /// Returns the depth of the given |scope| for the current execution context.
    #[inline]
    pub unsafe fn context_chain_depth(this: *mut Self, scope: *mut Scope) -> i32 {
        Scope::context_chain_length((*this).scope, scope)
    }

    /// Returns the execution context at |depth| in the current context chain if it
    /// is a function local execution context, otherwise returns nullptr.
    #[inline]
    pub unsafe fn previous(this: *mut Self, depth: i32) -> *mut Self {
        if depth > (*this).depth {
            return std::ptr::null_mut::<Self>();
        }
        let mut previous = this;
        let mut i = depth;
        while i > 0 {
            previous = (*previous).outer;
            i -= 1;
        }
        previous
    }

    #[inline]
    pub unsafe fn reg(this: *const Self) -> Register { (*this).register }

    #[inline]
    pub unsafe fn set_register(this: *mut Self, reg: Register) { (*this).register = reg; }
}

impl rt::Destroy for BytecodeGeneratorContextScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGeneratorContextScope) { BytecodeGeneratorContextScope::destroy(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for BytecodeGeneratorContextScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BytecodeGeneratorContextScope::destroy(this) }
}

/// Scoped class for tracking control statements entered by the
/// visitor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScope {
    pub vptr: *const rt::Table,
    pub generator: *mut BytecodeGenerator,
    pub outer: *mut ControlScope,
    pub context: *mut BytecodeGeneratorContextScope,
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
    pub unsafe fn construct(this: *mut Self, generator: *mut BytecodeGenerator) {
        (*this).vptr = &raw const CONTROL_SCOPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).generator = generator;
        (*this).outer = BytecodeGenerator::execution_control(generator);
        (*this).context = BytecodeGenerator::execution_context(generator);
        BytecodeGenerator::set_execution_control((*this).generator, this);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const CONTROL_SCOPE_VTABLE.0.0.slots as *const rt::Table;
        BytecodeGenerator::set_execution_control((*this).generator, Self::outer(this));
    }

    #[inline]
    pub unsafe fn break_(this: *mut Self, stmt: *mut Statement) {
        Self::perform_command(this, ControlScopeCommand::CMD_BREAK, stmt, NO_SOURCE_POSITION);
    }

    #[inline]
    pub unsafe fn continue_(this: *mut Self, stmt: *mut Statement) {
        Self::perform_command(this, ControlScopeCommand::CMD_CONTINUE, stmt, NO_SOURCE_POSITION);
    }

    #[inline]
    pub unsafe fn return_accumulator(this: *mut Self, source_position: i32) {
        Self::perform_command(
            this,
            ControlScopeCommand::CMD_RETURN,
            std::ptr::null_mut::<Statement>(),
            source_position,
        );
    }

    #[inline]
    pub unsafe fn async_return_accumulator(this: *mut Self, source_position: i32) {
        Self::perform_command(
            this,
            ControlScopeCommand::CMD_ASYNC_RETURN,
            std::ptr::null_mut::<Statement>(),
            source_position,
        );
    }
}

impl ControlScopeCommand {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn command(number: u32) -> Self {
        if !matches!(number, 0..=4) {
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

    #[inline]
    pub unsafe fn generator(this: *const Self) -> *mut BytecodeGenerator { (*this).generator }

    #[inline]
    pub unsafe fn outer(this: *const Self) -> *mut Self { (*this).outer }

    #[inline]
    pub unsafe fn context(this: *const Self) -> *mut BytecodeGeneratorContextScope { (*this).context }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScopeVtable {
    pub execute: unsafe fn(*mut ControlScope, u32, *mut Statement, i32) -> bool,
}

pub static CONTROL_SCOPE_VTABLE: rt::Const<(rt::VTable<ControlScopeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlScopeVtable { execute: |p0, p1, p2, p3| rt::pure_virtual() },
},));

/// Helper class for a try-finally control scope. It can record intercepted
/// control-flow commands that cause entry into a finally-block, and re-apply
/// them after again leaving that block. Special tokens are used to identify
/// paths going through the finally-block to dispatch after leaving the block.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeferredCommands {
    pub generator: *mut BytecodeGenerator,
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
    pub statement: *mut Statement,
    /// A token identifying this particular path.
    pub token: i32,
}

impl DeferredCommands {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        generator: *mut BytecodeGenerator,
        token_register: Register,
        result_register: Register,
        message_register: Register,
    ) {
        (*this).generator = generator;
        (*this).deferred = ZoneVector::<DeferredCommandsEntry>::new(BytecodeGenerator::zone(generator));
        (*this).token_register = token_register;
        (*this).result_register = result_register;
        (*this).message_register = message_register;
        (*this).return_token = -1;
        (*this).async_return_token = -1;
        (*this).fallthrough_from_try_block_needed = false;
        // There's always a rethrow path.
        // TODO(leszeks): We could decouple deferred index and token to allow us
        // to still push this lazily.
        const { assert!(TryFinallyContinuationToken::RethrowToken as i32 == 0) };
        ZoneVector::<DeferredCommandsEntry>::push_back_move(
            &raw mut (*this).deferred,
            &mut DeferredCommandsEntry {
                command: ControlScopeCommand::CMD_RETHROW,
                statement: std::ptr::null_mut::<Statement>(),
                token: TryFinallyContinuationToken::RethrowToken as i32,
            },
        );
    }

    /// Records a control-flow command while entering the finally-block. This also
    /// generates a new dispatch token that identifies one particular path. This
    /// expects the result to be in the accumulator.
    #[inline]
    pub unsafe fn record_command(this: *mut Self, command: ControlScopeCommand, statement: *mut Statement) {
        let token = Self::get_token_for_command(this, command, statement);
        if ControlScope::command_uses_accumulator(command) {
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), (*this).result_register);
        }
        BytecodeArrayBuilder::load_literal(Self::builder(this), Smi::from_int(token));
        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), (*this).token_register);
        if !ControlScope::command_uses_accumulator(command) {
            // If we're not saving the accumulator in the result register, shove a
            // harmless value there instead so that it is still considered "killed" in
            // the liveness analysis. Normally we would LdaUndefined first, but the
            // Smi token value is just as good, and by reusing it we save a bytecode.
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), (*this).result_register);
        }
        if matches!(command, ControlScopeCommand::CMD_RETHROW) {
            // Clear message object as we enter the catch block. It will be restored
            // if we rethrow.
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::set_pending_message(BytecodeArrayBuilder::load_the_hole(Self::builder(this))),
                (*this).message_register,
            );
        }
    }

    /// Records the dispatch token to be used to identify the re-throw path when
    /// the finally-block has been entered through the exception handler. This
    /// expects the exception to be in the accumulator.
    #[inline]
    pub unsafe fn record_handler_re_throw_path(this: *mut Self) {
        // The accumulator contains the exception object.
        Self::record_command(this, ControlScopeCommand::CMD_RETHROW, std::ptr::null_mut::<Statement>());
    }

    /// Records the dispatch token to be used to identify the implicit fall-through
    /// path at the end of a try-block into the corresponding finally-block.
    #[inline]
    pub unsafe fn record_fall_through_path(this: *mut Self) {
        (*this).fallthrough_from_try_block_needed = true;
        BytecodeArrayBuilder::load_literal(
            Self::builder(this),
            Smi::from_int(TryFinallyContinuationToken::FallthroughToken as i32),
        );
        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), (*this).token_register);
        // Since we're not saving the accumulator in the result register, shove a
        // harmless value there instead so that it is still considered "killed" in
        // the liveness analysis. Normally we would LdaUndefined first, but the Smi
        // token value is just as good, and by reusing it we save a bytecode.
        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), (*this).result_register);
    }

    #[inline]
    pub unsafe fn apply_deferred_command(this: *mut Self, entry: *const DeferredCommandsEntry) {
        if matches!((*entry).command, ControlScopeCommand::CMD_RETHROW) {
            // Pending message object is restored on exit.
            BytecodeArrayBuilder::set_pending_message(BytecodeArrayBuilder::load_accumulator_with_register(
                Self::builder(this),
                (*this).message_register,
            ));
        }
        if ControlScope::command_uses_accumulator((*entry).command) {
            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), (*this).result_register);
        }
        ControlScope::perform_command(
            Self::execution_control(this),
            (*entry).command,
            (*entry).statement,
            NO_SOURCE_POSITION,
        );
    }

    /// Applies all recorded control-flow commands after the finally-block again.
    /// This generates a dynamic dispatch on the token from the entry point.
    #[inline]
    pub unsafe fn apply_deferred_commands(this: *mut Self) {
        if ZoneVector::<DeferredCommandsEntry>::empty(&raw const (*this).deferred)
            || BytecodeArrayBuilder::remainder_of_block_is_dead(Self::builder(this))
        {
            return;
        }
        let mut fall_through_from_try_block = BytecodeLabel::new();
        if ZoneVector::<DeferredCommandsEntry>::size(&raw const (*this).deferred) == 1 {
            // For a single entry, just jump to the fallthrough if we don't match the
            // entry token.
            let entry = ZoneVector::<DeferredCommandsEntry>::index(&raw mut (*this).deferred, 0)
                as *const DeferredCommandsEntry;
            if (*this).fallthrough_from_try_block_needed {
                BytecodeArrayBuilder::jump_if_false(
                    BytecodeArrayBuilder::compare_reference(
                        BytecodeArrayBuilder::load_literal(Self::builder(this), Smi::from_int((*entry).token)),
                        (*this).token_register,
                    ),
                    ToBooleanMode::AlreadyBoolean,
                    &raw mut fall_through_from_try_block,
                );
            }
            Self::apply_deferred_command(this, entry);
        } else {
            // For multiple entries, build a jump table and switch on the token,
            // jumping to the fallthrough if none of them match.
            //
            // If fallthrough from the try block is not needed, generate a jump table
            // with one (1) fewer entries and reuse the fallthrough path for the final
            // entry.
            let jump_table_base_value: i32 = if (*this).fallthrough_from_try_block_needed { 0 } else { 1 };
            let jump_table_size = (ZoneVector::<DeferredCommandsEntry>::size(&raw const (*this).deferred) as i32)
                .wrapping_sub(jump_table_base_value);
            if jump_table_size == 1 {
                let mut fall_through_to_final_entry = BytecodeLabel::new();
                let first_entry = ZoneVector::<DeferredCommandsEntry>::index(&raw mut (*this).deferred, 0)
                    as *const DeferredCommandsEntry;
                let final_entry = ZoneVector::<DeferredCommandsEntry>::index(&raw mut (*this).deferred, 1)
                    as *const DeferredCommandsEntry;
                BytecodeArrayBuilder::jump_if_false(
                    BytecodeArrayBuilder::compare_reference(
                        BytecodeArrayBuilder::load_literal(Self::builder(this), Smi::from_int((*first_entry).token)),
                        (*this).token_register,
                    ),
                    ToBooleanMode::AlreadyBoolean,
                    &raw mut fall_through_to_final_entry,
                );
                Self::apply_deferred_command(this, first_entry);
                BytecodeArrayBuilder::bind(Self::builder(this), &raw mut fall_through_to_final_entry);
                Self::apply_deferred_command(this, final_entry);
            } else {
                let jump_table = BytecodeArrayBuilder::allocate_jump_table(
                    Self::builder(this),
                    jump_table_size,
                    jump_table_base_value,
                );
                BytecodeArrayBuilder::switch_on_smi_no_feedback(
                    BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), (*this).token_register),
                    jump_table,
                );
                let first_entry = ZoneVector::<DeferredCommandsEntry>::front(&raw mut (*this).deferred)
                    as *const DeferredCommandsEntry;
                if (*this).fallthrough_from_try_block_needed {
                    BytecodeArrayBuilder::jump(Self::builder(this), &raw mut fall_through_from_try_block);
                    BytecodeArrayBuilder::bind_bytecode_jump_table(
                        Self::builder(this),
                        jump_table,
                        (*first_entry).token,
                    );
                }
                Self::apply_deferred_command(this, first_entry);
                let range = iterate_without_first(&raw mut (*this).deferred);
                for entry in rt::each(range.begin(), range.end()) {
                    BytecodeArrayBuilder::bind_bytecode_jump_table(Self::builder(this), jump_table, (*entry).token);
                    Self::apply_deferred_command(this, entry);
                }
            }
        }
        if (*this).fallthrough_from_try_block_needed {
            BytecodeArrayBuilder::bind(Self::builder(this), &raw mut fall_through_from_try_block);
        }
    }

    #[inline]
    pub unsafe fn builder(this: *mut Self) -> *mut BytecodeArrayBuilder {
        BytecodeGenerator::builder((*this).generator)
    }

    #[inline]
    pub unsafe fn execution_control(this: *mut Self) -> *mut ControlScope {
        BytecodeGenerator::execution_control((*this).generator)
    }

    #[inline]
    pub unsafe fn get_token_for_command(
        this: *mut Self,
        command: ControlScopeCommand,
        statement: *mut Statement,
    ) -> i32 {
        match command {
            ControlScopeCommand::CMD_RETURN => Self::get_return_token(this),
            ControlScopeCommand::CMD_ASYNC_RETURN => Self::get_async_return_token(this),
            ControlScopeCommand::CMD_RETHROW => TryFinallyContinuationToken::RethrowToken as i32,
            _ => {
                // TODO(leszeks): We could also search for entries with the same
                // command and statement.
                Self::get_new_token_for_command(this, command, statement)
            }
        }
    }

    #[inline]
    pub unsafe fn get_return_token(this: *mut Self) -> i32 {
        if (*this).return_token == -1 {
            (*this).return_token = Self::get_new_token_for_command(
                this,
                ControlScopeCommand::CMD_RETURN,
                std::ptr::null_mut::<Statement>(),
            );
        }
        (*this).return_token
    }

    #[inline]
    pub unsafe fn get_async_return_token(this: *mut Self) -> i32 {
        if (*this).async_return_token == -1 {
            (*this).async_return_token = Self::get_new_token_for_command(
                this,
                ControlScopeCommand::CMD_ASYNC_RETURN,
                std::ptr::null_mut::<Statement>(),
            );
        }
        (*this).async_return_token
    }

    #[inline]
    pub unsafe fn get_new_token_for_command(
        this: *mut Self,
        command: ControlScopeCommand,
        statement: *mut Statement,
    ) -> i32 {
        let token = ZoneVector::<DeferredCommandsEntry>::size(&raw const (*this).deferred) as i32;
        ZoneVector::<DeferredCommandsEntry>::push_back_move(
            &raw mut (*this).deferred,
            &mut DeferredCommandsEntry { command, statement, token },
        );
        token
    }
}

/// Scoped class for dealing with control flow reaching the function level.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScopeForTopLevel {
    pub base: ControlScope,
}

impl ControlScopeForTopLevel {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlScope::destroy(this as *mut ControlScope); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, generator: *mut BytecodeGenerator) {
        ControlScope::construct(this as *mut ControlScope, generator);
        (*this).base.vptr = &raw const CONTROL_SCOPE_FOR_TOP_LEVEL_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn execute(
        this: *mut Self,
        command: ControlScopeCommand,
        statement: *mut Statement,
        source_position: i32,
    ) -> bool {
        match command {
            // We should never see break/continue in top-level.
            ControlScopeCommand::CMD_BREAK | ControlScopeCommand::CMD_CONTINUE => unreachable!(),
            ControlScopeCommand::CMD_RETURN => {
                // No need to pop contexts, execution leaves the method body.
                BytecodeGenerator::build_return(ControlScope::generator(this as *const ControlScope), source_position);
                true
            }
            ControlScopeCommand::CMD_ASYNC_RETURN => {
                // No need to pop contexts, execution leaves the method body.
                BytecodeGenerator::build_async_return(
                    ControlScope::generator(this as *const ControlScope),
                    source_position,
                );
                true
            }
            ControlScopeCommand::CMD_RETHROW => {
                // No need to pop contexts, execution leaves the method body.
                BytecodeGenerator::build_re_throw(ControlScope::generator(this as *const ControlScope));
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
    unsafe fn destroy(this: *mut ControlScopeForTopLevel) { ControlScopeForTopLevel::destroy(this) }
}

pub static CONTROL_SCOPE_FOR_TOP_LEVEL_VTABLE: rt::Const<(rt::VTable<ControlScopeForTopLevelVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ControlScopeForTopLevelVtable {
            execute: |p0, p1, p2, p3| unsafe {
                ControlScopeForTopLevel::execute(p0, ControlScopeCommand::command(p1), p2, p3)
            },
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
    pub bitmap: *mut usize,
    pub prev_bitmap_value: usize,
}

impl HoleCheckElisionScope {
    #[inline]
    pub unsafe fn new(bytecode_generator: *mut BytecodeGenerator) -> Self {
        Self::from_usize(&raw mut (*bytecode_generator).hole_check_bitmap)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *(*this).bitmap = (*this).prev_bitmap_value; }

    #[inline]
    pub unsafe fn from_usize(bitmap: *mut usize) -> Self { Self { bitmap, prev_bitmap_value: *bitmap } }
}

impl rt::Destroy for HoleCheckElisionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut HoleCheckElisionScope) { HoleCheckElisionScope::destroy(this) }
}

impl New<*mut BytecodeGenerator, false, (), (), (), false> for HoleCheckElisionScope {
    #[inline(always)]
    unsafe fn new(bytecode_generator: *mut BytecodeGenerator) -> Self { HoleCheckElisionScope::new(bytecode_generator) }
}

impl Destroy<(), (), (), 0, 0, 0> for HoleCheckElisionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { HoleCheckElisionScope::destroy(this) }
}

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
    pub bitmap: *mut usize,
    pub merge_value: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HoleCheckElisionMergeScopeBranch {
    pub base: HoleCheckElisionScope,
    pub merge_into_bitmap: *mut usize,
}

impl HoleCheckElisionMergeScopeBranch {
    #[inline]
    pub unsafe fn new(merge_into: *mut HoleCheckElisionMergeScope) -> Self {
        Self {
            base: HoleCheckElisionScope::from_usize((*merge_into).bitmap),
            merge_into_bitmap: &raw mut (*merge_into).merge_value,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(*this).merge_into_bitmap &= *(*this).base.bitmap;
        HoleCheckElisionScope::destroy(this as *mut HoleCheckElisionScope);
    }
}

impl rt::Destroy for HoleCheckElisionMergeScopeBranch {
    #[inline(always)]
    unsafe fn destroy(this: *mut HoleCheckElisionMergeScopeBranch) { HoleCheckElisionMergeScopeBranch::destroy(this) }
}

impl HoleCheckElisionMergeScope {
    #[inline]
    pub unsafe fn new(bytecode_generator: *mut BytecodeGenerator) -> Self {
        Self { bitmap: &raw mut (*bytecode_generator).hole_check_bitmap, merge_value: usize::MAX }
    }

    #[inline]
    pub unsafe fn merge_branch(this: *mut Self, generator: *mut BytecodeGenerator) {
        (*this).merge_value &= (*generator).hole_check_bitmap;
    }

    #[inline]
    pub unsafe fn merge(this: *mut Self) { *(*this).bitmap = (*this).merge_value; }

    #[inline]
    pub unsafe fn merge_if(this: *mut Self, cond: bool) {
        if cond {
            Self::merge(this);
        }
    }
}

/// Scoped class for enabling break inside blocks and switch blocks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScopeForBreakable {
    pub base: ControlScope,
    pub statement: *mut Statement,
    pub control_builder: *mut BreakableControlFlowBuilder,
    pub merge_elider: HoleCheckElisionMergeScope,
}

impl ControlScopeForBreakable {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlScope::destroy(this as *mut ControlScope); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        generator: *mut BytecodeGenerator,
        statement: *mut BreakableStatement,
        control_builder: *mut BreakableControlFlowBuilder,
    ) {
        ControlScope::construct(this as *mut ControlScope, generator);
        (*this).base.vptr = &raw const CONTROL_SCOPE_FOR_BREAKABLE_VTABLE.0.0.slots as *const rt::Table;
        (*this).statement = statement as *mut Statement;
        (*this).control_builder = control_builder;
        (*this).merge_elider = HoleCheckElisionMergeScope::new(generator);
    }

    #[inline]
    pub unsafe fn merge_elider(this: *mut Self) -> *mut HoleCheckElisionMergeScope { &raw mut (*this).merge_elider }

    #[inline]
    pub unsafe fn execute(
        this: *mut Self,
        command: ControlScopeCommand,
        statement: *mut Statement,
        source_position: i32,
    ) -> bool {
        if statement != (*this).statement {
            return false;
        }
        match command {
            ControlScopeCommand::CMD_BREAK => {
                HoleCheckElisionMergeScope::merge_branch(
                    &raw mut (*this).merge_elider,
                    ControlScope::generator(this as *const ControlScope),
                );
                ControlScope::pop_context_to_expected_depth(this as *mut ControlScope);
                BreakableControlFlowBuilder::break_((*this).control_builder);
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
    unsafe fn destroy(this: *mut ControlScopeForBreakable) { ControlScopeForBreakable::destroy(this) }
}

pub static CONTROL_SCOPE_FOR_BREAKABLE_VTABLE: rt::Const<(rt::VTable<ControlScopeForBreakableVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ControlScopeForBreakableVtable {
            execute: |p0, p1, p2, p3| unsafe {
                ControlScopeForBreakable::execute(p0, ControlScopeCommand::command(p1), p2, p3)
            },
        },
    },));

/// Scoped class for enabling 'break' and 'continue' in iteration
/// constructs, e.g. do...while, while..., for...
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScopeForIteration {
    pub base: ControlScope,
    pub statement: *mut Statement,
    pub loop_builder: *mut LoopBuilder,
    pub merge_elider: HoleCheckElisionMergeScope,
}

impl ControlScopeForIteration {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlScope::destroy(this as *mut ControlScope); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        generator: *mut BytecodeGenerator,
        statement: *mut IterationStatement,
        loop_builder: *mut LoopBuilder,
    ) {
        ControlScope::construct(this as *mut ControlScope, generator);
        (*this).base.vptr = &raw const CONTROL_SCOPE_FOR_ITERATION_VTABLE.0.0.slots as *const rt::Table;
        (*this).statement = &raw mut (*statement).base.base;
        (*this).loop_builder = loop_builder;
        (*this).merge_elider = HoleCheckElisionMergeScope::new(generator);
    }

    #[inline]
    pub unsafe fn merge_elider(this: *mut Self) -> *mut HoleCheckElisionMergeScope { &raw mut (*this).merge_elider }

    #[inline]
    pub unsafe fn execute(
        this: *mut Self,
        command: ControlScopeCommand,
        statement: *mut Statement,
        source_position: i32,
    ) -> bool {
        if statement != (*this).statement {
            return false;
        }
        match command {
            ControlScopeCommand::CMD_BREAK => {
                ControlScope::pop_context_to_expected_depth(this as *mut ControlScope);
                BreakableControlFlowBuilder::break_((*this).loop_builder as *mut BreakableControlFlowBuilder);
                return true;
            }
            ControlScopeCommand::CMD_CONTINUE => {
                HoleCheckElisionMergeScope::merge_branch(
                    &raw mut (*this).merge_elider,
                    ControlScope::generator(this as *const ControlScope),
                );
                ControlScope::pop_context_to_expected_depth(this as *mut ControlScope);
                LoopBuilder::continue_((*this).loop_builder);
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
    unsafe fn destroy(this: *mut ControlScopeForIteration) { ControlScopeForIteration::destroy(this) }
}

pub static CONTROL_SCOPE_FOR_ITERATION_VTABLE: rt::Const<(rt::VTable<ControlScopeForIterationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ControlScopeForIterationVtable {
            execute: |p0, p1, p2, p3| unsafe {
                ControlScopeForIteration::execute(p0, ControlScopeCommand::command(p1), p2, p3)
            },
        },
    },));

/// Scoped class for enabling 'throw' in try-catch constructs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScopeForTryCatch {
    pub base: ControlScope,
}

impl ControlScopeForTryCatch {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlScope::destroy(this as *mut ControlScope); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        generator: *mut BytecodeGenerator,
        try_catch_builder: *mut TryCatchBuilder,
    ) {
        ControlScope::construct(this as *mut ControlScope, generator);
        (*this).base.vptr = &raw const CONTROL_SCOPE_FOR_TRY_CATCH_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn execute(
        this: *mut Self,
        command: ControlScopeCommand,
        statement: *mut Statement,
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
                BytecodeGenerator::build_re_throw(ControlScope::generator(this as *const ControlScope));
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
    unsafe fn destroy(this: *mut ControlScopeForTryCatch) { ControlScopeForTryCatch::destroy(this) }
}

pub static CONTROL_SCOPE_FOR_TRY_CATCH_VTABLE: rt::Const<(rt::VTable<ControlScopeForTryCatchVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ControlScopeForTryCatchVtable {
            execute: |p0, p1, p2, p3| unsafe {
                ControlScopeForTryCatch::execute(p0, ControlScopeCommand::command(p1), p2, p3)
            },
        },
    },));

/// Scoped class for enabling control flow through try-finally constructs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlScopeForTryFinally {
    pub base: ControlScope,
    pub try_finally_builder: *mut TryFinallyBuilder,
    pub commands: *mut DeferredCommands,
}

impl ControlScopeForTryFinally {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlScope::destroy(this as *mut ControlScope); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        generator: *mut BytecodeGenerator,
        try_finally_builder: *mut TryFinallyBuilder,
        commands: *mut DeferredCommands,
    ) {
        ControlScope::construct(this as *mut ControlScope, generator);
        (*this).base.vptr = &raw const CONTROL_SCOPE_FOR_TRY_FINALLY_VTABLE.0.0.slots as *const rt::Table;
        (*this).try_finally_builder = try_finally_builder;
        (*this).commands = commands;
    }

    #[inline]
    pub unsafe fn execute(
        this: *mut Self,
        command: ControlScopeCommand,
        statement: *mut Statement,
        source_position: i32,
    ) -> bool {
        match command {
            ControlScopeCommand::CMD_BREAK
            | ControlScopeCommand::CMD_CONTINUE
            | ControlScopeCommand::CMD_RETURN
            | ControlScopeCommand::CMD_ASYNC_RETURN
            | ControlScopeCommand::CMD_RETHROW => {
                ControlScope::pop_context_to_expected_depth(this as *mut ControlScope);
                // We don't record source_position here since we don't generate return
                // bytecode right here and will generate it later as part of finally
                // block. Each return bytecode generated in finally block will get own
                // return source position from corresponded return statement or we'll
                // use end of function if no return statement is presented.
                DeferredCommands::record_command((*this).commands, command, statement);
                TryFinallyBuilder::leave_try((*this).try_finally_builder);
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
    unsafe fn destroy(this: *mut ControlScopeForTryFinally) { ControlScopeForTryFinally::destroy(this) }
}

pub static CONTROL_SCOPE_FOR_TRY_FINALLY_VTABLE: rt::Const<(rt::VTable<ControlScopeForTryFinallyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ControlScopeForTryFinallyVtable {
            execute: |p0, p1, p2, p3| unsafe {
                ControlScopeForTryFinally::execute(p0, ControlScopeCommand::command(p1), p2, p3)
            },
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
    pub check_return_value_labels: *mut BytecodeLabels,
}

impl ControlScopeForDerivedConstructor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ControlScope::destroy(this as *mut ControlScope); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        generator: *mut BytecodeGenerator,
        result_register: Register,
        check_return_value_labels: *mut BytecodeLabels,
    ) {
        ControlScope::construct(this as *mut ControlScope, generator);
        (*this).base.vptr = &raw const CONTROL_SCOPE_FOR_DERIVED_CONSTRUCTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).result_register = result_register;
        (*this).check_return_value_labels = check_return_value_labels;
    }

    #[inline]
    pub unsafe fn execute(
        this: *mut Self,
        command: ControlScopeCommand,
        statement: *mut Statement,
        source_position: i32,
    ) -> bool {
        // Constructors are never async.
        if matches!(command, ControlScopeCommand::CMD_RETURN) {
            ControlScope::pop_context_to_expected_depth(this as *mut ControlScope);
            BytecodeArrayBuilder::set_statement_position_i32(
                BytecodeGenerator::builder(ControlScope::generator(this as *const ControlScope)),
                source_position,
                true,
            );
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeGenerator::builder(ControlScope::generator(this as *const ControlScope)),
                (*this).result_register,
            );
            BytecodeArrayBuilder::jump(
                BytecodeGenerator::builder(ControlScope::generator(this as *const ControlScope)),
                BytecodeLabels::make((*this).check_return_value_labels),
            );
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
    unsafe fn destroy(this: *mut ControlScopeForDerivedConstructor) { ControlScopeForDerivedConstructor::destroy(this) }
}

pub static CONTROL_SCOPE_FOR_DERIVED_CONSTRUCTOR_VTABLE: rt::Const<(
    rt::VTable<ControlScopeForDerivedConstructorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ControlScopeForDerivedConstructorVtable {
        execute: |p0, p1, p2, p3| unsafe {
            ControlScopeForDerivedConstructor::execute(p0, ControlScopeCommand::command(p1), p2, p3)
        },
    },
},));

/// Allocate and fetch the coverage indices tracking NaryLogical Expressions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NaryCodeCoverageSlots {
    pub generator: *mut BytecodeGenerator,
    pub coverage_slots: VectorI32Allocator,
}

impl NaryCodeCoverageSlots {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorI32Allocator::destroy(&raw mut (*this).coverage_slots); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, generator: *mut BytecodeGenerator, expr: *mut NaryOperation) {
        (*this).generator = generator;
        (*this).coverage_slots = VectorI32Allocator::new();
        if (*(*this).generator).block_coverage_builder.is_null() {
            return;
        }
        let mut i: usize = 0;
        while i < NaryOperation::subsequent_length(expr) {
            VectorI32Allocator::push_back_move_move(
                &raw mut (*this).coverage_slots,
                BytecodeGenerator::allocate_nary_block_coverage_slot_if_enabled((*this).generator, expr, i),
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn get_slot_for(this: *const Self, subsequent_expr_index: usize) -> i32 {
        if (*(*this).generator).block_coverage_builder.is_null() {
            return BlockCoverageBuilder::NO_COVERAGE_ARRAY_SLOT;
        }
        *VectorI32Allocator::index_const(&raw const (*this).coverage_slots, subsequent_expr_index)
    }
}

impl rt::Destroy for NaryCodeCoverageSlots {
    #[inline(always)]
    unsafe fn destroy(this: *mut NaryCodeCoverageSlots) { NaryCodeCoverageSlots::destroy(this) }
}

impl ControlScope {
    pub unsafe fn perform_command(
        this: *mut Self,
        command: ControlScopeCommand,
        statement: *mut Statement,
        source_position: i32,
    ) {
        let mut current = this;
        loop {
            if ((**(current as *const *const ControlScopeVtable)).execute)(
                current,
                command as u32,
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
        unreachable!()
    }

    /// Helper to pop the context chain to a depth expected by this control scope.
    /// Note that it is the responsibility of each individual {Execute} method to
    /// trigger this when commands are handled and control-flow continues locally.
    pub unsafe fn pop_context_to_expected_depth(this: *mut Self) {
        // Pop context to the expected depth. Note that this can in fact pop multiple
        // contexts at once because the {pop_context} bytecode takes a saved register.
        if BytecodeGenerator::execution_context(Self::generator(this)) != Self::context(this) {
            BytecodeArrayBuilder::pop_context(
                BytecodeGenerator::builder(Self::generator(this)),
                BytecodeGeneratorContextScope::reg(Self::context(this)),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocationScope {
    pub generator: *mut BytecodeGenerator,
    pub outer_next_register_index: i32,
}

impl RegisterAllocationScope {
    #[inline]
    pub unsafe fn new(generator: *mut BytecodeGenerator) -> Self {
        Self {
            generator,
            outer_next_register_index: BytecodeRegisterAllocator::next_register_index(
                BytecodeGenerator::register_allocator(generator),
            ),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeRegisterAllocator::release_registers(
            BytecodeGenerator::register_allocator((*this).generator),
            (*this).outer_next_register_index,
        );
    }

    #[inline]
    pub unsafe fn generator(this: *const Self) -> *mut BytecodeGenerator { (*this).generator }
}

impl rt::Destroy for RegisterAllocationScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegisterAllocationScope) { RegisterAllocationScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccumulatorPreservingScope {
    pub generator: *mut BytecodeGenerator,
    pub saved_accumulator_register: Register,
}

impl AccumulatorPreservingScope {
    #[inline]
    pub unsafe fn new(generator: *mut BytecodeGenerator, mode: AccumulatorPreservingMode) -> Self {
        let mut this = Self { generator, saved_accumulator_register: Register::new(Register::INVALID_INDEX) };
        if matches!(mode, AccumulatorPreservingMode::Preserve) {
            this.saved_accumulator_register =
                BytecodeRegisterAllocator::new_register(BytecodeGenerator::register_allocator(this.generator));
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeGenerator::builder(this.generator),
                this.saved_accumulator_register,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).saved_accumulator_register.is_valid() {
            BytecodeArrayBuilder::load_accumulator_with_register(
                BytecodeGenerator::builder((*this).generator),
                (*this).saved_accumulator_register,
            );
        }
    }
}

impl rt::Destroy for AccumulatorPreservingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccumulatorPreservingScope) { AccumulatorPreservingScope::destroy(this) }
}

/// Scoped base class for determining how the result of an expression will be
/// used.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionResultScope {
    pub outer: *mut ExpressionResultScope,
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
    pub unsafe fn construct(this: *mut Self, generator: *mut BytecodeGenerator, kind: ExpressionResultScopeKind) {
        (*this).outer = BytecodeGenerator::execution_result(generator);
        (*this).allocator = RegisterAllocationScope::new(generator);
        (*this).kind = kind;
        (*this).type_hint = BytecodeGenerator::UNKNOWN;
        BytecodeGenerator::set_execution_result(generator, this);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeGenerator::set_execution_result(
            RegisterAllocationScope::generator(&raw const (*this).allocator),
            (*this).outer,
        );
        RegisterAllocationScope::destroy(&raw mut (*this).allocator);
    }

    #[inline]
    pub unsafe fn is_effect(this: *const Self) -> bool { matches!((*this).kind, ExpressionResultScopeKind::Effect) }

    #[inline]
    pub unsafe fn is_value_as_property_key(this: *const Self) -> bool {
        matches!((*this).kind, ExpressionResultScopeKind::ValueAsPropertyKey)
    }

    #[inline]
    pub unsafe fn is_test(this: *const Self) -> bool { matches!((*this).kind, ExpressionResultScopeKind::Test) }

    #[inline]
    pub unsafe fn as_test(this: *mut Self) -> *mut TestResultScope { this as *mut TestResultScope }

    /// Specify expression always returns a Boolean result value.
    #[inline]
    pub unsafe fn set_result_is_boolean(this: *mut Self) { (*this).type_hint = BytecodeGenerator::BOOLEAN; }

    #[inline]
    pub unsafe fn set_result_is_string(this: *mut Self) { (*this).type_hint = BytecodeGenerator::STRING; }

    #[inline]
    pub unsafe fn set_result_is_internalized_string(this: *mut Self) {
        (*this).type_hint = BytecodeGenerator::INTERNALIZED_STRING;
    }

    #[inline]
    pub unsafe fn type_hint(this: *const Self) -> TypeHint { (*this).type_hint }
}

/// Scoped class used when the result of the current expression is not
/// expected to produce a result.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectResultScope {
    pub base: ExpressionResultScope,
}

impl EffectResultScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExpressionResultScope::destroy(this as *mut ExpressionResultScope); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, generator: *mut BytecodeGenerator) {
        ExpressionResultScope::construct(
            this as *mut ExpressionResultScope,
            generator,
            ExpressionResultScopeKind::Effect,
        );
    }
}

impl rt::Destroy for EffectResultScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut EffectResultScope) { EffectResultScope::destroy(this) }
}

/// Scoped class used when the result of the current expression to be
/// evaluated should go into the interpreter's accumulator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueResultScope {
    pub base: ExpressionResultScope,
}

impl ValueResultScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExpressionResultScope::destroy(this as *mut ExpressionResultScope); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, generator: *mut BytecodeGenerator) {
        Self::construct_with_kind(this, generator, ExpressionResultScopeKind::Value);
    }

    #[inline]
    pub unsafe fn construct_with_kind(
        this: *mut Self,
        generator: *mut BytecodeGenerator,
        kind: ExpressionResultScopeKind,
    ) {
        ExpressionResultScope::construct(this as *mut ExpressionResultScope, generator, kind);
    }
}

impl rt::Destroy for ValueResultScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ValueResultScope) { ValueResultScope::destroy(this) }
}

/// Scoped class used when the result of the current expression to be
/// evaluated is only tested with jumps to two branches.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResultScope {
    pub outer: *mut ExpressionResultScope,
    pub allocator: RegisterAllocationScope,
    pub kind: ExpressionResultScopeKind,
    pub type_hint: TypeHint,
    pub result_consumed_by_test: bool,
    pub fallthrough: TestFallthrough,
    pub then_labels: *mut BytecodeLabels,
    pub else_labels: *mut BytecodeLabels,
}

impl TestResultScope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ExpressionResultScope::destroy(this as *mut ExpressionResultScope); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        generator: *mut BytecodeGenerator,
        then_labels: *mut BytecodeLabels,
        else_labels: *mut BytecodeLabels,
        fallthrough: TestFallthrough,
    ) {
        ExpressionResultScope::construct(
            this as *mut ExpressionResultScope,
            generator,
            ExpressionResultScopeKind::Test,
        );
        (*this).result_consumed_by_test = false;
        (*this).fallthrough = fallthrough;
        (*this).then_labels = then_labels;
        (*this).else_labels = else_labels;
    }

    /// Used when code special cases for TestResultScope and consumes any
    /// possible value by testing and jumping to a then/else label.
    #[inline]
    pub unsafe fn set_result_consumed_by_test(this: *mut Self) { (*this).result_consumed_by_test = true; }

    #[inline]
    pub unsafe fn result_consumed_by_test(this: *mut Self) -> bool { (*this).result_consumed_by_test }

    /// Inverts the control flow of the operation, swapping the then and else
    /// labels and the fallthrough.
    #[inline]
    pub unsafe fn invert_control_flow(this: *mut Self) {
        swap_ref::<*mut BytecodeLabels>(&raw mut (*this).then_labels, &raw mut (*this).else_labels);
        (*this).fallthrough = Self::inverted_fallthrough(this);
    }

    #[inline]
    pub unsafe fn new_then_label(this: *mut Self) -> *mut BytecodeLabel { BytecodeLabels::make((*this).then_labels) }

    #[inline]
    pub unsafe fn new_else_label(this: *mut Self) -> *mut BytecodeLabel { BytecodeLabels::make((*this).else_labels) }

    #[inline]
    pub unsafe fn then_labels(this: *const Self) -> *mut BytecodeLabels { (*this).then_labels }

    #[inline]
    pub unsafe fn else_labels(this: *const Self) -> *mut BytecodeLabels { (*this).else_labels }

    #[inline]
    pub unsafe fn fallthrough(this: *const Self) -> TestFallthrough { (*this).fallthrough }

    #[inline]
    pub unsafe fn inverted_fallthrough(this: *const Self) -> TestFallthrough {
        match (*this).fallthrough {
            TestFallthrough::Then => TestFallthrough::Else,
            TestFallthrough::Else => TestFallthrough::Then,
            _ => TestFallthrough::None,
        }
    }
}

impl rt::Destroy for TestResultScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestResultScope) { TestResultScope::destroy(this) }
}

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
    pub unsafe fn allocate_declarations<IsolateT: Copy, T: Copy>(
        this: *mut Self,
        info: *mut UnoptimizedCompilationInfo,
        generator: *mut BytecodeGenerator,
        script: Handle<Script>,
        isolate: *mut IsolateT,
    ) -> Handle<FixedArray>
    where
        FactoryBase<T>: NewFixedArray,
        IsolateT: Factory<T>,
        Compiler: GetSharedFunctionInfo<IsolateT>,
    {
        let data = <FactoryBase<T> as NewFixedArray>::new_fixed_array(
            <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            (*this).entry_slots as u32,
            AllocationType::Old,
            AllocationHint::new(),
        );
        let mut array_index: u32 = 0;
        if Scope::is_module_scope(UnoptimizedCompilationInfo::scope(info) as *const Scope) {
            let range = Scope::declarations(UnoptimizedCompilationInfo::scope(info) as *mut Scope);
            let mut begin = <ThreadedListBase<Declaration>>::begin(range);
            let end = <ThreadedListBase<Declaration>>::end(range);
            while !begin.eq(end) {
                'next: {
                    let decl = *<ThreadedListBaseIterator<Declaration>>::deref(&raw mut begin);
                    let var = Declaration::var(decl);
                    if !Variable::is_used(var) {
                        break 'next;
                    }
                    if !matches!(Variable::location(var), VariableLocation::MODULE) {
                        break 'next;
                    }
                    if (*decl).base.is_function_declaration() {
                        let f = FunctionDeclaration::fun(decl as *const FunctionDeclaration);
                        let sfi = <Compiler as GetSharedFunctionInfo<IsolateT>>::get_shared_function_info(
                            f,
                            DirectHandle::<Script>::from_handle(script),
                            isolate,
                        );
                        // Return a null handle if any initial values can't be created. Caller
                        // will set stack overflow.
                        if sfi.is_null() {
                            return Handle::new();
                        }
                        <TaggedArrayBase<FixedArray, Object>>::set_value(
                            data.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            TaggedObject::from_tagged_impl(sfi.deref().base.base),
                            DEFAULT_MODE,
                        );
                        array_index = array_index.wrapping_add(1);
                        let literal_index = BytecodeGenerator::get_new_closure_slot(generator, f);
                        <TaggedArrayBase<FixedArray, Object>>::set(
                            data.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Smi::from_int(literal_index),
                        );
                        array_index = array_index.wrapping_add(1);
                        <TaggedArrayBase<FixedArray, Object>>::set(
                            data.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Smi::from_int(Variable::index(var)),
                        );
                        array_index = array_index.wrapping_add(1);
                    } else if Variable::is_export(var) && Variable::binding_needs_init(var) {
                        <TaggedArrayBase<FixedArray, Object>>::set(
                            data.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Smi::from_int(Variable::index(var)),
                        );
                        array_index = array_index.wrapping_add(1);
                    }
                }
                <ThreadedListBaseIterator<Declaration>>::inc(&raw mut begin);
            }
        } else {
            let range = Scope::declarations(UnoptimizedCompilationInfo::scope(info) as *mut Scope);
            let mut begin = <ThreadedListBase<Declaration>>::begin(range);
            let end = <ThreadedListBase<Declaration>>::end(range);
            while !begin.eq(end) {
                'next: {
                    let decl = *<ThreadedListBaseIterator<Declaration>>::deref(&raw mut begin);
                    let var = Declaration::var(decl);
                    if !Variable::is_used(var) {
                        break 'next;
                    }
                    if !matches!(Variable::location(var), VariableLocation::UNALLOCATED) {
                        break 'next;
                    }
                    if (*decl).base.is_variable_declaration() {
                        <TaggedArrayBase<FixedArray, Object>>::set_value(
                            data.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            TaggedObject::from_tagged_impl(
                                AstRawString::string(Variable::raw_name(var)).deref().base.base,
                            ),
                            DEFAULT_MODE,
                        );
                        array_index = array_index.wrapping_add(1);
                    } else {
                        let f = FunctionDeclaration::fun(decl as *const FunctionDeclaration);
                        let sfi = <Compiler as GetSharedFunctionInfo<IsolateT>>::get_shared_function_info(
                            f,
                            DirectHandle::<Script>::from_handle(script),
                            isolate,
                        );
                        // Return a null handle if any initial values can't be created. Caller
                        // will set stack overflow.
                        if sfi.is_null() {
                            return Handle::new();
                        }
                        <TaggedArrayBase<FixedArray, Object>>::set_value(
                            data.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            TaggedObject::from_tagged_impl(sfi.deref().base.base),
                            DEFAULT_MODE,
                        );
                        array_index = array_index.wrapping_add(1);
                        let literal_index = BytecodeGenerator::get_new_closure_slot(generator, f);
                        <TaggedArrayBase<FixedArray, Object>>::set(
                            data.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                            array_index,
                            Smi::from_int(literal_index),
                        );
                        array_index = array_index.wrapping_add(1);
                    }
                }
                <ThreadedListBaseIterator<Declaration>>::inc(&raw mut begin);
            }
        }
        data
    }

    #[inline]
    pub unsafe fn constant_pool_entry(this: *mut Self) -> usize { (*this).constant_pool_entry }

    #[inline]
    pub unsafe fn set_constant_pool_entry(this: *mut Self, constant_pool_entry: usize) {
        (*this).constant_pool_entry = constant_pool_entry;
        (*this).has_constant_pool_entry = true;
    }

    #[inline]
    pub unsafe fn record_global_variable_declaration(this: *mut Self) {
        (*this).entry_slots = (*this).entry_slots.wrapping_add((*this).global_variable_declaration_size);
    }

    #[inline]
    pub unsafe fn record_global_function_declaration(this: *mut Self) {
        (*this).entry_slots = (*this).entry_slots.wrapping_add((*this).global_function_declaration_size);
    }

    #[inline]
    pub unsafe fn record_module_variable_declaration(this: *mut Self) {
        (*this).entry_slots = (*this).entry_slots.wrapping_add((*this).module_variable_declaration_size);
    }

    #[inline]
    pub unsafe fn record_module_function_declaration(this: *mut Self) {
        (*this).entry_slots = (*this).entry_slots.wrapping_add((*this).module_function_declaration_size);
    }

    #[inline]
    pub unsafe fn has_top_level_declaration(this: *mut Self) -> bool { (*this).entry_slots > 0 }

    #[inline]
    pub unsafe fn mark_processed(this: *mut Self) { (*this).processed = true; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorCurrentScope {
    pub generator: *mut BytecodeGenerator,
    pub outer_scope: *mut Scope,
}

impl BytecodeGeneratorCurrentScope {
    #[inline]
    pub unsafe fn new(generator: *mut BytecodeGenerator, scope: *mut Scope) -> Self {
        let this = Self { generator, outer_scope: BytecodeGenerator::current_scope(generator) };
        if !scope.is_null() {
            BytecodeGenerator::set_current_scope(this.generator, scope);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).outer_scope != BytecodeGenerator::current_scope((*this).generator) {
            BytecodeGenerator::set_current_scope((*this).generator, (*this).outer_scope);
        }
    }
}

impl rt::Destroy for BytecodeGeneratorCurrentScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGeneratorCurrentScope) { BytecodeGeneratorCurrentScope::destroy(this) }
}

impl address_region::New<*mut BytecodeGenerator, *mut Scope> for BytecodeGeneratorCurrentScope {
    #[inline(always)]
    unsafe fn new(generator: *mut BytecodeGenerator, scope: *mut Scope) -> Self {
        BytecodeGeneratorCurrentScope::new(generator, scope)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for BytecodeGeneratorCurrentScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BytecodeGeneratorCurrentScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MultipleEntryBlockContextScope {
    pub generator: *mut BytecodeGenerator,
    pub scope: *mut Scope,
    pub inner_context: Register,
    pub outer_context: Register,
    pub is_in_scope: bool,
    pub current_scope: optional_2<BytecodeGeneratorCurrentScope, OptionalMoveBaseCurrentScope>,
    pub context_scope: optional_2<BytecodeGeneratorContextScope, OptionalMoveBaseContextScope_2>,
}

impl MultipleEntryBlockContextScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, generator: *mut BytecodeGenerator, scope: *mut Scope) {
        (*this).generator = generator;
        (*this).scope = scope;
        (*this).inner_context = Register::new(Register::INVALID_INDEX);
        (*this).outer_context = Register::new(Register::INVALID_INDEX);
        (*this).is_in_scope = false;
        (*this).current_scope = optional_2::<BytecodeGeneratorCurrentScope, OptionalMoveBaseCurrentScope>::new();
        (*this).context_scope = optional_2::<BytecodeGeneratorContextScope, OptionalMoveBaseContextScope_2>::new();
        if !scope.is_null() {
            (*this).inner_context =
                BytecodeRegisterAllocator::new_register(BytecodeGenerator::register_allocator(generator));
            (*this).outer_context =
                BytecodeRegisterAllocator::new_register(BytecodeGenerator::register_allocator(generator));
            BytecodeGenerator::build_new_local_block_context(generator, (*this).scope);
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeGenerator::builder(generator),
                (*this).inner_context,
            );
        }
    }

    #[inline]
    pub unsafe fn set_entered_if(this: *mut Self, condition: bool) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new((*this).generator));
        if condition && !(*this).scope.is_null() && !(*this).is_in_scope {
            Self::enter_scope(this);
        } else if !condition && (*this).is_in_scope {
            Self::exit_scope(this);
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        optional_2::<BytecodeGeneratorContextScope, OptionalMoveBaseContextScope_2>::destroy(
            &raw mut (*this).context_scope,
        );
        optional_2::<BytecodeGeneratorCurrentScope, OptionalMoveBaseCurrentScope>::destroy(
            &raw mut (*this).current_scope,
        );
    }

    #[inline]
    pub unsafe fn enter_scope(this: *mut Self) {
        BytecodeArrayBuilder::load_accumulator_with_register(
            BytecodeGenerator::builder((*this).generator),
            (*this).inner_context,
        );
        optional_2::<BytecodeGeneratorCurrentScope, OptionalMoveBaseCurrentScope>::emplace_0_2::<
            *mut BytecodeGenerator,
            *mut Scope,
            *mut *mut BytecodeGenerator,
            *mut *mut Scope,
        >(&raw mut (*this).current_scope, &raw mut (*this).generator, &raw mut (*this).scope);
        optional_2::<BytecodeGeneratorContextScope, OptionalMoveBaseContextScope_2>::emplace_2::<
            BytecodeGenerator,
            *mut Scope,
            Register,
            *mut BytecodeGenerator,
            *mut *mut Scope,
            *mut Register,
        >(
            &raw mut (*this).context_scope,
            &raw mut (*this).generator,
            &raw mut (*this).scope,
            &raw mut (*this).outer_context,
        );
        (*this).is_in_scope = true;
    }

    #[inline]
    pub unsafe fn exit_scope(this: *mut Self) {
        optional_2::<BytecodeGeneratorContextScope, OptionalMoveBaseContextScope_2>::assign(
            &raw mut (*this).context_scope,
            NULLOPT,
        );
        optional_2::<BytecodeGeneratorCurrentScope, OptionalMoveBaseCurrentScope>::assign(
            &raw mut (*this).current_scope,
            NULLOPT,
        );
        (*this).is_in_scope = false;
    }
}

impl rt::Destroy for MultipleEntryBlockContextScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut MultipleEntryBlockContextScope) { MultipleEntryBlockContextScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackSlotCache {
    pub map: ZoneMapI32SlotKind,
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
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        ZoneMapI32SlotKind::construct(&raw mut (*this).map, zone);
    }

    #[inline]
    pub unsafe fn put(this: *mut Self, slot_kind: SlotKind, variable: *mut Variable, slot_index: i32) {
        Self::put_impl(this, slot_kind, 0, variable as *const rt::c_void, slot_index);
    }

    #[inline]
    pub unsafe fn put_i32(
        this: *mut Self,
        slot_kind: SlotKind,
        variable_index: i32,
        name: *const AstRawString,
        slot_index: i32,
    ) {
        Self::put_impl(this, slot_kind, variable_index, name as *const rt::c_void, slot_index);
    }

    #[inline]
    pub unsafe fn put_ast_raw_string(this: *mut Self, slot_kind: SlotKind, name: *const AstRawString, slot_index: i32) {
        Self::put_impl(this, slot_kind, 0, name as *const rt::c_void, slot_index);
    }

    #[inline]
    pub unsafe fn get(this: *const Self, slot_kind: SlotKind, variable: *mut Variable) -> i32 {
        Self::get_impl(this, slot_kind, 0, variable as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn get_i32(
        this: *const Self,
        slot_kind: SlotKind,
        variable_index: i32,
        name: *const AstRawString,
    ) -> i32 {
        Self::get_impl(this, slot_kind, variable_index, name as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn get_ast_raw_string(this: *const Self, slot_kind: SlotKind, name: *const AstRawString) -> i32 {
        Self::get_impl(this, slot_kind, 0, name as *const rt::c_void)
    }

    #[inline]
    pub unsafe fn put_impl(this: *mut Self, slot_kind: SlotKind, index: i32, node: *const rt::c_void, slot_index: i32) {
        let key = make_tuple_12::<SlotKind, i32, *const rt::c_void>(slot_kind, index, node);
        let mut entry = make_pair::<TupleI32Void, i32>(key, slot_index);
        MapI32SlotKind::insert::<*mut pair<TupleI32Void, i32>, (), ()>(&raw mut (*this).map.base, &raw mut entry);
    }

    #[inline]
    pub unsafe fn get_impl(this: *const Self, slot_kind: SlotKind, index: i32, node: *const rt::c_void) -> i32 {
        let key = make_tuple_12::<SlotKind, i32, *const rt::c_void>(slot_kind, index, node);
        let iter = MapI32SlotKind::find_const::<(), ()>(&raw const (*this).map.base, &raw const key);
        if ne_tree_const_iterator::<TupleI32Void, i32, TreeNodeI32SlotKind>(
            iter,
            MapI32SlotKind::end_const(&raw const (*this).map.base),
        ) {
            return (*__map_const_iterator::<TreeConstIteratorSlotKind>::arrow(&raw const iter)).second;
        }
        -1
    }
}

impl Construct for FeedbackSlotCache {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, zone: *mut Zone) { FeedbackSlotCache::construct(this, zone) }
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
    pub bytecode_generator: *mut BytecodeGenerator,
    pub labels: BytecodeLabels,
    pub prev: *mut BytecodeLabels,
    /// Use the same scope for the entire optional chain, as links earlier in the
    /// chain dominate later links, linearly.
    pub hole_check_scope: HoleCheckElisionScope,
}

impl OptionalChainNullLabelScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, bytecode_generator: *mut BytecodeGenerator) {
        (*this).bytecode_generator = bytecode_generator;
        BytecodeLabels::construct(&raw mut (*this).labels, BytecodeGenerator::zone(bytecode_generator));
        (*this).hole_check_scope = HoleCheckElisionScope::new(bytecode_generator);
        (*this).prev = (*(*this).bytecode_generator).optional_chaining_null_labels;
        (*(*this).bytecode_generator).optional_chaining_null_labels = &raw mut (*this).labels;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).bytecode_generator).optional_chaining_null_labels = (*this).prev;
        HoleCheckElisionScope::destroy(&raw mut (*this).hole_check_scope);
        BytecodeLabels::destroy(&raw mut (*this).labels);
    }

    #[inline]
    pub unsafe fn labels(this: *mut Self) -> *mut BytecodeLabels { &raw mut (*this).labels }
}

impl rt::Destroy for OptionalChainNullLabelScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionalChainNullLabelScope) { OptionalChainNullLabelScope::destroy(this) }
}

/// LoopScope delimits the scope of {loop}, from its header to its final jump.
/// It should be constructed iff a (conceptual) back edge should be produced. In
/// the case of creating a LoopBuilder but never emitting the loop, it is valid
/// to skip the creation of LoopScope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorLoopScope {
    pub bytecode_generator: *mut BytecodeGenerator,
    pub parent_loop_scope: *mut BytecodeGeneratorLoopScope,
    pub loop_builder: *mut LoopBuilder,
}

impl BytecodeGeneratorLoopScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, bytecode_generator: *mut BytecodeGenerator, loop_: *mut LoopBuilder) {
        (*this).bytecode_generator = bytecode_generator;
        (*this).parent_loop_scope = BytecodeGenerator::current_loop_scope((*this).bytecode_generator);
        (*this).loop_builder = loop_;
        LoopBuilder::loop_header((*this).loop_builder);
        BytecodeGenerator::set_current_loop_scope((*this).bytecode_generator, this);
        (*(*this).bytecode_generator).loop_depth = (*(*this).bytecode_generator).loop_depth.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).bytecode_generator).loop_depth = (*(*this).bytecode_generator).loop_depth.wrapping_sub(1);
        BytecodeGenerator::set_current_loop_scope((*this).bytecode_generator, (*this).parent_loop_scope);
        LoopBuilder::jump_to_header(
            (*this).loop_builder,
            (*(*this).bytecode_generator).loop_depth,
            if !(*this).parent_loop_scope.is_null() {
                (*(*this).parent_loop_scope).loop_builder
            } else {
                std::ptr::null_mut::<LoopBuilder>()
            },
        );
    }
}

impl rt::Destroy for BytecodeGeneratorLoopScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGeneratorLoopScope) { BytecodeGeneratorLoopScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInScope {
    pub bytecode_generator: *mut BytecodeGenerator,
    pub parent_for_in_scope: *mut ForInScope,
    pub each_var: *mut Variable,
    pub enum_index: Register,
    pub cache_type: Register,
}

impl ForInScope {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        bytecode_generator: *mut BytecodeGenerator,
        stmt: *mut ForInStatement,
        enum_index: Register,
        cache_type: Register,
    ) {
        (*this).bytecode_generator = bytecode_generator;
        (*this).parent_for_in_scope = BytecodeGenerator::current_for_in_scope((*this).bytecode_generator);
        (*this).each_var = std::ptr::null_mut::<Variable>();
        (*this).enum_index = enum_index;
        (*this).cache_type = cache_type;
        if (*V8_FLAGS.p()).enable_enumerated_keyed_access_bytecode.to_bool() {
            let each = ForEachStatement::each(stmt as *const ForEachStatement);
            if (*each).base.is_variable_proxy() {
                let each_var = VariableProxy::var(AstNode::as_variable_proxy(each as *mut AstNode));
                if Variable::is_stack_local(each_var) {
                    (*this).each_var = each_var;
                    BytecodeGenerator::set_variable_in_register(
                        (*this).bytecode_generator,
                        (*this).each_var,
                        BytecodeArrayBuilder::local(
                            BytecodeGenerator::builder((*this).bytecode_generator),
                            Variable::index((*this).each_var),
                        ),
                    );
                }
            }
            BytecodeGenerator::set_current_for_in_scope((*this).bytecode_generator, this);
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*V8_FLAGS.p()).enable_enumerated_keyed_access_bytecode.to_bool() {
            BytecodeGenerator::set_current_for_in_scope((*this).bytecode_generator, (*this).parent_for_in_scope);
        }
    }

    /// Get corresponding {ForInScope} for a given {each} variable.
    #[inline]
    pub unsafe fn get_for_in_scope(this: *mut Self, each: *mut Variable) -> *mut Self {
        let mut scope = this;
        loop {
            if each == (*scope).each_var {
                break;
            }
            scope = (*scope).parent_for_in_scope;
            if scope.is_null() {
                break;
            }
        }
        scope
    }

    #[inline]
    pub unsafe fn enum_index(this: *mut Self) -> Register { (*this).enum_index }

    #[inline]
    pub unsafe fn cache_type(this: *mut Self) -> Register { (*this).cache_type }
}

impl rt::Destroy for ForInScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInScope) { ForInScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisposablesStackScope {
    pub bytecode_generator: *mut BytecodeGenerator,
    pub prev_disposables_stack: Register,
}

impl DisposablesStackScope {
    #[inline]
    pub unsafe fn new(bytecode_generator: *mut BytecodeGenerator) -> Self {
        let mut this = Self { bytecode_generator, prev_disposables_stack: rt::room!(Register) };
        this.prev_disposables_stack = (*this.bytecode_generator).current_disposables_stack;
        BytecodeGenerator::set_current_disposables_stack(
            this.bytecode_generator,
            BytecodeRegisterAllocator::new_register(BytecodeGenerator::register_allocator(bytecode_generator)),
        );
        BytecodeArrayBuilder::call_runtime(
            BytecodeGenerator::builder(bytecode_generator),
            FunctionId::InitializeDisposableStack,
        );
        BytecodeArrayBuilder::store_accumulator_in_register(
            BytecodeGenerator::builder(bytecode_generator),
            BytecodeGenerator::current_disposables_stack(this.bytecode_generator),
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeGenerator::set_current_disposables_stack((*this).bytecode_generator, (*this).prev_disposables_stack);
    }
}

impl rt::Destroy for DisposablesStackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisposablesStackScope) { DisposablesStackScope::destroy(this) }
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
    pub ordered_accessors:
        vector<pair<*mut Literal, *mut Accessors<PropertyT>>, allocator<pair<*mut Literal, *mut Accessors<PropertyT>>>>,
    pub zone: *mut Zone,
}

impl<PropertyT: Copy> AccessorTable<PropertyT> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<pair<*mut Literal, *mut Accessors<PropertyT>>, allocator<pair<*mut Literal, *mut Accessors<PropertyT>>>>::destroy(&raw mut (*this).ordered_accessors);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        TemplateHashMap::<Accessors<PropertyT>>::construct(
            this as *mut TemplateHashMap<Accessors<PropertyT>>,
            Some(Literal::match_),
            ZoneAllocationPolicy::with_zone(zone),
        );
        (*this).ordered_accessors = vector::<
            pair<*mut Literal, *mut Accessors<PropertyT>>,
            allocator<pair<*mut Literal, *mut Accessors<PropertyT>>>,
        >::new();
        (*this).zone = zone;
    }

    #[inline]
    pub unsafe fn lookup_or_insert(this: *mut Self, key: *mut Literal) -> *mut Accessors<PropertyT>
    where
        __split_buffer<pair<*mut Literal, *mut Accessors<PropertyT>>>: rt::Destroy,
    {
        let mut it = TemplateHashMap::<Accessors<PropertyT>>::find(
            this as *mut TemplateHashMap<Accessors<PropertyT>>,
            key,
            true,
        );
        if (*TemplateHashMapIterator::<Accessors<PropertyT>>::arrow(&raw mut it)).second.is_null() {
            (*TemplateHashMapIterator::<Accessors<PropertyT>>::arrow(&raw mut it)).second =
                Zone::make::<Accessors<PropertyT>>((*this).zone, Accessors::<PropertyT>::new());
            vector::<
                pair<*mut Literal, *mut Accessors<PropertyT>>,
                allocator<pair<*mut Literal, *mut Accessors<PropertyT>>>,
            >::push_back_move_move(
                &raw mut (*this).ordered_accessors,
                pair::<*mut Literal, *mut Accessors<PropertyT>>::with_u1(
                    key,
                    (*TemplateHashMapIterator::<Accessors<PropertyT>>::arrow(&raw mut it)).second,
                ),
            );
        }
        (*TemplateHashMapIterator::<Accessors<PropertyT>>::arrow(&raw mut it)).second
    }

    #[inline]
    pub unsafe fn ordered_accessors(
        this: *mut Self,
    ) -> *const vector<
        pair<*mut Literal, *mut Accessors<PropertyT>>,
        allocator<pair<*mut Literal, *mut Accessors<PropertyT>>>,
    > {
        &raw const (*this).ordered_accessors
    }
}

impl<PropertyT: Copy> rt::Destroy for AccessorTable<PropertyT> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccessorTable<PropertyT>) { AccessorTable::<PropertyT>::destroy(this) }
}

impl BytecodeGenerator {
    pub unsafe fn construct(
        this: *mut Self,
        local_isolate: *mut LocalIsolate,
        compile_zone: *mut Zone,
        info: *mut UnoptimizedCompilationInfo,
        ast_string_constants: *const AstStringConstants,
        eager_inner_literals: *mut VectorFunctionLiteral,
        script: Handle<Script>,
    ) {
        (*this).local_isolate = local_isolate;
        (*this).zone = compile_zone;
        BytecodeArrayBuilder::construct_with_zone(
            &raw mut (*this).builder,
            Self::zone(this),
            UnoptimizedCompilationInfo::num_parameters_including_this(info),
            Scope::num_stack_slots(UnoptimizedCompilationInfo::scope(info) as *const Scope),
            UnoptimizedCompilationInfo::feedback_vector_spec(info),
            UnoptimizedCompilationInfo::source_position_recording_mode(info),
        );
        (*this).info = info;
        (*this).ast_string_constants = ast_string_constants;
        (*this).closure_scope = UnoptimizedCompilationInfo::scope(info);
        (*this).current_scope = UnoptimizedCompilationInfo::scope(info) as *mut Scope;
        (*this).eager_inner_literals = eager_inner_literals;
        (*this).script = script;
        (*this).feedback_slot_cache = Zone::make_zone::<FeedbackSlotCache>(Self::zone(this), Self::zone(this));
        (*this).top_level_builder =
            Zone::make::<TopLevelDeclarationsBuilder>(Self::zone(this), TopLevelDeclarationsBuilder::new());
        (*this).block_coverage_builder = std::ptr::null_mut::<BlockCoverageBuilder>();
        (*this).function_literals = ZoneVectorFunctionLiteral::with_size(0, Self::zone(this));
        (*this).native_function_literals = ZoneVectorNativeFunctionLiteral::with_size(0, Self::zone(this));
        (*this).object_literals = ZoneVectorObjectLiteralBoilerplateBuilder::with_size(0, Self::zone(this));
        (*this).array_literals = ZoneVectorArrayLiteralBoilerplateBuilder::with_size(0, Self::zone(this));
        (*this).class_literals = ZoneVectorClassLiteral::with_size(0, Self::zone(this));
        (*this).template_objects = ZoneVectorGetTemplateObject::with_size(0, Self::zone(this));
        (*this).vars_in_hole_check_bitmap = ZoneVector::<*mut Variable>::with_size_usize_zone(0, Self::zone(this));
        (*this).eval_calls = ZoneVectorCall::with_size(0, Self::zone(this));
        (*this).proto_assign_seq = ZoneVectorProtoAssignmentSeqBuilder::with_size(0, Self::zone(this));
        (*this).execution_control = std::ptr::null_mut::<ControlScope>();
        (*this).execution_context = std::ptr::null_mut::<BytecodeGeneratorContextScope>();
        (*this).execution_result = std::ptr::null_mut::<ExpressionResultScope>();
        (*this).incoming_new_target_or_generator = Register::new(Register::INVALID_INDEX);
        (*this).current_disposables_stack = Register::new(Register::INVALID_INDEX);
        (*this).optional_chaining_null_labels = std::ptr::null_mut::<BytecodeLabels>();
        (*this).dummy_feedback_slot = SharedFeedbackSlot::new(Self::feedback_spec(this), FeedbackSlotKind::CompareOp);
        (*this).generator_jump_table = std::ptr::null_mut::<BytecodeJumpTable>();
        (*this).suspend_count = 0;
        (*this).loop_depth = 0;
        (*this).hole_check_bitmap = 0;
        (*this).current_loop_scope = std::ptr::null_mut::<BytecodeGeneratorLoopScope>();
        (*this).current_for_in_scope = std::ptr::null_mut::<ForInScope>();
        (*this).catch_prediction = CatchPrediction::UNCAUGHT;
        if UnoptimizedCompilationInfo::has_source_range_map(info) {
            (*this).block_coverage_builder = Zone::make::<BlockCoverageBuilder>(
                Self::zone(this),
                BlockCoverageBuilder::new(
                    Self::zone(this),
                    Self::builder(this),
                    UnoptimizedCompilationInfo::source_range_map(info),
                ),
            );
        }
    }

    pub unsafe fn finalize_bytecode<IsolateT: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        script: Handle<Script>,
    ) -> Handle<BytecodeArray>
    where
        StringToBigIntHelper<IsolateT>: rt::Destroy + conversions::Construct<IsolateT>,
        FactoryBase<T>: NewFixedArray
            + Isolate<IsolateT>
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
            + UninitializedValue
            + NewTrustedByteArray
            + NewTrustedFixedArray
            + EmptyFixedArray
            + IteratorSymbol
            + NanValue,
        IsolateT: Factory<T> + BigintProcessor + RootsTable + ForSandbox,
        Compiler: GetSharedFunctionInfo<IsolateT>,
        DirectHandle<SharedFunctionInfo>: IndirectHandle<IsolateT, SharedFunctionInfo>,
        FunctionTemplateInfo: GetOrCreateSharedFunctionInfo<IsolateT, U>,
        U: New_3,
        ObjectBoilerplateDescription: Make<IsolateT>,
        ArrayLiteralBoilerplateBuilder: BuildBoilerplateDescription<IsolateT>,
        TaggedSmi: Handle_2<IsolateT, Smi> + DirectHandle_2<IsolateT, Smi>,
        T: AllocationTypeForInPlaceInternalizableString + AllocateRaw,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        Tagged<FreshlyAllocatedBigInt>: Handle_2<IsolateT, FreshlyAllocatedBigInt>,
        ClassBoilerplate: Make_2<IsolateT>,
        GetTemplateObject: GetOrBuildDescription<IsolateT>,
        *const CoverageInfo: Handle_3<IsolateT, CoverageInfo>,
        *const BytecodeWrapper: DirectHandle_3<IsolateT, BytecodeWrapper>,
        ExposedTrustedObject: InitDontPublish<IsolateT>,
        Tagged<BytecodeArray>: Handle_2<IsolateT, BytecodeArray>,
    {
        Self::allocate_deferred_constants::<IsolateT, T, U>(this, isolate, script);
        if !(*this).block_coverage_builder.is_null() {
            let coverage_info = FactoryBase::<T>::new_coverage_info::<IsolateT>(
                <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                BlockCoverageBuilder::slots((*this).block_coverage_builder),
            );
            UnoptimizedCompilationInfo::set_coverage_info(Self::info(this), coverage_info);
            if (*V8_FLAGS.p()).trace_block_coverage.to_bool() {
                rt::object!(os = StdoutStream::construct());
                CoverageInfo::coverage_info_print(
                    coverage_info.arrow().arrow(),
                    os as *mut basic_ostream,
                    FunctionLiteral::get_debug_name(UnoptimizedCompilationInfo::literal(Self::info(this))),
                );
            }
        }
        if Self::has_stack_overflow(this) {
            return Handle::new();
        }
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<IsolateT, T>(Self::builder(this), isolate);
        BytecodeArray::set_source_positions_coverage_flags(
            bytecode_array.arrow().arrow(),
            (*UnoptimizedCompilationInfo::flags(Self::info(this))).coverage_enabled(),
            (*UnoptimizedCompilationInfo::flags(Self::info(this))).block_coverage_enabled(),
        );
        if (*this).incoming_new_target_or_generator.is_valid() {
            BytecodeArray::set_incoming_new_target_or_generator_register(
                bytecode_array.arrow().arrow(),
                (*this).incoming_new_target_or_generator,
            );
        }
        bytecode_array
    }

    pub unsafe fn allocate_deferred_constants<IsolateT: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        script: Handle<Script>,
    ) where
        StringToBigIntHelper<IsolateT>: rt::Destroy + conversions::Construct<IsolateT>,
        FactoryBase<T>: NewFixedArray
            + Isolate<IsolateT>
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
        Compiler: GetSharedFunctionInfo<IsolateT>,
        DirectHandle<SharedFunctionInfo>: IndirectHandle<IsolateT, SharedFunctionInfo>,
        FunctionTemplateInfo: GetOrCreateSharedFunctionInfo<IsolateT, U>,
        U: New_3,
        ObjectBoilerplateDescription: Make<IsolateT>,
        ArrayLiteralBoilerplateBuilder: BuildBoilerplateDescription<IsolateT>,
        TaggedSmi: Handle_2<IsolateT, Smi> + DirectHandle_2<IsolateT, Smi>,
        T: AllocationTypeForInPlaceInternalizableString,
        *mut IsolateT: ThrowBigintTooBig<MutableBigInt> + Terminate,
        Tagged<FreshlyAllocatedBigInt>: Handle_2<IsolateT, FreshlyAllocatedBigInt>,
        ClassBoilerplate: Make_2<IsolateT>,
        GetTemplateObject: GetOrBuildDescription<IsolateT>,
    {
        if TopLevelDeclarationsBuilder::has_top_level_declaration(Self::top_level_builder(this)) {
            // Build global declaration pair array.
            let declarations = TopLevelDeclarationsBuilder::allocate_declarations::<IsolateT, T>(
                Self::top_level_builder(this),
                Self::info(this),
                this,
                script,
                isolate,
            );
            if declarations.base.is_null() {
                Self::set_stack_overflow(this);
                return;
            }
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                TopLevelDeclarationsBuilder::constant_pool_entry(Self::top_level_builder(this)),
                Handle::<Object>::from_handle::<FixedArray>(declarations),
            );
        }
        // Find or build shared function infos.
        for literal in rt::values(
            ZoneVectorFunctionLiteral::begin(&raw mut (*this).function_literals),
            ZoneVectorFunctionLiteral::end(&raw mut (*this).function_literals),
        ) {
            let expr = literal.first;
            let shared_info = <Compiler as GetSharedFunctionInfo<IsolateT>>::get_shared_function_info(
                expr,
                DirectHandle::<Script>::from_handle(script),
                isolate,
            );
            if shared_info.is_null() {
                Self::set_stack_overflow(this);
                return;
            }
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::from_handle::<SharedFunctionInfo>(
                    <DirectHandle<SharedFunctionInfo> as IndirectHandle<IsolateT, SharedFunctionInfo>>::indirect_handle(
                        shared_info,
                        isolate,
                    ),
                ),
            );
        }
        // Find or build shared function infos for the native function templates.
        for literal in rt::values(
            ZoneVectorNativeFunctionLiteral::begin(&raw mut (*this).native_function_literals),
            ZoneVectorNativeFunctionLiteral::end(&raw mut (*this).native_function_literals),
        ) {
            // This should only happen for main-thread compilations.
            let expr = literal.first;
            let v8_isolate = isolate as *mut v8_isolate::Isolate;
            // Compute the function template for the native function.
            let object = NativeFunctionLiteral::extension(expr);
            let info: Local<FunctionTemplate> = ((**(object as *const *const ExtensionVtable))
                .get_native_function_template)(
                object,
                v8_isolate,
                rt::same_bytes(Utils::to_local_internalized_string(NativeFunctionLiteral::name(expr))),
            );
            let shared_info = <FunctionTemplateInfo as GetOrCreateSharedFunctionInfo<IsolateT, U>>::get_or_create_shared_function_info(isolate, Utils::open_direct_handle_function_template(Local::<FunctionTemplate>::deref(&raw const info)), <U as New_3>::new(NativeFunctionLiteral::name(expr)));
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::from_handle::<SharedFunctionInfo>(shared_info),
            );
        }
        for call in rt::values(
            ZoneVectorCall::begin(&raw mut (*this).eval_calls),
            ZoneVectorCall::end(&raw mut (*this).eval_calls),
        ) {
            let mut current = <Tagged<ScopeInfo>>::new();
            let index = ast::Call::eval_scope_info_index(call.first) as i32;
            if <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::get_with_acquire_load_tag::<TaggedMaybeObject>(
                Script::infos(script.arrow().arrow()).arrow()
                    as *const TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                index as u32,
                ACQUIRE_LOAD,
            )
            .base
            .get_heap_object_if_weak(&raw mut current as *mut TaggedHeapObject)
            {
                let _cmp = cmp_eq_impl_tagged::<ScopeInfo, ScopeInfo>(current, Scope::scope_info(call.second).deref());
                rt::check!(_cmp, v8_fatal, c"current == *call.second->scope_info()");
            } else {
                <TaggedArrayBase<WeakFixedArray, UnionHeapObject>>::set_value_release_store_tag::<TaggedMaybeObject>(
                    Script::infos(script.arrow().arrow()).arrow()
                        as *mut TaggedArrayBase<WeakFixedArray, UnionHeapObject>,
                    ast::Call::eval_scope_info_index(call.first),
                    TaggedMaybeObject::from_tagged_weak::<ScopeInfo>(make_weak::<ScopeInfo>(
                        Scope::scope_info(call.second).deref(),
                    )),
                    RELEASE_STORE,
                    DEFAULT_MODE,
                );
            }
        }
        // Build object literal constant properties
        for literal in rt::values(
            ZoneVectorObjectLiteralBoilerplateBuilder::begin(&raw mut (*this).object_literals),
            ZoneVectorObjectLiteralBoilerplateBuilder::end(&raw mut (*this).object_literals),
        ) {
            let object_literal_builder = literal.first;
            if ObjectLiteralBoilerplateBuilder::properties_count(object_literal_builder) > 0 {
                // If constant properties is an empty fixed array, we've already added it
                // to the constant pool when visiting the object literal.
                let constant_properties = ObjectLiteralBoilerplateBuilder::get_or_build_boilerplate_description::<
                    IsolateT,
                    T,
                >(object_literal_builder, isolate);
                BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                    Self::builder(this),
                    literal.second,
                    Handle::<Object>::from_handle::<ObjectBoilerplateDescription>(constant_properties),
                );
            }
        }
        // Build array literal constant elements
        for literal in rt::values(
            ZoneVectorArrayLiteralBoilerplateBuilder::begin(&raw mut (*this).array_literals),
            ZoneVectorArrayLiteralBoilerplateBuilder::end(&raw mut (*this).array_literals),
        ) {
            let array_literal_builder = literal.first;
            let constant_elements = ArrayLiteralBoilerplateBuilder::get_or_build_boilerplate_description::<IsolateT>(
                array_literal_builder,
                isolate,
            );
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::from_handle::<ArrayBoilerplateDescription>(constant_elements),
            );
        }
        // Build class literal boilerplates.
        for literal in rt::values(
            ZoneVectorClassLiteral::begin(&raw mut (*this).class_literals),
            ZoneVectorClassLiteral::end(&raw mut (*this).class_literals),
        ) {
            let class_literal = literal.first;
            let class_boilerplate =
                <ClassBoilerplate as Make_2<IsolateT>>::make(isolate, class_literal, AllocationType::Old);
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::from_handle::<ClassBoilerplate>(class_boilerplate),
            );
        }
        // Build template literals.
        for literal in rt::values(
            ZoneVectorGetTemplateObject::begin(&raw mut (*this).template_objects),
            ZoneVectorGetTemplateObject::end(&raw mut (*this).template_objects),
        ) {
            let get_template_object = literal.first;
            let description = <GetTemplateObject as GetOrBuildDescription<IsolateT>>::get_or_build_description(
                get_template_object,
                isolate,
            );
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                literal.second,
                Handle::<Object>::from_handle::<TemplateObjectDescription>(description),
            );
        }
        // Build sequence proto object literal constant properties
        for literal in rt::each(
            ZoneVectorProtoAssignmentSeqBuilder::begin(&raw mut (*this).proto_assign_seq),
            ZoneVectorProtoAssignmentSeqBuilder::end(&raw mut (*this).proto_assign_seq),
        ) {
            // If constant properties is an empty fixed array, we've already added it
            // to the constant pool when visiting the object literal.
            let constant_properties = ProtoAssignmentSeqBuilder::get_or_build_boilerplate_description::<IsolateT, T>(
                (*literal).first,
                isolate,
                script,
            );
            BytecodeArrayBuilder::set_deferred_constant_pool_entry(
                Self::builder(this),
                (*literal).second,
                Handle::<Object>::from_handle::<ObjectBoilerplateDescription>(constant_properties),
            );
        }
    }

    pub unsafe fn build_try_catch<TryBodyFunc: Copy, CatchBodyFunc: Copy>(
        this: *mut Self,
        try_body_func: TryBodyFunc,
        catch_body_func: CatchBodyFunc,
        catch_prediction: CatchPrediction,
        stmt_for_coverage: *mut TryCatchStatement,
    ) where
        TryBodyFunc: Call,
        CatchBodyFunc: Call_2,
    {
        if BytecodeArrayBuilder::remainder_of_block_is_dead(Self::builder(this)) {
            return;
        }
        rt::scoped!(
            TryCatchBuilder,
            try_control_builder = TryCatchBuilder::new(
                Self::builder(this),
                if stmt_for_coverage.is_null() {
                    std::ptr::null_mut::<BlockCoverageBuilder>()
                } else {
                    (*this).block_coverage_builder
                },
                stmt_for_coverage,
                catch_prediction
            )
        );
        // Preserve the context in a dedicated register, so that it can be restored
        // when the handler is entered by the stack-unwinding machinery.
        // TODO(ignition): Be smarter about register allocation.
        let context = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        BytecodeArrayBuilder::move_register(Self::builder(this), Register::current_context(), context);
        // Evaluate the try-block inside a control scope. This simulates a handler
        // that is intercepting 'throw' control commands.
        TryCatchBuilder::begin_try(&raw mut try_control_builder, context);
        let throw_tracker = ThrowTrackingScope::new(Self::builder(this));
        let mut merge_elider = HoleCheckElisionMergeScope::new(this);
        {
            rt::object!(scope = ControlScopeForTryCatch::construct(this, &raw mut try_control_builder));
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
            let _branch_elider = rt::scoped(HoleCheckElisionMergeScopeBranch::new(&raw mut merge_elider));
            <TryBodyFunc as Call>::call(&raw const try_body_func);
        }
        let emit_catch = throw_tracker.has_emitted_throwing_bytecode() || !(*this).block_coverage_builder.is_null();
        TryCatchBuilder::end_try(&raw mut try_control_builder, emit_catch);
        if emit_catch {
            let _branch_elider = rt::scoped(HoleCheckElisionMergeScopeBranch::new(&raw mut merge_elider));
            <CatchBodyFunc as Call_2>::call(&raw const catch_body_func, context);
            TryCatchBuilder::end_catch(&raw mut try_control_builder);
        }
        HoleCheckElisionMergeScope::merge(&raw mut merge_elider);
    }

    pub unsafe fn build_try_finally<TryBodyFunc: Copy, FinallyBodyFunc: Copy>(
        this: *mut Self,
        try_body_func: TryBodyFunc,
        finally_body_func: FinallyBodyFunc,
        catch_prediction: CatchPrediction,
        stmt_for_coverage: *mut TryFinallyStatement,
    ) where
        TryBodyFunc: Call_3,
        FinallyBodyFunc: Call_4,
    {
        if BytecodeArrayBuilder::remainder_of_block_is_dead(Self::builder(this)) {
            return;
        }
        // We can't know whether the finally block will override ("catch") an
        // exception thrown in the try block, so we just adopt the outer prediction.
        rt::object!(
            try_control_builder = TryFinallyBuilder::construct(
                Self::builder(this),
                if stmt_for_coverage.is_null() {
                    std::ptr::null_mut::<BlockCoverageBuilder>()
                } else {
                    (*this).block_coverage_builder
                },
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
        let token = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        let result = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        let message = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        BytecodeArrayBuilder::store_accumulator_in_register(
            BytecodeArrayBuilder::load_the_hole(Self::builder(this)),
            message,
        );
        rt::local!(commands = DeferredCommands::construct(this, token, result, message));
        // Preserve the context in a dedicated register, so that it can be restored
        // when the handler is entered by the stack-unwinding machinery.
        // TODO(ignition): Be smarter about register allocation.
        let context = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        BytecodeArrayBuilder::move_register(Self::builder(this), Register::current_context(), context);
        // Evaluate the try-block inside a control scope. This simulates a handler
        // that is intercepting all control commands.
        TryFinallyBuilder::begin_try(try_control_builder, context);
        {
            rt::object!(scope = ControlScopeForTryFinally::construct(this, try_control_builder, commands));
            // The try-block itself, even though unconditionally executed, can throw
            // basically at any point, and so must be treated as conditional from the
            // perspective of the hole check elision analysis.
            let _elider = rt::scoped(HoleCheckElisionScope::new(this));
            <TryBodyFunc as Call_3>::call(&raw const try_body_func);
        }
        TryFinallyBuilder::end_try(try_control_builder);
        // Record fall-through and exception cases.
        if !BytecodeArrayBuilder::remainder_of_block_is_dead(Self::builder(this)) {
            DeferredCommands::record_fall_through_path(commands);
        }
        TryFinallyBuilder::leave_try(try_control_builder);
        TryFinallyBuilder::begin_handler(try_control_builder);
        DeferredCommands::record_handler_re_throw_path(commands);
        TryFinallyBuilder::begin_finally(try_control_builder);
        // Evaluate the finally-block.
        <FinallyBodyFunc as Call_4>::call(&raw const finally_body_func, token, result, message);
        TryFinallyBuilder::end_finally(try_control_builder);
        // Dynamic dispatch after the finally-block.
        DeferredCommands::apply_deferred_commands(commands);
    }

    pub unsafe fn build_dispose_scope<WrappedFunc: Copy>(
        this: *mut Self,
        mut wrapped_func: WrappedFunc,
        mut has_await_using: bool,
    ) where
        WrappedFunc: Call_5,
    {
        let _allocation_scope = rt::scoped(RegisterAllocationScope::new(this));
        let _disposables_stack_scope = rt::scoped(DisposablesStackScope::new(this));
        if has_await_using {
            Self::set_catch_prediction(
                this,
                if Scope::is_repl_mode_scope(UnoptimizedCompilationInfo::scope(Self::info(this)) as *const Scope) {
                    CatchPrediction::UNCAUGHT_ASYNC_AWAIT
                } else {
                    CatchPrediction::ASYNC_AWAIT
                },
            );
        }
        // Try block
        // Finally block
        Self::build_try_finally::<
            BytecodeGeneratorBuildDisposeScopeClosure<WrappedFunc>,
            BytecodeGeneratorBuildDisposeScopeClosure_2<WrappedFunc>,
        >(
            this,
            BytecodeGeneratorBuildDisposeScopeClosure::<WrappedFunc> { wrapped_func: &raw mut wrapped_func },
            BytecodeGeneratorBuildDisposeScopeClosure_2::<WrappedFunc> {
                has_await_using: &raw mut has_await_using,
                this_: this,
                _of: std::marker::PhantomData,
            },
            Self::catch_prediction(this),
            std::ptr::null_mut::<TryFinallyStatement>(),
        );
    }

    pub unsafe fn build_optional_chain_expression_func<ExpressionFunc: Copy, ElseFunc: Copy>(
        this: *mut Self,
        expression_func: ExpressionFunc,
        else_func: ElseFunc,
    ) where
        ExpressionFunc: Call_7,
        ElseFunc: Call_6,
    {
        let mut done = BytecodeLabel::new();
        rt::object!(label_scope = OptionalChainNullLabelScope::construct(this));
        <ExpressionFunc as Call_7>::call(&raw const expression_func);
        BytecodeArrayBuilder::jump(Self::builder(this), &raw mut done);
        BytecodeLabels::bind(OptionalChainNullLabelScope::labels(label_scope), Self::builder(this));
        <ElseFunc as Call_6>::call(&raw const else_func);
        BytecodeArrayBuilder::bind(Self::builder(this), &raw mut done);
    }
}

pub trait FinalizeSourcePositionTable<IsolateT>: Sized {
    unsafe fn finalize_source_position_table(
        this: *mut BytecodeGenerator,
        isolate: *mut IsolateT,
    ) -> DirectHandle<TrustedByteArray>;
}

impl BytecodeGenerator {
    pub unsafe fn finalize_source_position_table_isolate(
        this: *mut Self,
        isolate: *mut isolate::Isolate,
    ) -> DirectHandle<TrustedByteArray> {
        let source_position_table =
            BytecodeArrayBuilder::to_source_position_table::<isolate::Isolate>(Self::builder(this), isolate);
        let logger = isolate::Isolate::v8_file_logger(isolate);
        if V8FileLogger::is_listening_to_code_events(logger) {
            V8FileLogger::code_line_pos_info_record_event(
                logger,
                BytecodeArray::get_first_bytecode_address(
                    UnoptimizedCompilationInfo::bytecode_array((*this).info).arrow().arrow(),
                ),
                source_position_table.deref(),
                JitCodeEventCodeType::BYTE_CODE,
            );
        }
        source_position_table
    }

    pub unsafe fn finalize_source_position_table_local_isolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
    ) -> DirectHandle<TrustedByteArray> {
        let source_position_table =
            BytecodeArrayBuilder::to_source_position_table::<LocalIsolate>(Self::builder(this), isolate);
        let logger = LocalIsolate::v8_file_logger(isolate);
        if (*logger).is_listening_to_code_events() {
            LocalLogger::code_line_pos_info_record_event(
                logger,
                BytecodeArray::get_first_bytecode_address(
                    UnoptimizedCompilationInfo::bytecode_array((*this).info).arrow().arrow(),
                ),
                source_position_table.deref(),
                JitCodeEventCodeType::BYTE_CODE,
            );
        }
        source_position_table
    }
}

impl FinalizeSourcePositionTable<isolate::Isolate> for BytecodeGenerator {
    #[inline(always)]
    unsafe fn finalize_source_position_table(
        this: *mut Self,
        isolate: *mut isolate::Isolate,
    ) -> DirectHandle<TrustedByteArray> {
        BytecodeGenerator::finalize_source_position_table_isolate(this, isolate)
    }
}

impl FinalizeSourcePositionTable<LocalIsolate> for BytecodeGenerator {
    #[inline(always)]
    unsafe fn finalize_source_position_table(
        this: *mut Self,
        isolate: *mut LocalIsolate,
    ) -> DirectHandle<TrustedByteArray> {
        BytecodeGenerator::finalize_source_position_table_local_isolate(this, isolate)
    }
}

pub unsafe fn needs_context_initialization(scope: *mut DeclarationScope) -> bool {
    Scope::needs_context(scope as *const Scope)
        && !Scope::is_script_scope(scope as *const Scope)
        && !Scope::is_module_scope(scope as *const Scope)
}

impl BytecodeGenerator {
    pub unsafe fn generate_bytecode(this: *mut Self, stack_limit: usize) {
        Self::initialize_ast_visitor(this, stack_limit);
        if (*V8_FLAGS.p()).stress_lazy_compilation.to_u32() != 0
            && LocalIsolate::is_main_thread((*this).local_isolate)
            && !Bootstrapper::is_active(isolate::Isolate::bootstrapper(LocalIsolate::as_isolate((*this).local_isolate)))
        {
            // Trigger stack overflow with 1/stress_lazy_compilation probability.
            // Do this only for the main thread compilations because querying random
            // numbers from background threads will make the random values dependent
            // on the thread scheduling and thus non-deterministic.
            (*this).stack_overflow =
                RandomNumberGenerator::next_double(LocalIsolate::fuzzer_rng((*this).local_isolate))
                    < 1.0 / (*V8_FLAGS.p()).stress_lazy_compilation.to_u32() as f64;
        }
        // Initialize the incoming context.
        rt::object!(
            incoming_context = BytecodeGeneratorContextScope::construct(
                this,
                Self::closure_scope(this) as *mut Scope,
                Register::new(Register::INVALID_INDEX)
            )
        );
        // Initialize control scope.
        rt::object!(control = ControlScopeForTopLevel::construct(this));
        let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
        Self::allocate_top_level_registers(this);
        BytecodeArrayBuilder::emit_function_start_source_position(
            Self::builder(this),
            FunctionLiteral::start_position(UnoptimizedCompilationInfo::literal(Self::info(this))),
        );
        if FunctionLiteral::can_suspend(UnoptimizedCompilationInfo::literal(Self::info(this))) {
            Self::build_generator_prologue(this);
        }
        if needs_context_initialization(Self::closure_scope(this)) {
            // Push a new inner context scope for the function.
            Self::build_new_local_activation_context(this);
            rt::object!(
                local_function_context = BytecodeGeneratorContextScope::construct(
                    this,
                    Self::closure_scope(this) as *mut Scope,
                    Register::new(Register::INVALID_INDEX)
                )
            );
            Self::build_local_activation_context_initialization(this);
            Self::generate_bytecode_body(this);
        } else {
            Self::generate_bytecode_body(this);
        }
        // Reset variables with hole check bitmap indices for subsequent compilations
        // in the same parsing zone.
        for var in rt::values(
            ZoneVector::<*mut Variable>::begin(&raw mut (*this).vars_in_hole_check_bitmap),
            ZoneVector::<*mut Variable>::end(&raw mut (*this).vars_in_hole_check_bitmap),
        ) {
            Variable::reset_hole_check_bitmap_index(var);
        }
        // Check that we are not falling off the end.
        if FunctionLiteral::can_suspend(UnoptimizedCompilationInfo::literal(Self::info(this))) {
            Self::build_generator_epilogue(this);
        }
    }

    pub unsafe fn generate_bytecode_body(this: *mut Self) {
        Self::generate_body_prologue(this);
        if is_base_constructor(Self::function_kind(this)) {
            Self::generate_base_constructor_body(this);
        } else if matches!(Self::function_kind(this), FunctionKind::DerivedConstructor) {
            Self::generate_derived_constructor_body(this);
        } else if is_async_function(Self::function_kind(this))
            || is_module_with_top_level_await(Self::function_kind(this))
        {
            if is_async_generator_function(Self::function_kind(this)) {
                Self::generate_async_generator_function_body(this);
            } else {
                Self::generate_async_function_body(this);
            }
        } else {
            let mut start: i32 = 0;
            if Self::build_initialization_block_for_parameters_if_exist(this) {
                start = 1;
            }
            if is_resumable_function(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(this)))) {
                Self::build_generator_object_variable_initialization(this);
            }
            Self::generate_body_statements(this, start);
        }
    }

    pub unsafe fn generate_body_prologue(this: *mut Self) {
        // Build the arguments object if it is used.
        Self::visit_arguments_object(this, DeclarationScope::arguments(Self::closure_scope(this)));
        // Build rest arguments array if it is used.
        let rest_parameter = DeclarationScope::rest_parameter(Self::closure_scope(this));
        Self::visit_rest_arguments_array(this, rest_parameter);
        // Build assignment to the function name or {.this_function}
        // variables if used.
        Self::visit_this_function_variable(this, DeclarationScope::function_var(Self::closure_scope(this)));
        Self::visit_this_function_variable(this, DeclarationScope::this_function_var(Self::closure_scope(this)));
        // Build assignment to {new.target} variable if it is used.
        Self::visit_new_target_variable(this, DeclarationScope::new_target_var(Self::closure_scope(this)));
        let literal = UnoptimizedCompilationInfo::literal(Self::info(this));
        // Emit tracing call if requested to do so.
        if (*V8_FLAGS.p()).trace.to_bool() {
            BytecodeArrayBuilder::call_runtime(Self::builder(this), FunctionId::TraceEnter);
        }
        // Increment the function-scope block coverage counter.
        Self::build_increment_block_coverage_counter_if_enabled_ast_node(
            this,
            literal as *mut AstNode,
            SourceRangeKind::Body,
        );
        // Visit declarations within the function scope.
        if Scope::is_script_scope(Self::closure_scope(this) as *const Scope) {
            Self::visit_global_declarations(this, Scope::declarations(Self::closure_scope(this) as *mut Scope));
        } else if Scope::is_module_scope(Self::closure_scope(this) as *const Scope) {
            Self::visit_module_declarations(this, Scope::declarations(Self::closure_scope(this) as *mut Scope));
        } else {
            Self::visit_declarations(this, Scope::declarations(Self::closure_scope(this) as *mut Scope));
        }
        // Emit initializing assignments for module namespace imports (if any).
        Self::visit_module_namespace_imports(this);
    }

    pub unsafe fn generate_base_constructor_body(this: *mut Self) {
        let literal = UnoptimizedCompilationInfo::literal(Self::info(this));
        // The derived constructor case is handled in visit_call_super.
        if FunctionLiteral::class_scope_has_private_brand(literal) {
            let scope = Scope::as_class_scope(Scope::outer_scope(
                UnoptimizedCompilationInfo::scope(Self::info(this)) as *const Scope
            ));
            Self::build_private_brand_initialization(
                this,
                BytecodeArrayBuilder::receiver(Self::builder(this)),
                ClassScope::brand(scope),
            );
        }
        if FunctionLiteral::requires_instance_members_initializer(literal) {
            Self::build_instance_member_initialization(
                this,
                Register::function_closure(),
                BytecodeArrayBuilder::receiver(Self::builder(this)),
            );
        }
        Self::generate_body_statements(this, 0);
    }

    pub unsafe fn generate_derived_constructor_body(this: *mut Self) {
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

        rt::object!(check_return_value = BytecodeLabels::construct(Self::zone(this)));
        let result = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        rt::object!(control = ControlScopeForDerivedConstructor::construct(this, result, check_return_value));
        {
            let _elider = rt::scoped(HoleCheckElisionScope::new(this));
            Self::generate_body_statements_without_implicit_final_return(this, 0);
        }
        if BytecodeLabels::empty(check_return_value) {
            if !BytecodeArrayBuilder::remainder_of_block_is_dead(Self::builder(this)) {
                Self::build_this_variable_load(this);
                Self::build_return(this, FunctionLiteral::return_position(literal));
            }
        } else {
            rt::object!(return_this = BytecodeLabels::construct(Self::zone(this)));
            if !BytecodeArrayBuilder::remainder_of_block_is_dead(Self::builder(this)) {
                BytecodeArrayBuilder::jump(Self::builder(this), BytecodeLabels::make(return_this));
            }
            BytecodeLabels::bind(check_return_value, Self::builder(this));
            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), result);
            BytecodeArrayBuilder::jump_if_undefined(Self::builder(this), BytecodeLabels::make(return_this));
            Self::build_return(this, FunctionLiteral::return_position(literal));
            BytecodeLabels::bind(return_this, Self::builder(this));
            Self::build_this_variable_load(this);
            Self::build_return(this, FunctionLiteral::return_position(literal));
        }
    }

    pub unsafe fn generate_async_function_body(this: *mut Self) {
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
        Self::build_generator_object_variable_initialization(this);
        let mut outer_catch_prediction = Self::catch_prediction(this);
        // When compiling a REPL script, use UNCAUGHT_ASYNC_AWAIT to preserve the
        // pending message so DevTools can inspect it.
        Self::set_catch_prediction(
            this,
            if Scope::is_repl_mode_scope(FunctionLiteral::scope(literal) as *const Scope) {
                CatchPrediction::UNCAUGHT_ASYNC_AWAIT
            } else {
                CatchPrediction::ASYNC_AWAIT
            },
        );
        Self::build_try_catch::<
            BytecodeGeneratorGenerateAsyncFunctionBodyClosure,
            BytecodeGeneratorGenerateAsyncFunctionBodyClosure_2,
        >(
            this,
            BytecodeGeneratorGenerateAsyncFunctionBodyClosure {
                this_: this,
                outer_catch_prediction: &raw mut outer_catch_prediction,
            },
            BytecodeGeneratorGenerateAsyncFunctionBodyClosure_2 { this_: this, literal: &raw mut literal },
            Self::catch_prediction(this),
            std::ptr::null_mut::<TryCatchStatement>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorGenerateAsyncFunctionBodyClosure {
    pub this_: *mut BytecodeGenerator,
    pub outer_catch_prediction: *mut CatchPrediction,
}

impl BytecodeGeneratorGenerateAsyncFunctionBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeGenerator::generate_body_statements((*this).this_, 0);
        BytecodeGenerator::set_catch_prediction((*this).this_, *(*this).outer_catch_prediction);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorGenerateAsyncFunctionBodyClosure_2 {
    pub this_: *mut BytecodeGenerator,
    pub literal: *mut *mut FunctionLiteral,
}

impl BytecodeGeneratorGenerateAsyncFunctionBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, context: Register) {
        let args =
            BytecodeRegisterAllocator::new_register_list(BytecodeGenerator::register_allocator((*this).this_), 2);
        BytecodeArrayBuilder::store_accumulator_in_register(
            BytecodeArrayBuilder::move_register(
                BytecodeGenerator::builder((*this).this_),
                BytecodeGenerator::generator_object((*this).this_),
                args.index(0),
            ),
            args.index(1),
        ); // exception
        if !Scope::is_repl_mode_scope(FunctionLiteral::scope(*(*this).literal) as *const Scope) {
            BytecodeArrayBuilder::set_pending_message(BytecodeArrayBuilder::load_the_hole(BytecodeGenerator::builder(
                (*this).this_,
            )));
        }
        BytecodeArrayBuilder::call_runtime_with_args(
            BytecodeGenerator::builder((*this).this_),
            FunctionId::InlineAsyncFunctionReject,
            args,
        );
        // TODO(358404372): Should this return have a statement position?
        // Without one it is not possible to apply a debugger breakpoint.
        BytecodeGenerator::build_return((*this).this_, NO_SOURCE_POSITION);
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self);
}

impl Call for BytecodeGeneratorGenerateAsyncFunctionBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { BytecodeGeneratorGenerateAsyncFunctionBodyClosure::call(this) }
}

pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, context: Register);
}

impl Call_2 for BytecodeGeneratorGenerateAsyncFunctionBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, context: Register) {
        BytecodeGeneratorGenerateAsyncFunctionBodyClosure_2::call(this, context)
    }
}

impl BytecodeGenerator {
    pub unsafe fn build_initialization_block_for_parameters_if_exist(this: *mut Self) -> bool {
        let body = FunctionLiteral::body(UnoptimizedCompilationInfo::literal(Self::info(this)));
        if ZoneList::<*mut Statement>::length(body) > 0 && (**ZoneList::<*mut Statement>::at(body, 0)).base.is_block() {
            let block = AstNode::as_block(*ZoneList::<*mut Statement>::at(body, 0) as *mut AstNode);
            if Block::is_initialization_block_for_parameters(block) {
                let _allocation_scope = rt::scoped(RegisterAllocationScope::new(this));
                Self::visit_block_declarations_and_statements(this, block);
                return true;
            }
        }
        false
    }

    pub unsafe fn generate_async_generator_function_body(this: *mut Self) {
        Self::set_catch_prediction(this, CatchPrediction::ASYNC_AWAIT);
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
        if Self::build_initialization_block_for_parameters_if_exist(this) {
            start = 1;
        }
        Self::build_generator_object_variable_initialization(this);
        Self::build_try_finally::<
            BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure_4,
            BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure_3,
        >(
            this,
            BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure_4 { this_: this, start: &raw mut start },
            BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure_3 { this_: this },
            Self::catch_prediction(this),
            std::ptr::null_mut::<TryFinallyStatement>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure_4 {
    pub this_: *mut BytecodeGenerator,
    pub start: *mut i32,
}

impl BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeGenerator::build_try_catch::<
            BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure,
            BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure_2,
        >(
            (*this).this_,
            BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure { this_: (*this).this_, start: (*this).start },
            BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure_2 { this_: (*this).this_ },
            BytecodeGenerator::catch_prediction((*this).this_),
            std::ptr::null_mut::<TryCatchStatement>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure {
    pub this_: *mut BytecodeGenerator,
    pub start: *mut i32,
}

impl BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeGenerator::generate_body_statements((*this).this_, *(*this).start);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure_2 {
    pub this_: *mut BytecodeGenerator,
}

impl BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, context: Register) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new((*this).this_));
        let args =
            BytecodeRegisterAllocator::new_register_list(BytecodeGenerator::register_allocator((*this).this_), 2);
        // exception
        BytecodeArrayBuilder::call_runtime_with_args(
            BytecodeArrayBuilder::set_pending_message(BytecodeArrayBuilder::load_the_hole(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::move_register(
                        BytecodeGenerator::builder((*this).this_),
                        BytecodeGenerator::generator_object((*this).this_),
                        args.index(0),
                    ),
                    args.index(1),
                ),
            )),
            FunctionId::InlineAsyncGeneratorReject,
            args,
        );
        ControlScope::return_accumulator(BytecodeGenerator::execution_control((*this).this_), NO_SOURCE_POSITION);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure_3 {
    pub this_: *mut BytecodeGenerator,
}

impl BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure_3 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        body_continuation_token: Register,
        body_continuation_result: Register,
        message: Register,
    ) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new((*this).this_));
        let arg = BytecodeRegisterAllocator::new_register(BytecodeGenerator::register_allocator((*this).this_));
        BytecodeArrayBuilder::call_runtime_with_arg(
            BytecodeArrayBuilder::move_register(
                BytecodeGenerator::builder((*this).this_),
                BytecodeGenerator::generator_object((*this).this_),
                arg,
            ),
            FunctionId::InlineGeneratorClose,
            arg,
        );
    }
}

pub trait Call_3: Sized {
    unsafe fn call(this: *const Self);
}

impl Call_3 for BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self) { BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure_4::call(this) }
}

impl Call for BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure::call(this) }
}

impl Call_2 for BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, context: Register) {
        BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure_2::call(this, context)
    }
}

pub trait Call_4: Sized {
    unsafe fn call(
        this: *const Self,
        body_continuation_token: Register,
        body_continuation_result: Register,
        message: Register,
    );
}

impl Call_4 for BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure_3 {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        body_continuation_token: Register,
        body_continuation_result: Register,
        message: Register,
    ) {
        BytecodeGeneratorGenerateAsyncGeneratorFunctionBodyClosure_3::call(
            this,
            body_continuation_token,
            body_continuation_result,
            message,
        )
    }
}

impl BytecodeGenerator {
    pub unsafe fn generate_body_statements(this: *mut Self, start: i32) {
        Self::generate_body_statements_without_implicit_final_return(this, start);
        // Emit an implicit return instruction in case control flow can fall off the
        // end of the function without an explicit return being present on all paths.
        //
        // ControlScope is used instead of building the Return bytecode directly, as
        // the entire body is wrapped in a try-finally block for async generators.
        if !BytecodeArrayBuilder::remainder_of_block_is_dead(Self::builder(this)) {
            BytecodeArrayBuilder::load_undefined(Self::builder(this));
            let pos = FunctionLiteral::return_position(UnoptimizedCompilationInfo::literal(Self::info(this)));
            if is_async_function(Self::function_kind(this)) || is_module_with_top_level_await(Self::function_kind(this))
            {
                ControlScope::async_return_accumulator(Self::execution_control(this), pos);
            } else {
                ControlScope::return_accumulator(Self::execution_control(this), pos);
            }
        }
    }

    pub unsafe fn generate_body_statements_without_implicit_final_return(this: *mut Self, mut start: i32) {
        let mut body = FunctionLiteral::body(UnoptimizedCompilationInfo::literal(Self::info(this)));
        if !Self::closure_scope(this).is_null()
            && (Scope::has_using_declaration(Self::closure_scope(this) as *const Scope)
                || Scope::has_await_using_declaration(Self::closure_scope(this) as *const Scope))
        {
            Self::build_dispose_scope::<GenerateBodyStatementsWithoutImplicitFinalReturnClosure>(
                this,
                GenerateBodyStatementsWithoutImplicitFinalReturnClosure {
                    this_: this,
                    body: &raw mut body,
                    start: &raw mut start,
                },
                Scope::has_await_using_declaration(Self::closure_scope(this) as *const Scope),
            );
        } else {
            Self::visit_statements(this, body, start);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateBodyStatementsWithoutImplicitFinalReturnClosure {
    pub this_: *mut BytecodeGenerator,
    pub body: *mut *mut ZoneList<*mut Statement>,
    pub start: *mut i32,
}

impl GenerateBodyStatementsWithoutImplicitFinalReturnClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeGenerator::visit_statements((*this).this_, *(*this).body, *(*this).start);
    }
}

pub trait Call_5: Sized {
    unsafe fn call(this: *const Self);
}

impl Call_5 for GenerateBodyStatementsWithoutImplicitFinalReturnClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { GenerateBodyStatementsWithoutImplicitFinalReturnClosure::call(this) }
}

impl BytecodeGenerator {
    pub unsafe fn allocate_top_level_registers(this: *mut Self) {
        if is_resumable_function(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(this)))) {
            // Either directly use generator_object_var or allocate a new register for
            // the incoming generator object.
            let generator_object_var = DeclarationScope::generator_object_var(Self::closure_scope(this));
            if matches!(Variable::location(generator_object_var), VariableLocation::LOCAL) {
                (*this).incoming_new_target_or_generator =
                    Self::get_register_for_local_variable(this, generator_object_var);
            } else {
                (*this).incoming_new_target_or_generator =
                    BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            }
        } else if !DeclarationScope::new_target_var(Self::closure_scope(this)).is_null() {
            // Either directly use new_target_var or allocate a new register for
            // the incoming new target object.
            let new_target_var = DeclarationScope::new_target_var(Self::closure_scope(this));
            if matches!(Variable::location(new_target_var), VariableLocation::LOCAL) {
                (*this).incoming_new_target_or_generator = Self::get_register_for_local_variable(this, new_target_var);
            } else {
                (*this).incoming_new_target_or_generator =
                    BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            }
        }
    }

    pub unsafe fn build_generator_prologue(this: *mut Self) {
        (*this).generator_jump_table = BytecodeArrayBuilder::allocate_jump_table(
            Self::builder(this),
            FunctionLiteral::suspend_count(UnoptimizedCompilationInfo::literal(Self::info(this))),
            0,
        );
        // If the generator is not undefined, this is a resume, so perform state
        // dispatch.
        BytecodeArrayBuilder::switch_on_generator_state(
            Self::builder(this),
            Self::generator_object(this),
            (*this).generator_jump_table,
        );
        // Otherwise, fall-through to the ordinary function prologue, after which we
        // will run into the generator object creation and other extra code inserted
        // by the parser.
    }

    pub unsafe fn build_generator_epilogue(this: *mut Self) {
        BytecodeArrayBuilder::trim_jump_table(Self::builder(this), (*this).generator_jump_table, (*this).suspend_count);
        check_eq!(
            (*this).suspend_count,
            BytecodeJumpTable::size((*this).generator_jump_table),
            c"suspend_count_ == generator_jump_table_->size()"
        );
    }

    pub unsafe fn visit_block(this: *mut Self, stmt: *mut Block) {
        // Visit declarations and statements.
        let _current_scope = rt::scoped(BytecodeGeneratorCurrentScope::new(this, Block::scope(stmt)));
        if !Block::scope(stmt).is_null() && Scope::needs_context(Block::scope(stmt)) {
            Self::build_new_local_block_context(this, Block::scope(stmt));
            rt::object!(
                scope = BytecodeGeneratorContextScope::construct(
                    this,
                    Block::scope(stmt),
                    Register::new(Register::INVALID_INDEX)
                )
            );
            Self::visit_block_maybe_dispose(this, stmt);
        } else {
            Self::visit_block_maybe_dispose(this, stmt);
        }
    }

    pub unsafe fn visit_block_maybe_dispose(this: *mut Self, mut stmt: *mut Block) {
        if !Block::scope(stmt).is_null()
            && (Scope::has_using_declaration(Block::scope(stmt))
                || Scope::has_await_using_declaration(Block::scope(stmt)))
        {
            Self::build_dispose_scope::<VisitBlockMaybeDisposeClosure>(
                this,
                VisitBlockMaybeDisposeClosure { this_: this, stmt: &raw mut stmt },
                Scope::has_await_using_declaration(Block::scope(stmt)),
            );
        } else {
            Self::visit_block_declarations_and_statements(this, stmt);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitBlockMaybeDisposeClosure {
    pub this_: *mut BytecodeGenerator,
    pub stmt: *mut *mut Block,
}

impl VisitBlockMaybeDisposeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeGenerator::visit_block_declarations_and_statements((*this).this_, *(*this).stmt);
    }
}

impl Call_5 for VisitBlockMaybeDisposeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { VisitBlockMaybeDisposeClosure::call(this) }
}

impl BytecodeGenerator {
    pub unsafe fn visit_block_declarations_and_statements(this: *mut Self, stmt: *mut Block) {
        rt::object!(
            block_builder = BlockBuilder::construct(
                Self::builder(this),
                (*this).block_coverage_builder,
                stmt as *mut BreakableStatement
            )
        );
        if !Block::scope(stmt).is_null() {
            Self::visit_declarations(this, Scope::declarations(Block::scope(stmt)));
        }
        if Block::is_breakable(stmt) {
            rt::object!(
                execution_control = ControlScopeForBreakable::construct(
                    this,
                    stmt as *mut BreakableStatement,
                    block_builder as *mut BreakableControlFlowBuilder
                )
            );
            {
                let _branch_elider = rt::scoped(HoleCheckElisionMergeScopeBranch::new(
                    ControlScopeForBreakable::merge_elider(execution_control),
                ));
                Self::visit_statements(this, Block::statements(stmt), 0);
            }
            HoleCheckElisionMergeScope::merge(ControlScopeForBreakable::merge_elider(execution_control));
        } else {
            Self::visit_statements(this, Block::statements(stmt), 0);
        }
    }

    pub unsafe fn visit_variable_declaration(this: *mut Self, decl: *mut VariableDeclaration) {
        let variable = Declaration::var(decl as *const Declaration);
        // Unused variables don't need to be visited.
        if !Variable::is_used(variable) {
            return;
        }
        match Variable::location(variable) {
            VariableLocation::UNALLOCATED | VariableLocation::MODULE => {
                unreachable!();
            }
            VariableLocation::LOCAL => {
                if Variable::binding_needs_init(variable) {
                    let destination = BytecodeArrayBuilder::local(Self::builder(this), Variable::index(variable));
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::load_tdz_hole(Self::builder(this)),
                        destination,
                    );
                }
            }
            VariableLocation::PARAMETER => {
                if Variable::binding_needs_init(variable) {
                    let destination = BytecodeArrayBuilder::parameter(Self::builder(this), Variable::index(variable));
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::load_tdz_hole(Self::builder(this)),
                        destination,
                    );
                }
            }
            // REPL let's are stored in script contexts. They get initialized
            // with the hole the same way as normal context allocated variables.
            VariableLocation::REPL_GLOBAL | VariableLocation::CONTEXT => {
                if Variable::binding_needs_init(variable) {
                    BytecodeArrayBuilder::store_context_slot(
                        BytecodeArrayBuilder::load_tdz_hole(Self::builder(this)),
                        BytecodeGeneratorContextScope::reg(Self::execution_context(this)),
                        variable,
                        0,
                    );
                }
            }
            VariableLocation::LOOKUP => {
                let name = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                BytecodeArrayBuilder::call_runtime_with_arg(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::load_literal_ast_raw_string(
                            Self::builder(this),
                            Variable::raw_name(variable),
                        ),
                        name,
                    ),
                    FunctionId::DeclareEvalVar,
                    name,
                );
            }
        }
    }

    pub unsafe fn visit_function_declaration(this: *mut Self, decl: *mut FunctionDeclaration) {
        let variable = Declaration::var(decl as *const Declaration);
        // Unused variables don't need to be visited.
        if !Variable::is_used(variable) {
            return;
        }
        match Variable::location(variable) {
            VariableLocation::UNALLOCATED | VariableLocation::MODULE => {
                unreachable!();
            }
            VariableLocation::PARAMETER | VariableLocation::LOCAL => {
                Self::visit_function_literal(this, FunctionDeclaration::fun(decl));
                Self::build_variable_assignment(
                    this,
                    variable,
                    TokenValue::Init,
                    HoleCheckMode::Elided,
                    LookupHoistingMode::Normal,
                );
            }
            VariableLocation::REPL_GLOBAL | VariableLocation::CONTEXT => {
                Self::visit_function_literal(this, FunctionDeclaration::fun(decl));
                BytecodeArrayBuilder::store_context_slot(
                    Self::builder(this),
                    BytecodeGeneratorContextScope::reg(Self::execution_context(this)),
                    variable,
                    0,
                );
            }
            VariableLocation::LOOKUP => {
                let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_literal_ast_raw_string(
                        Self::builder(this),
                        Variable::raw_name(variable),
                    ),
                    args.index(0),
                );
                Self::visit_function_literal(this, FunctionDeclaration::fun(decl));
                BytecodeArrayBuilder::call_runtime_with_args(
                    BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), args.index(1)),
                    FunctionId::DeclareEvalFunction,
                    args,
                );
            }
        }
    }

    pub unsafe fn visit_module_namespace_imports(this: *mut Self) {
        if !Scope::is_module_scope(Self::closure_scope(this) as *const Scope) {
            return;
        }
        let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
        let module_request = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        let descriptor = ModuleScope::module(Scope::as_module_scope(Self::closure_scope(this) as *mut Scope));
        let range = SourceTextModuleDescriptor::namespace_imports(descriptor);
        let mut begin = MapSourceTextModuleDescriptorEntryAstRawStringComparer::begin_const(
            range as *const MapSourceTextModuleDescriptorEntryAstRawStringComparer,
        );
        let end = MapSourceTextModuleDescriptorEntryAstRawStringComparer::end_const(
            range as *const MapSourceTextModuleDescriptorEntryAstRawStringComparer,
        );
        while ne_tree_const_iterator::<
            *const AstRawString,
            *const SourceTextModuleDescriptorEntry,
            TreeNodeSourceTextModuleDescriptorEntry,
        >(begin, end)
        {
            'next: {
                let entry =
                    *__map_const_iterator::<TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry>::deref(
                        &raw const begin,
                    );
                let var = DeclarationScope::lookup_in_module(Self::closure_scope(this), entry.first);
                if !Variable::is_used(var) {
                    break 'next;
                }
                BytecodeArrayBuilder::call_runtime_with_arg(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::load_literal(
                            Self::builder(this),
                            Smi::from_int((*entry.second).module_request),
                        ),
                        module_request,
                    ),
                    FunctionId::GetModuleNamespace,
                    module_request,
                );
                Self::build_variable_assignment(
                    this,
                    var,
                    TokenValue::Init,
                    HoleCheckMode::Elided,
                    LookupHoistingMode::Normal,
                );
            }
            __map_const_iterator::<TreeConstIteratorAstRawStringSourceTextModuleDescriptorEntry>::inc(&raw mut begin);
        }
    }

    pub unsafe fn build_declare_call(this: *mut Self, id: FunctionId) {
        if !TopLevelDeclarationsBuilder::has_top_level_declaration(Self::top_level_builder(this)) {
            return;
        }
        TopLevelDeclarationsBuilder::set_constant_pool_entry(
            Self::top_level_builder(this),
            BytecodeArrayBuilder::allocate_deferred_constant_pool_entry(Self::builder(this)),
        );
        // Emit code to declare globals.
        let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
        BytecodeArrayBuilder::call_runtime_with_args(
            BytecodeArrayBuilder::move_register(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_constant_pool_entry(
                        Self::builder(this),
                        TopLevelDeclarationsBuilder::constant_pool_entry(Self::top_level_builder(this)),
                    ),
                    args.index(0),
                ),
                Register::function_closure(),
                args.index(1),
            ),
            id,
            args,
        );
        TopLevelDeclarationsBuilder::mark_processed(Self::top_level_builder(this));
    }

    /// Visiting function for declarations list and statements are overridden.
    pub unsafe fn visit_module_declarations(this: *mut Self, decls: *mut ThreadedListBase<Declaration>) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
        let mut begin = <ThreadedListBase<Declaration>>::begin(decls);
        let end = <ThreadedListBase<Declaration>>::end(decls);
        while !begin.eq(end) {
            'next: {
                let decl = *<ThreadedListBaseIterator<Declaration>>::deref(&raw mut begin);
                let var = Declaration::var(decl);
                if !Variable::is_used(var) {
                    break 'next;
                }
                if matches!(Variable::location(var), VariableLocation::MODULE) {
                    if (*decl).base.is_function_declaration() {
                        let f = decl as *mut FunctionDeclaration;
                        Self::add_to_eager_literals_if_eager(this, FunctionDeclaration::fun(f));
                        TopLevelDeclarationsBuilder::record_module_function_declaration(Self::top_level_builder(this));
                    } else if Variable::is_export(var) && Variable::binding_needs_init(var) {
                        TopLevelDeclarationsBuilder::record_module_variable_declaration(Self::top_level_builder(this));
                    }
                } else {
                    let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(this));
                    Self::visit(this, decl as *mut AstNode);
                }
            }
            <ThreadedListBaseIterator<Declaration>>::inc(&raw mut begin);
        }
        Self::build_declare_call(this, FunctionId::DeclareModuleExports);
    }

    pub unsafe fn visit_global_declarations(this: *mut Self, decls: *mut ThreadedListBase<Declaration>) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
        let mut begin = <ThreadedListBase<Declaration>>::begin(decls);
        let end = <ThreadedListBase<Declaration>>::end(decls);
        while !begin.eq(end) {
            let decl = *<ThreadedListBaseIterator<Declaration>>::deref(&raw mut begin);
            let var = Declaration::var(decl);
            if matches!(Variable::location(var), VariableLocation::UNALLOCATED) {
                // var or function.
                if (*decl).base.is_function_declaration() {
                    TopLevelDeclarationsBuilder::record_global_function_declaration(Self::top_level_builder(this));
                    let f = decl as *mut FunctionDeclaration;
                    Self::add_to_eager_literals_if_eager(this, FunctionDeclaration::fun(f));
                } else {
                    TopLevelDeclarationsBuilder::record_global_variable_declaration(Self::top_level_builder(this));
                }
            } else {
                // let or const. Handled in new_script_context.
            }
            <ThreadedListBaseIterator<Declaration>>::inc(&raw mut begin);
        }
        Self::build_declare_call(this, FunctionId::DeclareGlobals);
    }

    pub unsafe fn visit_declarations(this: *mut Self, declarations: *mut ThreadedListBase<Declaration>) {
        let mut begin = <ThreadedListBase<Declaration>>::begin(declarations);
        let end = <ThreadedListBase<Declaration>>::end(declarations);
        while !begin.eq(end) {
            {
                let decl = *<ThreadedListBaseIterator<Declaration>>::deref(&raw mut begin);
                let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
                Self::visit(this, decl as *mut AstNode);
            }
            <ThreadedListBaseIterator<Declaration>>::inc(&raw mut begin);
        }
    }

    // Helper to match a sequence of statements of the form:
    //   <Var>.prototype.<key> = <literal|function literal>
    // The first one in the sequence will assign <var>.
    // The subsequent ones must be about the same <var> to return true.

    pub unsafe fn is_prototype_assignment(
        this: *mut Self,
        stmt: *mut Statement,
        assignments: *mut UniquePtrPrototypeAssignments,
    ) -> bool {
        // The expression Statement is an assignment
        // ========================================
        let expr_stmt = AstNode::as_expression_statement(stmt as *mut AstNode);
        if expr_stmt.is_null() {
            return false;
        }
        let assign = AstNode::as_assignment((*expr_stmt).expression() as *mut AstNode);
        if assign.is_null() {
            return false;
        }
        let target = Assignment::target(assign) as *mut AstNode;
        let value = Assignment::value(assign);
        if !matches!(Assignment::op(assign), TokenValue::Assign) {
            return false;
        }
        // The value (RHS) is something reasonable
        // =======================================
        if !(*value).base.is_literal() && !(*value).base.is_function_literal() {
            return false;
        }
        // The target (LHS) is a property
        // ==============================
        if !(*target).is_property() {
            return false;
        }
        let prop = AstNode::as_property(target);
        if !Expression::is_property_name(Property::key(prop)) {
            return false;
        }
        let prop_str = Literal::as_raw_string(AstNode::as_literal(Property::key(prop) as *mut AstNode));
        if prop_str == AstStringConstants::proto_string(Self::ast_string_constants(this))
            || prop_str == AstStringConstants::constructor_string(Self::ast_string_constants(this))
        {
            return false;
        }
        // The target Object is the "prototype" property
        // =============================================
        if !(*Property::obj(prop)).base.is_property() {
            return false;
        }
        let proto_prop = AstNode::as_property(Property::obj(prop) as *mut AstNode);
        if !Expression::is_string_literal(Property::key(proto_prop))
            || AstStringConstants::prototype_string(Self::ast_string_constants(this))
                != Literal::as_raw_string(AstNode::as_literal(Property::key(proto_prop) as *mut AstNode))
        {
            return false;
        }
        // Immediately on the left of "prototype" should be the leftmost object
        // ====================================================================
        if !(*Property::obj(proto_prop)).base.is_variable_proxy() {
            return false;
        }
        let tmp_var = VariableProxy::var(AstNode::as_variable_proxy(Property::obj(proto_prop) as *mut AstNode));
        let loc = Variable::location(tmp_var);
        if !matches!(loc, VariableLocation::PARAMETER | VariableLocation::LOCAL)
            && !(matches!(loc, VariableLocation::CONTEXT)
                && matches!(Variable::maybe_assigned(tmp_var), MaybeAssignedFlag::NotAssigned))
        {
            return false;
        }
        if !(*assignments).to_bool() {
            // This is the first prototype assignment in the sequence.
            UniquePtrPrototypeAssignments::assign_move_unique_ptr_move(
                assignments,
                &mut rt::scoped(make_unique_prototype_assignments(
                    tmp_var,
                    VariableProxy::hole_check_mode(AstNode::as_variable_proxy(
                        Property::obj(proto_prop) as *mut AstNode
                    )),
                    &mut ZoneVectorAstRawString::new(Self::zone(this)),
                ))
                .0,
            );
            ZoneVectorAstRawString::reserve_2(&raw mut (*(*assignments).arrow()).properties, 8);
            raw_hash_set::<FlatHashSetPolicy<*const AstRawString>>::insert_2(
                &raw mut (*(*assignments).arrow()).duplicates.base,
                prop_str,
            );
        } else {
            if !raw_hash_set::<FlatHashSetPolicy<*const AstRawString>>::insert_2(
                &raw mut (*(*assignments).arrow()).duplicates.base,
                prop_str,
            )
            .second
            {
                return false;
            }
            if (*(*assignments).arrow()).var != tmp_var {
                // This prototype assignment is about another var.
                return false;
            }
        }
        // Success!
        ZoneVectorAstRawString::push_back_move_3(
            &raw mut (*(*assignments).arrow()).properties,
            &mut make_pair::<*const AstRawString, *mut Expression>(prop_str, value),
        ); // This will be reused as part of an ObjectLiteral.
        true
    }

    #[inline(never)]
    pub unsafe fn visit_consecutive_prototype_assignments(
        this: *mut Self,
        mut assignments: UniquePtrPrototypeAssignments,
    ) {
        let _assignments = rt::guard(&raw mut assignments);
        // Create a boiler plate object in the constant pool to be merged into the
        // proto.
        let entry = BytecodeArrayBuilder::allocate_deferred_constant_pool_entry(Self::builder(this));
        ZoneVectorProtoAssignmentSeqBuilder::push_back_move_3(
            &raw mut (*this).proto_assign_seq,
            &mut make_pair::<*mut ProtoAssignmentSeqBuilder, usize>(
                Zone::make_proto_assignment_seq_builder(Self::zone(this), &raw mut (*assignments.arrow()).properties),
                entry,
            ),
        );
        let props = ProtoAssignmentSeqBuilder::properties(
            (*ZoneVectorProtoAssignmentSeqBuilder::back(&raw mut (*this).proto_assign_seq)).first,
        );
        let mut first_idx: i32 = -1;
        for p in rt::each(ZoneVectorAstRawString::begin_const(props), ZoneVectorAstRawString::end_const(props)) {
            let func = AstNode::as_function_literal((*p).second as *mut AstNode);
            if !func.is_null() {
                let idx = Self::get_new_closure_slot(this, func);
                if first_idx == -1 {
                    first_idx = idx;
                }
                Self::add_to_eager_literals_if_eager(this, func);
            }
        }
        // We need {first_idx} to be valid, even if it's unused.
        if first_idx == -1 {
            first_idx = 0;
        }
        // Load the variable whose prototype is to be set into the Accumulator.
        Self::build_variable_load(
            this,
            (*assignments.arrow()).var,
            (*assignments.arrow()).hole_check_mode,
            TypeofMode::NotInside,
        );
        // Merge in-place proto-def boilerplate object into the Accumulator.
        BytecodeArrayBuilder::set_prototype_properties(Self::builder(this), entry, first_idx as usize);
    }

    pub unsafe fn visit_statements(this: *mut Self, statements: *const ZoneList<*mut Statement>, start: i32) {
        if BytecodeArrayBuilder::remainder_of_block_is_dead(Self::builder(this)) {
            return;
        }
        let mut stmt_idx = start;
        'outer: while stmt_idx < ZoneList::<*mut Statement>::length(statements) {
            'next: {
                if (*V8_FLAGS.p()).proto_assign_seq_opt.to_bool() {
                    let mut proto_assign_idx = stmt_idx;
                    // {visit_statements} can be used for deep recursions, so this is a
                    // stack-friendly design: statically we only need one {unique_ptr}, and
                    // the actual storage is heap-allocated when it is needed.
                    rt::scoped!(UniquePtrPrototypeAssignments, assignments = UniquePtrPrototypeAssignments::new());
                    while proto_assign_idx < ZoneList::<*mut Statement>::length(statements)
                        && Self::is_prototype_assignment(
                            this,
                            *ZoneList::<*mut Statement>::at(statements, proto_assign_idx),
                            &raw mut assignments,
                        )
                    {
                        proto_assign_idx += 1;
                    }
                    let num_assignments = proto_assign_idx.wrapping_sub(stmt_idx);
                    if num_assignments >= (*V8_FLAGS.p()).proto_assign_seq_opt_count.to_u32() as i32 {
                        Self::visit_consecutive_prototype_assignments(
                            this,
                            UniquePtrPrototypeAssignments::new_move(&raw mut assignments),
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
                let _allocation_scope = rt::scoped(RegisterAllocationScope::new(this));
                Self::visit(this, stmt as *mut AstNode);
                if BytecodeArrayBuilder::remainder_of_block_is_dead(Self::builder(this)) {
                    break 'outer;
                }
            }
            stmt_idx = stmt_idx.wrapping_add(1);
        }
    }

    pub unsafe fn visit_expression_statement(this: *mut Self, stmt: *mut ExpressionStatement) {
        BytecodeArrayBuilder::set_statement_position(Self::builder(this), stmt as *mut Statement, true);
        Self::visit_for_effect(this, (*stmt).expression());
    }

    pub unsafe fn visit_empty_statement(this: *mut Self, stmt: *mut EmptyStatement) {}

    pub unsafe fn visit_if_statement(this: *mut Self, stmt: *mut IfStatement) {
        rt::object!(
            conditional_builder = ConditionalControlFlowBuilder::construct(
                Self::builder(this),
                (*this).block_coverage_builder,
                &raw mut (*stmt).base.base
            )
        );
        BytecodeArrayBuilder::set_statement_position(Self::builder(this), stmt as *mut Statement, true);
        if Expression::to_boolean_is_true(IfStatement::condition(stmt)) {
            // Generate then block unconditionally as always true.
            ConditionalControlFlowBuilder::then(conditional_builder);
            Self::visit(this, IfStatement::then_statement(stmt) as *mut AstNode);
        } else if Expression::to_boolean_is_false(IfStatement::condition(stmt)) {
            // Generate else block unconditionally if it exists.
            if IfStatement::has_else_statement(stmt) {
                ConditionalControlFlowBuilder::else_(conditional_builder);
                Self::visit(this, IfStatement::else_statement(stmt) as *mut AstNode);
            }
        } else {
            // TODO(oth): If then statement is BreakStatement or
            // ContinueStatement we can reduce number of generated
            // jump/jump_ifs here. See BasicLoops test.
            Self::visit_for_test(
                this,
                IfStatement::condition(stmt),
                ConditionalControlFlowBuilder::then_labels(conditional_builder),
                ConditionalControlFlowBuilder::else_labels(conditional_builder),
                TestFallthrough::Then,
            );
            let mut merge_elider = HoleCheckElisionMergeScope::new(this);
            {
                let _branch = rt::scoped(HoleCheckElisionMergeScopeBranch::new(&raw mut merge_elider));
                ConditionalControlFlowBuilder::then(conditional_builder);
                Self::visit(this, IfStatement::then_statement(stmt) as *mut AstNode);
            }
            {
                let _branch = rt::scoped(HoleCheckElisionMergeScopeBranch::new(&raw mut merge_elider));
                if IfStatement::has_else_statement(stmt) {
                    ConditionalControlFlowBuilder::jump_to_end(conditional_builder);
                    ConditionalControlFlowBuilder::else_(conditional_builder);
                    Self::visit(this, IfStatement::else_statement(stmt) as *mut AstNode);
                }
            }
            HoleCheckElisionMergeScope::merge(&raw mut merge_elider);
        }
    }

    pub unsafe fn visit_sloppy_block_function_statement(this: *mut Self, stmt: *mut SloppyBlockFunctionStatement) {
        Self::visit(this, SloppyBlockFunctionStatement::statement(stmt) as *mut AstNode);
    }

    pub unsafe fn visit_continue_statement(this: *mut Self, stmt: *mut ContinueStatement) {
        Self::allocate_block_coverage_slot_if_enabled(
            this,
            &raw mut (*stmt).base.base.base,
            SourceRangeKind::Continuation,
        );
        BytecodeArrayBuilder::set_statement_position(Self::builder(this), &raw mut (*stmt).base.base, true);
        ControlScope::continue_(Self::execution_control(this), &raw mut (*(*stmt).target()).base.base);
    }

    pub unsafe fn visit_break_statement(this: *mut Self, stmt: *mut BreakStatement) {
        Self::allocate_block_coverage_slot_if_enabled(
            this,
            &raw mut (*stmt).base.base.base,
            SourceRangeKind::Continuation,
        );
        BytecodeArrayBuilder::set_statement_position(Self::builder(this), &raw mut (*stmt).base.base, true);
        ControlScope::break_(Self::execution_control(this), (*stmt).target() as *mut Statement);
    }

    pub unsafe fn visit_return_statement(this: *mut Self, stmt: *mut ReturnStatement) {
        Self::allocate_block_coverage_slot_if_enabled(
            this,
            &raw mut (*stmt).base.base.base,
            SourceRangeKind::Continuation,
        );
        BytecodeArrayBuilder::set_statement_position(Self::builder(this), &raw mut (*stmt).base.base, true);
        Self::visit_for_accumulator_value(this, ReturnStatement::expression(stmt));
        let mut return_position = ReturnStatement::end_position(stmt);
        if return_position == ReturnStatement::FUNCTION_LITERAL_RETURN_POSITION {
            return_position = FunctionLiteral::return_position(UnoptimizedCompilationInfo::literal(Self::info(this)));
        }
        if ReturnStatement::is_async_return(stmt) {
            ControlScope::async_return_accumulator(Self::execution_control(this), return_position);
        } else {
            ControlScope::return_accumulator(Self::execution_control(this), return_position);
        }
    }

    pub unsafe fn visit_with_statement(this: *mut Self, stmt: *mut WithStatement) {
        BytecodeArrayBuilder::set_statement_position(Self::builder(this), stmt as *mut Statement, true);
        Self::visit_for_accumulator_value(this, WithStatement::expression(stmt));
        Self::build_new_local_with_context(this, WithStatement::scope(stmt));
        Self::visit_in_scope(this, WithStatement::statement(stmt), WithStatement::scope(stmt));
    }
}

#[inline]
pub unsafe fn try_reduce_to_smi_switch_case_value(expr: *mut Expression) -> optional<i32> {
    if Expression::is_smi_literal(expr) {
        return optional::from_v((*AstNode::as_literal(expr as *mut AstNode)).as_smi_literal().value());
    }
    if (*expr).base.is_literal()
        && (*AstNode::as_literal(expr as *mut AstNode)).is_number()
        && (*AstNode::as_literal(expr as *mut AstNode)).as_number() == 0.0
    {
        return optional::from_v(0);
    }
    optional::<i32>::new_2()
}

/// Is the range of Smi's small enough relative to number of cases?
#[inline]
pub unsafe fn is_spread_acceptable(spread: i32, ncases: i32) -> bool {
    spread < (*V8_FLAGS.p()).switch_table_spread_threshold.to_i32().wrapping_mul(ncases)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchInfo {
    pub covered_cases: MapCaseClause,
    pub default_case: i32,
}

impl SwitchInfo {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapCaseClause::destroy_4::<allocator<TreeNodeCaseClause>>(&raw mut (*this).covered_cases);
    }

    pub const DEFAULT_NOT_FOUND: i32 = -1;

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MapCaseClause::construct(&raw mut (*this).covered_cases);
        (*this).default_case = Self::DEFAULT_NOT_FOUND;
    }

    #[inline]
    pub unsafe fn default_exists(this: *mut Self) -> bool { (*this).default_case != Self::DEFAULT_NOT_FOUND }

    #[inline]
    pub unsafe fn case_exists(this: *const Self, j: i32) -> bool {
        ne_tree_const_iterator::<i32, *mut CaseClause, TreeNodeCaseClause>(
            MapCaseClause::find_const(&raw const (*this).covered_cases, &raw const j),
            MapCaseClause::end_const(&raw const (*this).covered_cases),
        )
    }

    #[inline]
    pub unsafe fn case_exists_expression(this: *const Self, expr: *mut Expression) -> bool {
        let mut j = try_reduce_to_smi_switch_case_value(expr);
        if !j.to_bool() {
            return false;
        }
        Self::case_exists(this, *optional::<i32>::deref_mut(&raw mut j))
    }

    /// Returns true if this clause represents a case value, but there already
    /// exists another clause with the same case value.
    #[inline]
    pub unsafe fn is_duplicate(this: *const Self, clause: *mut CaseClause) -> bool {
        let mut j = try_reduce_to_smi_switch_case_value(CaseClause::label(clause));
        if !j.to_bool() {
            return false;
        }
        let it = MapCaseClause::find_const(&raw const (*this).covered_cases, optional::<i32>::deref_mut(&raw mut j));
        if eq_tree_const_iterator::<i32, *mut CaseClause, TreeNodeCaseClause>(
            it,
            MapCaseClause::end_const(&raw const (*this).covered_cases),
        ) {
            return false;
        }
        (*__map_const_iterator::<TreeConstIteratorI32ValueTypeCaseClause>::arrow(&raw const it)).second != clause
    }

    #[inline]
    pub unsafe fn min_case(this: *const Self) -> i32 {
        (*__map_const_iterator::<TreeConstIteratorI32ValueTypeCaseClause>::arrow(&MapCaseClause::begin_const(
            &raw const (*this).covered_cases,
        )))
        .first
    }

    #[inline]
    pub unsafe fn max_case(this: *const Self) -> i32 {
        (*MapCaseClause::rbegin_const(&raw const (*this).covered_cases).arrow_2::<*const pair<i32, *mut CaseClause>>())
            .first
    }
}

impl rt::Destroy for SwitchInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut SwitchInfo) { SwitchInfo::destroy(this) }
}

/// Checks whether we should use a jump table to implement a switch operation.
pub unsafe fn is_switch_optimizable(stmt: *mut SwitchStatement, info: *mut SwitchInfo) -> bool {
    let cases = SwitchStatement::cases(stmt);
    let mut i: i32 = 0;
    while i < ZoneList::<*mut CaseClause>::length(cases) {
        let clause = *ZoneList::<*mut CaseClause>::at(cases, i);
        if !CaseClause::is_default(clause) {
            if !(*CaseClause::label(clause)).base.is_literal() {
                // Don't consider Smi cases after a non-literal, because we
                // need to evaluate the non-literal.
                break;
            } else {
                let mut maybe_value = try_reduce_to_smi_switch_case_value(CaseClause::label(clause));
                if maybe_value.to_bool() {
                    MapCaseClause::insert_pair_move::<TreeNodeCaseClause>(
                        &raw mut (*info).covered_cases,
                        &mut pair::<i32, *mut CaseClause>::with_u1(
                            *optional::<i32>::deref_mut(&raw mut maybe_value),
                            clause,
                        ),
                    );
                }
            }
        }
        i += 1;
    }
    // This flag is not allowed to be <= 0.
    // GCC also jump-table optimizes switch statements with 6 cases or more.
    if MapCaseClause::size(&raw const (*info).covered_cases) >= (*V8_FLAGS.p()).switch_table_min_cases.to_u32() as usize
    {
        // Due to case spread will be used as the size of jump-table,
        // we need to check if it doesn't overflow by casting its
        // min and max bounds to int64_t, and calculate if the difference is less
        // than or equal to INT_MAX.
        let min = SwitchInfo::min_case(info) as isize;
        let max = SwitchInfo::max_case(info) as isize;
        let spread = max - min + 1;
        // Check if casted spread is acceptable and doesn't overflow.
        if spread <= 2147483647 && is_spread_acceptable(spread as i32, ZoneList::<*mut CaseClause>::length(cases)) {
            return true;
        }
    }
    // Invariant- covered_cases has all cases and only cases that will go in the
    // jump table.
    MapCaseClause::clear_2(&raw mut (*info).covered_cases);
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

    pub unsafe fn visit_switch_statement(this: *mut Self, stmt: *mut SwitchStatement) {
        if BytecodeArrayBuilder::remainder_of_block_is_dead(Self::builder(this)) {
            return;
        }
        // We need this scope because we visit for register values. We have to
        // maintain an execution result scope where registers can be allocated.
        let clauses = SwitchStatement::cases(stmt);
        BytecodeArrayBuilder::set_statement_position(Self::builder(this), &raw mut (*stmt).base.base, true);
        Self::visit_for_accumulator_value(this, SwitchStatement::tag(stmt));
        if BytecodeArrayBuilder::remainder_of_block_is_dead(Self::builder(this)) {
            return;
        }
        rt::object!(info = SwitchInfo::construct());
        let mut jump_table: *mut BytecodeJumpTable = std::ptr::null_mut::<BytecodeJumpTable>();
        let use_jump_table = is_switch_optimizable(stmt, info);
        // N_comp_cases is number of cases we will generate comparison jumps for.
        // Note we ignore duplicate cases, since they are very unlikely.

        let mut n_comp_cases = ZoneList::<*mut CaseClause>::length(clauses);
        if use_jump_table {
            n_comp_cases = n_comp_cases.wrapping_sub(MapCaseClause::size(&raw const (*info).covered_cases) as i32);
            jump_table = BytecodeArrayBuilder::allocate_jump_table(
                Self::builder(this),
                SwitchInfo::max_case(info).wrapping_sub(SwitchInfo::min_case(info)).wrapping_add(1),
                SwitchInfo::min_case(info),
            );
        }
        // Are we still using any if-else bytecodes to evaluate the switch?
        let use_jumps = n_comp_cases != 0;
        // Does the comparison for non-jump table jumps need an elision scope?
        let mut jump_comparison_needs_hole_check_elision_scope = false;
        rt::object!(
            switch_builder = SwitchBuilder::construct(
                Self::builder(this),
                (*this).block_coverage_builder,
                stmt,
                n_comp_cases,
                jump_table
            )
        );
        rt::object!(
            scope = ControlScopeForBreakable::construct(
                this,
                stmt as *mut BreakableStatement,
                switch_builder as *mut BreakableControlFlowBuilder
            )
        );
        if use_jump_table {
            // Release temps so that they can be reused in clauses.
            let _allocation_scope = rt::scoped(RegisterAllocationScope::new(this));
            // This also fills empty slots in jump table.
            let r2 = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            let r1 = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), r1);
            BytecodeArrayBuilder::compare_type_of(Self::builder(this), LiteralFlag::Number);
            SwitchBuilder::jump_to_fall_through_if_false(switch_builder);
            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), r1);
            // TODO(leszeks): Note these are duplicated range checks with the
            // SwitchOnSmi handler for the most part.

            BytecodeArrayBuilder::load_literal_f64(Self::builder(this), Smi::MIN_VALUE as f64);
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), r2);
            BytecodeArrayBuilder::compare_operation(
                Self::builder(this),
                TokenValue::GreaterThanEq,
                r1,
                FEEDBACK_IS_EMBEDDED,
            );
            SwitchBuilder::jump_to_fall_through_if_false(switch_builder);
            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), r1);
            BytecodeArrayBuilder::load_literal_f64(Self::builder(this), Smi::MAX_VALUE as f64);
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), r2);
            BytecodeArrayBuilder::compare_operation(
                Self::builder(this),
                TokenValue::LessThanEq,
                r1,
                FEEDBACK_IS_EMBEDDED,
            );
            SwitchBuilder::jump_to_fall_through_if_false(switch_builder);
            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), r1);
            BytecodeArrayBuilder::binary_operation_smi_literal(
                Self::builder(this),
                TokenValue::BitOr,
                Smi::from_int(0),
                FEEDBACK_IS_EMBEDDED,
            );
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), r2);
            BytecodeArrayBuilder::compare_operation(
                Self::builder(this),
                TokenValue::EqStrict,
                r1,
                FEEDBACK_IS_EMBEDDED,
            );
            SwitchBuilder::jump_to_fall_through_if_false(switch_builder);
            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), r2);
            SwitchBuilder::emit_jump_table_if_exists(
                switch_builder,
                SwitchInfo::min_case(info),
                SwitchInfo::max_case(info),
                &raw mut (*info).covered_cases,
            );
            if use_jumps {
                // When using a jump table, the first jump comparison is conditionally
                // executed if the discriminant wasn't matched by anything in the jump
                // table, and so needs its own elision scope.
                jump_comparison_needs_hole_check_elision_scope = true;
                BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), r1);
            }
        }
        let mut case_compare_ctr: i32 = 0;
        if use_jumps {
            let tag_holder = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), tag_holder);
            {
                // The comparisons linearly dominate, so no need to open a new elision
                // scope for each one.
                rt::scoped!(optional_2<HoleCheckElisionScope, OptionalMoveBaseHoleCheckElisionScope>, elider = optional_2::<HoleCheckElisionScope, OptionalMoveBaseHoleCheckElisionScope>::new());
                let mut i: i32 = 0;
                while i < ZoneList::<*mut CaseClause>::length(clauses) {
                    let clause = *ZoneList::<*mut CaseClause>::at(clauses, i);
                    if CaseClause::is_default(clause) {
                        (*info).default_case = i;
                    } else if !SwitchInfo::case_exists_expression(info, CaseClause::label(clause)) {
                        if jump_comparison_needs_hole_check_elision_scope
                            && !optional_2::<HoleCheckElisionScope, OptionalMoveBaseHoleCheckElisionScope>::to_bool(
                                &raw const elider,
                            )
                        {
                            optional_2::<HoleCheckElisionScope, OptionalMoveBaseHoleCheckElisionScope>::emplace::<Self>(
                                &raw mut elider,
                                &mut { this },
                            );
                        }
                        // Perform label comparison as if via '===' with tag.
                        Self::visit_for_accumulator_value(this, CaseClause::label(clause));
                        BytecodeArrayBuilder::compare_operation(
                            Self::builder(this),
                            TokenValue::EqStrict,
                            tag_holder,
                            FEEDBACK_IS_EMBEDDED,
                        );
                        SwitchBuilder::jump_to_case_if_true(
                            switch_builder,
                            ToBooleanMode::AlreadyBoolean,
                            case_compare_ctr,
                        );
                        case_compare_ctr = case_compare_ctr.wrapping_add(1);
                        // The second and subsequent non-default comparisons are always
                        // conditionally executed, and need an elision scope.
                        jump_comparison_needs_hole_check_elision_scope = true;
                    }
                    i += 1;
                }
            }
            BytecodeRegisterAllocator::release_register(Self::register_allocator(this), tag_holder);
        }
        // For fall-throughs after comparisons (or out-of-range/non-Smi's for jump
        // tables).
        if SwitchInfo::default_exists(info) {
            SwitchBuilder::jump_to_default(switch_builder);
        } else {
            BreakableControlFlowBuilder::break_(switch_builder as *mut BreakableControlFlowBuilder);
        }
        case_compare_ctr = 0;
        let mut i: i32 = 0;
        while i < ZoneList::<*mut CaseClause>::length(clauses) {
            {
                let clause = *ZoneList::<*mut CaseClause>::at(clauses, i);
                if i != (*info).default_case {
                    if !SwitchInfo::is_duplicate(info, clause) {
                        let use_table =
                            use_jump_table && SwitchInfo::case_exists_expression(info, CaseClause::label(clause));
                        if !use_table {
                            SwitchBuilder::bind_case_target_for_compare_jump(switch_builder, case_compare_ctr, clause);
                            case_compare_ctr = case_compare_ctr.wrapping_add(1);
                        } else {
                            // Use jump table if this is not a duplicate label.
                            SwitchBuilder::bind_case_target_for_jump_table(
                                switch_builder,
                                *optional::<i32>::deref_mut_3(&mut try_reduce_to_smi_switch_case_value(
                                    CaseClause::label(clause),
                                )),
                                clause,
                            );
                        }
                    }
                } else {
                    SwitchBuilder::bind_default(switch_builder, clause);
                }
                // Regardless, generate code (in case of fall throughs).
                let _branch_elider =
                    rt::scoped(HoleCheckElisionMergeScopeBranch::new(ControlScopeForBreakable::merge_elider(scope)));
                Self::visit_statements(this, CaseClause::statements(clause), 0);
            }
            i += 1;
        }
        HoleCheckElisionMergeScope::merge_if(
            ControlScopeForBreakable::merge_elider(scope),
            SwitchInfo::default_exists(info),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorBuildDisposeScopeClosure<WrappedFunc> {
    pub wrapped_func: *mut WrappedFunc,
}

impl<WrappedFunc: Copy> BytecodeGeneratorBuildDisposeScopeClosure<WrappedFunc> {
    #[inline]
    pub unsafe fn call(this: *const Self)
    where
        WrappedFunc: Call_5,
    {
        <WrappedFunc as Call_5>::call((*this).wrapped_func);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorBuildDisposeScopeClosure_2<WrappedFunc> {
    pub has_await_using: *mut bool,
    pub this_: *mut BytecodeGenerator,
    pub _of: std::marker::PhantomData<WrappedFunc>,
}

impl<WrappedFunc: Copy> BytecodeGeneratorBuildDisposeScopeClosure_2<WrappedFunc> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        body_continuation_token: Register,
        body_continuation_result: Register,
        message: Register,
    ) {
        if *(*this).has_await_using {
            let result_register =
                BytecodeRegisterAllocator::new_register(BytecodeGenerator::register_allocator((*this).this_));
            let mut disposable_stack_register =
                BytecodeRegisterAllocator::new_register(BytecodeGenerator::register_allocator((*this).this_));
            BytecodeArrayBuilder::move_register(
                BytecodeGenerator::builder((*this).this_),
                BytecodeGenerator::current_disposables_stack((*this).this_),
                disposable_stack_register,
            );
            rt::object!(
                loop_builder = LoopBuilder::construct(
                    BytecodeGenerator::builder((*this).this_),
                    std::ptr::null_mut::<BlockCoverageBuilder>(),
                    std::ptr::null_mut::<AstNode>(),
                    BytecodeGenerator::feedback_spec((*this).this_)
                )
            );
            rt::object!(loop_scope = BytecodeGeneratorLoopScope::construct((*this).this_, loop_builder));
            {
                let _allocation_scope = rt::scoped(RegisterAllocationScope::new((*this).this_));
                let args = BytecodeRegisterAllocator::new_register_list(
                    BytecodeGenerator::register_allocator((*this).this_),
                    5,
                );
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_literal(
                        BytecodeArrayBuilder::move_register(
                            BytecodeArrayBuilder::move_register(
                                BytecodeArrayBuilder::move_register(
                                    BytecodeArrayBuilder::move_register(
                                        BytecodeGenerator::builder((*this).this_),
                                        disposable_stack_register,
                                        args.index(0),
                                    ),
                                    body_continuation_token,
                                    args.index(1),
                                ),
                                body_continuation_result,
                                args.index(2),
                            ),
                            message,
                            args.index(3),
                        ),
                        Smi::from_enum_disposable_stack_resources_type(DisposableStackResourcesType::AtLeastOneAsync),
                    ),
                    args.index(4),
                );
                BytecodeArrayBuilder::call_runtime_with_args(
                    BytecodeGenerator::builder((*this).this_),
                    FunctionId::DisposeDisposableStack,
                    args,
                );
            }
            BytecodeArrayBuilder::compare_reference(
                BytecodeArrayBuilder::load_true(BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeGenerator::builder((*this).this_),
                    result_register,
                )),
                result_register,
            );
            BreakableControlFlowBuilder::break_if_true(
                loop_builder as *mut BreakableControlFlowBuilder,
                ToBooleanMode::ConvertToBoolean,
            );
            BytecodeArrayBuilder::load_accumulator_with_register(
                BytecodeGenerator::builder((*this).this_),
                result_register,
            );
            BytecodeGenerator::build_try_catch::<
                BytecodeGeneratorBuildDisposeScopeClosure_3<WrappedFunc>,
                BytecodeGeneratorBuildDisposeScopeClosure_4<WrappedFunc>,
            >(
                (*this).this_,
                BytecodeGeneratorBuildDisposeScopeClosure_3::<WrappedFunc> {
                    this_: (*this).this_,
                    _of: std::marker::PhantomData,
                },
                BytecodeGeneratorBuildDisposeScopeClosure_4::<WrappedFunc> {
                    this_: (*this).this_,
                    disposable_stack_register: &raw mut disposable_stack_register,
                    _of: std::marker::PhantomData,
                },
                BytecodeGenerator::catch_prediction((*this).this_),
                std::ptr::null_mut::<TryCatchStatement>(),
            );
            LoopBuilder::bind_continue_target(loop_builder);
        } else {
            let args =
                BytecodeRegisterAllocator::new_register_list(BytecodeGenerator::register_allocator((*this).this_), 5);
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_literal(
                    BytecodeArrayBuilder::move_register(
                        BytecodeArrayBuilder::move_register(
                            BytecodeArrayBuilder::move_register(
                                BytecodeArrayBuilder::move_register(
                                    BytecodeGenerator::builder((*this).this_),
                                    BytecodeGenerator::current_disposables_stack((*this).this_),
                                    args.index(0),
                                ),
                                body_continuation_token,
                                args.index(1),
                            ),
                            body_continuation_result,
                            args.index(2),
                        ),
                        message,
                        args.index(3),
                    ),
                    Smi::from_enum_disposable_stack_resources_type(DisposableStackResourcesType::AllSync),
                ),
                args.index(4),
            );
            BytecodeArrayBuilder::call_runtime_with_args(
                BytecodeGenerator::builder((*this).this_),
                FunctionId::DisposeDisposableStack,
                args,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorBuildDisposeScopeClosure_3<WrappedFunc> {
    pub this_: *mut BytecodeGenerator,
    pub _of: std::marker::PhantomData<WrappedFunc>,
}

impl<WrappedFunc: Copy> BytecodeGeneratorBuildDisposeScopeClosure_3<WrappedFunc> {
    #[inline]
    pub unsafe fn call(this: *const Self) { BytecodeGenerator::build_await((*this).this_, NO_SOURCE_POSITION); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorBuildDisposeScopeClosure_4<WrappedFunc> {
    pub this_: *mut BytecodeGenerator,
    pub disposable_stack_register: *mut Register,
    pub _of: std::marker::PhantomData<WrappedFunc>,
}

impl<WrappedFunc: Copy> BytecodeGeneratorBuildDisposeScopeClosure_4<WrappedFunc> {
    #[inline]
    pub unsafe fn call(this: *const Self, context: Register) {
        let args =
            BytecodeRegisterAllocator::new_register_list(BytecodeGenerator::register_allocator((*this).this_), 3);
        // exception
        BytecodeArrayBuilder::call_runtime_with_args(
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::set_pending_message(BytecodeArrayBuilder::load_the_hole(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::move_register(
                            BytecodeGenerator::builder((*this).this_),
                            BytecodeGenerator::current_disposables_stack((*this).this_),
                            args.index(0),
                        ),
                        args.index(1),
                    ),
                )),
                args.index(2),
            ),
            FunctionId::HandleExceptionsInDisposeDisposableStack,
            args,
        );
        BytecodeArrayBuilder::store_accumulator_in_register(
            BytecodeGenerator::builder((*this).this_),
            *(*this).disposable_stack_register,
        );
    }
}

impl<WrappedFunc: Copy> Call_3 for BytecodeGeneratorBuildDisposeScopeClosure<WrappedFunc>
where
    WrappedFunc: Call_5,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) { BytecodeGeneratorBuildDisposeScopeClosure::<WrappedFunc>::call(this) }
}

impl<WrappedFunc: Copy> Call_4 for BytecodeGeneratorBuildDisposeScopeClosure_2<WrappedFunc> {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        body_continuation_token: Register,
        body_continuation_result: Register,
        message: Register,
    ) {
        BytecodeGeneratorBuildDisposeScopeClosure_2::<WrappedFunc>::call(
            this,
            body_continuation_token,
            body_continuation_result,
            message,
        )
    }
}

impl<WrappedFunc: Copy> Call for BytecodeGeneratorBuildDisposeScopeClosure_3<WrappedFunc> {
    #[inline(always)]
    unsafe fn call(this: *const Self) { BytecodeGeneratorBuildDisposeScopeClosure_3::<WrappedFunc>::call(this) }
}

impl<WrappedFunc: Copy> Call_2 for BytecodeGeneratorBuildDisposeScopeClosure_4<WrappedFunc> {
    #[inline(always)]
    unsafe fn call(this: *const Self, context: Register) {
        BytecodeGeneratorBuildDisposeScopeClosure_4::<WrappedFunc>::call(this, context)
    }
}

impl BytecodeGenerator {
    /// Visit the body of a loop iteration.
    pub unsafe fn visit_iteration_body(this: *mut Self, stmt: *mut IterationStatement, loop_builder: *mut LoopBuilder) {
        LoopBuilder::loop_body(loop_builder);
        rt::object!(execution_control = ControlScopeForIteration::construct(this, stmt, loop_builder));
        {
            let _branch_elider = rt::scoped(HoleCheckElisionMergeScopeBranch::new(
                ControlScopeForIteration::merge_elider(execution_control),
            ));
            Self::visit(this, (*stmt).body() as *mut AstNode);
        }
        HoleCheckElisionMergeScope::merge(ControlScopeForIteration::merge_elider(execution_control));
        LoopBuilder::bind_continue_target(loop_builder);
    }

    pub unsafe fn visit_iteration_body_in_hole_check_elision_scope(
        this: *mut Self,
        stmt: *mut IterationStatement,
        loop_builder: *mut LoopBuilder,
    ) {
        let _elider = rt::scoped(HoleCheckElisionScope::new(this));
        Self::visit_iteration_body(this, stmt, loop_builder);
    }

    pub unsafe fn visit_do_while_statement(this: *mut Self, stmt: *mut DoWhileStatement) {
        rt::object!(
            loop_builder = LoopBuilder::construct(
                Self::builder(this),
                (*this).block_coverage_builder,
                &raw mut (*stmt).base.base.base.base,
                Self::feedback_spec(this)
            )
        );
        if Expression::to_boolean_is_false(DoWhileStatement::cond(stmt)) {
            // Since we know that the condition is false, we don't create a loop.
            // Therefore, we don't create a LoopScope (and thus we don't create a header
            // and a jump_to_header). However, we still need to iterate once through the
            // body.
            Self::visit_iteration_body_in_hole_check_elision_scope(this, stmt as *mut IterationStatement, loop_builder);
        } else if Expression::to_boolean_is_true(DoWhileStatement::cond(stmt)) {
            rt::object!(loop_scope = BytecodeGeneratorLoopScope::construct(this, loop_builder));
            Self::visit_iteration_body_in_hole_check_elision_scope(this, stmt as *mut IterationStatement, loop_builder);
        } else {
            rt::object!(loop_scope = BytecodeGeneratorLoopScope::construct(this, loop_builder));
            Self::visit_iteration_body_in_hole_check_elision_scope(this, stmt as *mut IterationStatement, loop_builder);
            BytecodeArrayBuilder::set_expression_as_statement_position(
                Self::builder(this),
                DoWhileStatement::cond(stmt),
                true,
            );
            rt::object!(loop_backbranch = BytecodeLabels::construct(Self::zone(this)));
            if !BytecodeLabels::empty(BreakableControlFlowBuilder::break_labels(
                loop_builder as *mut BreakableControlFlowBuilder,
            )) {
                // The test may be conditionally executed if there was a break statement
                // inside the loop body, and therefore requires its own elision scope.
                let _elider = rt::scoped(HoleCheckElisionScope::new(this));
                Self::visit_for_test(
                    this,
                    DoWhileStatement::cond(stmt),
                    loop_backbranch,
                    BreakableControlFlowBuilder::break_labels(loop_builder as *mut BreakableControlFlowBuilder),
                    TestFallthrough::Then,
                );
            } else {
                Self::visit_for_test(
                    this,
                    DoWhileStatement::cond(stmt),
                    loop_backbranch,
                    BreakableControlFlowBuilder::break_labels(loop_builder as *mut BreakableControlFlowBuilder),
                    TestFallthrough::Then,
                );
            }
            BytecodeLabels::bind(loop_backbranch, Self::builder(this));
        }
    }

    pub unsafe fn visit_while_statement(this: *mut Self, stmt: *mut WhileStatement) {
        rt::object!(
            loop_builder = LoopBuilder::construct(
                Self::builder(this),
                (*this).block_coverage_builder,
                &raw mut (*stmt).base.base.base.base,
                Self::feedback_spec(this)
            )
        );
        if Expression::to_boolean_is_false(WhileStatement::cond(stmt)) {
            // If the condition is false there is no need to generate the loop.
            return;
        }
        rt::object!(loop_scope = BytecodeGeneratorLoopScope::construct(this, loop_builder));
        if !Expression::to_boolean_is_true(WhileStatement::cond(stmt)) {
            BytecodeArrayBuilder::set_expression_as_statement_position(
                Self::builder(this),
                WhileStatement::cond(stmt),
                true,
            );
            rt::object!(loop_body = BytecodeLabels::construct(Self::zone(this)));
            Self::visit_for_test(
                this,
                WhileStatement::cond(stmt),
                loop_body,
                BreakableControlFlowBuilder::break_labels(loop_builder as *mut BreakableControlFlowBuilder),
                TestFallthrough::Then,
            );
            BytecodeLabels::bind(loop_body, Self::builder(this));
        }
        Self::visit_iteration_body_in_hole_check_elision_scope(this, stmt as *mut IterationStatement, loop_builder);
    }

    pub unsafe fn visit_for_statement(this: *mut Self, stmt: *mut ForStatement) {
        if !ForStatement::init(stmt).is_null() {
            Self::visit(this, ForStatement::init(stmt) as *mut AstNode);
        }
        rt::object!(
            loop_builder = LoopBuilder::construct(
                Self::builder(this),
                (*this).block_coverage_builder,
                &raw mut (*stmt).base.base.base.base,
                Self::feedback_spec(this)
            )
        );
        if !ForStatement::cond(stmt).is_null() && Expression::to_boolean_is_false(ForStatement::cond(stmt)) {
            // If the condition is known to be false there is no need to generate
            // body, next or condition blocks. Init block should be generated.
            return;
        }
        rt::object!(loop_scope = BytecodeGeneratorLoopScope::construct(this, loop_builder));
        if !ForStatement::cond(stmt).is_null() && !Expression::to_boolean_is_true(ForStatement::cond(stmt)) {
            BytecodeArrayBuilder::set_expression_as_statement_position(
                Self::builder(this),
                ForStatement::cond(stmt),
                true,
            );
            rt::object!(loop_body = BytecodeLabels::construct(Self::zone(this)));
            Self::visit_for_test(
                this,
                ForStatement::cond(stmt),
                loop_body,
                BreakableControlFlowBuilder::break_labels(loop_builder as *mut BreakableControlFlowBuilder),
                TestFallthrough::Then,
            );
            BytecodeLabels::bind(loop_body, Self::builder(this));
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
        let _elider = rt::scoped(HoleCheckElisionScope::new(this));
        Self::visit_iteration_body(this, stmt as *mut IterationStatement, loop_builder);
        if !ForStatement::next(stmt).is_null() {
            BytecodeArrayBuilder::set_statement_position(Self::builder(this), ForStatement::next(stmt), true);
            Self::visit(this, ForStatement::next(stmt) as *mut AstNode);
        }
    }

    pub unsafe fn visit_for_in_statement(this: *mut Self, stmt: *mut ForInStatement) {
        if Expression::is_null_literal(ForEachStatement::subject(stmt as *const ForEachStatement))
            || Expression::is_undefined_literal(ForEachStatement::subject(stmt as *const ForEachStatement))
        {
            // for_in generates lots of code, skip if it wouldn't produce any effects.
            return;
        }
        let mut subject_undefined_label = BytecodeLabel::new();
        let slot = FeedbackVectorSpec::add_for_in_slot(Self::feedback_spec(this));
        // Prepare the state for executing for_in.
        BytecodeArrayBuilder::set_expression_as_statement_position(
            Self::builder(this),
            ForEachStatement::subject(stmt as *const ForEachStatement),
            true,
        );
        {
            let _current_scope = rt::scoped(BytecodeGeneratorCurrentScope::new(
                this,
                ForEachStatement::subject_scope(stmt as *const ForEachStatement),
            ));
            Self::visit_for_accumulator_value(this, ForEachStatement::subject(stmt as *const ForEachStatement));
        }
        BytecodeArrayBuilder::jump_if_undefined_or_null(Self::builder(this), &raw mut subject_undefined_label);
        let receiver = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        BytecodeArrayBuilder::to_object(Self::builder(this), receiver);
        // Used as kRegTriple and RegPair in ForInPrepare and ForInNext.
        let mut triple = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 3);
        let cache_length = triple.index(2);
        BytecodeArrayBuilder::for_in_enumerate(Self::builder(this), receiver);
        BytecodeArrayBuilder::for_in_prepare(Self::builder(this), triple, Self::feedback_index(this, slot));
        // Set up loop counter
        let index = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        BytecodeArrayBuilder::load_literal(Self::builder(this), Smi::zero());
        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), index);
        // The loop
        {
            rt::object!(
                loop_builder = LoopBuilder::construct(
                    Self::builder(this),
                    (*this).block_coverage_builder,
                    &raw mut (*stmt).base.base.base.base.base,
                    Self::feedback_spec(this)
                )
            );
            rt::object!(loop_scope = BytecodeGeneratorLoopScope::construct(this, loop_builder));
            let _elider = rt::scoped(HoleCheckElisionScope::new(this));
            BytecodeArrayBuilder::set_expression_as_statement_position(
                Self::builder(this),
                ForEachStatement::each(stmt as *const ForEachStatement),
                /* is_breakable= */ false,
            );
            BreakableControlFlowBuilder::break_if_for_in_done(
                loop_builder as *mut BreakableControlFlowBuilder,
                index,
                cache_length,
            );
            BytecodeArrayBuilder::for_in_next(
                Self::builder(this),
                receiver,
                index,
                RegisterList::truncate(&raw mut triple, 2),
                Self::feedback_index(this, slot),
            );
            LoopBuilder::continue_if_undefined(loop_builder);
            // Assign accumulator value to the 'each' target.
            {
                rt::object!(scope = EffectResultScope::construct(this));
                // Make sure to preserve the accumulator across the prepare_assignment_lhs
                // call.
                BytecodeArrayBuilder::set_expression_as_statement_position(
                    Self::builder(this),
                    ForEachStatement::each(stmt as *const ForEachStatement),
                    true,
                );
                let lhs_data = Self::prepare_assignment_lhs(
                    this,
                    ForEachStatement::each(stmt as *const ForEachStatement),
                    AccumulatorPreservingMode::Preserve,
                );
                BytecodeArrayBuilder::set_expression_position(
                    Self::builder(this),
                    ForEachStatement::each(stmt as *const ForEachStatement),
                );
                Self::build_assignment(this, &raw const lhs_data, TokenValue::Assign, LookupHoistingMode::Normal);
            }
            {
                let cache_type = triple.index(0);
                rt::object!(scope = ForInScope::construct(this, stmt, index, cache_type));
                Self::visit_iteration_body(this, &raw mut (*stmt).base.base, loop_builder);
                BytecodeArrayBuilder::for_in_step(Self::builder(this), index);
            }
        }
        BytecodeArrayBuilder::bind(Self::builder(this), &raw mut subject_undefined_label);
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
    pub unsafe fn visit_for_of_statement(this: *mut Self, mut stmt: *mut ForOfStatement) {
        rt::object!(effect_scope = EffectResultScope::construct(this));
        BytecodeArrayBuilder::set_expression_as_statement_position(
            Self::builder(this),
            ForEachStatement::subject(stmt as *const ForEachStatement),
            true,
        );
        {
            let _current_scope = rt::scoped(BytecodeGeneratorCurrentScope::new(
                this,
                ForEachStatement::subject_scope(stmt as *const ForEachStatement),
            ));
            Self::visit_for_accumulator_value(this, ForEachStatement::subject(stmt as *const ForEachStatement));
        }
        // Store the iterator in a dedicated register so that it can be closed on
        // exit, and the 'done' value in a dedicated register so that it can be
        // changed and accessed independently of the iteration result.
        let mut iterator = Self::build_get_iterator_record(this, ForOfStatement::type_(stmt));
        let mut next_result = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        let mut done = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        BytecodeArrayBuilder::load_false(Self::builder(this));
        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), done);
        // Try block.
        // Finally block.
        Self::build_try_finally::<
            BytecodeGeneratorVisitForOfStatementClosure_2,
            BytecodeGeneratorVisitForOfStatementClosure,
        >(
            this,
            BytecodeGeneratorVisitForOfStatementClosure_2 {
                this_: this,
                stmt: &raw mut stmt,
                done: &raw mut done,
                iterator: &raw mut iterator,
                next_result: &raw mut next_result,
            },
            BytecodeGeneratorVisitForOfStatementClosure {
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
pub struct BytecodeGeneratorVisitForOfStatementClosure_2 {
    pub this_: *mut BytecodeGenerator,
    pub stmt: *mut *mut ForOfStatement,
    pub done: *mut Register,
    pub iterator: *mut BytecodeGeneratorIteratorRecord,
    pub next_result: *mut Register,
}

impl BytecodeGeneratorVisitForOfStatementClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::object!(
            loop_builder = LoopBuilder::construct(
                BytecodeGenerator::builder((*this).this_),
                (*(*this).this_).block_coverage_builder,
                &raw mut (**(*this).stmt).base.base.base.base.base,
                BytecodeGenerator::feedback_spec((*this).this_)
            )
        );
        rt::object!(loop_scope = BytecodeGeneratorLoopScope::construct((*this).this_, loop_builder));
        // This doesn't need a HoleCheckElisionScope because build_try_finally
        // already makes one for try blocks.

        BytecodeArrayBuilder::store_accumulator_in_register(
            BytecodeArrayBuilder::load_true(BytecodeGenerator::builder((*this).this_)),
            *(*this).done,
        );
        {
            let _allocation_scope = rt::scoped(RegisterAllocationScope::new((*this).this_));
            // Call the iterator's .next() method. Break from the loop if the
            // `done` property is truthy, otherwise load the value from the
            // iterator result and append the argument.
            BytecodeArrayBuilder::set_expression_as_statement_position(
                BytecodeGenerator::builder((*this).this_),
                ForEachStatement::each(*(*this).stmt as *const ForEachStatement),
                /* is_breakable */ false,
            );
            if (*V8_FLAGS.p()).for_of_optimization.to_bool()
                && !matches!((*(*this).iterator).type_(), IteratorType::Async)
            {
                let call_slot = FeedbackVectorSpec::add_call_ic_slot(BytecodeGenerator::feedback_spec((*this).this_));
                FeedbackVectorSpec::add_load_ic_slot(BytecodeGenerator::feedback_spec((*this).this_)); // iterated_object_slot
                FeedbackVectorSpec::add_load_ic_slot(BytecodeGenerator::feedback_spec((*this).this_)); // value_slot
                FeedbackVectorSpec::add_load_ic_slot(BytecodeGenerator::feedback_spec((*this).this_)); // done_slot
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::for_of_next(
                        BytecodeGenerator::builder((*this).this_),
                        (*(*this).iterator).object(),
                        (*(*this).iterator).next(),
                        BytecodeGenerator::feedback_index((*this).this_, call_slot),
                    ),
                    *(*this).next_result,
                );
                // TODO(marja): Consider adding a BreakIfHole helper.
                BytecodeArrayBuilder::compare_reference(
                    BytecodeArrayBuilder::load_the_hole(BytecodeGenerator::builder((*this).this_)),
                    *(*this).next_result,
                );
                BreakableControlFlowBuilder::break_if_true(
                    loop_builder as *mut BreakableControlFlowBuilder,
                    ToBooleanMode::AlreadyBoolean,
                );
            } else {
                BytecodeGenerator::build_iterator_next((*this).this_, (*this).iterator, *(*this).next_result);
                BytecodeArrayBuilder::load_named_property(
                    BytecodeGenerator::builder((*this).this_),
                    *(*this).next_result,
                    AstStringConstants::done_string(BytecodeGenerator::ast_string_constants((*this).this_)),
                    BytecodeGenerator::feedback_index(
                        (*this).this_,
                        FeedbackVectorSpec::add_load_ic_slot(BytecodeGenerator::feedback_spec((*this).this_)),
                    ),
                );
                BreakableControlFlowBuilder::break_if_true(
                    loop_builder as *mut BreakableControlFlowBuilder,
                    ToBooleanMode::ConvertToBoolean,
                );
                // value = value.value
                BytecodeArrayBuilder::load_named_property(
                    BytecodeGenerator::builder((*this).this_),
                    *(*this).next_result,
                    AstStringConstants::value_string(BytecodeGenerator::ast_string_constants((*this).this_)),
                    BytecodeGenerator::feedback_index(
                        (*this).this_,
                        FeedbackVectorSpec::add_load_ic_slot(BytecodeGenerator::feedback_spec((*this).this_)),
                    ),
                );
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeGenerator::builder((*this).this_),
                    *(*this).next_result,
                );
            }
            // done = false, before the assignment to each happens, so that done
            // is false if the assignment throws.

            // TODO(marja): consider removing "done" completely and passing
            // next_result directly to build_finalize_iteration.
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_false(BytecodeGenerator::builder((*this).this_)),
                *(*this).done,
            );
            // Assign to the 'each' target.
            BytecodeArrayBuilder::set_expression_as_statement_position(
                BytecodeGenerator::builder((*this).this_),
                ForEachStatement::each(*(*this).stmt as *const ForEachStatement),
                true,
            );
            let lhs_data = BytecodeGenerator::prepare_assignment_lhs(
                (*this).this_,
                ForEachStatement::each(*(*this).stmt as *const ForEachStatement),
                AccumulatorPreservingMode::None,
            );
            BytecodeArrayBuilder::load_accumulator_with_register(
                BytecodeGenerator::builder((*this).this_),
                *(*this).next_result,
            );
            BytecodeGenerator::build_assignment(
                (*this).this_,
                &raw const lhs_data,
                TokenValue::Assign,
                LookupHoistingMode::Normal,
            );
        }
        BytecodeGenerator::visit_iteration_body((*this).this_, &raw mut (**(*this).stmt).base.base, loop_builder);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorVisitForOfStatementClosure {
    /// Finish the iteration in the finally block.
    pub this_: *mut BytecodeGenerator,
    pub iterator: *mut BytecodeGeneratorIteratorRecord,
    pub done: *mut Register,
}

impl BytecodeGeneratorVisitForOfStatementClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        iteration_continuation_token: Register,
        iteration_continuation_result: Register,
        message: Register,
    ) {
        // Finish the iteration in the finally block.
        BytecodeGenerator::build_finalize_iteration(
            (*this).this_,
            *(*this).iterator,
            *(*this).done,
            iteration_continuation_token,
        );
    }
}

impl Call_3 for BytecodeGeneratorVisitForOfStatementClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) { BytecodeGeneratorVisitForOfStatementClosure_2::call(this) }
}

impl Call_4 for BytecodeGeneratorVisitForOfStatementClosure {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        iteration_continuation_token: Register,
        iteration_continuation_result: Register,
        message: Register,
    ) {
        BytecodeGeneratorVisitForOfStatementClosure::call(
            this,
            iteration_continuation_token,
            iteration_continuation_result,
            message,
        )
    }
}

impl BytecodeGenerator {
    pub unsafe fn visit_try_catch_statement(this: *mut Self, mut stmt: *mut TryCatchStatement) {
        // Update catch prediction tracking. The updated catch_prediction value lasts
        // until the end of the try_block in the AST node, and does not apply to the
        // catch_block.
        let mut outer_catch_prediction = Self::catch_prediction(this);
        Self::set_catch_prediction(this, TryCatchStatement::get_catch_prediction(stmt, outer_catch_prediction));
        // Try body.
        // Catch body.
        Self::build_try_catch::<
            BytecodeGeneratorVisitTryCatchStatementClosure,
            BytecodeGeneratorVisitTryCatchStatementClosure_2,
        >(
            this,
            BytecodeGeneratorVisitTryCatchStatementClosure {
                this_: this,
                stmt: &raw mut stmt,
                outer_catch_prediction: &raw mut outer_catch_prediction,
            },
            BytecodeGeneratorVisitTryCatchStatementClosure_2 {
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
pub struct BytecodeGeneratorVisitTryCatchStatementClosure {
    pub this_: *mut BytecodeGenerator,
    pub stmt: *mut *mut TryCatchStatement,
    pub outer_catch_prediction: *mut CatchPrediction,
}

impl BytecodeGeneratorVisitTryCatchStatementClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeGenerator::visit((*this).this_, &raw mut (*(**(*this).stmt).base.try_block()).base.base.base);
        BytecodeGenerator::set_catch_prediction((*this).this_, *(*this).outer_catch_prediction);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorVisitTryCatchStatementClosure_2 {
    pub stmt: *mut *mut TryCatchStatement,
    /// Create a catch scope that binds the exception.
    pub this_: *mut BytecodeGenerator,
    pub outer_catch_prediction: *mut CatchPrediction,
}

impl BytecodeGeneratorVisitTryCatchStatementClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, context: Register) {
        if !TryCatchStatement::scope(*(*this).stmt).is_null() {
            // Create a catch scope that binds the exception.
            BytecodeGenerator::build_new_local_catch_context((*this).this_, TryCatchStatement::scope(*(*this).stmt));
            BytecodeArrayBuilder::store_accumulator_in_register(BytecodeGenerator::builder((*this).this_), context);
        }
        // If requested, clear message object as we enter the catch block.
        if TryCatchStatement::should_clear_exception(*(*this).stmt, *(*this).outer_catch_prediction) {
            BytecodeArrayBuilder::set_pending_message(BytecodeArrayBuilder::load_the_hole(BytecodeGenerator::builder(
                (*this).this_,
            )));
        }
        // Load the catch context into the accumulator.
        BytecodeArrayBuilder::load_accumulator_with_register(BytecodeGenerator::builder((*this).this_), context);
        // Evaluate the catch-block.
        if !TryCatchStatement::scope(*(*this).stmt).is_null() {
            BytecodeGenerator::visit_in_scope(
                (*this).this_,
                &raw mut (*TryCatchStatement::catch_block(*(*this).stmt)).base.base,
                TryCatchStatement::scope(*(*this).stmt),
            );
        } else {
            BytecodeGenerator::visit_block((*this).this_, TryCatchStatement::catch_block(*(*this).stmt));
        }
    }
}

impl Call for BytecodeGeneratorVisitTryCatchStatementClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { BytecodeGeneratorVisitTryCatchStatementClosure::call(this) }
}

impl Call_2 for BytecodeGeneratorVisitTryCatchStatementClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, context: Register) {
        BytecodeGeneratorVisitTryCatchStatementClosure_2::call(this, context)
    }
}

impl BytecodeGenerator {
    pub unsafe fn visit_try_finally_statement(this: *mut Self, mut stmt: *mut TryFinallyStatement) {
        // Try block.
        // Finally block.
        Self::build_try_finally::<
            BytecodeGeneratorVisitTryFinallyStatementClosure,
            BytecodeGeneratorVisitTryFinallyStatementClosure_2,
        >(
            this,
            BytecodeGeneratorVisitTryFinallyStatementClosure { this_: this, stmt: &raw mut stmt },
            BytecodeGeneratorVisitTryFinallyStatementClosure_2 { this_: this, stmt: &raw mut stmt },
            Self::catch_prediction(this),
            stmt,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorVisitTryFinallyStatementClosure {
    pub this_: *mut BytecodeGenerator,
    pub stmt: *mut *mut TryFinallyStatement,
}

impl BytecodeGeneratorVisitTryFinallyStatementClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeGenerator::visit((*this).this_, &raw mut (*(**(*this).stmt).base.try_block()).base.base.base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorVisitTryFinallyStatementClosure_2 {
    pub this_: *mut BytecodeGenerator,
    pub stmt: *mut *mut TryFinallyStatement,
}

impl BytecodeGeneratorVisitTryFinallyStatementClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        body_continuation_token: Register,
        body_continuation_result: Register,
        message: Register,
    ) {
        BytecodeGenerator::visit(
            (*this).this_,
            &raw mut (*TryFinallyStatement::finally_block(*(*this).stmt)).base.base.base,
        );
    }
}

impl Call_3 for BytecodeGeneratorVisitTryFinallyStatementClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { BytecodeGeneratorVisitTryFinallyStatementClosure::call(this) }
}

impl Call_4 for BytecodeGeneratorVisitTryFinallyStatementClosure_2 {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        body_continuation_token: Register,
        body_continuation_result: Register,
        message: Register,
    ) {
        BytecodeGeneratorVisitTryFinallyStatementClosure_2::call(
            this,
            body_continuation_token,
            body_continuation_result,
            message,
        )
    }
}

impl BytecodeGenerator {
    pub unsafe fn visit_debugger_statement(this: *mut Self, stmt: *mut DebuggerStatement) {
        BytecodeArrayBuilder::set_statement_position(Self::builder(this), stmt as *mut Statement, true);
        BytecodeArrayBuilder::debugger(Self::builder(this));
    }

    pub unsafe fn visit_function_literal(this: *mut Self, expr: *mut FunctionLiteral) {
        check_lt!(
            FunctionLiteral::function_literal_id(UnoptimizedCompilationInfo::literal((*this).info)),
            FunctionLiteral::function_literal_id(expr),
            c"info_->literal()->function_literal_id() < expr->function_literal_id()"
        );
        let _cmp = cmp_eq_impl_ptr_5::<Scope>(
            Scope::outer_scope(FunctionLiteral::scope(expr) as *const Scope),
            Self::current_scope(this),
        );
        rt::check!(_cmp, v8_fatal, c"expr->scope()->outer_scope() == current_scope()");
        let flags = CreateClosureFlags::encode(Scope::is_function_scope(Self::closure_scope(this) as *const Scope));
        let entry = BytecodeArrayBuilder::allocate_deferred_constant_pool_entry(Self::builder(this));
        BytecodeArrayBuilder::create_closure(
            Self::builder(this),
            entry,
            Self::get_new_closure_slot(this, expr),
            flags as i32,
        );
        ZoneVectorFunctionLiteral::push_back_move_3(
            &raw mut (*this).function_literals,
            &mut make_pair::<*mut FunctionLiteral, usize>(expr, entry),
        );
        Self::add_to_eager_literals_if_eager(this, expr);
    }

    pub unsafe fn add_to_eager_literals_if_eager(this: *mut Self, literal: *mut FunctionLiteral) {
        // Only parallel compile when there's a script (not the case for source
        // position collection).
        if !(*this).script.base.is_null() && FunctionLiteral::should_parallel_compile(literal) {
            // If we should normally be eagerly compiling this function, we must be here
            // because of post_parallel_compile_tasks_for_eager_toplevel.
            // There exists a lazy compile dispatcher.
            // There exists a cloneable character stream.
            rt::object!(scope = UnparkedScopeIfOnBackground::construct((*this).local_isolate));
            // If there doesn't already exist a SharedFunctionInfo for this function,
            // then create one and enqueue it. Otherwise, we're reparsing (e.g. for the
            // debugger, source position collection, call printing, recompile after
            // flushing, etc.) and don't want to over-compile.
            let shared_info = Compiler::get_shared_function_info_local_isolate(
                literal,
                DirectHandle::<Script>::from_handle((*this).script),
                (*this).local_isolate,
            );
            if !SharedFunctionInfo::is_compiled(shared_info.arrow().arrow().arrow()) {
                LazyCompileDispatcher::enqueue(
                    UnoptimizedCompilationInfo::dispatcher(Self::info(this)),
                    (*this).local_isolate,
                    indirect_handle_with_isolate_local_isolate::<SharedFunctionInfo>(
                        shared_info,
                        (*this).local_isolate,
                    ),
                    {
                        let object = UnoptimizedCompilationInfo::character_stream(Self::info(this));
                        ((**(object as *const *const Utf16CharacterStreamVtable)).clone)(object)
                    },
                );
            }
        } else if !(*this).eager_inner_literals.is_null() && FunctionLiteral::should_eager_compile(literal) {
            VectorFunctionLiteral::push_back((*this).eager_inner_literals, literal);
        }
    }

    pub unsafe fn build_class_literal(this: *mut Self, expr: *mut ClassLiteral, name: Register) {
        let class_boilerplate_entry = BytecodeArrayBuilder::allocate_deferred_constant_pool_entry(Self::builder(this));
        ZoneVectorClassLiteral::push_back_move_3(
            &raw mut (*this).class_literals,
            &mut make_pair::<*mut ClassLiteral, usize>(expr, class_boilerplate_entry),
        );
        Self::visit_declarations(this, Scope::declarations(ClassLiteral::scope(expr) as *mut Scope));
        let class_constructor = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        // Create the class brand symbol and store it on the context during class
        // evaluation. This will be stored in the instance later in the constructor.
        // We do this early so that invalid access to private methods or accessors
        // in computed property keys throw.
        if !ClassScope::brand(ClassLiteral::scope(expr)).is_null() {
            let brand = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            let class_name: *const AstRawString = if !ClassScope::class_variable(ClassLiteral::scope(expr)).is_null() {
                Variable::raw_name(ClassScope::class_variable(ClassLiteral::scope(expr)))
            } else {
                AstStringConstants::anonymous_string(Self::ast_string_constants(this))
            };
            BytecodeArrayBuilder::call_runtime_with_arg(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_literal_ast_raw_string(Self::builder(this), class_name),
                    brand,
                ),
                FunctionId::CreatePrivateBrandSymbol,
                brand,
            );
            BytecodeRegisterAllocator::release_register(Self::register_allocator(this), brand);
            Self::build_variable_assignment(
                this,
                ClassScope::brand(ClassLiteral::scope(expr)),
                TokenValue::Init,
                HoleCheckMode::Elided,
                LookupHoistingMode::Normal,
            );
        }
        rt::object!(private_accessors = AccessorTable::<ClassLiteralProperty>::construct(Self::zone(this)));
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length(ClassLiteral::private_members(expr)) {
            let property = *ZoneList::<*mut ClassLiteralProperty>::at(ClassLiteral::private_members(expr), i);
            match ClassLiteralProperty::kind(property) {
                ClassLiteralPropertyKind::FIELD => {
                    // Initialize the private field variables early.
                    // Create the private name symbols for fields during class
                    // evaluation and store them on the context. These will be
                    // used as keys later during instance or static initialization.
                    let _private_name_register_scope = rt::scoped(RegisterAllocationScope::new(this));
                    let private_name = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                    Self::visit_for_register_value_with_destination(this, (*property).base.key(), private_name);
                    BytecodeArrayBuilder::call_runtime_with_arg(
                        BytecodeArrayBuilder::store_accumulator_in_register(
                            BytecodeArrayBuilder::load_literal_ast_raw_string(
                                Self::builder(this),
                                Literal::as_raw_property_name(AstNode::as_literal(
                                    (*property).base.key() as *mut AstNode
                                )),
                            ),
                            private_name,
                        ),
                        FunctionId::CreatePrivateNameSymbol,
                        private_name,
                    );
                    Self::build_variable_assignment(
                        this,
                        ClassLiteralProperty::private_name_var(property),
                        TokenValue::Init,
                        HoleCheckMode::Elided,
                        LookupHoistingMode::Normal,
                    );
                }
                ClassLiteralPropertyKind::METHOD => {
                    let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
                    Self::visit_for_accumulator_value(this, (*property).base.value());
                    Self::build_variable_assignment(
                        this,
                        ClassLiteralProperty::private_name_var(property),
                        TokenValue::Init,
                        HoleCheckMode::Elided,
                        LookupHoistingMode::Normal,
                    );
                }
                // Collect private accessors into a table to merge the creation of
                // those closures later.
                ClassLiteralPropertyKind::GETTER => {
                    let key = AstNode::as_literal((*property).base.key() as *mut AstNode);
                    (*AccessorTable::<ClassLiteralProperty>::lookup_or_insert(private_accessors, key)).getter =
                        property;
                }
                ClassLiteralPropertyKind::SETTER => {
                    let key = AstNode::as_literal((*property).base.key() as *mut AstNode);
                    (*AccessorTable::<ClassLiteralProperty>::lookup_or_insert(private_accessors, key)).setter =
                        property;
                }
                ClassLiteralPropertyKind::AUTO_ACCESSOR => {
                    let key = AstNode::as_literal((*property).base.key() as *mut AstNode);
                    let _private_name_register_scope = rt::scoped(RegisterAllocationScope::new(this));
                    let accessor_storage_private_name =
                        BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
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
                    BytecodeArrayBuilder::call_runtime_with_arg(
                        BytecodeArrayBuilder::store_accumulator_in_register(
                            BytecodeArrayBuilder::load_literal_ast_raw_string(
                                Self::builder(this),
                                Variable::raw_name(accessor_storage_private_name_var),
                            ),
                            accessor_storage_private_name,
                        ),
                        FunctionId::CreatePrivateNameSymbol,
                        accessor_storage_private_name,
                    );
                    Self::build_variable_assignment(
                        this,
                        accessor_storage_private_name_var,
                        TokenValue::Init,
                        HoleCheckMode::Elided,
                        LookupHoistingMode::Normal,
                    );
                    let accessor_pair = AccessorTable::<ClassLiteralProperty>::lookup_or_insert(private_accessors, key);
                    (*accessor_pair).getter = property;
                    (*accessor_pair).setter = property;
                }
            }
            i += 1;
        }
        // Define private accessors early, using only a single call to the runtime for
        // each pair of corresponding getters and setters, in the order the first
        // component is declared.
        let range = AccessorTable::<ClassLiteralProperty>::ordered_accessors(private_accessors);
        for accessors in rt::values(
            VectorLiteralClassLiteralProperty::begin_const(range).__i,
            VectorLiteralClassLiteralProperty::end_const(range).__i,
        ) {
            let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(this));
            let accessors_reg = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
            let getter = (*accessors.second).getter;
            let setter = (*accessors.second).setter;
            let accessor_pair_var: *mut Variable = if !getter.is_null()
                && matches!(ClassLiteralProperty::kind(getter), ClassLiteralPropertyKind::AUTO_ACCESSOR)
            {
                let auto_accessor_info = ClassLiteralProperty::auto_accessor_info(getter);
                Self::visit_for_register_value_with_destination(
                    this,
                    AutoAccessorInfo::generated_getter(auto_accessor_info) as *mut Expression,
                    accessors_reg.index(0),
                );
                Self::visit_for_register_value_with_destination(
                    this,
                    AutoAccessorInfo::generated_setter(auto_accessor_info) as *mut Expression,
                    accessors_reg.index(1),
                );
                VariableProxy::var(AutoAccessorInfo::property_private_name_proxy(auto_accessor_info))
            } else {
                Self::visit_literal_accessor(this, getter as *mut LiteralProperty, accessors_reg.index(0));
                Self::visit_literal_accessor(this, setter as *mut LiteralProperty, accessors_reg.index(1));
                if !getter.is_null() {
                    ClassLiteralProperty::private_name_var(getter)
                } else {
                    ClassLiteralProperty::private_name_var(setter)
                }
            };
            BytecodeArrayBuilder::call_runtime_with_args(
                Self::builder(this),
                FunctionId::CreatePrivateAccessors,
                accessors_reg,
            );
            Self::build_variable_assignment(
                this,
                accessor_pair_var,
                TokenValue::Init,
                HoleCheckMode::Elided,
                LookupHoistingMode::Normal,
            );
        }
        {
            let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
            let mut args = BytecodeRegisterAllocator::new_growable_register_list(Self::register_allocator(this));
            let class_boilerplate =
                BytecodeRegisterAllocator::grow_register_list(Self::register_allocator(this), &raw mut args);
            let class_constructor_in_args =
                BytecodeRegisterAllocator::grow_register_list(Self::register_allocator(this), &raw mut args);
            let super_class =
                BytecodeRegisterAllocator::grow_register_list(Self::register_allocator(this), &raw mut args);
            {
                let _heritage = rt::scoped(HeritageParsingScope::new(ClassLiteral::scope(expr)));
                Self::visit_for_accumulator_value_or_the_hole(this, ClassLiteral::extends(expr));
            }
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), super_class);
            Self::visit_function_literal(this, ClassLiteral::constructor(expr));
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_constant_pool_entry(
                    BytecodeArrayBuilder::move_register(
                        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), class_constructor),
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
                        let key = BytecodeRegisterAllocator::grow_register_list(
                            Self::register_allocator(this),
                            &raw mut args,
                        );
                        BytecodeArrayBuilder::set_expression_as_statement_position(
                            Self::builder(this),
                            (*property).base.key(),
                            true,
                        );
                        Self::build_load_property_key(this, property as *mut LiteralProperty, key);
                        if ClassLiteralProperty::is_static(property) {
                            // The static prototype property is read only. We handle the non
                            // computed property name case in the parser. Since this is the only
                            // case where we need to check for an own read only property we
                            // special case this so we do not need to do this for every property.

                            let mut done = BytecodeLabel::new();
                            BytecodeArrayBuilder::bind(
                                BytecodeArrayBuilder::call_runtime(
                                    BytecodeArrayBuilder::jump_if_false(
                                        BytecodeArrayBuilder::compare_operation(
                                            BytecodeArrayBuilder::load_literal_ast_raw_string(
                                                Self::builder(this),
                                                AstStringConstants::prototype_string(Self::ast_string_constants(this)),
                                            ),
                                            TokenValue::EqStrict,
                                            key,
                                            FEEDBACK_IS_EMBEDDED,
                                        ),
                                        ToBooleanMode::AlreadyBoolean,
                                        &raw mut done,
                                    ),
                                    FunctionId::ThrowStaticPrototypeError,
                                ),
                                &raw mut done,
                            );
                        }
                        if matches!(ClassLiteralProperty::kind(property), ClassLiteralPropertyKind::FIELD) {
                            // Initialize field's name variable with the computed name.
                            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), key);
                            Self::build_variable_assignment(
                                this,
                                ClassLiteralProperty::computed_name_var(property),
                                TokenValue::Init,
                                HoleCheckMode::Elided,
                                LookupHoistingMode::Normal,
                            );
                        }
                    }
                    if matches!(ClassLiteralProperty::kind(property), ClassLiteralPropertyKind::FIELD) {
                        // We don't compute field's value here, but instead do it in the
                        // initializer function.
                        break 'next;
                    }
                    if matches!(ClassLiteralProperty::kind(property), ClassLiteralPropertyKind::AUTO_ACCESSOR) {
                        {
                            let _private_name_register_scope = rt::scoped(RegisterAllocationScope::new(this));
                            let name_register = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                            let accessor_storage_private_name_var =
                                VariableProxy::var(AutoAccessorInfo::accessor_storage_name_proxy(
                                    ClassLiteralProperty::auto_accessor_info(property),
                                ));
                            BytecodeArrayBuilder::call_runtime_with_arg(
                                BytecodeArrayBuilder::store_accumulator_in_register(
                                    BytecodeArrayBuilder::load_literal_ast_raw_string(
                                        Self::builder(this),
                                        Variable::raw_name(accessor_storage_private_name_var),
                                    ),
                                    name_register,
                                ),
                                FunctionId::CreatePrivateNameSymbol,
                                name_register,
                            );
                            Self::build_variable_assignment(
                                this,
                                accessor_storage_private_name_var,
                                TokenValue::Init,
                                HoleCheckMode::Elided,
                                LookupHoistingMode::Normal,
                            );
                        }
                        let getter = BytecodeRegisterAllocator::grow_register_list(
                            Self::register_allocator(this),
                            &raw mut args,
                        );
                        let setter = BytecodeRegisterAllocator::grow_register_list(
                            Self::register_allocator(this),
                            &raw mut args,
                        );
                        let auto_accessor_info = ClassLiteralProperty::auto_accessor_info(property);
                        Self::visit_for_register_value_with_destination(
                            this,
                            AutoAccessorInfo::generated_getter(auto_accessor_info) as *mut Expression,
                            getter,
                        );
                        Self::visit_for_register_value_with_destination(
                            this,
                            AutoAccessorInfo::generated_setter(auto_accessor_info) as *mut Expression,
                            setter,
                        );
                        break 'next;
                    }
                    let value =
                        BytecodeRegisterAllocator::grow_register_list(Self::register_allocator(this), &raw mut args);
                    Self::visit_for_register_value_with_destination(this, (*property).base.value(), value);
                }
                i += 1;
            }
            BytecodeArrayBuilder::call_runtime_with_args(Self::builder(this), FunctionId::DefineClass, args);
        }
        // Assign to the home object variable. Accumulator already contains the
        // prototype.
        let home_object_variable = ClassLiteral::home_object(expr);
        if !home_object_variable.is_null() {
            Self::build_variable_assignment(
                this,
                home_object_variable,
                TokenValue::Init,
                HoleCheckMode::Elided,
                LookupHoistingMode::Normal,
            );
        }
        let static_home_object_variable = ClassLiteral::static_home_object(expr);
        if !static_home_object_variable.is_null() {
            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), class_constructor);
            Self::build_variable_assignment(
                this,
                static_home_object_variable,
                TokenValue::Init,
                HoleCheckMode::Elided,
                LookupHoistingMode::Normal,
            );
        }
        // Assign to class variable.
        let class_variable = ClassScope::class_variable(ClassLiteral::scope(expr));
        if !class_variable.is_null() && Variable::is_used(class_variable) {
            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), class_constructor);
            Self::build_variable_assignment(
                this,
                class_variable,
                TokenValue::Init,
                HoleCheckMode::Elided,
                LookupHoistingMode::Normal,
            );
        }
        if !ClassLiteral::instance_members_initializer_function(expr).is_null() {
            Self::visit_for_accumulator_value(
                this,
                ClassLiteral::instance_members_initializer_function(expr) as *mut Expression,
            );
            let slot = FeedbackVectorSpec::add_store_ic_slot(Self::feedback_spec(this), Self::language_mode(this));
            BytecodeArrayBuilder::load_accumulator_with_register(
                BytecodeArrayBuilder::store_class_fields_initializer(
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
            // passed to the define_class runtime function and have it set
            // there.
            // TODO(v8:13451): Alternatively, port set_function_name to an ic so that we
            // can replace the runtime call to a dedicate bytecode here.
            if name.is_valid() {
                let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(this));
                let mut args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
                BytecodeArrayBuilder::call_runtime_with_args(
                    BytecodeArrayBuilder::move_register(
                        BytecodeArrayBuilder::move_register(Self::builder(this), class_constructor, args.index(0)),
                        name,
                        args.index(1),
                    ),
                    FunctionId::SetFunctionName,
                    args,
                );
            }
            let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(this));
            let mut args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 1);
            let initializer =
                Self::visit_for_register_value(this, ClassLiteral::static_initializer(expr) as *mut Expression);
            BytecodeArrayBuilder::call_property(
                BytecodeArrayBuilder::move_register(Self::builder(this), class_constructor, args.index(0)),
                initializer,
                args,
                Self::feedback_index(this, FeedbackVectorSpec::add_call_ic_slot(Self::feedback_spec(this))),
            );
        }
        BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), class_constructor);
    }

    pub unsafe fn visit_class_literal(this: *mut Self, expr: *mut ClassLiteral) {
        Self::visit_class_literal_with_name(this, expr, Register::invalid_value());
    }

    pub unsafe fn visit_class_literal_with_name(this: *mut Self, expr: *mut ClassLiteral, name: Register) {
        let _current_scope =
            rt::scoped(BytecodeGeneratorCurrentScope::new(this, ClassLiteral::scope(expr) as *mut Scope));
        if Scope::needs_context(ClassLiteral::scope(expr) as *const Scope) {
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
            let mut source_info = BytecodeArrayBuilder::maybe_pop_source_position(
                Self::builder(this),
                Scope::start_position(ClassLiteral::scope(expr) as *const Scope),
            );
            Self::build_new_local_block_context(this, ClassLiteral::scope(expr) as *mut Scope);
            rt::object!(
                scope = BytecodeGeneratorContextScope::construct(
                    this,
                    ClassLiteral::scope(expr) as *mut Scope,
                    Register::new(Register::INVALID_INDEX)
                )
            );
            if source_info.to_bool() {
                BytecodeArrayBuilder::push_source_position(Self::builder(this), &mut {
                    *optional::<BytecodeSourceInfo>::deref_mut(&raw mut source_info)
                });
            }
            Self::build_class_literal(this, expr, name);
        } else {
            Self::build_class_literal(this, expr, name);
        }
    }

    pub unsafe fn build_class_property(this: *mut Self, property: *mut ClassLiteralProperty) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
        let mut key = Register::new(Register::INVALID_INDEX);
        // Private methods are not initialized in build_class_property.
        BytecodeArrayBuilder::set_expression_position(Self::builder(this), (*property).base.key());
        let is_literal_store = Expression::is_property_name((*property).base.key())
            && !(*property).base.is_computed_name()
            && !ClassLiteralProperty::is_private(property)
            && !ClassLiteralProperty::is_auto_accessor(property);
        if !is_literal_store {
            key = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            if ClassLiteralProperty::is_auto_accessor(property) {
                let var = VariableProxy::var(AutoAccessorInfo::accessor_storage_name_proxy(
                    ClassLiteralProperty::auto_accessor_info(property),
                ));
                Self::build_variable_load(this, var, HoleCheckMode::Elided, TypeofMode::NotInside);
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), key);
            } else if (*property).base.is_computed_name() {
                let var = ClassLiteralProperty::computed_name_var(property);
                // The computed name is already evaluated and stored in a variable at
                // class definition time.
                Self::build_variable_load(this, var, HoleCheckMode::Elided, TypeofMode::NotInside);
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), key);
            } else if ClassLiteralProperty::is_private(property) {
                let private_name_var = ClassLiteralProperty::private_name_var(property);
                Self::build_variable_load(this, private_name_var, HoleCheckMode::Elided, TypeofMode::NotInside);
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), key);
            } else {
                Self::visit_for_register_value_with_destination(this, (*property).base.key(), key);
            }
        }
        BytecodeArrayBuilder::set_expression_as_statement_position(Self::builder(this), (*property).base.value(), true);
        if is_literal_store {
            Self::visit_for_accumulator_value(this, (*property).base.value());
            let slot = FeedbackVectorSpec::add_define_named_own_ic_slot(Self::feedback_spec(this));
            BytecodeArrayBuilder::define_named_own_property(
                Self::builder(this),
                BytecodeArrayBuilder::receiver(Self::builder(this)),
                Literal::as_raw_property_name(AstNode::as_literal((*property).base.key() as *mut AstNode)),
                Self::feedback_index(this, slot),
            );
        } else {
            let mut flags = <Flags<DefineKeyedOwnPropertyFlag, i32>>::from_flag_define_keyed_own_property_flag(
                DefineKeyedOwnPropertyFlag::NoFlags,
            );
            if LiteralProperty::needs_set_function_name(property as *const LiteralProperty) {
                // Static class fields require the name property to be set on
                // the class, meaning we can't wait until the
                // define_keyed_own_property call later to set the name.
                if (*(*property).base.value()).base.is_class_literal()
                    && !ClassLiteral::static_initializer(AstNode::as_class_literal(
                        (*property).base.value() as *mut AstNode
                    ))
                    .is_null()
                {
                    Self::visit_class_literal_with_name(
                        this,
                        AstNode::as_class_literal((*property).base.value() as *mut AstNode),
                        key,
                    );
                } else {
                    Self::visit_for_accumulator_value(this, (*property).base.value());
                    <Flags<DefineKeyedOwnPropertyFlag, i32>>::bitor_assign(
                        &raw mut flags,
                        DefineKeyedOwnPropertyFlag::SetFunctionName,
                    );
                }
            } else {
                Self::visit_for_accumulator_value(this, (*property).base.value());
            }
            let slot = FeedbackVectorSpec::add_define_keyed_own_ic_slot(Self::feedback_spec(this));
            BytecodeArrayBuilder::define_keyed_own_property(
                Self::builder(this),
                BytecodeArrayBuilder::receiver(Self::builder(this)),
                key,
                flags,
                Self::feedback_index(this, slot),
            );
        }
    }

    pub unsafe fn visit_initialize_class_members_statement(
        this: *mut Self,
        stmt: *mut InitializeClassMembersStatement,
    ) {
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length((*stmt).fields()) {
            Self::build_class_property(this, *ZoneList::<*mut ClassLiteralProperty>::at((*stmt).fields(), i));
            i += 1;
        }
    }

    pub unsafe fn visit_initialize_class_static_elements_statement(
        this: *mut Self,
        stmt: *mut InitializeClassStaticElementsStatement,
    ) {
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralStaticElement>::length((*stmt).elements()) {
            let element = *ZoneList::<*mut ClassLiteralStaticElement>::at((*stmt).elements(), i);
            match (*element).kind() {
                ClassLiteralStaticElementKind::PROPERTY => {
                    Self::build_class_property(this, (*element).property());
                }
                ClassLiteralStaticElementKind::STATIC_BLOCK => {
                    Self::visit_block(this, (*element).static_block());
                }
            }
            i += 1;
        }
    }

    pub unsafe fn visit_auto_accessor_getter_body(this: *mut Self, stmt: *mut AutoAccessorGetterBody) {
        Self::build_variable_load(
            this,
            VariableProxy::var((*stmt).name_proxy()),
            HoleCheckMode::Elided,
            TypeofMode::NotInside,
        );
        BytecodeArrayBuilder::load_keyed_property(
            Self::builder(this),
            BytecodeArrayBuilder::receiver(Self::builder(this)),
            Self::feedback_index(this, FeedbackVectorSpec::add_keyed_load_ic_slot(Self::feedback_spec(this))),
        );
        Self::build_return(this, (*stmt).base.base.position());
    }

    pub unsafe fn visit_auto_accessor_setter_body(this: *mut Self, stmt: *mut AutoAccessorSetterBody) {
        let key = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        let value = BytecodeArrayBuilder::parameter(Self::builder(this), 0);
        let slot = FeedbackVectorSpec::add_keyed_store_ic_slot(Self::feedback_spec(this), Self::language_mode(this));
        Self::build_variable_load(
            this,
            VariableProxy::var((*stmt).name_proxy()),
            HoleCheckMode::Elided,
            TypeofMode::NotInside,
        );
        BytecodeArrayBuilder::set_keyed_property(
            BytecodeArrayBuilder::load_accumulator_with_register(
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), key),
                value,
            ),
            BytecodeArrayBuilder::receiver(Self::builder(this)),
            key,
            Self::feedback_index(this, slot),
            Self::language_mode(this),
        );
    }

    pub unsafe fn build_invalid_property_access(this: *mut Self, tmpl: MessageTemplate, property: *mut Property) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
        let name = VariableProxy::raw_name(AstNode::as_variable_proxy(Property::key(property) as *mut AstNode));
        let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
        BytecodeArrayBuilder::throw(BytecodeArrayBuilder::call_runtime_with_args(
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_literal_ast_raw_string(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::load_literal(Self::builder(this), Smi::from_enum_message_template(tmpl)),
                        args.index(0),
                    ),
                    name,
                ),
                args.index(1),
            ),
            FunctionId::NewTypeError,
            args,
        ));
    }

    pub unsafe fn build_private_brand_initialization(this: *mut Self, receiver: Register, brand: *mut Variable) {
        Self::build_variable_load(this, brand, HoleCheckMode::Elided, TypeofMode::NotInside);
        let depth =
            BytecodeGeneratorContextScope::context_chain_depth(Self::execution_context(this), Variable::scope(brand));
        let class_context = BytecodeGeneratorContextScope::previous(Self::execution_context(this), depth);
        if !class_context.is_null() {
            let brand_reg = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            let slot = FeedbackVectorSpec::add_define_keyed_own_ic_slot(Self::feedback_spec(this));
            BytecodeArrayBuilder::define_keyed_own_property(
                BytecodeArrayBuilder::load_accumulator_with_register(
                    BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), brand_reg),
                    BytecodeGeneratorContextScope::reg(class_context),
                ),
                receiver,
                brand_reg,
                <Flags<DefineKeyedOwnPropertyFlag, i32>>::from_flag_define_keyed_own_property_flag(
                    DefineKeyedOwnPropertyFlag::NoFlags,
                ),
                Self::feedback_index(this, slot),
            );
        } else {
            // We are in the slow case where super() is called from a nested
            // arrow function or an eval(), so the class scope context isn't
            // tracked in a context register in the stack, and we have to
            // walk the context chain from the runtime to find it.
            let brand_args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 4);
            BytecodeArrayBuilder::call_runtime_with_args(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_literal(
                        BytecodeArrayBuilder::move_register(
                            BytecodeArrayBuilder::move_register(
                                BytecodeArrayBuilder::store_accumulator_in_register(
                                    Self::builder(this),
                                    brand_args.index(1),
                                ),
                                receiver,
                                brand_args.index(0),
                            ),
                            BytecodeGeneratorContextScope::reg(Self::execution_context(this)),
                            brand_args.index(2),
                        ),
                        Smi::from_int(depth),
                    ),
                    brand_args.index(3),
                ),
                FunctionId::AddPrivateBrand,
                brand_args,
            );
        }
    }

    pub unsafe fn build_instance_member_initialization(this: *mut Self, constructor: Register, instance: Register) {
        let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 1);
        let initializer = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        let slot = FeedbackVectorSpec::add_load_ic_slot(Self::feedback_spec(this));
        let mut done = BytecodeLabel::new();
        // TODO(gsathya): This jump can be elided for the base
        // constructor and derived constructor. This is only required
        // when called from an arrow function.
        BytecodeArrayBuilder::bind(
            BytecodeArrayBuilder::call_property(
                BytecodeArrayBuilder::move_register(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::jump_if_undefined(
                            BytecodeArrayBuilder::load_class_fields_initializer(
                                Self::builder(this),
                                constructor,
                                Self::feedback_index(this, slot),
                            ),
                            &raw mut done,
                        ),
                        initializer,
                    ),
                    instance,
                    args.index(0),
                ),
                initializer,
                args,
                Self::feedback_index(this, FeedbackVectorSpec::add_call_ic_slot(Self::feedback_spec(this))),
            ),
            &raw mut done,
        );
    }

    pub unsafe fn visit_native_function_literal(this: *mut Self, expr: *mut NativeFunctionLiteral) {
        let entry = BytecodeArrayBuilder::allocate_deferred_constant_pool_entry(Self::builder(this));
        // Native functions don't use argument adaption and so have the special
        // kDontAdaptArgumentsSentinel as their parameter count.
        let index = FeedbackVectorSpec::add_create_closure_parameter_count(
            Self::feedback_spec(this),
            kDontAdaptArgumentsSentinel,
        );
        let flags = CreateClosureFlags::encode(false);
        BytecodeArrayBuilder::create_closure(Self::builder(this), entry, index, flags as i32);
        ZoneVectorNativeFunctionLiteral::push_back_move_3(
            &raw mut (*this).native_function_literals,
            &mut make_pair::<*mut NativeFunctionLiteral, usize>(expr, entry),
        );
    }

    pub unsafe fn visit_conditional_chain(this: *mut Self, expr: *mut ConditionalChain) {
        rt::object!(
            conditional_builder = ConditionalChainControlFlowBuilder::construct(
                Self::builder(this),
                (*this).block_coverage_builder,
                &raw mut (*expr).base.base,
                ConditionalChain::conditional_chain_length(expr)
            )
        );
        let mut merge_elider = HoleCheckElisionMergeScope::new(this);
        {
            let mut should_visit_else_expression = true;
            let _elider = rt::scoped(HoleCheckElisionScope::new(this));
            let mut i: usize = 0;
            while i < ConditionalChain::conditional_chain_length(expr) {
                if Expression::to_boolean_is_true(ConditionalChain::condition_at(expr, i)) {
                    // Generate then block unconditionally as always true.
                    should_visit_else_expression = false;
                    let _branch = rt::scoped(HoleCheckElisionMergeScopeBranch::new(&raw mut merge_elider));
                    ConditionalChainControlFlowBuilder::then_at(conditional_builder, i);
                    Self::visit_for_accumulator_value(this, ConditionalChain::then_expression_at(expr, i));
                    break;
                } else if Expression::to_boolean_is_false(ConditionalChain::condition_at(expr, i)) {
                    // Generate else block unconditionally by skipping the then block.
                    let _branch = rt::scoped(HoleCheckElisionMergeScopeBranch::new(&raw mut merge_elider));
                    ConditionalChainControlFlowBuilder::else_at(conditional_builder, i);
                } else {
                    Self::visit_for_test(
                        this,
                        ConditionalChain::condition_at(expr, i),
                        ConditionalChainControlFlowBuilder::then_labels_at(conditional_builder, i),
                        ConditionalChainControlFlowBuilder::else_labels_at(conditional_builder, i),
                        TestFallthrough::Then,
                    );
                    {
                        let _branch = rt::scoped(HoleCheckElisionMergeScopeBranch::new(&raw mut merge_elider));
                        ConditionalChainControlFlowBuilder::then_at(conditional_builder, i);
                        Self::visit_for_accumulator_value(this, ConditionalChain::then_expression_at(expr, i));
                    }
                    ConditionalChainControlFlowBuilder::jump_to_end(conditional_builder);
                    {
                        let _branch = rt::scoped(HoleCheckElisionMergeScopeBranch::new(&raw mut merge_elider));
                        ConditionalChainControlFlowBuilder::else_at(conditional_builder, i);
                    }
                }
                i += 1;
            }
            if should_visit_else_expression {
                Self::visit_for_accumulator_value(this, ConditionalChain::else_expression(expr));
            }
        }
        HoleCheckElisionMergeScope::merge(&raw mut merge_elider);
    }

    pub unsafe fn visit_conditional(this: *mut Self, expr: *mut Conditional) {
        rt::object!(
            conditional_builder = ConditionalControlFlowBuilder::construct(
                Self::builder(this),
                (*this).block_coverage_builder,
                &raw mut (*expr).base.base
            )
        );
        if Expression::to_boolean_is_true(Conditional::condition(expr)) {
            // Generate then block unconditionally as always true.
            ConditionalControlFlowBuilder::then(conditional_builder);
            Self::visit_for_accumulator_value(this, Conditional::then_expression(expr));
        } else if Expression::to_boolean_is_false(Conditional::condition(expr)) {
            // Generate else block unconditionally if it exists.
            ConditionalControlFlowBuilder::else_(conditional_builder);
            Self::visit_for_accumulator_value(this, Conditional::else_expression(expr));
        } else {
            Self::visit_for_test(
                this,
                Conditional::condition(expr),
                ConditionalControlFlowBuilder::then_labels(conditional_builder),
                ConditionalControlFlowBuilder::else_labels(conditional_builder),
                TestFallthrough::Then,
            );
            let mut merge_elider = HoleCheckElisionMergeScope::new(this);
            ConditionalControlFlowBuilder::then(conditional_builder);
            {
                let _branch_elider = rt::scoped(HoleCheckElisionMergeScopeBranch::new(&raw mut merge_elider));
                Self::visit_for_accumulator_value(this, Conditional::then_expression(expr));
            }
            ConditionalControlFlowBuilder::jump_to_end(conditional_builder);
            ConditionalControlFlowBuilder::else_(conditional_builder);
            {
                let _branch_elider = rt::scoped(HoleCheckElisionMergeScopeBranch::new(&raw mut merge_elider));
                Self::visit_for_accumulator_value(this, Conditional::else_expression(expr));
            }
            HoleCheckElisionMergeScope::merge(&raw mut merge_elider);
        }
    }

    pub unsafe fn visit_literal(this: *mut Self, expr: *mut Literal) {
        if ExpressionResultScope::is_effect(Self::execution_result(this)) {
            return;
        }
        match (*expr).type_() {
            LiteralType::Smi => {
                BytecodeArrayBuilder::load_literal(Self::builder(this), (*expr).as_smi_literal());
            }
            LiteralType::HeapNumber => {
                BytecodeArrayBuilder::load_literal_f64(Self::builder(this), (*expr).as_number());
            }
            LiteralType::Undefined => {
                BytecodeArrayBuilder::load_undefined(Self::builder(this));
            }
            LiteralType::Boolean => {
                BytecodeArrayBuilder::load_boolean(Self::builder(this), Literal::to_boolean_is_true(expr));
                ExpressionResultScope::set_result_is_boolean(Self::execution_result(this));
            }
            LiteralType::Null => {
                BytecodeArrayBuilder::load_null(Self::builder(this));
            }
            LiteralType::TheHole => {
                BytecodeArrayBuilder::load_the_hole(Self::builder(this));
            }
            LiteralType::String => {
                BytecodeArrayBuilder::load_literal_ast_raw_string(Self::builder(this), Literal::as_raw_string(expr));
                ExpressionResultScope::set_result_is_internalized_string(Self::execution_result(this));
            }
            LiteralType::ConsString => {
                BytecodeArrayBuilder::load_literal_ast_cons_string(Self::builder(this), Literal::as_cons_string(expr));
            }
            LiteralType::BigInt => {
                BytecodeArrayBuilder::load_literal_ast_bigint(Self::builder(this), (*expr).as_bigint());
            }
        }
    }

    pub unsafe fn visit_regexp_literal(this: *mut Self, expr: *mut RegExpLiteral) {
        // Materialize a regular expression literal.
        BytecodeArrayBuilder::create_regexp_literal(
            Self::builder(this),
            RegExpLiteral::raw_pattern(expr),
            Self::feedback_index(this, FeedbackVectorSpec::add_literal_slot(Self::feedback_spec(this))),
            RegExpLiteral::flags(expr),
        );
    }

    pub unsafe fn build_create_object_literal(this: *mut Self, literal: Register, flags: u8, entry: usize) {
        // TODO(cbruni): Directly generate runtime call for literals we cannot
        // optimize once the CreateShallowObjectLiteral stub is in sync with the TF
        // optimizations.
        let literal_index = Self::feedback_index(this, FeedbackVectorSpec::add_literal_slot(Self::feedback_spec(this)));
        BytecodeArrayBuilder::store_accumulator_in_register(
            BytecodeArrayBuilder::create_object_literal(Self::builder(this), entry, literal_index, flags as i32),
            literal,
        );
    }

    pub unsafe fn visit_object_literal(this: *mut Self, expr: *mut ObjectLiteral) {
        ObjectLiteralBoilerplateBuilder::init_depth_and_flags(ObjectLiteral::builder_mut(expr));
        // Fast path for the empty object literal which doesn't need an
        // AllocationSite.
        if ObjectLiteralBoilerplateBuilder::is_empty_object_literal(ObjectLiteral::builder_mut(expr)) {
            BytecodeArrayBuilder::create_empty_object_literal(Self::builder(this));
            return;
        }
        let home_object = ObjectLiteral::home_object(expr);
        if !home_object.is_null() {}
        rt::object!(
            object_literal_context_scope = MultipleEntryBlockContextScope::construct(
                this,
                if !home_object.is_null() { Variable::scope(home_object) } else { std::ptr::null_mut::<Scope>() }
            )
        );
        // Deep-copy the literal boilerplate.
        let flags = CreateObjectLiteralFlags::encode(
            ObjectLiteralBoilerplateBuilder::compute_flags(ObjectLiteral::builder_mut(expr)),
            ObjectLiteralBoilerplateBuilder::is_fast_cloning_supported(ObjectLiteral::builder_mut(expr)),
        );
        let literal = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        // Create literal object.
        let mut property_index: i32 = 0;
        let clone_object_spread = matches!(
            ObjectLiteralProperty::kind(*ZoneList::<*mut ObjectLiteralProperty>::first(ObjectLiteral::properties(
                expr
            ))),
            ObjectLiteralPropertyKind::SPREAD
        );
        if clone_object_spread {
            // Avoid the slow path for spreads in the following common cases:
            //   1) `let obj = { ...source }`
            //   2) `let obj = { ...source, override: 1 }`
            //   3) `let obj = { ...source, ...overrides }`
            let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
            let property =
                (**ZoneList::<*mut ObjectLiteralProperty>::first(ObjectLiteral::properties(expr))).base.value();
            let from_value = Self::visit_for_register_value(this, property);
            let clone_index =
                Self::feedback_index(this, FeedbackVectorSpec::add_clone_object_slot(Self::feedback_spec(this)));
            BytecodeArrayBuilder::clone_object(Self::builder(this), from_value, flags as i32, clone_index);
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), literal);
            property_index = property_index.wrapping_add(1);
        } else {
            // If constant properties is an empty fixed array, use a cached empty fixed
            // array to ensure it's only added to the constant pool once.
            let entry: usize;
            if ObjectLiteralBoilerplateBuilder::properties_count(ObjectLiteral::builder_mut(expr)) == 0 {
                entry =
                    BytecodeArrayBuilder::empty_object_boilerplate_description_constant_pool_entry(Self::builder(this));
            } else {
                entry = BytecodeArrayBuilder::allocate_deferred_constant_pool_entry(Self::builder(this));
                ZoneVectorObjectLiteralBoilerplateBuilder::push_back_move_3(
                    &raw mut (*this).object_literals,
                    &mut make_pair::<*mut ObjectLiteralBoilerplateBuilder, usize>(
                        ObjectLiteral::builder_mut(expr),
                        entry,
                    ),
                );
            }
            Self::build_create_object_literal(this, literal, flags, entry);
        }
        // Store computed values into the literal.
        rt::object!(accessor_table = AccessorTable::<ObjectLiteralProperty>::construct(Self::zone(this)));
        'outer: while property_index < ZoneList::<*mut ObjectLiteralProperty>::length(ObjectLiteral::properties(expr)) {
            'next: {
                let property =
                    *ZoneList::<*mut ObjectLiteralProperty>::at(ObjectLiteral::properties(expr), property_index);
                if (*property).base.is_computed_name() {
                    break 'outer;
                }
                if !clone_object_spread && ObjectLiteralProperty::is_compile_time_value(property) {
                    break 'next;
                }
                let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(this));
                let key = AstNode::as_literal((*property).base.key() as *mut AstNode);
                let on = ObjectLiteralProperty::kind(property);
                match on {
                    ObjectLiteralPropertyKind::SPREAD => {
                        unreachable!();
                    }
                    ObjectLiteralPropertyKind::CONSTANT
                    | ObjectLiteralPropertyKind::MATERIALIZED_LITERAL
                    | ObjectLiteralPropertyKind::COMPUTED => {
                        matches!(
                            on,
                            ObjectLiteralPropertyKind::CONSTANT | ObjectLiteralPropertyKind::MATERIALIZED_LITERAL
                        );
                        // It is safe to use [[Put]] here because the boilerplate already
                        // contains computed properties with an uninitialized value.
                        let mut key_reg = Register::new(Register::INVALID_INDEX);
                        if !Expression::is_string_literal(key as *const Expression) {
                            key_reg = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                            BytecodeArrayBuilder::set_expression_position(Self::builder(this), (*property).base.key());
                            Self::visit_for_register_value_with_destination(this, (*property).base.key(), key_reg);
                        }
                        MultipleEntryBlockContextScope::set_entered_if(
                            object_literal_context_scope,
                            Expression::is_concise_method_definition((*property).base.value()),
                        );
                        BytecodeArrayBuilder::set_expression_position(Self::builder(this), (*property).base.value());
                        if ObjectLiteralProperty::emit_store(property) {
                            Self::visit_for_accumulator_value(this, (*property).base.value());
                            if Expression::is_string_literal(key as *const Expression) {
                                let slot = FeedbackVectorSpec::add_define_named_own_ic_slot(Self::feedback_spec(this));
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
                                BytecodeArrayBuilder::define_named_own_property_in_literal(
                                    Self::builder(this),
                                    literal,
                                    Literal::as_raw_property_name(key),
                                    Self::feedback_index(this, slot),
                                );
                            } else {
                                let slot = FeedbackVectorSpec::add_define_keyed_own_ic_slot(Self::feedback_spec(this));
                                BytecodeArrayBuilder::define_keyed_own_property(
                                    Self::builder(this),
                                    literal,
                                    key_reg,
                                    <Flags<DefineKeyedOwnPropertyFlag, i32>>::from_flag_define_keyed_own_property_flag(
                                        DefineKeyedOwnPropertyFlag::NoFlags,
                                    ),
                                    Self::feedback_index(this, slot),
                                );
                            }
                        } else {
                            Self::visit_for_effect(this, (*property).base.value());
                        }
                    }
                    ObjectLiteralPropertyKind::PROTOTYPE => 'switch: {
                        // __proto__:null is handled by CreateObjectLiteral.
                        if ObjectLiteralProperty::is_null_prototype(property) {
                            break 'switch;
                        }
                        let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
                        BytecodeArrayBuilder::move_register(Self::builder(this), literal, args.index(0));
                        MultipleEntryBlockContextScope::set_entered_if(object_literal_context_scope, false);
                        BytecodeArrayBuilder::set_expression_position(Self::builder(this), (*property).base.value());
                        Self::visit_for_register_value_with_destination(this, (*property).base.value(), args.index(1));
                        BytecodeArrayBuilder::call_runtime_with_args(
                            Self::builder(this),
                            FunctionId::InternalSetPrototype,
                            args,
                        );
                    }
                    ObjectLiteralPropertyKind::GETTER => {
                        if ObjectLiteralProperty::emit_store(property) {
                            (*AccessorTable::<ObjectLiteralProperty>::lookup_or_insert(accessor_table, key)).getter =
                                property;
                        }
                    }
                    ObjectLiteralPropertyKind::SETTER => {
                        if ObjectLiteralProperty::emit_store(property) {
                            (*AccessorTable::<ObjectLiteralProperty>::lookup_or_insert(accessor_table, key)).setter =
                                property;
                        }
                    }
                }
            }
            property_index += 1;
        }
        // Define accessors, using only a single call to the runtime for each pair
        // of corresponding getters and setters.
        MultipleEntryBlockContextScope::set_entered_if(object_literal_context_scope, true);
        let range = AccessorTable::<ObjectLiteralProperty>::ordered_accessors(accessor_table);
        for accessors in rt::values(
            VectorLiteralObjectLiteralProperty::begin_const(range).__i,
            VectorLiteralObjectLiteralProperty::end_const(range).__i,
        ) {
            let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(this));
            let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 5);
            BytecodeArrayBuilder::move_register(Self::builder(this), literal, args.index(0));
            Self::visit_for_register_value_with_destination(this, accessors.first as *mut Expression, args.index(1));
            Self::visit_literal_accessor(this, (*accessors.second).getter as *mut LiteralProperty, args.index(2));
            Self::visit_literal_accessor(this, (*accessors.second).setter as *mut LiteralProperty, args.index(3));
            BytecodeArrayBuilder::call_runtime_with_args(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_literal(Self::builder(this), Smi::from_int(NONE as i32)),
                    args.index(4),
                ),
                FunctionId::DefineAccessorPropertyUnchecked,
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
                let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(this));
                let should_be_in_object_literal_scope =
                    Expression::is_concise_method_definition((*property).base.value())
                        || Expression::is_accessor_function_definition((*property).base.value());
                if ObjectLiteralProperty::is_prototype(property) {
                    // __proto__:null is handled by CreateObjectLiteral.
                    if ObjectLiteralProperty::is_null_prototype(property) {
                        break 'next;
                    }
                    let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
                    BytecodeArrayBuilder::move_register(Self::builder(this), literal, args.index(0));
                    MultipleEntryBlockContextScope::set_entered_if(object_literal_context_scope, false);
                    BytecodeArrayBuilder::set_expression_position(Self::builder(this), (*property).base.value());
                    Self::visit_for_register_value_with_destination(this, (*property).base.value(), args.index(1));
                    BytecodeArrayBuilder::call_runtime_with_args(
                        Self::builder(this),
                        FunctionId::InternalSetPrototype,
                        args,
                    );
                    break 'next;
                }
                match ObjectLiteralProperty::kind(property) {
                    ObjectLiteralPropertyKind::CONSTANT
                    | ObjectLiteralPropertyKind::COMPUTED
                    | ObjectLiteralPropertyKind::MATERIALIZED_LITERAL => {
                        // Computed property keys don't belong to the object literal scope (even
                        // if they're syntactically inside it).
                        if (*property).base.is_computed_name() {
                            MultipleEntryBlockContextScope::set_entered_if(object_literal_context_scope, false);
                        }
                        let key = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                        Self::build_load_property_key(this, property as *mut LiteralProperty, key);
                        MultipleEntryBlockContextScope::set_entered_if(
                            object_literal_context_scope,
                            should_be_in_object_literal_scope,
                        );
                        BytecodeArrayBuilder::set_expression_position(Self::builder(this), (*property).base.value());
                        let mut data_property_flags = <Flags<DefineKeyedOwnPropertyInLiteralFlag, i32>>::from_flag_define_keyed_own_property_in_literal_flag(DefineKeyedOwnPropertyInLiteralFlag::NoFlags);
                        if LiteralProperty::needs_set_function_name(property as *const LiteralProperty) {
                            // Static class fields require the name property to be set on
                            // the class, meaning we can't wait until the
                            // define_keyed_own_property_in_literal call later to set the name.
                            if (*(*property).base.value()).base.is_class_literal()
                                && !ClassLiteral::static_initializer(AstNode::as_class_literal(
                                    (*property).base.value() as *mut AstNode,
                                ))
                                .is_null()
                            {
                                Self::visit_class_literal_with_name(
                                    this,
                                    AstNode::as_class_literal((*property).base.value() as *mut AstNode),
                                    key,
                                );
                            } else {
                                <Flags<DefineKeyedOwnPropertyInLiteralFlag, i32>>::bitor_assign(
                                    &raw mut data_property_flags,
                                    DefineKeyedOwnPropertyInLiteralFlag::SetFunctionName,
                                );
                                Self::visit_for_accumulator_value(this, (*property).base.value());
                            }
                        } else {
                            Self::visit_for_accumulator_value(this, (*property).base.value());
                        }
                        let slot = FeedbackVectorSpec::add_define_keyed_own_property_in_literal_ic_slot(
                            Self::feedback_spec(this),
                        );
                        BytecodeArrayBuilder::define_keyed_own_property_in_literal(
                            Self::builder(this),
                            literal,
                            key,
                            data_property_flags,
                            Self::feedback_index(this, slot),
                        );
                    }
                    ObjectLiteralPropertyKind::GETTER | ObjectLiteralPropertyKind::SETTER => {
                        // Computed property keys don't belong to the object literal scope (even
                        // if they're syntactically inside it).
                        if (*property).base.is_computed_name() {
                            MultipleEntryBlockContextScope::set_entered_if(object_literal_context_scope, false);
                        }
                        let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 4);
                        BytecodeArrayBuilder::move_register(Self::builder(this), literal, args.index(0));
                        Self::build_load_property_key(this, property as *mut LiteralProperty, args.index(1));
                        MultipleEntryBlockContextScope::set_entered_if(object_literal_context_scope, true);
                        BytecodeArrayBuilder::set_expression_position(Self::builder(this), (*property).base.value());
                        Self::visit_for_register_value_with_destination(this, (*property).base.value(), args.index(2));
                        BytecodeArrayBuilder::store_accumulator_in_register(
                            BytecodeArrayBuilder::load_literal(Self::builder(this), Smi::from_int(NONE as i32)),
                            args.index(3),
                        );
                        let function_id: FunctionId =
                            if matches!(ObjectLiteralProperty::kind(property), ObjectLiteralPropertyKind::GETTER) {
                                FunctionId::DefineGetterPropertyUnchecked
                            } else {
                                FunctionId::DefineSetterPropertyUnchecked
                            };
                        BytecodeArrayBuilder::call_runtime_with_args(Self::builder(this), function_id, args);
                    }
                    ObjectLiteralPropertyKind::SPREAD => {
                        // TODO(olivf, chrome:1204540) This can be slower than the Babel
                        // translation. Should we compile this to a copying loop in bytecode?
                        let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
                        BytecodeArrayBuilder::move_register(Self::builder(this), literal, args.index(0));
                        BytecodeArrayBuilder::set_expression_position(Self::builder(this), (*property).base.value());
                        MultipleEntryBlockContextScope::set_entered_if(object_literal_context_scope, false);
                        Self::visit_for_register_value_with_destination(this, (*property).base.value(), args.index(1));
                        BytecodeArrayBuilder::call_runtime_with_args(
                            Self::builder(this),
                            FunctionId::InlineCopyDataProperties,
                            args,
                        );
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
            MultipleEntryBlockContextScope::set_entered_if(object_literal_context_scope, true);
            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), literal);
            Self::build_variable_assignment(
                this,
                home_object,
                TokenValue::Init,
                HoleCheckMode::Elided,
                LookupHoistingMode::Normal,
            );
        }
        // Make sure to exit the scope before materialising the value into the
        // accumulator, to prevent the context scope from clobbering it.
        MultipleEntryBlockContextScope::set_entered_if(object_literal_context_scope, false);
        BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), literal);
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
        this: *mut Self,
        iterator: BytecodeGeneratorIteratorRecord,
        array: Register,
        index: Register,
        value: Register,
        next_value_slot: FeedbackSlot,
        next_done_slot: FeedbackSlot,
        element_slot: FeedbackSlot,
    ) {
        rt::object!(
            loop_builder = LoopBuilder::construct(
                Self::builder(this),
                std::ptr::null_mut::<BlockCoverageBuilder>(),
                std::ptr::null_mut::<AstNode>(),
                Self::feedback_spec(this)
            )
        );
        rt::object!(loop_scope = BytecodeGeneratorLoopScope::construct(this, loop_builder));
        // Call the iterator's .next() method. Break from the loop if the `done`
        // property is truthy, otherwise load the value from the iterator result and
        // append the argument.
        Self::build_iterator_next(this, &raw const iterator, value);
        BytecodeArrayBuilder::load_named_property(
            Self::builder(this),
            value,
            AstStringConstants::done_string(Self::ast_string_constants(this)),
            Self::feedback_index(this, FeedbackVectorSpec::add_load_ic_slot(Self::feedback_spec(this))),
        );
        BreakableControlFlowBuilder::break_if_true(
            loop_builder as *mut BreakableControlFlowBuilder,
            ToBooleanMode::ConvertToBoolean,
        );
        LoopBuilder::loop_body(loop_builder);
        // value = value.value
        // array[index] = value
        // index++
        BytecodeArrayBuilder::store_accumulator_in_register(
            BytecodeArrayBuilder::unary_operation(
                BytecodeArrayBuilder::load_accumulator_with_register(
                    BytecodeArrayBuilder::store_in_array_literal(
                        BytecodeArrayBuilder::load_named_property(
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
                TokenValue::Inc,
                FEEDBACK_IS_EMBEDDED,
            ),
            index,
        );
        LoopBuilder::bind_continue_target(loop_builder);
    }

    /// Create Array literals. |expr| can be nullptr, but if provided,
    /// a boilerplate will be used to create an initial array for elements
    /// before the first spread.
    pub unsafe fn build_create_array_literal(
        this: *mut Self,
        elements: *const ZoneList<*mut Expression>,
        expr: *mut ArrayLiteral,
    ) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
        // Make this the first register allocated so that it has a chance of aliasing
        // the next register allocated after returning from this function.
        let array = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        let index = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        let mut element_slot =
            SharedFeedbackSlot::new(Self::feedback_spec(this), FeedbackSlotKind::StoreInArrayLiteral);
        let mut current = ZoneList::<*mut Expression>::begin_const(elements);
        let end = ZoneList::<*mut Expression>::end_const(elements);
        let is_empty = ZoneList::<*mut Expression>::is_empty(elements);
        if !is_empty && (**current).base.is_spread() {
            // If we have a leading spread, use create_array_from_iterable to create
            // an array from it and then add the remaining components to that array.
            Self::visit_for_accumulator_value(this, *current);
            BytecodeArrayBuilder::set_expression_position(
                Self::builder(this),
                Spread::expression(AstNode::as_spread(*current as *mut AstNode)),
            );
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::create_array_from_iterable(Self::builder(this)),
                array,
            );
            current = current.add(1);
            if current != end {
                // If there are remaining elements, prepare the index register that is
                // used for adding those elements. The next index is the length of the
                // newly created array.
                let length = AstStringConstants::length_string(Self::ast_string_constants(this));
                let length_load_slot =
                    Self::feedback_index(this, FeedbackVectorSpec::add_load_ic_slot(Self::feedback_spec(this)));
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_named_property(Self::builder(this), array, length, length_load_slot),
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
                array_literal_builder = ArrayLiteral::builder_mut(expr);
            } else {
                // get first_spread_index
                let mut first_spread_index: i32 = -1;
                let mut iter = ZoneList::<*mut Expression>::begin_const(elements);
                while iter != ZoneList::<*mut Expression>::end_const(elements) {
                    if (**iter).base.is_spread() {
                        first_spread_index =
                            rt::ptr_diff(iter, ZoneList::<*mut Expression>::begin_const(elements)) as i32;
                        break;
                    }
                    iter = iter.add(1);
                }
                array_literal_builder = Zone::make::<ArrayLiteralBoilerplateBuilder>(
                    Self::zone(this),
                    ArrayLiteralBoilerplateBuilder::new(elements, first_spread_index),
                );
                ArrayLiteralBoilerplateBuilder::init_depth_and_flags(array_literal_builder);
            }
            let flags = CreateArrayLiteralFlags::encode(
                ArrayLiteralBoilerplateBuilder::is_fast_cloning_supported(array_literal_builder),
                ArrayLiteralBoilerplateBuilder::compute_flags(array_literal_builder),
            );
            if is_empty {
                // Empty array literal fast-path.
                let literal_index =
                    Self::feedback_index(this, FeedbackVectorSpec::add_literal_slot(Self::feedback_spec(this)));
                BytecodeArrayBuilder::create_empty_array_literal(Self::builder(this), literal_index);
            } else {
                // Create array literal from boilerplate.
                let entry = BytecodeArrayBuilder::allocate_deferred_constant_pool_entry(Self::builder(this));
                ZoneVectorArrayLiteralBoilerplateBuilder::push_back_move_3(
                    &raw mut (*this).array_literals,
                    &mut make_pair::<*mut ArrayLiteralBoilerplateBuilder, usize>(array_literal_builder, entry),
                );
                let literal_index =
                    Self::feedback_index(this, FeedbackVectorSpec::add_literal_slot(Self::feedback_spec(this)));
                BytecodeArrayBuilder::create_array_literal(Self::builder(this), entry, literal_index, flags as i32);
            }
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), array);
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
                    if Expression::is_compile_time_value(subexpr) {
                        break 'next;
                    }
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::load_literal(Self::builder(this), Smi::from_int(array_index)),
                        index,
                    );
                    Self::visit_for_accumulator_value(this, subexpr);
                    BytecodeArrayBuilder::store_in_array_literal(
                        Self::builder(this),
                        array,
                        index,
                        Self::feedback_index(this, SharedFeedbackSlot::get(&raw mut element_slot)),
                    );
                }
                current = current.add(1);
                array_index = array_index.wrapping_add(1);
            }
            if current != end {
                // If there are remaining elements, prepare the index register
                // to store the next element, which comes from the first spread.
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_literal(Self::builder(this), Smi::from_int(array_index)),
                    index,
                );
            }
        }
        // Now build insertions for the remaining elements from current to end.
        let mut length_slot = SharedFeedbackSlot::new(
            Self::feedback_spec(this),
            FeedbackVectorSpec::get_store_ic_slot(Self::feedback_spec(this), LanguageMode::Strict),
        );
        while current != end {
            let subexpr = *current;
            if (*subexpr).base.is_spread() {
                let _scope = rt::scoped(RegisterAllocationScope::new(this));
                BytecodeArrayBuilder::set_expression_position(
                    Self::builder(this),
                    Spread::expression(AstNode::as_spread(subexpr as *mut AstNode)),
                );
                Self::visit_for_accumulator_value(
                    this,
                    Spread::expression(AstNode::as_spread(subexpr as *mut AstNode)),
                );
                BytecodeArrayBuilder::set_expression_position(
                    Self::builder(this),
                    Spread::expression(AstNode::as_spread(subexpr as *mut AstNode)),
                );
                let iterator = Self::build_get_iterator_record(this, IteratorType::Normal);
                let value = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                let next_value_load_slot = FeedbackVectorSpec::add_load_ic_slot(Self::feedback_spec(this));
                let next_done_load_slot = FeedbackVectorSpec::add_load_ic_slot(Self::feedback_spec(this));
                let real_element_slot = SharedFeedbackSlot::get(&raw mut element_slot);
                Self::build_fill_array_with_iterator(
                    this,
                    iterator,
                    array,
                    index,
                    value,
                    next_value_load_slot,
                    next_done_load_slot,
                    real_element_slot,
                );
            } else if !Expression::is_the_hole_literal(subexpr) {
                // literal[index++] = subexpr
                Self::visit_for_accumulator_value(this, subexpr);
                BytecodeArrayBuilder::load_accumulator_with_register(
                    BytecodeArrayBuilder::store_in_array_literal(
                        Self::builder(this),
                        array,
                        index,
                        Self::feedback_index(this, SharedFeedbackSlot::get(&raw mut element_slot)),
                    ),
                    index,
                );
                // Only increase the index if we are not the last element.
                if current.add(1) != end {
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::unary_operation(
                            Self::builder(this),
                            TokenValue::Inc,
                            FEEDBACK_IS_EMBEDDED,
                        ),
                        index,
                    );
                }
            } else {
                // literal.length = ++index
                // length_slot is only used when there are holes.
                let length = AstStringConstants::length_string(Self::ast_string_constants(this));
                BytecodeArrayBuilder::set_named_property_ast_raw_string(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::unary_operation(
                            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), index),
                            TokenValue::Inc,
                            FEEDBACK_IS_EMBEDDED,
                        ),
                        index,
                    ),
                    array,
                    length,
                    Self::feedback_index(this, SharedFeedbackSlot::get(&raw mut length_slot)),
                    LanguageMode::Strict,
                );
            }
            current = current.add(1);
        }
        BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), array);
    }

    pub unsafe fn visit_array_literal(this: *mut Self, expr: *mut ArrayLiteral) {
        ArrayLiteralBoilerplateBuilder::init_depth_and_flags(ArrayLiteral::builder_mut(expr));
        Self::build_create_array_literal(this, ArrayLiteral::values(expr), expr);
    }

    pub unsafe fn visit_variable_proxy(this: *mut Self, proxy: *mut VariableProxy) {
        BytecodeArrayBuilder::set_expression_position(Self::builder(this), proxy as *mut Expression);
        Self::build_variable_load(
            this,
            VariableProxy::var(proxy),
            VariableProxy::hole_check_mode(proxy),
            TypeofMode::NotInside,
        );
    }

    pub unsafe fn is_variable_in_register(this: *mut Self, var: *mut Variable, reg: Register) -> bool {
        let optimizer = BytecodeArrayBuilder::get_register_optimizer(Self::builder(this));
        if !optimizer.is_null() {
            return BytecodeRegisterOptimizer::is_variable_in_register(optimizer, var, reg);
        }
        false
    }

    pub unsafe fn set_variable_in_register(this: *mut Self, var: *mut Variable, reg: Register) {
        let optimizer = BytecodeArrayBuilder::get_register_optimizer(Self::builder(this));
        if !optimizer.is_null() {
            BytecodeRegisterOptimizer::set_variable_in_register(optimizer, var, reg);
        }
    }

    pub unsafe fn get_potential_variable_in_accumulator(this: *mut Self) -> *mut Variable {
        let optimizer = BytecodeArrayBuilder::get_register_optimizer(Self::builder(this));
        if !optimizer.is_null() {
            return BytecodeRegisterOptimizer::get_potential_variable_in_accumulator(optimizer);
        }
        std::ptr::null_mut::<Variable>()
    }

    pub unsafe fn build_variable_load(
        this: *mut Self,
        variable: *mut Variable,
        hole_check_mode: HoleCheckMode,
        typeof_mode: TypeofMode,
    ) {
        match Variable::location(variable) {
            VariableLocation::LOCAL => {
                let source = BytecodeArrayBuilder::local(Self::builder(this), Variable::index(variable));
                // We need to load the variable into the accumulator, even when in a
                // VisitForRegisterScope, in order to avoid register aliasing if
                // subsequent expressions assign to the same variable.
                BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), source);
                if Self::variable_needs_hole_check_in_current_block(this, variable, hole_check_mode) {
                    Self::build_throw_if_tdz_hole(this, variable);
                }
            }
            VariableLocation::PARAMETER => {
                let source: Register = if Variable::is_receiver(variable) {
                    BytecodeArrayBuilder::receiver(Self::builder(this))
                } else {
                    BytecodeArrayBuilder::parameter(Self::builder(this), Variable::index(variable))
                };
                // We need to load the variable into the accumulator, even when in a
                // VisitForRegisterScope, in order to avoid register aliasing if
                // subsequent expressions assign to the same variable.
                BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), source);
                if Self::variable_needs_hole_check_in_current_block(this, variable, hole_check_mode) {
                    Self::build_throw_if_tdz_hole(this, variable);
                }
            }
            VariableLocation::UNALLOCATED => {
                // The global identifier "undefined" is immutable. Everything
                // else could be reassigned. For performance, we do a pointer comparison
                // rather than checking if the raw_name is really "undefined".
                if Variable::raw_name(variable)
                    == AstStringConstants::undefined_string(Self::ast_string_constants(this))
                {
                    BytecodeArrayBuilder::load_undefined(Self::builder(this));
                } else {
                    let slot = Self::get_cached_load_global_ic_slot(this, typeof_mode, variable);
                    BytecodeArrayBuilder::load_global(
                        Self::builder(this),
                        Variable::raw_name(variable),
                        Self::feedback_index(this, slot),
                        typeof_mode,
                    );
                }
            }
            VariableLocation::CONTEXT => {
                let mut depth = BytecodeGeneratorContextScope::context_chain_depth(
                    Self::execution_context(this),
                    Variable::scope(variable),
                );
                let context = BytecodeGeneratorContextScope::previous(Self::execution_context(this), depth);
                let context_reg: Register;
                if !context.is_null() {
                    context_reg = BytecodeGeneratorContextScope::reg(context);
                    depth = 0;
                } else {
                    context_reg = BytecodeGeneratorContextScope::reg(Self::execution_context(this));
                }
                let is_immutable = matches!(Variable::maybe_assigned(variable), MaybeAssignedFlag::NotAssigned);
                let acc = Register::virtual_accumulator();
                if is_immutable && Self::is_variable_in_register(this, variable, acc) {
                    return;
                }
                BytecodeArrayBuilder::load_context_slot(Self::builder(this), context_reg, variable, depth);
                if Self::variable_needs_hole_check_in_current_block(this, variable, hole_check_mode) {
                    Self::build_throw_if_tdz_hole(this, variable);
                }
                if is_immutable {
                    Self::set_variable_in_register(this, variable, acc);
                }
            }
            VariableLocation::LOOKUP => {
                match Variable::mode(variable) {
                    VariableMode::DynamicLocal => {
                        let local_variable = Variable::local_if_not_shadowed(variable);
                        let mut depth = BytecodeGeneratorContextScope::context_chain_depth(
                            Self::execution_context(this),
                            Variable::scope(local_variable),
                        );
                        let context_mode: ContextMode = if Scope::has_context_cells(Variable::scope(local_variable)) {
                            ContextMode::HasContextCells
                        } else {
                            ContextMode::NoContextCells
                        };
                        BytecodeArrayBuilder::load_lookup_context_slot(
                            Self::builder(this),
                            Variable::raw_name(variable),
                            typeof_mode,
                            context_mode,
                            Variable::index(local_variable),
                            depth,
                        );
                        if Self::variable_needs_hole_check_in_current_block(this, local_variable, hole_check_mode) {
                            Self::build_throw_if_tdz_hole(this, local_variable);
                        }
                    }
                    VariableMode::DynamicGlobal => {
                        let mut depth =
                            Scope::context_chain_length_until_outermost_sloppy_eval(Self::current_scope(this));
                        // TODO(1008414): Add back caching here when bug is fixed properly.
                        let slot = FeedbackVectorSpec::add_load_global_ic_slot(Self::feedback_spec(this), typeof_mode);
                        BytecodeArrayBuilder::load_lookup_global_slot(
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
                        // lookup will be done in %has_private_member(), %set_private_member(),
                        // and %get_private_member() calls, not here.
                        BytecodeArrayBuilder::load_lookup_slot(
                            Self::builder(this),
                            Variable::raw_name(variable),
                            typeof_mode,
                        );
                    }
                }
            }
            VariableLocation::MODULE => {
                let mut depth = BytecodeGeneratorContextScope::context_chain_depth(
                    Self::execution_context(this),
                    Variable::scope(variable),
                );
                BytecodeArrayBuilder::load_module_variable(Self::builder(this), Variable::index(variable), depth);
                if Self::variable_needs_hole_check_in_current_block(this, variable, hole_check_mode) {
                    Self::build_throw_if_tdz_hole(this, variable);
                }
            }
            VariableLocation::REPL_GLOBAL => {
                let slot = Self::get_cached_load_global_ic_slot(this, typeof_mode, variable);
                BytecodeArrayBuilder::load_global(
                    Self::builder(this),
                    Variable::raw_name(variable),
                    Self::feedback_index(this, slot),
                    typeof_mode,
                );
            }
        }
    }

    pub unsafe fn build_variable_load_for_accumulator_value(
        this: *mut Self,
        variable: *mut Variable,
        hole_check_mode: HoleCheckMode,
        typeof_mode: TypeofMode,
    ) {
        rt::object!(accumulator_result = ValueResultScope::construct(this));
        Self::build_variable_load(this, variable, hole_check_mode, typeof_mode);
    }

    pub unsafe fn build_return(this: *mut Self, source_position: i32) {
        if (*V8_FLAGS.p()).trace.to_bool() {
            let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
            let result = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            // Runtime returns {result} value, preserving accumulator.
            BytecodeArrayBuilder::call_runtime_with_arg(
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), result),
                FunctionId::TraceExit,
                result,
            );
        }
        BytecodeArrayBuilder::set_statement_position_i32(Self::builder(this), source_position, true);
        BytecodeArrayBuilder::return_(Self::builder(this));
    }

    pub unsafe fn build_async_return(this: *mut Self, source_position: i32) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
        if is_async_generator_function(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(this)))) {
            let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 3);
            // generator
            // value
            // done
            BytecodeArrayBuilder::call_runtime_with_args(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_true(BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::move_register(
                            Self::builder(this),
                            Self::generator_object(this),
                            args.index(0),
                        ),
                        args.index(1),
                    )),
                    args.index(2),
                ),
                FunctionId::InlineAsyncGeneratorResolve,
                args,
            );
        } else {
            let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
            // generator
            // value
            BytecodeArrayBuilder::call_runtime_with_args(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::move_register(
                        Self::builder(this),
                        Self::generator_object(this),
                        args.index(0),
                    ),
                    args.index(1),
                ),
                FunctionId::InlineAsyncFunctionResolve,
                args,
            );
        }
        Self::build_return(this, source_position);
    }

    pub unsafe fn build_re_throw(this: *mut Self) { BytecodeArrayBuilder::re_throw(Self::builder(this)); }

    pub unsafe fn remember_hole_check_in_current_block(this: *mut Self, variable: *mut Variable) {
        if !(*V8_FLAGS.p()).ignition_elide_redundant_tdz_checks.to_bool() {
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
        Variable::remember_hole_check_in_bitmap(
            variable,
            &raw mut (*this).hole_check_bitmap,
            &raw mut (*this).vars_in_hole_check_bitmap,
        );
    }

    pub unsafe fn build_throw_if_tdz_hole(this: *mut Self, variable: *mut Variable) {
        if Variable::is_this(variable) {
            BytecodeArrayBuilder::throw_super_not_called_if_tdz_hole(Self::builder(this));
        } else {
            BytecodeArrayBuilder::throw_reference_error_if_tdz_hole(Self::builder(this), Variable::raw_name(variable));
        }
        Self::remember_hole_check_in_current_block(this, variable);
    }

    pub unsafe fn variable_needs_hole_check_in_current_block(
        this: *mut Self,
        variable: *mut Variable,
        hole_check_mode: HoleCheckMode,
    ) -> bool {
        matches!(hole_check_mode, HoleCheckMode::Required)
            && !Variable::has_remembered_hole_check(variable, (*this).hole_check_bitmap)
    }

    pub unsafe fn variable_needs_hole_check_in_current_block_for_assignment(
        this: *mut Self,
        variable: *mut Variable,
        op: TokenValue,
        hole_check_mode: HoleCheckMode,
    ) -> bool {
        Self::variable_needs_hole_check_in_current_block(this, variable, hole_check_mode)
            || (Variable::is_this(variable)
                && matches!(Variable::mode(variable), VariableMode::Const)
                && matches!(op, TokenValue::Init))
    }

    pub unsafe fn build_hole_check_for_variable_assignment(this: *mut Self, variable: *mut Variable, op: TokenValue) {
        if Variable::is_this(variable) {
            // Perform an initialization check for 'this'. 'this' variable is the
            // only variable able to trigger bind operations outside the TDZ
            // via 'super' calls.
            //
            // Do not remember the hole check because this bytecode throws if 'this' is
            // *not* the hole, i.e. the opposite of the TDZ hole check.
            BytecodeArrayBuilder::throw_super_already_called_if_not_tdz_hole(Self::builder(this));
        } else {
            // Perform an initialization check for let/const declared variables.
            // E.g. let x = (x = 20); is not allowed.
            Self::build_throw_if_tdz_hole(this, variable);
        }
    }

    pub unsafe fn add_disposable_value(this: *mut Self, mode: VariableMode) {
        if matches!(mode, VariableMode::Using) {
            let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
            BytecodeArrayBuilder::call_runtime_with_args(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::move_register(
                        Self::builder(this),
                        Self::current_disposables_stack(this),
                        args.index(0),
                    ),
                    args.index(1),
                ),
                FunctionId::AddDisposableValue,
                args,
            );
        } else if matches!(mode, VariableMode::AwaitUsing) {
            let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
            BytecodeArrayBuilder::call_runtime_with_args(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::move_register(
                        Self::builder(this),
                        Self::current_disposables_stack(this),
                        args.index(0),
                    ),
                    args.index(1),
                ),
                FunctionId::AddAsyncDisposableValue,
                args,
            );
        }
    }

    pub unsafe fn build_variable_assignment(
        this: *mut Self,
        variable: *mut Variable,
        op: TokenValue,
        hole_check_mode: HoleCheckMode,
        lookup_hoisting_mode: LookupHoistingMode,
    ) {
        let mode = Variable::mode(variable);
        let _assignment_register_scope = rt::scoped(RegisterAllocationScope::new(this));
        match Variable::location(variable) {
            VariableLocation::PARAMETER | VariableLocation::LOCAL => {
                let destination: Register = if matches!(Variable::location(variable), VariableLocation::PARAMETER) {
                    if Variable::is_receiver(variable) {
                        BytecodeArrayBuilder::receiver(Self::builder(this))
                    } else {
                        BytecodeArrayBuilder::parameter(Self::builder(this), Variable::index(variable))
                    }
                } else {
                    BytecodeArrayBuilder::local(Self::builder(this), Variable::index(variable))
                };
                if Self::variable_needs_hole_check_in_current_block_for_assignment(this, variable, op, hole_check_mode)
                {
                    // Load destination to check for hole.
                    let value_temp = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                    BytecodeArrayBuilder::load_accumulator_with_register(
                        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), value_temp),
                        destination,
                    );
                    Self::build_hole_check_for_variable_assignment(this, variable, op);
                    BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), value_temp);
                }
                if !matches!(mode, VariableMode::Const | VariableMode::Using | VariableMode::AwaitUsing)
                    || matches!(op, TokenValue::Init)
                {
                    if matches!(op, TokenValue::Init) {
                        if Variable::has_hole_check_use_in_same_closure_scope(variable) {
                            // After initializing a variable it won't be the hole anymore, so
                            // elide subsequent checks.
                            Self::remember_hole_check_in_current_block(this, variable);
                        }
                        Self::add_disposable_value(this, mode);
                    }
                    BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), destination);
                } else if Variable::throw_on_const_assignment(variable, Self::language_mode(this))
                    && matches!(mode, VariableMode::Const)
                {
                    BytecodeArrayBuilder::call_runtime(Self::builder(this), FunctionId::ThrowConstAssignError);
                } else if Variable::throw_on_const_assignment(variable, Self::language_mode(this))
                    && matches!(mode, VariableMode::Using)
                {
                    BytecodeArrayBuilder::call_runtime(Self::builder(this), FunctionId::ThrowUsingAssignError);
                } else if Variable::throw_on_const_assignment(variable, Self::language_mode(this))
                    && matches!(mode, VariableMode::AwaitUsing)
                {
                    BytecodeArrayBuilder::call_runtime(Self::builder(this), FunctionId::ThrowAwaitUsingAssignError);
                }
            }
            VariableLocation::UNALLOCATED => {
                Self::build_store_global(this, variable);
            }
            VariableLocation::CONTEXT => {
                let mut depth = BytecodeGeneratorContextScope::context_chain_depth(
                    Self::execution_context(this),
                    Variable::scope(variable),
                );
                let context = BytecodeGeneratorContextScope::previous(Self::execution_context(this), depth);
                let context_reg: Register;
                if !context.is_null() {
                    context_reg = BytecodeGeneratorContextScope::reg(context);
                    depth = 0;
                } else {
                    context_reg = BytecodeGeneratorContextScope::reg(Self::execution_context(this));
                }
                if Self::variable_needs_hole_check_in_current_block_for_assignment(this, variable, op, hole_check_mode)
                {
                    // Load destination to check for hole.
                    let value_temp = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                    BytecodeArrayBuilder::load_context_slot(
                        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), value_temp),
                        context_reg,
                        variable,
                        depth,
                    );
                    Self::build_hole_check_for_variable_assignment(this, variable, op);
                    BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), value_temp);
                }
                if !matches!(mode, VariableMode::Const | VariableMode::Using | VariableMode::AwaitUsing)
                    || matches!(op, TokenValue::Init)
                {
                    if matches!(op, TokenValue::Init) {
                        if Variable::has_hole_check_use_in_same_closure_scope(variable) {
                            // After initializing a variable it won't be the hole anymore, so
                            // elide subsequent checks.
                            Self::remember_hole_check_in_current_block(this, variable);
                        }
                        Self::add_disposable_value(this, mode);
                    }
                    BytecodeArrayBuilder::store_context_slot(Self::builder(this), context_reg, variable, depth);
                } else if Variable::throw_on_const_assignment(variable, Self::language_mode(this)) {
                    if matches!(mode, VariableMode::Using) {
                        BytecodeArrayBuilder::call_runtime(Self::builder(this), FunctionId::ThrowUsingAssignError);
                    } else if matches!(mode, VariableMode::AwaitUsing) {
                        BytecodeArrayBuilder::call_runtime(Self::builder(this), FunctionId::ThrowAwaitUsingAssignError);
                    } else {
                        BytecodeArrayBuilder::call_runtime(Self::builder(this), FunctionId::ThrowConstAssignError);
                    }
                }
            }
            VariableLocation::LOOKUP => {
                BytecodeArrayBuilder::store_lookup_slot(
                    Self::builder(this),
                    Variable::raw_name(variable),
                    Self::language_mode(this),
                    lookup_hoisting_mode,
                );
            }
            VariableLocation::MODULE => 'switch: {
                if is_immutable_lexical_variable_mode(mode) && !matches!(op, TokenValue::Init) {
                    if matches!(mode, VariableMode::Using) {
                        BytecodeArrayBuilder::call_runtime(Self::builder(this), FunctionId::ThrowUsingAssignError);
                    } else if matches!(mode, VariableMode::AwaitUsing) {
                        BytecodeArrayBuilder::call_runtime(Self::builder(this), FunctionId::ThrowAwaitUsingAssignError);
                    } else {
                        BytecodeArrayBuilder::call_runtime(Self::builder(this), FunctionId::ThrowConstAssignError);
                    }
                    break 'switch;
                }
                // If we don't throw above, we know that we're dealing with an
                // export because imports are const and we do not generate initializing
                // assignments for them.
                let mut depth = BytecodeGeneratorContextScope::context_chain_depth(
                    Self::execution_context(this),
                    Variable::scope(variable),
                );
                if Self::variable_needs_hole_check_in_current_block_for_assignment(this, variable, op, hole_check_mode)
                {
                    let value_temp = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                    BytecodeArrayBuilder::load_module_variable(
                        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), value_temp),
                        Variable::index(variable),
                        depth,
                    );
                    Self::build_hole_check_for_variable_assignment(this, variable, op);
                    BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), value_temp);
                }
                if matches!(op, TokenValue::Init) {
                    if Variable::has_hole_check_use_in_same_closure_scope(variable) {
                        // After initializing a variable it won't be the hole anymore, so
                        // elide subsequent checks.
                        Self::remember_hole_check_in_current_block(this, variable);
                    }
                    Self::add_disposable_value(this, mode);
                }
                BytecodeArrayBuilder::store_module_variable(Self::builder(this), Variable::index(variable), depth);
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
                if matches!(op, TokenValue::Init) {
                    let store_args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::load_literal_ast_raw_string(
                            BytecodeArrayBuilder::store_accumulator_in_register(
                                Self::builder(this),
                                store_args.index(1),
                            ),
                            Variable::raw_name(variable),
                        ),
                        store_args.index(0),
                    );
                    BytecodeArrayBuilder::call_runtime_with_args(
                        Self::builder(this),
                        FunctionId::StoreGlobalNoHoleCheckForReplLetOrConst,
                        store_args,
                    );
                } else if matches!(mode, VariableMode::Const) {
                    BytecodeArrayBuilder::call_runtime(Self::builder(this), FunctionId::ThrowConstAssignError);
                } else if matches!(mode, VariableMode::Using) {
                    BytecodeArrayBuilder::call_runtime(Self::builder(this), FunctionId::ThrowUsingAssignError);
                } else if matches!(mode, VariableMode::AwaitUsing) {
                    BytecodeArrayBuilder::call_runtime(Self::builder(this), FunctionId::ThrowAwaitUsingAssignError);
                } else {
                    Self::build_store_global(this, variable);
                }
            }
        }
    }

    pub unsafe fn build_load_named_property(
        this: *mut Self,
        object_expr: *const Expression,
        object: Register,
        name: *const AstRawString,
    ) {
        let slot = Self::get_cached_load_ic_slot(this, object_expr, name);
        BytecodeArrayBuilder::load_named_property(Self::builder(this), object, name, Self::feedback_index(this, slot));
    }

    pub unsafe fn build_set_named_property(
        this: *mut Self,
        object_expr: *const Expression,
        object: Register,
        name: *const AstRawString,
    ) {
        let mut value = Register::new(Register::INVALID_INDEX);
        if !ExpressionResultScope::is_effect(Self::execution_result(this)) {
            value = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), value);
        }
        let slot = Self::get_cached_store_ic_slot(this, object_expr, name);
        BytecodeArrayBuilder::set_named_property_ast_raw_string(
            Self::builder(this),
            object,
            name,
            Self::feedback_index(this, slot),
            Self::language_mode(this),
        );
        if !ExpressionResultScope::is_effect(Self::execution_result(this)) {
            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), value);
        }
    }

    pub unsafe fn build_store_global(this: *mut Self, variable: *mut Variable) {
        let mut value = Register::new(Register::INVALID_INDEX);
        if !ExpressionResultScope::is_effect(Self::execution_result(this)) {
            value = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), value);
        }
        let slot = Self::get_cached_store_global_ic_slot(this, Self::language_mode(this), variable);
        BytecodeArrayBuilder::store_global(
            Self::builder(this),
            Variable::raw_name(variable),
            Self::feedback_index(this, slot),
        );
        if !ExpressionResultScope::is_effect(Self::execution_result(this)) {
            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), value);
        }
    }

    pub unsafe fn build_load_keyed_property(this: *mut Self, object: Register, slot: FeedbackSlot) {
        if (*V8_FLAGS.p()).enable_enumerated_keyed_access_bytecode.to_bool()
            && !Self::current_for_in_scope(this).is_null()
        {
            let key = Self::get_potential_variable_in_accumulator(this);
            if !key.is_null() {
                let scope = ForInScope::get_for_in_scope(Self::current_for_in_scope(this), key);
                if !scope.is_null() {
                    let enum_index = ForInScope::enum_index(scope);
                    let cache_type = ForInScope::cache_type(scope);
                    BytecodeArrayBuilder::load_enumerated_keyed_property(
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
        BytecodeArrayBuilder::load_keyed_property(Self::builder(this), object, Self::feedback_index(this, slot));
    }
}

impl AssignmentLhsData {
    pub unsafe fn non_property(expr: *mut Expression) -> Self {
        Self::new(
            AssignType::NON_PROPERTY,
            expr,
            RegisterList::new(),
            Register::new(Register::INVALID_INDEX),
            Register::new(Register::INVALID_INDEX),
            std::ptr::null_mut::<Expression>(),
            std::ptr::null::<AstRawString>(),
            false,
            0,
            0,
        )
    }

    pub unsafe fn named_property(object_expr: *mut Expression, object: Register, name: *const AstRawString) -> Self {
        Self::new(
            AssignType::NAMED_PROPERTY,
            std::ptr::null_mut::<Expression>(),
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

    pub unsafe fn named_super_property(super_property_args: RegisterList) -> Self {
        Self::new(
            AssignType::NAMED_SUPER_PROPERTY,
            std::ptr::null_mut::<Expression>(),
            super_property_args,
            Register::new(Register::INVALID_INDEX),
            Register::new(Register::INVALID_INDEX),
            std::ptr::null_mut::<Expression>(),
            std::ptr::null::<AstRawString>(),
            false,
            0,
            0,
        )
    }

    pub unsafe fn private_method_or_accessor(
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

    pub unsafe fn private_debug_evaluate(type_: AssignType, property: *mut Property, object: Register) -> Self {
        Self::new(
            type_,
            property as *mut Expression,
            RegisterList::new(),
            object,
            Register::new(Register::INVALID_INDEX),
            std::ptr::null_mut::<Expression>(),
            std::ptr::null::<AstRawString>(),
            false,
            0,
            0,
        )
    }

    pub unsafe fn keyed_super_property(super_property_args: RegisterList) -> Self {
        Self::new(
            AssignType::KEYED_SUPER_PROPERTY,
            std::ptr::null_mut::<Expression>(),
            super_property_args,
            Register::new(Register::INVALID_INDEX),
            Register::new(Register::INVALID_INDEX),
            std::ptr::null_mut::<Expression>(),
            std::ptr::null::<AstRawString>(),
            false,
            0,
            0,
        )
    }

    pub unsafe fn private_field(object: Register, slot_index: i32, depth: i32) -> Self {
        // Changed from AstRawString*
        Self::new(
            AssignType::KEYED_PROPERTY,
            std::ptr::null_mut::<Expression>(),
            RegisterList::new(),
            object,
            Register::new(Register::INVALID_INDEX),
            std::ptr::null_mut::<Expression>(),
            std::ptr::null::<AstRawString>(),
            true,
            slot_index,
            depth,
        )
    }
}

impl BytecodeGenerator {
    pub unsafe fn prepare_assignment_lhs(
        this: *mut Self,
        lhs: *mut Expression,
        accumulator_preserving_mode: AccumulatorPreservingMode,
    ) -> AssignmentLhsData {
        // Left-hand side can only be a property, a global or a variable slot.
        let property = AstNode::as_property(lhs as *mut AstNode);
        let assign_type = Property::get_assign_type(property);
        // Evaluate LHS expression.
        match assign_type {
            AssignType::NON_PROPERTY => AssignmentLhsData::non_property(lhs),
            AssignType::NAMED_PROPERTY => {
                let _scope = rt::scoped(AccumulatorPreservingScope::new(this, accumulator_preserving_mode));
                let object = Self::visit_for_register_value(this, Property::obj(property));
                let name = Literal::as_raw_property_name(AstNode::as_literal(Property::key(property) as *mut AstNode));
                AssignmentLhsData::named_property(Property::obj(property), object, name)
            }
            AssignType::KEYED_PROPERTY => {
                let _scope = rt::scoped(AccumulatorPreservingScope::new(this, accumulator_preserving_mode));
                let object = Self::visit_for_register_value(this, Property::obj(property));
                if (*V8_FLAGS.p()).private_field_bytecodes.to_bool() && Property::is_private_reference(property) {
                    let var = VariableProxy::var(AstNode::as_variable_proxy(Property::key(property) as *mut AstNode));
                    let depth = BytecodeGeneratorContextScope::context_chain_depth(
                        Self::execution_context(this),
                        Variable::scope(var),
                    );
                    return AssignmentLhsData::private_field(object, Variable::index(var), depth);
                }
                let key = Self::visit_for_register_value(this, Property::key(property));
                AssignmentLhsData::keyed_property(object, key)
            }
            AssignType::PRIVATE_METHOD
            | AssignType::PRIVATE_GETTER_ONLY
            | AssignType::PRIVATE_SETTER_ONLY
            | AssignType::PRIVATE_GETTER_AND_SETTER => {
                let _scope = rt::scoped(AccumulatorPreservingScope::new(this, accumulator_preserving_mode));
                let object = Self::visit_for_register_value(this, Property::obj(property));
                let key = Self::visit_for_register_value(this, Property::key(property));
                AssignmentLhsData::private_method_or_accessor(assign_type, property, object, key)
            }
            AssignType::PRIVATE_DEBUG_DYNAMIC => {
                let _scope = rt::scoped(AccumulatorPreservingScope::new(this, accumulator_preserving_mode));
                let object = Self::visit_for_register_value(this, Property::obj(property));
                // Do not visit the key here, instead we will look them up at run time.
                AssignmentLhsData::private_debug_evaluate(assign_type, property, object)
            }
            AssignType::NAMED_SUPER_PROPERTY => {
                let _scope = rt::scoped(AccumulatorPreservingScope::new(this, accumulator_preserving_mode));
                let super_property_args =
                    BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 4);
                Self::build_this_variable_load(this);
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), super_property_args.index(0));
                Self::build_variable_load(
                    this,
                    VariableProxy::var(
                        (*AstNode::as_super_property_reference(Property::obj(property) as *mut AstNode)).home_object(),
                    ),
                    HoleCheckMode::Elided,
                    TypeofMode::NotInside,
                );
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), super_property_args.index(1));
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_literal_ast_raw_string(
                        Self::builder(this),
                        Literal::as_raw_property_name(AstNode::as_literal(Property::key(property) as *mut AstNode)),
                    ),
                    super_property_args.index(2),
                );
                AssignmentLhsData::named_super_property(super_property_args)
            }
            AssignType::KEYED_SUPER_PROPERTY => {
                let _scope = rt::scoped(AccumulatorPreservingScope::new(this, accumulator_preserving_mode));
                let super_property_args =
                    BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 4);
                Self::build_this_variable_load(this);
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), super_property_args.index(0));
                Self::build_variable_load(
                    this,
                    VariableProxy::var(
                        (*AstNode::as_super_property_reference(Property::obj(property) as *mut AstNode)).home_object(),
                    ),
                    HoleCheckMode::Elided,
                    TypeofMode::NotInside,
                );
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), super_property_args.index(1));
                Self::visit_for_register_value_with_destination(
                    this,
                    Property::key(property),
                    super_property_args.index(2),
                );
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
        this: *mut Self,
        mut iterator: BytecodeGeneratorIteratorRecord,
        done: Register,
        mut iteration_continuation_token: Register,
    ) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
        rt::object!(iterator_is_done = BytecodeLabels::construct(Self::zone(this)));
        // if (!done) {
        BytecodeArrayBuilder::jump_if_true(
            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), done),
            ToBooleanMode::ConvertToBoolean,
            BytecodeLabels::make(iterator_is_done),
        );
        {
            let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(this));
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
            Self::build_try_catch::<
                BytecodeGeneratorBuildFinalizeIterationClosure,
                BytecodeGeneratorBuildFinalizeIterationClosure_2,
            >(
                this,
                BytecodeGeneratorBuildFinalizeIterationClosure {
                    this_: this,
                    iterator: &raw mut iterator,
                    iterator_is_done,
                },
                BytecodeGeneratorBuildFinalizeIterationClosure_2 {
                    this_: this,
                    iteration_continuation_token: &raw mut iteration_continuation_token,
                },
                Self::catch_prediction(this),
                std::ptr::null_mut::<TryCatchStatement>(),
            );
        }
        BytecodeLabels::bind(iterator_is_done, Self::builder(this));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorBuildFinalizeIterationClosure {
    pub this_: *mut BytecodeGenerator,
    pub iterator: *mut BytecodeGeneratorIteratorRecord,
    pub iterator_is_done: *mut BytecodeLabels,
}

impl BytecodeGeneratorBuildFinalizeIterationClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let method = BytecodeRegisterAllocator::new_register(BytecodeGenerator::register_allocator((*this).this_));
        BytecodeArrayBuilder::store_accumulator_in_register(
            BytecodeArrayBuilder::jump_if_undefined_or_null(
                BytecodeArrayBuilder::load_named_property(
                    BytecodeGenerator::builder((*this).this_),
                    (*(*this).iterator).object(),
                    AstStringConstants::return_string(BytecodeGenerator::ast_string_constants((*this).this_)),
                    BytecodeGenerator::feedback_index(
                        (*this).this_,
                        FeedbackVectorSpec::add_load_ic_slot(BytecodeGenerator::feedback_spec((*this).this_)),
                    ),
                ),
                BytecodeLabels::make((*this).iterator_is_done),
            ),
            method,
        );
        let args = RegisterList::with_r((*(*this).iterator).object());
        BytecodeArrayBuilder::call_property(
            BytecodeGenerator::builder((*this).this_),
            method,
            args,
            BytecodeGenerator::feedback_index(
                (*this).this_,
                FeedbackVectorSpec::add_call_ic_slot(BytecodeGenerator::feedback_spec((*this).this_)),
            ),
        );
        if matches!((*(*this).iterator).type_(), IteratorType::Async) {
            BytecodeGenerator::build_await((*this).this_, NO_SOURCE_POSITION);
        }
        BytecodeArrayBuilder::jump_if_js_receiver(
            BytecodeGenerator::builder((*this).this_),
            BytecodeLabels::make((*this).iterator_is_done),
        );
        {
            // Throw this exception inside the try block so that it is
            // suppressed by the iteration continuation if necessary.
            let _register_scope = rt::scoped(RegisterAllocationScope::new((*this).this_));
            let return_result =
                BytecodeRegisterAllocator::new_register(BytecodeGenerator::register_allocator((*this).this_));
            BytecodeArrayBuilder::call_runtime_with_arg(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeGenerator::builder((*this).this_),
                    return_result,
                ),
                FunctionId::ThrowIteratorResultNotAnObject,
                return_result,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorBuildFinalizeIterationClosure_2 {
    pub this_: *mut BytecodeGenerator,
    pub iteration_continuation_token: *mut Register,
}

impl BytecodeGeneratorBuildFinalizeIterationClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, context: Register) {
        // Reuse context register to store the exception.
        let close_exception = context;
        BytecodeArrayBuilder::store_accumulator_in_register(BytecodeGenerator::builder((*this).this_), close_exception);
        let mut suppress_close_exception = BytecodeLabel::new();
        BytecodeArrayBuilder::bind(
            BytecodeArrayBuilder::re_throw(BytecodeArrayBuilder::load_accumulator_with_register(
                BytecodeArrayBuilder::jump_if_true(
                    BytecodeArrayBuilder::compare_reference(
                        BytecodeArrayBuilder::load_literal(
                            BytecodeGenerator::builder((*this).this_),
                            Smi::from_int(TryFinallyContinuationToken::RethrowToken as i32),
                        ),
                        *(*this).iteration_continuation_token,
                    ),
                    ToBooleanMode::AlreadyBoolean,
                    &raw mut suppress_close_exception,
                ),
                close_exception,
            )),
            &raw mut suppress_close_exception,
        );
    }
}

impl Call for BytecodeGeneratorBuildFinalizeIterationClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { BytecodeGeneratorBuildFinalizeIterationClosure::call(this) }
}

impl Call_2 for BytecodeGeneratorBuildFinalizeIterationClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, context: Register) {
        BytecodeGeneratorBuildFinalizeIterationClosure_2::call(this, context)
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
    pub unsafe fn get_destructuring_default_value(this: *mut Self, target: *mut *mut Expression) -> *mut Expression {
        let mut default_value: *mut Expression = std::ptr::null_mut::<Expression>();
        if (**target).base.is_assignment() {
            let default_init = AstNode::as_assignment(*target as *mut AstNode);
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
    pub unsafe fn build_destructuring_array_assignment(
        this: *mut Self,
        mut pattern: *mut ArrayLiteral,
        mut op: TokenValue,
        mut lookup_hoisting_mode: LookupHoistingMode,
    ) {
        // A pattern can use the fast destructuring bytecode if the feature flag is
        // enabled and all targets are simple variable assignments without defaults,
        // holes, spreads, or property assignments that could trigger observable side
        // effects.
        let mut can_use_destructure_bytecode = (*V8_FLAGS.p()).array_destructure_bytecode.to_bool();
        if can_use_destructure_bytecode {
            let range = ArrayLiteral::values(pattern);
            for target in rt::values(
                ZoneList::<*mut Expression>::begin_const(range),
                ZoneList::<*mut Expression>::end_const(range),
            ) {
                if !(*target).base.is_variable_proxy() {
                    can_use_destructure_bytecode = false;
                    break;
                }
            }
        }
        if can_use_destructure_bytecode {
            let _allocation_scope = rt::scoped(RegisterAllocationScope::new(this));
            let mut rhs = Register::new(Register::INVALID_INDEX);
            if !ExpressionResultScope::is_effect(Self::execution_result(this)) {
                rhs = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), rhs);
            }
            let count = ZoneList::<*mut Expression>::length(ArrayLiteral::values(pattern));
            // TODO(leszeks): If all the targets are registers that all happen to be
            // sequential (likely with sequential local variables like in `let [x,y] =
            // a`), write into those directly instead of allocating a temporary
            // RegisterList.
            let outputs = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), count);
            if count > 0 {
                let first_target = *ZoneList::<*mut Expression>::at(ArrayLiteral::values(pattern), 0);
                BytecodeArrayBuilder::set_expression_position(Self::builder(this), first_target);
            }
            BytecodeArrayBuilder::array_destructure(Self::builder(this), outputs, count);
            for i in 0..count {
                let target = *ZoneList::<*mut Expression>::at(ArrayLiteral::values(pattern), i);
                BytecodeArrayBuilder::set_expression_position(Self::builder(this), target);
                let lhs_data = Self::prepare_assignment_lhs(this, target, AccumulatorPreservingMode::None);
                BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), outputs.index(i as usize));
                Self::build_assignment(this, &raw const lhs_data, op, lookup_hoisting_mode);
            }
            if !ExpressionResultScope::is_effect(Self::execution_result(this)) {
                BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), rhs);
            }
            return;
        }
        let _scope = rt::scoped(RegisterAllocationScope::new(this));
        let value = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), value);
        // Store the iterator in a dedicated register so that it can be closed on
        // exit, and the 'done' value in a dedicated register so that it can be
        // changed and accessed independently of the iteration result.
        let mut iterator = Self::build_get_iterator_record(this, IteratorType::Normal);
        let mut done = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        BytecodeArrayBuilder::load_false(Self::builder(this));
        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), done);
        // Try block.
        // Finally block.
        Self::build_try_finally::<
            BytecodeGeneratorBuildDestructuringArrayAssignmentClosure_2,
            BytecodeGeneratorBuildDestructuringArrayAssignmentClosure,
        >(
            this,
            BytecodeGeneratorBuildDestructuringArrayAssignmentClosure_2 {
                this_: this,
                pattern: &raw mut pattern,
                done: &raw mut done,
                iterator: &raw mut iterator,
                op: &raw mut op,
                lookup_hoisting_mode: &raw mut lookup_hoisting_mode,
            },
            BytecodeGeneratorBuildDestructuringArrayAssignmentClosure {
                this_: this,
                iterator: &raw mut iterator,
                done: &raw mut done,
            },
            CatchPrediction::UNCAUGHT,
            std::ptr::null_mut::<TryFinallyStatement>(),
        );
        if !ExpressionResultScope::is_effect(Self::execution_result(this)) {
            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), value);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorBuildDestructuringArrayAssignmentClosure_2 {
    pub this_: *mut BytecodeGenerator,
    pub pattern: *mut *mut ArrayLiteral,
    pub done: *mut Register,
    pub iterator: *mut BytecodeGeneratorIteratorRecord,
    pub op: *mut TokenValue,
    pub lookup_hoisting_mode: *mut LookupHoistingMode,
}

impl BytecodeGeneratorBuildDestructuringArrayAssignmentClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let next_result = BytecodeRegisterAllocator::new_register(BytecodeGenerator::register_allocator((*this).this_));
        let next_value_load_slot =
            FeedbackVectorSpec::add_load_ic_slot(BytecodeGenerator::feedback_spec((*this).this_));
        let next_done_load_slot = FeedbackVectorSpec::add_load_ic_slot(BytecodeGenerator::feedback_spec((*this).this_));
        let mut spread: *mut Spread = std::ptr::null_mut::<Spread>();
        let range = ArrayLiteral::values(*(*this).pattern);
        for mut target in
            rt::values(ZoneList::<*mut Expression>::begin_const(range), ZoneList::<*mut Expression>::end_const(range))
        {
            if (*target).base.is_spread() {
                spread = AstNode::as_spread(target as *mut AstNode);
                break;
            }
            let default_value = BytecodeGenerator::get_destructuring_default_value((*this).this_, &raw mut target);
            BytecodeArrayBuilder::set_expression_position(BytecodeGenerator::builder((*this).this_), target);
            let lhs_data =
                BytecodeGenerator::prepare_assignment_lhs((*this).this_, target, AccumulatorPreservingMode::None);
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
            rt::object!(is_done = BytecodeLabels::construct(BytecodeGenerator::zone((*this).this_)));
            BytecodeArrayBuilder::load_accumulator_with_register(
                BytecodeGenerator::builder((*this).this_),
                *(*this).done,
            );
            BytecodeArrayBuilder::jump_if_true(
                BytecodeGenerator::builder((*this).this_),
                ToBooleanMode::ConvertToBoolean,
                BytecodeLabels::make(is_done),
            );
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_true(BytecodeGenerator::builder((*this).this_)),
                *(*this).done,
            );
            BytecodeGenerator::build_iterator_next((*this).this_, (*this).iterator, next_result);
            BytecodeArrayBuilder::jump_if_true(
                BytecodeArrayBuilder::load_named_property(
                    BytecodeGenerator::builder((*this).this_),
                    next_result,
                    AstStringConstants::done_string(BytecodeGenerator::ast_string_constants((*this).this_)),
                    BytecodeGenerator::feedback_index((*this).this_, next_done_load_slot),
                ),
                ToBooleanMode::ConvertToBoolean,
                BytecodeLabels::make(is_done),
            );
            // Only do the assignment if this is not a hole (i.e. 'elided').
            if !Expression::is_the_hole_literal(target) {
                BytecodeArrayBuilder::load_accumulator_with_register(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::load_false(BytecodeArrayBuilder::store_accumulator_in_register(
                            BytecodeArrayBuilder::load_named_property(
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
                    BytecodeArrayBuilder::jump_if_not_undefined(
                        BytecodeGenerator::builder((*this).this_),
                        &raw mut do_assignment,
                    );
                    // Since done == true => temp == undefined, jump directly to using
                    // the default value for that case.
                    BytecodeLabels::bind(is_done, BytecodeGenerator::builder((*this).this_));
                    BytecodeGenerator::visit_in_hole_check_elision_scope_for_accumulator_value(
                        (*this).this_,
                        default_value,
                    );
                } else {
                    BytecodeArrayBuilder::jump(BytecodeGenerator::builder((*this).this_), &raw mut do_assignment);
                    BytecodeLabels::bind(is_done, BytecodeGenerator::builder((*this).this_));
                    BytecodeArrayBuilder::load_undefined(BytecodeGenerator::builder((*this).this_));
                }
                BytecodeArrayBuilder::bind(BytecodeGenerator::builder((*this).this_), &raw mut do_assignment);
                BytecodeGenerator::build_assignment(
                    (*this).this_,
                    &raw const lhs_data,
                    *(*this).op,
                    *(*this).lookup_hoisting_mode,
                );
            } else {
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_false(BytecodeGenerator::builder((*this).this_)),
                    *(*this).done,
                );
                BytecodeLabels::bind(is_done, BytecodeGenerator::builder((*this).this_));
            }
        }
        if !spread.is_null() {
            let _scope = rt::scoped(RegisterAllocationScope::new((*this).this_));
            let mut is_done = BytecodeLabel::new();
            // A spread is turned into a loop over the remainer of the iterator.
            let mut target = Spread::expression(spread);
            BytecodeArrayBuilder::set_expression_position(
                BytecodeGenerator::builder((*this).this_),
                spread as *mut Expression,
            );
            let lhs_data =
                BytecodeGenerator::prepare_assignment_lhs((*this).this_, target, AccumulatorPreservingMode::None);
            // var array = [];
            let array = BytecodeRegisterAllocator::new_register(BytecodeGenerator::register_allocator((*this).this_));
            BytecodeArrayBuilder::create_empty_array_literal(
                BytecodeGenerator::builder((*this).this_),
                BytecodeGenerator::feedback_index(
                    (*this).this_,
                    FeedbackVectorSpec::add_literal_slot(BytecodeGenerator::feedback_spec((*this).this_)),
                ),
            );
            BytecodeArrayBuilder::store_accumulator_in_register(BytecodeGenerator::builder((*this).this_), array);
            // If done, jump to assigning empty array
            BytecodeArrayBuilder::load_accumulator_with_register(
                BytecodeGenerator::builder((*this).this_),
                *(*this).done,
            );
            BytecodeArrayBuilder::jump_if_true(
                BytecodeGenerator::builder((*this).this_),
                ToBooleanMode::ConvertToBoolean,
                &raw mut is_done,
            );
            // var index = 0;
            let index = BytecodeRegisterAllocator::new_register(BytecodeGenerator::register_allocator((*this).this_));
            BytecodeArrayBuilder::load_literal(BytecodeGenerator::builder((*this).this_), Smi::zero());
            BytecodeArrayBuilder::store_accumulator_in_register(BytecodeGenerator::builder((*this).this_), index);
            // Set done to true, since it's guaranteed to be true by the time the
            // array fill completes.
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_true(BytecodeGenerator::builder((*this).this_)),
                *(*this).done,
            );
            // Fill the array with the iterator.
            let element_slot =
                FeedbackVectorSpec::add_store_in_array_literal_ic_slot(BytecodeGenerator::feedback_spec((*this).this_));
            BytecodeGenerator::build_fill_array_with_iterator(
                (*this).this_,
                *(*this).iterator,
                array,
                index,
                next_result,
                next_value_load_slot,
                next_done_load_slot,
                element_slot,
            );
            BytecodeArrayBuilder::bind(BytecodeGenerator::builder((*this).this_), &raw mut is_done);
            // Assign the array to the LHS.
            BytecodeArrayBuilder::load_accumulator_with_register(BytecodeGenerator::builder((*this).this_), array);
            BytecodeGenerator::build_assignment(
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
pub struct BytecodeGeneratorBuildDestructuringArrayAssignmentClosure {
    /// Finish the iteration in the finally block.
    pub this_: *mut BytecodeGenerator,
    pub iterator: *mut BytecodeGeneratorIteratorRecord,
    pub done: *mut Register,
}

impl BytecodeGeneratorBuildDestructuringArrayAssignmentClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        iteration_continuation_token: Register,
        iteration_continuation_result: Register,
        message: Register,
    ) {
        // Finish the iteration in the finally block.
        BytecodeGenerator::build_finalize_iteration(
            (*this).this_,
            *(*this).iterator,
            *(*this).done,
            iteration_continuation_token,
        );
    }
}

impl Call_3 for BytecodeGeneratorBuildDestructuringArrayAssignmentClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) { BytecodeGeneratorBuildDestructuringArrayAssignmentClosure_2::call(this) }
}

impl Call_4 for BytecodeGeneratorBuildDestructuringArrayAssignmentClosure {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        iteration_continuation_token: Register,
        iteration_continuation_result: Register,
        message: Register,
    ) {
        BytecodeGeneratorBuildDestructuringArrayAssignmentClosure::call(
            this,
            iteration_continuation_token,
            iteration_continuation_result,
            message,
        )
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
    /// %copy_data_properties_with_excluded_properties_on_stack.call(rest_runtime_callargs);
    pub unsafe fn build_destructuring_object_assignment(
        this: *mut Self,
        pattern: *mut ObjectLiteral,
        op: TokenValue,
        lookup_hoisting_mode: LookupHoistingMode,
    ) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
        // Store the assignment value in a register.
        let mut rest_runtime_callargs = RegisterList::new();
        let value: Register = if ObjectLiteralBoilerplateBuilder::has_rest_property(ObjectLiteral::builder_mut(pattern))
        {
            rest_runtime_callargs = BytecodeRegisterAllocator::new_register_list(
                Self::register_allocator(this),
                ZoneList::<*mut ObjectLiteralProperty>::length(ObjectLiteral::properties(pattern)),
            );
            rest_runtime_callargs.index(0)
        } else {
            BytecodeRegisterAllocator::new_register(Self::register_allocator(this))
        };
        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), value);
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
        let is_empty_pattern = ZoneList::<*mut ObjectLiteralProperty>::is_empty(ObjectLiteral::properties(pattern));
        let is_only_rest_property = ZoneList::<*mut ObjectLiteralProperty>::length(ObjectLiteral::properties(pattern))
            == 1
            && matches!(
                ObjectLiteralProperty::kind(*ZoneList::<*mut ObjectLiteralProperty>::at(
                    ObjectLiteral::properties(pattern),
                    0
                )),
                ObjectLiteralPropertyKind::SPREAD
            );
        let is_first_property_computed_name = !is_empty_pattern
            && (**ZoneList::<*mut ObjectLiteralProperty>::at(ObjectLiteral::properties(pattern), 0))
                .base
                .is_computed_name()
            && !matches!(
                ObjectLiteralProperty::kind(*ZoneList::<*mut ObjectLiteralProperty>::at(
                    ObjectLiteral::properties(pattern),
                    0
                )),
                ObjectLiteralPropertyKind::SPREAD
            );
        if is_empty_pattern || is_only_rest_property || is_first_property_computed_name {
            let mut is_null_or_undefined = BytecodeLabel::new();
            let mut not_null_or_undefined = BytecodeLabel::new();
            BytecodeArrayBuilder::jump(
                BytecodeArrayBuilder::jump_if_undefined_or_null(Self::builder(this), &raw mut is_null_or_undefined),
                &raw mut not_null_or_undefined,
            );
            BytecodeArrayBuilder::bind(Self::builder(this), &raw mut is_null_or_undefined);
            BytecodeArrayBuilder::set_expression_position(Self::builder(this), &raw mut (*pattern).base.base.base);
            BytecodeArrayBuilder::call_runtime_with_arg(
                Self::builder(this),
                FunctionId::ThrowPatternAssignmentNonCoercible,
                value,
            );
            BytecodeArrayBuilder::bind(Self::builder(this), &raw mut not_null_or_undefined);
        }
        let mut i: i32 = 0;
        let range = ObjectLiteral::properties(pattern);
        for pattern_property in rt::values(
            ZoneList::<*mut ObjectLiteralProperty>::begin(range),
            ZoneList::<*mut ObjectLiteralProperty>::end(range),
        ) {
            let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(this));
            // The key of the pattern becomes the key into the RHS value, and the value
            // of the pattern becomes the target of the assignment.
            //
            // e.g. { a: b } = o becomes b = o.a
            let pattern_key = (*pattern_property).base.key();
            let mut target = (*pattern_property).base.value();
            let default_value = Self::get_destructuring_default_value(this, &raw mut target);
            BytecodeArrayBuilder::set_expression_position(Self::builder(this), target);
            // Calculate this property's key into the assignment RHS value, additionally
            // storing the key for rest_runtime_callargs if needed.
            //
            // The RHS is accessed using the key either by load_named_property (if
            // value_name is valid) or by load_keyed_property (otherwise).
            let mut value_name: *const AstRawString = std::ptr::null::<AstRawString>();
            let mut value_key = Register::new(Register::INVALID_INDEX);
            if !matches!(ObjectLiteralProperty::kind(pattern_property), ObjectLiteralPropertyKind::SPREAD) {
                if Expression::is_property_name(pattern_key) {
                    value_name = Literal::as_raw_property_name(AstNode::as_literal(pattern_key as *mut AstNode));
                }
                if ObjectLiteralBoilerplateBuilder::has_rest_property(ObjectLiteral::builder_mut(pattern))
                    || value_name.is_null()
                {
                    if ObjectLiteralBoilerplateBuilder::has_rest_property(ObjectLiteral::builder_mut(pattern)) {
                        value_key = rest_runtime_callargs.index(i.wrapping_add(1) as usize);
                    } else {
                        value_key = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                    }
                    if (*pattern_property).base.is_computed_name() {
                        // { [a()]: b().x } = c
                        // becomes
                        // var tmp = a()
                        // b().x = c[tmp]
                        Self::visit_for_accumulator_value(this, pattern_key);
                        BytecodeArrayBuilder::store_accumulator_in_register(
                            BytecodeArrayBuilder::to_name(Self::builder(this)),
                            value_key,
                        );
                    } else {
                        // We only need the key for non-computed properties when it is numeric
                        // or is being saved for the rest_runtime_callargs.
                        Self::visit_for_register_value_with_destination(this, pattern_key, value_key);
                    }
                }
            }
            let lhs_data = Self::prepare_assignment_lhs(this, target, AccumulatorPreservingMode::None);
            // Get the value from the RHS.
            if matches!(ObjectLiteralProperty::kind(pattern_property), ObjectLiteralPropertyKind::SPREAD) {
                if ZoneList::<*mut ObjectLiteralProperty>::length(ObjectLiteral::properties(pattern)) == 1 {
                    // If there is only the rest property, we have no excluded properties.
                    // We can use the clone_object bytecode instead of the more expensive
                    // copy_data_properties_with_excluded_properties_on_stack runtime call.
                    // E.g. for `let { ...rest } = obj;`.
                    let flags = CreateObjectLiteralFlags::encode(0, false) as i32;
                    let clone_index = Self::feedback_index(
                        this,
                        FeedbackVectorSpec::add_clone_object_slot(Self::feedback_spec(this)),
                    );
                    BytecodeArrayBuilder::clone_object(Self::builder(this), value, flags, clone_index);
                } else {
                    BytecodeArrayBuilder::call_runtime_with_args(
                        Self::builder(this),
                        FunctionId::InlineCopyDataPropertiesWithExcludedPropertiesOnStack,
                        rest_runtime_callargs,
                    );
                }
            } else if !value_name.is_null() {
                BytecodeArrayBuilder::load_named_property(
                    Self::builder(this),
                    value,
                    value_name,
                    Self::feedback_index(this, FeedbackVectorSpec::add_load_ic_slot(Self::feedback_spec(this))),
                );
            } else {
                BytecodeArrayBuilder::load_keyed_property(
                    BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), value_key),
                    value,
                    Self::feedback_index(this, FeedbackVectorSpec::add_keyed_load_ic_slot(Self::feedback_spec(this))),
                );
            }
            // {<pattern> = <init>} = <value>
            //   becomes
            // temp = <value>;
            // <pattern> = temp === undefined ? <init> : temp;
            if !default_value.is_null() {
                let mut value_not_undefined = BytecodeLabel::new();
                BytecodeArrayBuilder::jump_if_not_undefined(Self::builder(this), &raw mut value_not_undefined);
                Self::visit_in_hole_check_elision_scope_for_accumulator_value(this, default_value);
                BytecodeArrayBuilder::bind(Self::builder(this), &raw mut value_not_undefined);
            }
            Self::build_assignment(this, &raw const lhs_data, op, lookup_hoisting_mode);
            i = i.wrapping_add(1);
        }
        if !ExpressionResultScope::is_effect(Self::execution_result(this)) {
            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), value);
        }
    }

    pub unsafe fn build_assignment(
        this: *mut Self,
        lhs_data: *const AssignmentLhsData,
        op: TokenValue,
        lookup_hoisting_mode: LookupHoistingMode,
    ) {
        // Assign the value to the LHS.
        match AssignmentLhsData::assign_type(lhs_data) {
            AssignType::NON_PROPERTY => {
                let pattern_as_object = AstNode::as_object_literal(AssignmentLhsData::expr(lhs_data) as *mut AstNode);
                if !pattern_as_object.is_null() {
                    // Split object literals into destructuring.
                    Self::build_destructuring_object_assignment(this, pattern_as_object, op, lookup_hoisting_mode);
                } else {
                    let pattern_as_array = AstNode::as_array_literal(AssignmentLhsData::expr(lhs_data) as *mut AstNode);
                    if !pattern_as_array.is_null() {
                        // Split object literals into destructuring.
                        Self::build_destructuring_array_assignment(this, pattern_as_array, op, lookup_hoisting_mode);
                    } else {
                        let proxy = AstNode::as_variable_proxy(AssignmentLhsData::expr(lhs_data) as *mut AstNode);
                        Self::build_variable_assignment(
                            this,
                            VariableProxy::var(proxy),
                            op,
                            VariableProxy::hole_check_mode(proxy),
                            lookup_hoisting_mode,
                        );
                    }
                }
            }
            AssignType::NAMED_PROPERTY => {
                Self::build_set_named_property(
                    this,
                    AssignmentLhsData::object_expr(lhs_data),
                    AssignmentLhsData::object(lhs_data),
                    AssignmentLhsData::name(lhs_data),
                );
            }
            AssignType::KEYED_PROPERTY => {
                let slot =
                    FeedbackVectorSpec::add_keyed_store_ic_slot(Self::feedback_spec(this), Self::language_mode(this));
                let mut value = Register::new(Register::INVALID_INDEX);
                if !ExpressionResultScope::is_effect(Self::execution_result(this)) {
                    value = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                    BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), value);
                }
                if (*V8_FLAGS.p()).private_field_bytecodes.to_bool() && AssignmentLhsData::is_private_field(lhs_data) {
                    let mut depth = AssignmentLhsData::depth(lhs_data);
                    let context = BytecodeGeneratorContextScope::previous(Self::execution_context(this), depth);
                    let context_reg: Register;
                    if !context.is_null() {
                        context_reg = BytecodeGeneratorContextScope::reg(context);
                        depth = 0;
                    } else {
                        context_reg = BytecodeGeneratorContextScope::reg(Self::execution_context(this));
                    }
                    BytecodeArrayBuilder::set_private_field(
                        Self::builder(this),
                        context_reg,
                        AssignmentLhsData::slot_index(lhs_data),
                        depth,
                        AssignmentLhsData::object(lhs_data),
                        Self::feedback_index(this, slot),
                    );
                } else {
                    BytecodeArrayBuilder::set_keyed_property(
                        Self::builder(this),
                        AssignmentLhsData::object(lhs_data),
                        AssignmentLhsData::key(lhs_data),
                        Self::feedback_index(this, slot),
                        Self::language_mode(this),
                    );
                }
                if !ExpressionResultScope::is_effect(Self::execution_result(this)) {
                    BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), value);
                }
            }
            AssignType::NAMED_SUPER_PROPERTY => {
                BytecodeArrayBuilder::call_runtime_with_args(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        Self::builder(this),
                        AssignmentLhsData::super_property_args(lhs_data).index(3),
                    ),
                    FunctionId::StoreToSuper,
                    AssignmentLhsData::super_property_args(lhs_data),
                );
            }
            AssignType::KEYED_SUPER_PROPERTY => {
                BytecodeArrayBuilder::call_runtime_with_args(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        Self::builder(this),
                        AssignmentLhsData::super_property_args(lhs_data).index(3),
                    ),
                    FunctionId::StoreKeyedToSuper,
                    AssignmentLhsData::super_property_args(lhs_data),
                );
            }
            AssignType::PRIVATE_METHOD => {
                let property = AstNode::as_property(AssignmentLhsData::expr(lhs_data) as *mut AstNode);
                Self::build_private_brand_check(this, property, AssignmentLhsData::object(lhs_data));
                Self::build_invalid_property_access(
                    this,
                    MessageTemplate::InvalidPrivateMethodWrite,
                    AstNode::as_property(AssignmentLhsData::expr(lhs_data) as *mut AstNode),
                );
            }
            AssignType::PRIVATE_GETTER_ONLY => {
                let property = AstNode::as_property(AssignmentLhsData::expr(lhs_data) as *mut AstNode);
                Self::build_private_brand_check(this, property, AssignmentLhsData::object(lhs_data));
                Self::build_invalid_property_access(
                    this,
                    MessageTemplate::InvalidPrivateSetterAccess,
                    AstNode::as_property(AssignmentLhsData::expr(lhs_data) as *mut AstNode),
                );
            }
            AssignType::PRIVATE_SETTER_ONLY | AssignType::PRIVATE_GETTER_AND_SETTER => {
                let mut value = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), value);
                let property = AstNode::as_property(AssignmentLhsData::expr(lhs_data) as *mut AstNode);
                Self::build_private_brand_check(this, property, AssignmentLhsData::object(lhs_data));
                Self::build_private_setter_access(
                    this,
                    AssignmentLhsData::object(lhs_data),
                    AssignmentLhsData::key(lhs_data),
                    value,
                );
                if !ExpressionResultScope::is_effect(Self::execution_result(this)) {
                    BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), value);
                }
            }
            AssignType::PRIVATE_DEBUG_DYNAMIC => {
                let mut value = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), value);
                let property = AstNode::as_property(AssignmentLhsData::expr(lhs_data) as *mut AstNode);
                Self::build_private_debug_dynamic_set(this, property, AssignmentLhsData::object(lhs_data), value);
                if !ExpressionResultScope::is_effect(Self::execution_result(this)) {
                    BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), value);
                }
            }
        }
    }

    pub unsafe fn visit_assignment(this: *mut Self, expr: *mut Assignment) {
        let lhs_data = Self::prepare_assignment_lhs(this, Assignment::target(expr), AccumulatorPreservingMode::None);
        Self::visit_for_accumulator_value(this, Assignment::value(expr));
        BytecodeArrayBuilder::set_expression_position(Self::builder(this), expr as *mut Expression);
        Self::build_assignment(this, &raw const lhs_data, Assignment::op(expr), Assignment::lookup_hoisting_mode(expr));
    }

    pub unsafe fn visit_compound_assignment(this: *mut Self, expr: *mut CompoundAssignment) {
        let lhs_data = Self::prepare_assignment_lhs(
            this,
            Assignment::target(expr as *const Assignment),
            AccumulatorPreservingMode::None,
        );
        // Evaluate the value and potentially handle compound assignments by loading
        // the left-hand side value and performing a binary operation.
        match AssignmentLhsData::assign_type(&raw const lhs_data) {
            AssignType::NON_PROPERTY => {
                let proxy = AstNode::as_variable_proxy(Assignment::target(expr as *const Assignment) as *mut AstNode);
                Self::build_variable_load(
                    this,
                    VariableProxy::var(proxy),
                    VariableProxy::hole_check_mode(proxy),
                    TypeofMode::NotInside,
                );
            }
            AssignType::NAMED_PROPERTY => {
                Self::build_load_named_property(
                    this,
                    AssignmentLhsData::object_expr(&raw const lhs_data),
                    AssignmentLhsData::object(&raw const lhs_data),
                    AssignmentLhsData::name(&raw const lhs_data),
                );
            }
            AssignType::KEYED_PROPERTY => 'switch: {
                let slot = FeedbackVectorSpec::add_keyed_load_ic_slot(Self::feedback_spec(this));
                if (*V8_FLAGS.p()).private_field_bytecodes.to_bool()
                    && AssignmentLhsData::is_private_field(&raw const lhs_data)
                {
                    let mut depth = AssignmentLhsData::depth(&raw const lhs_data);
                    let context = BytecodeGeneratorContextScope::previous(Self::execution_context(this), depth);
                    let context_reg: Register;
                    if !context.is_null() {
                        context_reg = BytecodeGeneratorContextScope::reg(context);
                        depth = 0;
                    } else {
                        context_reg = BytecodeGeneratorContextScope::reg(Self::execution_context(this));
                    }
                    BytecodeArrayBuilder::get_private_field(
                        Self::builder(this),
                        context_reg,
                        AssignmentLhsData::slot_index(&raw const lhs_data),
                        depth,
                        AssignmentLhsData::object(&raw const lhs_data),
                        Self::feedback_index(this, slot),
                    );
                    break 'switch;
                }
                BytecodeArrayBuilder::load_accumulator_with_register(
                    Self::builder(this),
                    AssignmentLhsData::key(&raw const lhs_data),
                );
                Self::build_load_keyed_property(this, AssignmentLhsData::object(&raw const lhs_data), slot);
            }
            AssignType::NAMED_SUPER_PROPERTY => {
                BytecodeArrayBuilder::call_runtime_with_args(
                    Self::builder(this),
                    FunctionId::LoadFromSuper,
                    RegisterList::truncate(&mut AssignmentLhsData::super_property_args(&raw const lhs_data), 3),
                );
            }
            AssignType::KEYED_SUPER_PROPERTY => {
                BytecodeArrayBuilder::call_runtime_with_args(
                    Self::builder(this),
                    FunctionId::LoadKeyedFromSuper,
                    RegisterList::truncate(&mut AssignmentLhsData::super_property_args(&raw const lhs_data), 3),
                );
            }
            // build_assignment() will throw an error about the private method being
            // read-only.
            AssignType::PRIVATE_METHOD => {
                let property = AstNode::as_property(AssignmentLhsData::expr(&raw const lhs_data) as *mut AstNode);
                Self::build_private_brand_check(this, property, AssignmentLhsData::object(&raw const lhs_data));
                BytecodeArrayBuilder::load_accumulator_with_register(
                    Self::builder(this),
                    AssignmentLhsData::key(&raw const lhs_data),
                );
            }
            // For read-only properties, build_assignment() will throw an error about
            // the missing setter.
            AssignType::PRIVATE_GETTER_ONLY | AssignType::PRIVATE_GETTER_AND_SETTER => {
                let property = AstNode::as_property(AssignmentLhsData::expr(&raw const lhs_data) as *mut AstNode);
                Self::build_private_brand_check(this, property, AssignmentLhsData::object(&raw const lhs_data));
                Self::build_private_getter_access(
                    this,
                    AssignmentLhsData::object(&raw const lhs_data),
                    AssignmentLhsData::key(&raw const lhs_data),
                );
            }
            AssignType::PRIVATE_SETTER_ONLY => {
                // The property access is invalid, but if the brand check fails too, we
                // need to return the error from the brand check.
                let property = AstNode::as_property(AssignmentLhsData::expr(&raw const lhs_data) as *mut AstNode);
                Self::build_private_brand_check(this, property, AssignmentLhsData::object(&raw const lhs_data));
                Self::build_invalid_property_access(
                    this,
                    MessageTemplate::InvalidPrivateGetterAccess,
                    AstNode::as_property(AssignmentLhsData::expr(&raw const lhs_data) as *mut AstNode),
                );
            }
            AssignType::PRIVATE_DEBUG_DYNAMIC => {
                let property = AstNode::as_property(AssignmentLhsData::expr(&raw const lhs_data) as *mut AstNode);
                Self::build_private_debug_dynamic_get(this, property, AssignmentLhsData::object(&raw const lhs_data));
            }
        }
        let binop = CompoundAssignment::binary_operation(expr);
        let mut short_circuit = BytecodeLabel::new();
        if matches!(BinaryOperation::op(binop), TokenValue::Nullish) {
            let mut nullish = BytecodeLabel::new();
            BytecodeArrayBuilder::bind(
                BytecodeArrayBuilder::jump(
                    BytecodeArrayBuilder::jump_if_undefined_or_null(Self::builder(this), &raw mut nullish),
                    &raw mut short_circuit,
                ),
                &raw mut nullish,
            );
            Self::visit_in_hole_check_elision_scope_for_accumulator_value(
                this,
                Assignment::value(expr as *const Assignment),
            );
        } else if matches!(BinaryOperation::op(binop), TokenValue::Or) {
            BytecodeArrayBuilder::jump_if_true(
                Self::builder(this),
                ToBooleanMode::ConvertToBoolean,
                &raw mut short_circuit,
            );
            Self::visit_in_hole_check_elision_scope_for_accumulator_value(
                this,
                Assignment::value(expr as *const Assignment),
            );
        } else if matches!(BinaryOperation::op(binop), TokenValue::And) {
            BytecodeArrayBuilder::jump_if_false(
                Self::builder(this),
                ToBooleanMode::ConvertToBoolean,
                &raw mut short_circuit,
            );
            Self::visit_in_hole_check_elision_scope_for_accumulator_value(
                this,
                Assignment::value(expr as *const Assignment),
            );
        } else if Expression::is_smi_literal(Assignment::value(expr as *const Assignment)) {
            BytecodeArrayBuilder::binary_operation_smi_literal(
                Self::builder(this),
                BinaryOperation::op(binop),
                (*AstNode::as_literal(Assignment::value(expr as *const Assignment) as *mut AstNode)).as_smi_literal(),
                FEEDBACK_IS_EMBEDDED,
            );
        } else {
            let old_value = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), old_value);
            Self::visit_for_accumulator_value(this, Assignment::value(expr as *const Assignment));
            BytecodeArrayBuilder::binary_operation(
                Self::builder(this),
                BinaryOperation::op(binop),
                old_value,
                FEEDBACK_IS_EMBEDDED,
            );
        }
        BytecodeArrayBuilder::set_expression_position(Self::builder(this), &raw mut (*expr).base.base);
        Self::build_assignment(
            this,
            &raw const lhs_data,
            Assignment::op(expr as *const Assignment),
            Assignment::lookup_hoisting_mode(expr as *const Assignment),
        );
        BytecodeArrayBuilder::bind(Self::builder(this), &raw mut short_circuit);
    }

    /// Suspends the generator to resume at the next suspend_id, with output stored
    /// in the accumulator. When the generator is resumed, the sent value is loaded
    /// in the accumulator.
    pub unsafe fn build_suspend_point(this: *mut Self, position: i32) {
        // Because we eliminate jump targets in dead code, we also eliminate resumes
        // when the suspend is not emitted because otherwise the below call to Bind
        // would start a new basic block and the code would be considered alive.
        if BytecodeArrayBuilder::remainder_of_block_is_dead(Self::builder(this)) {
            return;
        }
        let suspend_id = (*this).suspend_count;
        (*this).suspend_count = suspend_id.wrapping_add(1);
        let registers = BytecodeRegisterAllocator::all_live_registers(Self::register_allocator(this));
        // Save context, registers, and state. This bytecode then returns the value
        // in the accumulator.
        BytecodeArrayBuilder::set_expression_position_i32(Self::builder(this), position);
        BytecodeArrayBuilder::suspend_generator(
            Self::builder(this),
            Self::generator_object(this),
            registers,
            suspend_id,
        );
        // Upon resume, we continue here.
        BytecodeArrayBuilder::bind_bytecode_jump_table(Self::builder(this), (*this).generator_jump_table, suspend_id);
        // Clobbers all registers and sets the accumulator to the
        // [[input_or_debug_pos]] slot of the generator object.
        BytecodeArrayBuilder::resume_generator(Self::builder(this), Self::generator_object(this), registers);
    }

    pub unsafe fn visit_yield(this: *mut Self, expr: *mut Yield) {
        BytecodeArrayBuilder::set_expression_position(Self::builder(this), &raw mut (*expr).base.base);
        Self::visit_for_accumulator_value(this, (*expr).base.expression());
        if BytecodeArrayBuilder::remainder_of_block_is_dead(Self::builder(this)) {
            return;
        }
        let is_async = is_async_generator_function(Self::function_kind(this));
        // If this is not the first yield
        if (*this).suspend_count > 0 {
            if is_async {
                // async_generator yields (with the exception of the initial yield)
                // delegate work to the async_generator_yield_with_await stub, which Awaits
                // the operand and on success, wraps the value in an IteratorResult.
                //
                // In the spec the Await is a separate operation, but they are combined
                // here to reduce bytecode size.
                let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
                let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
                // generator
                // value
                BytecodeArrayBuilder::call_runtime_with_args(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::move_register(
                            Self::builder(this),
                            Self::generator_object(this),
                            args.index(0),
                        ),
                        args.index(1),
                    ),
                    FunctionId::InlineAsyncGeneratorYieldWithAwait,
                    args,
                );
            } else {
                // Generator yields (with the exception of the initial yield) wrap the
                // value into IteratorResult.
                let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
                let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
                // value
                // generator
                BytecodeArrayBuilder::call_runtime_with_args(
                    BytecodeArrayBuilder::move_register(
                        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), args.index(0)),
                        Self::generator_object(this),
                        args.index(1),
                    ),
                    FunctionId::InlineGeneratorYieldResult,
                    args,
                );
            }
        }
        Self::build_suspend_point(this, (*expr).base.base.base.position());
        // At this point, the generator has been resumed, with the received value in
        // the accumulator.

        // TODO(caitp): remove once yield* desugaring for async generators is handled
        // in BytecodeGenerator.
        if matches!((*expr).base.on_abrupt_resume(), OnAbruptResume::NoControl) {
            return;
        }
        let input = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        BytecodeArrayBuilder::call_runtime_with_arg(
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), input),
            FunctionId::InlineGeneratorGetResumeMode,
            Self::generator_object(this),
        );
        // Now dispatch on resume mode. NextAllocSkipped is never observed here;
        // every resume path overwrites resume_mode first.
        const { assert!(ResumeMode::Next as i32 + 1 == ResumeMode::NextTrySkipAlloc as i32) };
        const { assert!(ResumeMode::NextTrySkipAlloc as i32 + 1 == ResumeMode::Return as i32) };
        const { assert!(ResumeMode::Return as i32 + 1 == ResumeMode::Throw as i32) };
        const { assert!(ResumeMode::Throw as i32 + 1 == ResumeMode::Rethrow as i32) };
        let jump_table = BytecodeArrayBuilder::allocate_jump_table(
            Self::builder(this),
            if is_async { 4 } else { 3 },
            ResumeMode::Next as i32,
        );
        BytecodeArrayBuilder::switch_on_smi_no_feedback(Self::builder(this), jump_table);
        if is_async {
            // Resume with rethrow (switch fallthrough).
            // This case is only necessary in async generators.
            BytecodeArrayBuilder::set_expression_position(Self::builder(this), &raw mut (*expr).base.base);
            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), input);
            BytecodeArrayBuilder::re_throw(Self::builder(this));
            // Add label for Throw (next case).
            BytecodeArrayBuilder::bind_bytecode_jump_table(Self::builder(this), jump_table, ResumeMode::Throw as i32);
        }
        // Resume with throw (switch fallthrough in sync case).
        // TODO(leszeks): Add a debug-only check that the accumulator is
        // JSGeneratorObject::Throw.
        BytecodeArrayBuilder::set_expression_position(Self::builder(this), &raw mut (*expr).base.base);
        BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), input);
        BytecodeArrayBuilder::throw(Self::builder(this));
        // Resume with return.
        BytecodeArrayBuilder::bind_bytecode_jump_table(Self::builder(this), jump_table, ResumeMode::Return as i32);
        BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), input);
        if is_async {
            ControlScope::async_return_accumulator(Self::execution_control(this), NO_SOURCE_POSITION);
        } else {
            ControlScope::return_accumulator(Self::execution_control(this), NO_SOURCE_POSITION);
        }
        // Resume with next.
        BytecodeArrayBuilder::bind_bytecode_jump_table(Self::builder(this), jump_table, ResumeMode::Next as i32);
        BytecodeArrayBuilder::bind_bytecode_jump_table(
            Self::builder(this),
            jump_table,
            ResumeMode::NextTrySkipAlloc as i32,
        );
        Self::build_increment_block_coverage_counter_if_enabled_ast_node(
            this,
            &raw mut (*expr).base.base.base,
            SourceRangeKind::Continuation,
        );
        BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), input);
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
    pub unsafe fn visit_yield_star(this: *mut Self, expr: *mut YieldStar) {
        let output = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        let resume_mode = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        let iterator_type: IteratorType = if is_async_generator_function(Self::function_kind(this)) {
            IteratorType::Async
        } else {
            IteratorType::Normal
        };
        {
            let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
            let iterator_and_input = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
            Self::visit_for_accumulator_value(this, (*expr).base.expression());
            if BytecodeArrayBuilder::remainder_of_block_is_dead(Self::builder(this)) {
                return;
            }
            // next method
            let iterator = Self::build_get_iterator_record_register(
                this,
                BytecodeRegisterAllocator::new_register(Self::register_allocator(this)),
                iterator_and_input.index(0),
                iterator_type,
            );
            let input = iterator_and_input.index(1);
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_undefined(Self::builder(this)),
                input,
            );
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_literal(Self::builder(this), Smi::from_int(ResumeMode::Next as i32)),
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

                rt::object!(
                    loop_builder = LoopBuilder::construct(
                        Self::builder(this),
                        std::ptr::null_mut::<BlockCoverageBuilder>(),
                        std::ptr::null_mut::<AstNode>(),
                        Self::feedback_spec(this)
                    )
                );
                rt::object!(loop_scope = BytecodeGeneratorLoopScope::construct(this, loop_builder));
                {
                    rt::object!(after_switch = BytecodeLabels::construct(Self::zone(this)));
                    // The table is based at Return, so every mode below it (the whole
                    // Next family) falls through to the default case below.
                    let switch_jump_table =
                        BytecodeArrayBuilder::allocate_jump_table(Self::builder(this), 2, ResumeMode::Return as i32);
                    BytecodeArrayBuilder::switch_on_smi_no_feedback(
                        BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), resume_mode),
                        switch_jump_table,
                    );
                    // Fallthrough to default case.
                    // TODO(ignition): Add debug code to check that {resume_mode} really is
                    // {JSGeneratorObject::Next} or
                    // {JSGeneratorObject::NextTrySkipAlloc} in this case.
                    const { assert!((ResumeMode::Next as i32) < ResumeMode::Return as i32) };
                    const { assert!((ResumeMode::NextTrySkipAlloc as i32) < ResumeMode::Return as i32) };
                    let slot = FeedbackVectorSpec::add_call_ic_slot(Self::feedback_spec(this));
                    BytecodeArrayBuilder::call_property(
                        Self::builder(this),
                        iterator.next(),
                        iterator_and_input,
                        Self::feedback_index(this, slot),
                    );
                    BytecodeArrayBuilder::jump(Self::builder(this), BytecodeLabels::make(after_switch));
                    const { assert!(ResumeMode::Return as i32 + 1 == ResumeMode::Throw as i32) };
                    BytecodeArrayBuilder::bind_bytecode_jump_table(
                        Self::builder(this),
                        switch_jump_table,
                        ResumeMode::Return as i32,
                    );
                    {
                        let return_string = AstStringConstants::return_string(Self::ast_string_constants(this));
                        rt::object!(no_return_method = BytecodeLabels::construct(Self::zone(this)));
                        Self::build_call_iterator_method(
                            this,
                            iterator.object(),
                            return_string,
                            iterator_and_input,
                            BytecodeLabels::make(after_switch),
                            no_return_method,
                        );
                        BytecodeLabels::bind(no_return_method, Self::builder(this));
                        BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), input);
                        if matches!(iterator_type, IteratorType::Async) {
                            // Await input.
                            Self::build_await(this, (*expr).base.base.base.position());
                            ControlScope::async_return_accumulator(Self::execution_control(this), NO_SOURCE_POSITION);
                        } else {
                            ControlScope::return_accumulator(Self::execution_control(this), NO_SOURCE_POSITION);
                        }
                    }
                    BytecodeArrayBuilder::bind_bytecode_jump_table(
                        Self::builder(this),
                        switch_jump_table,
                        ResumeMode::Throw as i32,
                    );
                    {
                        let throw_string = AstStringConstants::throw_string(Self::ast_string_constants(this));
                        rt::object!(no_throw_method = BytecodeLabels::construct(Self::zone(this)));
                        Self::build_call_iterator_method(
                            this,
                            iterator.object(),
                            throw_string,
                            iterator_and_input,
                            BytecodeLabels::make(after_switch),
                            no_throw_method,
                        );
                        // If there is no "throw" method, perform IteratorClose, and finally
                        // throw a type_error.
                        BytecodeLabels::bind(no_throw_method, Self::builder(this));
                        Self::build_iterator_close(this, &raw const iterator, &raw mut (*expr).base.base);
                        BytecodeArrayBuilder::call_runtime(Self::builder(this), FunctionId::ThrowThrowMethodMissing);
                    }
                    BytecodeLabels::bind(after_switch, Self::builder(this));
                }
                if matches!(iterator_type, IteratorType::Async) {
                    // Await the result of the method invocation.
                    Self::build_await(this, (*expr).base.base.base.position());
                }
                // Check that output is an object.
                let mut check_if_done = BytecodeLabel::new();
                BytecodeArrayBuilder::call_runtime_with_arg(
                    BytecodeArrayBuilder::jump_if_js_receiver(
                        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), output),
                        &raw mut check_if_done,
                    ),
                    FunctionId::ThrowIteratorResultNotAnObject,
                    output,
                );
                BytecodeArrayBuilder::bind(Self::builder(this), &raw mut check_if_done);
                // Break once output.done is true.
                BytecodeArrayBuilder::load_named_property(
                    Self::builder(this),
                    output,
                    AstStringConstants::done_string(Self::ast_string_constants(this)),
                    Self::feedback_index(this, FeedbackVectorSpec::add_load_ic_slot(Self::feedback_spec(this))),
                );
                BreakableControlFlowBuilder::break_if_true(
                    loop_builder as *mut BreakableControlFlowBuilder,
                    ToBooleanMode::ConvertToBoolean,
                );
                // Suspend the current generator.
                if matches!(iterator_type, IteratorType::Normal) {
                    BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), output);
                } else {
                    let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(this));
                    // If generatorKind is async, perform
                    // async_generator_resolve(output.value, /* done = */ false), which will
                    // resolve the current AsyncGeneratorRequest's promise with
                    // output.value.
                    BytecodeArrayBuilder::load_named_property(
                        Self::builder(this),
                        output,
                        AstStringConstants::value_string(Self::ast_string_constants(this)),
                        Self::feedback_index(this, FeedbackVectorSpec::add_load_ic_slot(Self::feedback_spec(this))),
                    );
                    let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 3);
                    // generator
                    // value
                    // done
                    BytecodeArrayBuilder::call_runtime_with_args(
                        BytecodeArrayBuilder::store_accumulator_in_register(
                            BytecodeArrayBuilder::load_false(BytecodeArrayBuilder::store_accumulator_in_register(
                                BytecodeArrayBuilder::move_register(
                                    Self::builder(this),
                                    Self::generator_object(this),
                                    args.index(0),
                                ),
                                args.index(1),
                            )),
                            args.index(2),
                        ),
                        FunctionId::InlineAsyncGeneratorResolve,
                        args,
                    );
                }
                Self::build_suspend_point(this, (*expr).base.base.base.position());
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), input);
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::call_runtime_with_arg(
                        Self::builder(this),
                        FunctionId::InlineGeneratorGetResumeMode,
                        Self::generator_object(this),
                    ),
                    resume_mode,
                );
                LoopBuilder::bind_continue_target(loop_builder);
            }
        }
        // Decide if we trigger a return or if the yield* expression should just
        // produce a value.
        let mut completion_is_output_value = BytecodeLabel::new();
        let output_value = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        BytecodeArrayBuilder::load_accumulator_with_register(
            BytecodeArrayBuilder::jump_if_false(
                BytecodeArrayBuilder::compare_reference(
                    BytecodeArrayBuilder::load_literal(
                        BytecodeArrayBuilder::store_accumulator_in_register(
                            BytecodeArrayBuilder::load_named_property(
                                Self::builder(this),
                                output,
                                AstStringConstants::value_string(Self::ast_string_constants(this)),
                                Self::feedback_index(
                                    this,
                                    FeedbackVectorSpec::add_load_ic_slot(Self::feedback_spec(this)),
                                ),
                            ),
                            output_value,
                        ),
                        Smi::from_int(ResumeMode::Return as i32),
                    ),
                    resume_mode,
                ),
                ToBooleanMode::AlreadyBoolean,
                &raw mut completion_is_output_value,
            ),
            output_value,
        );
        if matches!(iterator_type, IteratorType::Async) {
            ControlScope::async_return_accumulator(Self::execution_control(this), NO_SOURCE_POSITION);
        } else {
            ControlScope::return_accumulator(Self::execution_control(this), NO_SOURCE_POSITION);
        }
        BytecodeArrayBuilder::bind(Self::builder(this), &raw mut completion_is_output_value);
        Self::build_increment_block_coverage_counter_if_enabled_ast_node(
            this,
            &raw mut (*expr).base.base.base,
            SourceRangeKind::Continuation,
        );
        BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), output_value);
    }

    pub unsafe fn build_await(this: *mut Self, position: i32) {
        // Rather than HandlerTable::UNCAUGHT, async functions use
        // HandlerTable::ASYNC_AWAIT to communicate that top-level exceptions are
        // transformed into promise rejections. This is necessary to prevent emitting
        // multiple debug events for the same uncaught exception. There is no point
        // in the body of an async function where catch prediction is
        // HandlerTable::UNCAUGHT.
        {
            // Await(operand) and suspend.
            let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
            let mut await_intrinsic_id = FunctionId::DebugBreakOnBytecode;
            if is_async_generator_function(Self::function_kind(this)) {
                await_intrinsic_id = FunctionId::InlineAsyncGeneratorAwait;
            } else {
                await_intrinsic_id = FunctionId::InlineAsyncFunctionAwait;
            }
            let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
            BytecodeArrayBuilder::call_runtime_with_args(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::move_register(
                        Self::builder(this),
                        Self::generator_object(this),
                        args.index(0),
                    ),
                    args.index(1),
                ),
                await_intrinsic_id,
                args,
            );
        }
        Self::build_suspend_point(this, position);
        let input = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        let resume_mode = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        // Now dispatch on resume mode. The skip-allocation handshake is only set on
        // JS_GENERATOR_OBJECT_TYPE receivers, which never await.
        let mut resume_next = BytecodeLabel::new();
        BytecodeArrayBuilder::jump_if_true(
            BytecodeArrayBuilder::compare_reference(
                BytecodeArrayBuilder::load_literal(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::call_runtime_with_arg(
                            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), input),
                            FunctionId::InlineGeneratorGetResumeMode,
                            Self::generator_object(this),
                        ),
                        resume_mode,
                    ),
                    Smi::from_int(ResumeMode::Next as i32),
                ),
                resume_mode,
            ),
            ToBooleanMode::AlreadyBoolean,
            &raw mut resume_next,
        );
        // Resume with "throw" completion (rethrow the received value).
        // TODO(leszeks): Add a debug-only check that the accumulator is
        // JSGeneratorObject::Throw.
        BytecodeArrayBuilder::re_throw(BytecodeArrayBuilder::load_accumulator_with_register(
            Self::builder(this),
            input,
        ));
        // Resume with next.
        BytecodeArrayBuilder::bind(Self::builder(this), &raw mut resume_next);
        BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), input);
    }

    pub unsafe fn visit_await(this: *mut Self, expr: *mut Await) {
        BytecodeArrayBuilder::set_expression_position(Self::builder(this), &raw mut (*expr).base.base);
        Self::visit_for_accumulator_value(this, (*expr).base.expression());
        Self::build_await(this, (*expr).base.base.base.position());
        Self::build_increment_block_coverage_counter_if_enabled_ast_node(
            this,
            &raw mut (*expr).base.base.base,
            SourceRangeKind::Continuation,
        );
    }

    pub unsafe fn visit_throw(this: *mut Self, expr: *mut Throw) {
        Self::allocate_block_coverage_slot_if_enabled(this, &raw mut (*expr).base.base, SourceRangeKind::Continuation);
        Self::visit_for_accumulator_value(this, (*expr).exception());
        BytecodeArrayBuilder::set_expression_position(Self::builder(this), expr as *mut Expression);
        BytecodeArrayBuilder::throw(Self::builder(this));
    }

    pub unsafe fn visit_property_load(this: *mut Self, obj: Register, property: *mut Property) {
        if Property::is_optional_chain_link(property) {
            let right_range = Self::allocate_block_coverage_slot_if_enabled(
                this,
                &raw mut (*property).base.base,
                SourceRangeKind::Right,
            );
            BytecodeArrayBuilder::jump_if_undefined_or_null(
                BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), obj),
                BytecodeLabels::make((*this).optional_chaining_null_labels),
            );
            Self::build_increment_block_coverage_counter_if_enabled(this, right_range);
        }
        let property_kind = Property::get_assign_type(property);
        match property_kind {
            AssignType::NON_PROPERTY => {
                unreachable!();
            }
            AssignType::NAMED_PROPERTY => {
                BytecodeArrayBuilder::set_expression_position(Self::builder(this), property as *mut Expression);
                let name = Literal::as_raw_property_name(AstNode::as_literal(Property::key(property) as *mut AstNode));
                Self::build_load_named_property(this, Property::obj(property), obj, name);
            }
            AssignType::KEYED_PROPERTY => 'switch: {
                if (*V8_FLAGS.p()).private_field_bytecodes.to_bool() && Property::is_private_reference(property) {
                    BytecodeArrayBuilder::set_expression_position(Self::builder(this), property as *mut Expression);
                    let var = VariableProxy::var(AstNode::as_variable_proxy(Property::key(property) as *mut AstNode));
                    let mut depth = BytecodeGeneratorContextScope::context_chain_depth(
                        Self::execution_context(this),
                        Variable::scope(var),
                    );
                    let context = BytecodeGeneratorContextScope::previous(Self::execution_context(this), depth);
                    let context_reg: Register;
                    if !context.is_null() {
                        context_reg = BytecodeGeneratorContextScope::reg(context);
                        depth = 0;
                    } else {
                        context_reg = BytecodeGeneratorContextScope::reg(Self::execution_context(this));
                    }
                    BytecodeArrayBuilder::get_private_field(
                        Self::builder(this),
                        context_reg,
                        Variable::index(var),
                        depth,
                        obj,
                        Self::feedback_index(
                            this,
                            FeedbackVectorSpec::add_keyed_load_ic_slot(Self::feedback_spec(this)),
                        ),
                    );
                    break 'switch;
                }
                Self::visit_for_accumulator_value_as_property_key(this, Property::key(property));
                BytecodeArrayBuilder::set_expression_position(Self::builder(this), property as *mut Expression);
                Self::build_load_keyed_property(
                    this,
                    obj,
                    FeedbackVectorSpec::add_keyed_load_ic_slot(Self::feedback_spec(this)),
                );
            }
            AssignType::NAMED_SUPER_PROPERTY => {
                Self::visit_named_super_property_load(this, property, Register::invalid_value());
            }
            AssignType::KEYED_SUPER_PROPERTY => {
                Self::visit_keyed_super_property_load(this, property, Register::invalid_value());
            }
            AssignType::PRIVATE_SETTER_ONLY => {
                Self::build_private_brand_check(this, property, obj);
                Self::build_invalid_property_access(this, MessageTemplate::InvalidPrivateGetterAccess, property);
            }
            AssignType::PRIVATE_GETTER_ONLY | AssignType::PRIVATE_GETTER_AND_SETTER => {
                let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
                let key = Self::visit_for_register_value(this, Property::key(property));
                Self::build_private_brand_check(this, property, obj);
                Self::build_private_getter_access(this, obj, key);
            }
            AssignType::PRIVATE_METHOD => {
                Self::build_private_brand_check(this, property, obj);
                // In the case of private methods, property->key() is the function to be
                // loaded (stored in a context slot), so load this directly.
                Self::visit_for_accumulator_value(this, Property::key(property));
            }
            AssignType::PRIVATE_DEBUG_DYNAMIC => {
                Self::build_private_debug_dynamic_get(this, property, obj);
            }
        }
    }

    pub unsafe fn build_private_debug_dynamic_get(this: *mut Self, property: *mut Property, obj: Register) {
        let _scope = rt::scoped(RegisterAllocationScope::new(this));
        let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
        let private_name = VariableProxy::var(AstNode::as_variable_proxy(Property::key(property) as *mut AstNode));
        BytecodeArrayBuilder::call_runtime_with_args(
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_literal_ast_raw_string(
                    BytecodeArrayBuilder::move_register(Self::builder(this), obj, args.index(0)),
                    Variable::raw_name(private_name),
                ),
                args.index(1),
            ),
            FunctionId::GetPrivateMember,
            args,
        );
    }

    pub unsafe fn build_private_debug_dynamic_set(
        this: *mut Self,
        property: *mut Property,
        obj: Register,
        value: Register,
    ) {
        let _scope = rt::scoped(RegisterAllocationScope::new(this));
        let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 3);
        let private_name = VariableProxy::var(AstNode::as_variable_proxy(Property::key(property) as *mut AstNode));
        BytecodeArrayBuilder::call_runtime_with_args(
            BytecodeArrayBuilder::move_register(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_literal_ast_raw_string(
                        BytecodeArrayBuilder::move_register(Self::builder(this), obj, args.index(0)),
                        Variable::raw_name(private_name),
                    ),
                    args.index(1),
                ),
                value,
                args.index(2),
            ),
            FunctionId::SetPrivateMember,
            args,
        );
    }

    pub unsafe fn build_private_debug_dynamic_in(
        this: *mut Self,
        private_name: *mut Variable,
        object_expression: *mut Expression,
    ) {
        Self::visit_for_accumulator_value(this, object_expression);
        let _scope = rt::scoped(RegisterAllocationScope::new(this));
        let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
        BytecodeArrayBuilder::set_expression_position(Self::builder(this), object_expression);
        BytecodeArrayBuilder::call_runtime_with_args(
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_literal_ast_raw_string(
                    BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), args.index(0)),
                    Variable::raw_name(private_name),
                ),
                args.index(1),
            ),
            FunctionId::HasPrivateMember,
            args,
        );
        ExpressionResultScope::set_result_is_boolean(Self::execution_result(this));
    }

    pub unsafe fn build_private_getter_access(this: *mut Self, object: Register, accessor_pair: Register) {
        let _scope = rt::scoped(RegisterAllocationScope::new(this));
        let accessor = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 1);
        BytecodeArrayBuilder::call_property(
            BytecodeArrayBuilder::move_register(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::call_runtime_with_arg(
                        Self::builder(this),
                        FunctionId::LoadPrivateGetter,
                        accessor_pair,
                    ),
                    accessor,
                ),
                object,
                args.index(0),
            ),
            accessor,
            args,
            Self::feedback_index(this, FeedbackVectorSpec::add_call_ic_slot(Self::feedback_spec(this))),
        );
    }

    pub unsafe fn build_private_setter_access(
        this: *mut Self,
        object: Register,
        accessor_pair: Register,
        value: Register,
    ) {
        let _scope = rt::scoped(RegisterAllocationScope::new(this));
        let accessor = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
        BytecodeArrayBuilder::call_property(
            BytecodeArrayBuilder::move_register(
                BytecodeArrayBuilder::move_register(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::call_runtime_with_arg(
                            Self::builder(this),
                            FunctionId::LoadPrivateSetter,
                            accessor_pair,
                        ),
                        accessor,
                    ),
                    object,
                    args.index(0),
                ),
                value,
                args.index(1),
            ),
            accessor,
            args,
            Self::feedback_index(this, FeedbackVectorSpec::add_call_ic_slot(Self::feedback_spec(this))),
        );
    }

    pub unsafe fn build_private_method_in(
        this: *mut Self,
        private_name: *mut Variable,
        object_expression: *mut Expression,
    ) {
        let scope = Scope::as_class_scope(Variable::scope(private_name));
        if Variable::is_static(private_name) {
            // For static private methods, "#privatemethod in ..." only returns true for
            // the class constructor.
            if ClassScope::class_variable(scope).is_null() {
                // Can only happen via the debugger. See comment in
                // build_private_brand_check.
                let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
                let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
                BytecodeArrayBuilder::throw(BytecodeArrayBuilder::call_runtime_with_args(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::load_literal_ast_raw_string(
                            BytecodeArrayBuilder::store_accumulator_in_register(
                                BytecodeArrayBuilder::load_literal(
                                    Self::builder(this),
                                    Smi::from_enum_message_template(
                                        MessageTemplate::InvalidUnusedPrivateStaticMethodAccessedByDebugger,
                                    ),
                                ),
                                args.index(0),
                            ),
                            Variable::raw_name(private_name),
                        ),
                        args.index(1),
                    ),
                    FunctionId::NewError,
                    args,
                ));
            } else {
                Self::visit_for_accumulator_value(this, object_expression);
                let object = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), object);
                let mut is_object = BytecodeLabel::new();
                BytecodeArrayBuilder::jump_if_js_receiver(Self::builder(this), &raw mut is_object);
                let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 3);
                BytecodeArrayBuilder::throw(BytecodeArrayBuilder::call_runtime_with_args(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::load_literal_ast_raw_string(
                            BytecodeArrayBuilder::store_accumulator_in_register(
                                BytecodeArrayBuilder::load_literal(
                                    BytecodeArrayBuilder::store_accumulator_in_register(
                                        Self::builder(this),
                                        args.index(2),
                                    ),
                                    Smi::from_enum_message_template(MessageTemplate::InvalidInOperatorUse),
                                ),
                                args.index(0),
                            ),
                            Variable::raw_name(private_name),
                        ),
                        args.index(1),
                    ),
                    FunctionId::NewTypeError,
                    args,
                ));
                BytecodeArrayBuilder::bind(Self::builder(this), &raw mut is_object);
                Self::build_variable_load_for_accumulator_value(
                    this,
                    ClassScope::class_variable(scope),
                    HoleCheckMode::Elided,
                    TypeofMode::NotInside,
                );
                BytecodeArrayBuilder::compare_reference(Self::builder(this), object);
            }
        } else {
            Self::build_variable_load_for_accumulator_value(
                this,
                ClassScope::brand(scope),
                HoleCheckMode::Elided,
                TypeofMode::NotInside,
            );
            let brand = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), brand);
            Self::visit_for_accumulator_value(this, object_expression);
            BytecodeArrayBuilder::set_expression_position(Self::builder(this), object_expression);
            let slot = FeedbackVectorSpec::add_keyed_has_ic_slot(Self::feedback_spec(this));
            BytecodeArrayBuilder::compare_operation(
                Self::builder(this),
                TokenValue::In,
                brand,
                Self::feedback_index(this, slot),
            );
            ExpressionResultScope::set_result_is_boolean(Self::execution_result(this));
        }
    }

    pub unsafe fn build_private_brand_check(this: *mut Self, property: *mut Property, object: Register) {
        let private_name = VariableProxy::var(AstNode::as_variable_proxy(Property::key(property) as *mut AstNode));
        let scope = Scope::as_class_scope(Variable::scope(private_name));
        BytecodeArrayBuilder::set_expression_position(Self::builder(this), property as *mut Expression);
        if Variable::is_static(private_name) {
            // For static private methods, the only valid receiver is the class.
            // Load the class constructor.
            if ClassScope::class_variable(scope).is_null() {
                // If the static private method has not been used used in source
                // code (either explicitly or through the presence of eval), but is
                // accessed by the debugger at runtime, reference to the class variable
                // is not available since it was not be context-allocated. Therefore we
                // can't build a branch check, and throw an reference_error as if the
                // method was optimized away.
                // TODO(joyee): get a reference to the class constructor through
                // something other than scope->class_variable() in this scenario.
                let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
                let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
                BytecodeArrayBuilder::throw(BytecodeArrayBuilder::call_runtime_with_args(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::load_literal_ast_raw_string(
                            BytecodeArrayBuilder::store_accumulator_in_register(
                                BytecodeArrayBuilder::load_literal(
                                    Self::builder(this),
                                    Smi::from_enum_message_template(
                                        MessageTemplate::InvalidUnusedPrivateStaticMethodAccessedByDebugger,
                                    ),
                                ),
                                args.index(0),
                            ),
                            Variable::raw_name(private_name),
                        ),
                        args.index(1),
                    ),
                    FunctionId::NewError,
                    args,
                ));
            } else {
                Self::build_variable_load_for_accumulator_value(
                    this,
                    ClassScope::class_variable(scope),
                    HoleCheckMode::Elided,
                    TypeofMode::NotInside,
                );
                let mut return_check = BytecodeLabel::new();
                BytecodeArrayBuilder::jump_if_true(
                    BytecodeArrayBuilder::compare_reference(Self::builder(this), object),
                    ToBooleanMode::AlreadyBoolean,
                    &raw mut return_check,
                );
                let name = Variable::raw_name(ClassScope::class_variable(scope));
                let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
                let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
                BytecodeArrayBuilder::throw(BytecodeArrayBuilder::call_runtime_with_args(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::load_literal_ast_raw_string(
                            BytecodeArrayBuilder::store_accumulator_in_register(
                                BytecodeArrayBuilder::load_literal(
                                    Self::builder(this),
                                    Smi::from_enum_message_template(MessageTemplate::InvalidPrivateBrandStatic),
                                ),
                                args.index(0),
                            ),
                            name,
                        ),
                        args.index(1),
                    ),
                    FunctionId::NewTypeError,
                    args,
                ));
                BytecodeArrayBuilder::bind(Self::builder(this), &raw mut return_check);
            }
        } else {
            Self::build_variable_load_for_accumulator_value(
                this,
                ClassScope::brand(scope),
                HoleCheckMode::Elided,
                TypeofMode::NotInside,
            );
            BytecodeArrayBuilder::load_keyed_property(
                Self::builder(this),
                object,
                Self::feedback_index(this, FeedbackVectorSpec::add_keyed_load_ic_slot(Self::feedback_spec(this))),
            );
        }
    }

    pub unsafe fn visit_property_load_for_register(
        this: *mut Self,
        obj: Register,
        expr: *mut Property,
        destination: Register,
    ) {
        rt::object!(result_scope = ValueResultScope::construct(this));
        Self::visit_property_load(this, obj, expr);
        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), destination);
    }

    /// Visit a named super property load. The optional
    /// |opt_receiver_out| register will have the receiver stored to it
    /// if it's a valid register. The loaded value is placed in the
    /// accumulator.
    pub unsafe fn visit_named_super_property_load(
        this: *mut Self,
        property: *mut Property,
        opt_receiver_out: Register,
    ) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
        if (*V8_FLAGS.p()).super_ic.to_bool() {
            let receiver = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            Self::build_this_variable_load(this);
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), receiver);
            Self::build_variable_load(
                this,
                VariableProxy::var(
                    (*AstNode::as_super_property_reference(Property::obj(property) as *mut AstNode)).home_object(),
                ),
                HoleCheckMode::Elided,
                TypeofMode::NotInside,
            );
            BytecodeArrayBuilder::set_expression_position(Self::builder(this), property as *mut Expression);
            let name = Literal::as_raw_property_name(AstNode::as_literal(Property::key(property) as *mut AstNode));
            let slot = Self::get_cached_load_super_ic_slot(this, name);
            BytecodeArrayBuilder::load_named_property_from_super(
                Self::builder(this),
                receiver,
                name,
                Self::feedback_index(this, slot),
            );
            if opt_receiver_out.is_valid() {
                BytecodeArrayBuilder::move_register(Self::builder(this), receiver, opt_receiver_out);
            }
        } else {
            let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 3);
            Self::build_this_variable_load(this);
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), args.index(0));
            Self::build_variable_load(
                this,
                VariableProxy::var(
                    (*AstNode::as_super_property_reference(Property::obj(property) as *mut AstNode)).home_object(),
                ),
                HoleCheckMode::Elided,
                TypeofMode::NotInside,
            );
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), args.index(1));
            BytecodeArrayBuilder::set_expression_position(Self::builder(this), property as *mut Expression);
            BytecodeArrayBuilder::call_runtime_with_args(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_literal_ast_raw_string(
                        Self::builder(this),
                        Literal::as_raw_property_name(AstNode::as_literal(Property::key(property) as *mut AstNode)),
                    ),
                    args.index(2),
                ),
                FunctionId::LoadFromSuper,
                args,
            );
            if opt_receiver_out.is_valid() {
                BytecodeArrayBuilder::move_register(Self::builder(this), args.index(0), opt_receiver_out);
            }
        }
    }

    /// Visit a keyed super property load. The optional
    /// |opt_receiver_out| register will have the receiver stored to it
    /// if it's a valid register. The loaded value is placed in the
    /// accumulator.
    pub unsafe fn visit_keyed_super_property_load(
        this: *mut Self,
        property: *mut Property,
        opt_receiver_out: Register,
    ) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
        let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 3);
        Self::build_this_variable_load(this);
        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), args.index(0));
        Self::build_variable_load(
            this,
            VariableProxy::var(
                (*AstNode::as_super_property_reference(Property::obj(property) as *mut AstNode)).home_object(),
            ),
            HoleCheckMode::Elided,
            TypeofMode::NotInside,
        );
        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), args.index(1));
        Self::visit_for_register_value_with_destination(this, Property::key(property), args.index(2));
        BytecodeArrayBuilder::set_expression_position(Self::builder(this), property as *mut Expression);
        BytecodeArrayBuilder::call_runtime_with_args(Self::builder(this), FunctionId::LoadKeyedFromSuper, args);
        if opt_receiver_out.is_valid() {
            BytecodeArrayBuilder::move_register(Self::builder(this), args.index(0), opt_receiver_out);
        }
    }

    pub unsafe fn build_optional_chain(this: *mut Self, expression_func: VisitOptionalChainClosure) {
        Self::build_optional_chain_expression_func::<VisitOptionalChainClosure, BuildOptionalChainClosure>(
            this,
            expression_func,
            BuildOptionalChainClosure { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildOptionalChainClosure {
    pub this_: *mut BytecodeGenerator,
}

impl BuildOptionalChainClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeArrayBuilder::load_undefined(BytecodeGenerator::builder((*this).this_));
    }
}

pub trait Call_6: Sized {
    unsafe fn call(this: *const Self);
}

impl Call_6 for BuildOptionalChainClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { BuildOptionalChainClosure::call(this) }
}

impl BytecodeGenerator {
    pub unsafe fn visit_optional_chain(this: *mut Self, mut expr: *mut OptionalChain) {
        Self::build_optional_chain(this, VisitOptionalChainClosure { this_: this, expr: &raw mut expr });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitOptionalChainClosure {
    pub this_: *mut BytecodeGenerator,
    pub expr: *mut *mut OptionalChain,
}

impl VisitOptionalChainClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeGenerator::visit_for_accumulator_value((*this).this_, (**(*this).expr).expression());
    }
}

pub trait Call_7: Sized {
    unsafe fn call(this: *const Self);
}

impl Call_7 for VisitOptionalChainClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { VisitOptionalChainClosure::call(this) }
}

impl BytecodeGenerator {
    pub unsafe fn visit_property(this: *mut Self, expr: *mut Property) {
        let property_kind = Property::get_assign_type(expr);
        if !matches!(property_kind, AssignType::NAMED_SUPER_PROPERTY | AssignType::KEYED_SUPER_PROPERTY) {
            let obj = Self::visit_for_register_value(this, Property::obj(expr));
            Self::visit_property_load(this, obj, expr);
        } else {
            Self::visit_property_load(this, Register::invalid_value(), expr);
        }
    }

    /// Visit the arguments expressions in |args| and store them in |args_regs|,
    /// growing |args_regs| for each argument visited.
    pub unsafe fn visit_arguments(
        this: *mut Self,
        args: *const ZoneList<*mut Expression>,
        arg_regs: *mut RegisterList,
    ) {
        // Visit arguments.
        BytecodeArrayBuilder::update_max_arguments(Self::builder(this), ZoneList::<*mut Expression>::length(args));
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(args) {
            Self::visit_and_push_into_register_list(this, *ZoneList::<*mut Expression>::at(args, i), arg_regs);
            i += 1;
        }
    }

    pub unsafe fn visit_call(this: *mut Self, mut expr: *mut ast::Call) {
        let callee_expr = CallBase::expression(expr as *const CallBase);
        let call_type = ast::Call::get_call_type(expr);
        if matches!(call_type, CallType::SUPER_CALL) {
            Self::visit_call_super(this, expr);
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
        let eval_with_final_spread = matches!(spread_position, SpreadPosition::HasFinalSpread)
            && ast::Call::is_possibly_eval(expr)
            && ZoneList::<*mut Expression>::length(CallBase::arguments(expr as *const CallBase)) > 0;
        let use_reflect_apply = matches!(spread_position, SpreadPosition::HasNonFinalSpread) || eval_with_final_spread;
        // Grow the args list as we visit receiver / arguments to avoid allocating all
        // the registers up-front. Otherwise these registers are unavailable during
        // receiver / argument visiting and we can end up with memory leaks due to
        // registers keeping objects alive.
        let mut args = BytecodeRegisterAllocator::new_growable_register_list(Self::register_allocator(this));
        // The callee is the first register in args for ease of calling %reflect_apply
        // if we have a non-final spread. For all other cases it is popped from args
        // before emitting the call below.
        let callee = BytecodeRegisterAllocator::grow_register_list(Self::register_allocator(this), &raw mut args);
        let mut implicit_undefined_receiver = false;
        // TODO(petermarshall): We have a lot of call bytecodes that are very similar,
        // see if we can reduce the number by adding a separate argument which
        // specifies the call type (e.g., property, spread, tailcall, etc.).

        // Prepare the callee and the receiver to the function call. This depends on
        // the semantics of the underlying call type.
        match call_type {
            CallType::NAMED_PROPERTY_CALL | CallType::KEYED_PROPERTY_CALL | CallType::PRIVATE_CALL => {
                let mut property = AstNode::as_property(callee_expr as *mut AstNode);
                Self::visit_and_push_into_register_list(this, Property::obj(property), &raw mut args);
                Self::visit_property_load_for_register(this, args.last_register(), property, callee);
            }
            CallType::GLOBAL_CALL => {
                // Receiver is undefined for global calls.
                if matches!(spread_position, SpreadPosition::NoSpread) {
                    implicit_undefined_receiver = true;
                } else {
                    // TODO(leszeks): There's no special bytecode for tail calls or spread
                    // calls with an undefined receiver, so just push undefined ourselves.
                    Self::build_push_undefined_into_register_list(this, &raw mut args);
                }
                // Load callee as a global variable.
                let proxy = AstNode::as_variable_proxy(callee_expr as *mut AstNode);
                Self::build_variable_load_for_accumulator_value(
                    this,
                    VariableProxy::var(proxy),
                    VariableProxy::hole_check_mode(proxy),
                    TypeofMode::NotInside,
                );
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), callee);
            }
            CallType::WITH_CALL => {
                let receiver =
                    BytecodeRegisterAllocator::grow_register_list(Self::register_allocator(this), &raw mut args);
                {
                    let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(this));
                    let name = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                    // Call %LoadLookupSlotForCall to get the callee and receiver.
                    let result_pair = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
                    let variable = VariableProxy::var(AstNode::as_variable_proxy(callee_expr as *mut AstNode));
                    BytecodeArrayBuilder::move_register(
                        BytecodeArrayBuilder::move_register(
                            BytecodeArrayBuilder::call_runtime_for_pair_register(
                                BytecodeArrayBuilder::store_accumulator_in_register(
                                    BytecodeArrayBuilder::load_literal_ast_raw_string(
                                        Self::builder(this),
                                        Variable::raw_name(variable),
                                    ),
                                    name,
                                ),
                                FunctionId::LoadLookupSlotForCall,
                                name,
                                result_pair,
                            ),
                            result_pair.index(0),
                            callee,
                        ),
                        result_pair.index(1),
                        receiver,
                    );
                }
            }
            CallType::OTHER_CALL => {
                // Receiver is undefined for other calls.
                if matches!(spread_position, SpreadPosition::NoSpread) {
                    implicit_undefined_receiver = true;
                } else {
                    // TODO(leszeks): There's no special bytecode for tail calls or spread
                    // calls with an undefined receiver, so just push undefined ourselves.
                    Self::build_push_undefined_into_register_list(this, &raw mut args);
                }
                Self::visit_for_register_value_with_destination(this, callee_expr, callee);
            }
            CallType::NAMED_SUPER_PROPERTY_CALL => {
                let receiver =
                    BytecodeRegisterAllocator::grow_register_list(Self::register_allocator(this), &raw mut args);
                let mut property = AstNode::as_property(callee_expr as *mut AstNode);
                Self::visit_named_super_property_load(this, property, receiver);
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), callee);
            }
            CallType::KEYED_SUPER_PROPERTY_CALL => {
                let receiver =
                    BytecodeRegisterAllocator::grow_register_list(Self::register_allocator(this), &raw mut args);
                let mut property = AstNode::as_property(callee_expr as *mut AstNode);
                Self::visit_keyed_super_property_load(this, property, receiver);
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), callee);
            }
            CallType::NAMED_OPTIONAL_CHAIN_PROPERTY_CALL
            | CallType::KEYED_OPTIONAL_CHAIN_PROPERTY_CALL
            | CallType::PRIVATE_OPTIONAL_CHAIN_CALL => {
                let chain = AstNode::as_optional_chain(callee_expr as *mut AstNode);
                let mut property = AstNode::as_property((*chain).expression() as *mut AstNode);
                Self::build_optional_chain_expression_func::<
                    BytecodeGeneratorVisitCallClosure,
                    BytecodeGeneratorVisitCallClosure_2,
                >(
                    this,
                    BytecodeGeneratorVisitCallClosure { this_: this, property: &raw mut property, args: &raw mut args },
                    BytecodeGeneratorVisitCallClosure_2 { this_: this, args: &raw mut args },
                );
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), callee);
            }
            CallType::SUPER_CALL => {
                unreachable!();
            }
        }
        if ast::Call::is_optional_chain_link(expr) {
            let right_range = Self::allocate_block_coverage_slot_if_enabled(
                this,
                &raw mut (*expr).base.base.base,
                SourceRangeKind::Right,
            );
            BytecodeArrayBuilder::jump_if_undefined_or_null(
                BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), callee),
                BytecodeLabels::make((*this).optional_chaining_null_labels),
            );
            Self::build_increment_block_coverage_counter_if_enabled(this, right_range);
        }
        let mut receiver_arg_count: i32 = -1;
        if use_reflect_apply {
            // If we're building %reflect_apply, build the array literal and put it in
            // the 3rd argument.
            Self::build_create_array_literal(
                this,
                CallBase::arguments(expr as *const CallBase),
                std::ptr::null_mut::<ArrayLiteral>(),
            );
            BytecodeArrayBuilder::store_accumulator_in_register(
                Self::builder(this),
                BytecodeRegisterAllocator::grow_register_list(Self::register_allocator(this), &raw mut args),
            );
        } else {
            // If we're not building %reflect_apply and don't need to build an array
            // literal, pop the callee and evaluate all arguments to the function call
            // and store in sequential args registers.
            args = args.pop_left();
            Self::visit_arguments(this, CallBase::arguments(expr as *const CallBase), &raw mut args);
            receiver_arg_count = if implicit_undefined_receiver { 0 } else { 1 };
            check_eq!(
                receiver_arg_count
                    .wrapping_add(ZoneList::<*mut Expression>::length(CallBase::arguments(expr as *const CallBase))),
                args.register_count(),
                c"receiver_arg_count + expr->arguments()->length() == args.register_count()"
            );
        }
        // Resolve callee for a potential direct eval call. This block will mutate the
        // callee value.
        if ast::Call::is_possibly_eval(expr)
            && ZoneList::<*mut Expression>::length(CallBase::arguments(expr as *const CallBase)) > 0
        {
            let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(this));
            let runtime_call_args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 6);
            // Set up arguments for ResolvePossiblyDirectEval by copying callee, source
            // strings and function closure, and loading language and
            // position.

            // Move the first arg.
            if use_reflect_apply {
                let feedback_slot_index =
                    Self::feedback_index(this, FeedbackVectorSpec::add_keyed_load_ic_slot(Self::feedback_spec(this)));
                let args_array = args.index(2);
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_keyed_property(
                        BytecodeArrayBuilder::load_literal(Self::builder(this), Smi::from_int(0)),
                        args_array,
                        feedback_slot_index,
                    ),
                    runtime_call_args.index(1),
                );
            } else {
                BytecodeArrayBuilder::move_register(
                    Self::builder(this),
                    args.index(receiver_arg_count as usize),
                    runtime_call_args.index(1),
                );
            }
            let mut scope_with_context = Self::current_scope(this);
            let mut private_name_lookup_skips_outer_class = false;
            if !Scope::needs_context(scope_with_context) {
                private_name_lookup_skips_outer_class =
                    Scope::private_name_lookup_skips_outer_class(scope_with_context);
                scope_with_context = Scope::get_outer_scope_with_context(scope_with_context);
            } else if Scope::is_class_scope(scope_with_context) {
                private_name_lookup_skips_outer_class =
                    ClassScope::is_parsing_heritage(Scope::as_class_scope(scope_with_context));
            }
            if !scope_with_context.is_null()
                && Scope::is_outer_scope_up_to_closure_scope_of(scope_with_context, Self::current_scope(this))
            {
                ZoneVectorCall::emplace_back_ptr_ref(
                    &raw mut (*this).eval_calls,
                    &raw mut expr,
                    &raw mut scope_with_context,
                );
            }
            let eval_flags = ResolveEvalFlags::encode(Self::language_mode(this), private_name_lookup_skips_outer_class);
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_literal(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::load_literal(
                            BytecodeArrayBuilder::store_accumulator_in_register(
                                BytecodeArrayBuilder::load_literal(
                                    BytecodeArrayBuilder::move_register(
                                        BytecodeArrayBuilder::move_register(
                                            Self::builder(this),
                                            callee,
                                            runtime_call_args.index(0),
                                        ),
                                        Register::function_closure(),
                                        runtime_call_args.index(2),
                                    ),
                                    Smi::from_int(eval_flags),
                                ),
                                runtime_call_args.index(3),
                            ),
                            Smi::from_int(ast::Call::eval_scope_info_index(expr) as i32),
                        ),
                        runtime_call_args.index(4),
                    ),
                    Smi::from_int((*expr).base.base.base.position()),
                ),
                runtime_call_args.index(5),
            );
            // Call ResolvePossiblyDirectEval and modify the callee.
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::call_runtime_with_args(
                    Self::builder(this),
                    FunctionId::ResolvePossiblyDirectEval,
                    runtime_call_args,
                ),
                callee,
            );
        }
        BytecodeArrayBuilder::set_expression_position(Self::builder(this), &raw mut (*expr).base.base);
        if use_reflect_apply {
            BytecodeArrayBuilder::call_js_runtime(Self::builder(this), ContextField::REFLECT_APPLY_INDEX as i32, args);
        } else if matches!(spread_position, SpreadPosition::HasFinalSpread) {
            BytecodeArrayBuilder::call_with_spread(
                Self::builder(this),
                callee,
                args,
                Self::feedback_index(this, FeedbackVectorSpec::add_call_ic_slot(Self::feedback_spec(this))),
            );
        } else if matches!(call_type, CallType::NAMED_PROPERTY_CALL | CallType::KEYED_PROPERTY_CALL) {
            BytecodeArrayBuilder::call_property(
                Self::builder(this),
                callee,
                args,
                Self::feedback_index(this, FeedbackVectorSpec::add_call_ic_slot(Self::feedback_spec(this))),
            );
        } else if implicit_undefined_receiver {
            BytecodeArrayBuilder::call_undefined_receiver(
                Self::builder(this),
                callee,
                args,
                Self::feedback_index(this, FeedbackVectorSpec::add_call_ic_slot(Self::feedback_spec(this))),
            );
        } else {
            BytecodeArrayBuilder::call_any_receiver(
                Self::builder(this),
                callee,
                args,
                Self::feedback_index(this, FeedbackVectorSpec::add_call_ic_slot(Self::feedback_spec(this))),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorVisitCallClosure {
    pub this_: *mut BytecodeGenerator,
    pub property: *mut *mut Property,
    pub args: *mut RegisterList,
}

impl BytecodeGeneratorVisitCallClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeGenerator::visit_and_push_into_register_list(
            (*this).this_,
            Property::obj(*(*this).property),
            (*this).args,
        );
        BytecodeGenerator::visit_property_load((*this).this_, (*(*this).args).last_register(), *(*this).property);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGeneratorVisitCallClosure_2 {
    pub this_: *mut BytecodeGenerator,
    pub args: *mut RegisterList,
}

impl BytecodeGeneratorVisitCallClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BytecodeArrayBuilder::store_accumulator_in_register(
            BytecodeArrayBuilder::load_undefined(BytecodeGenerator::builder((*this).this_)),
            (*(*this).args).last_register(),
        );
    }
}

impl Call_7 for BytecodeGeneratorVisitCallClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) { BytecodeGeneratorVisitCallClosure::call(this) }
}

impl Call_6 for BytecodeGeneratorVisitCallClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self) { BytecodeGeneratorVisitCallClosure_2::call(this) }
}

impl BytecodeGenerator {
    pub unsafe fn visit_call_super(this: *mut Self, expr: *mut ast::Call) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
        let super_ = AstNode::as_super_call_reference(CallBase::expression(expr as *const CallBase) as *mut AstNode);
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
            Self::visit_for_register_value(this, SuperCallReference::this_function_var(super_) as *mut Expression);
        // This register will initially hold the constructor, then afterward it will
        // hold the instance -- the lifetimes of the two don't need to overlap, and
        // this way find_non_default_constructor_or_construct can choose to write either
        // the instance or the constructor into the same register.
        let constructor_then_instance = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        let mut super_ctor_call_done = BytecodeLabel::new();
        if matches!(spread_position, SpreadPosition::HasNonFinalSpread) {
            let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(this));
            let mut construct_args = RegisterList::with_r(constructor_then_instance);
            let constructor = &raw const constructor_then_instance;
            // Generate the array containing all arguments.
            Self::build_create_array_literal(this, args, std::ptr::null_mut::<ArrayLiteral>());
            let args_array =
                BytecodeRegisterAllocator::grow_register_list(Self::register_allocator(this), &raw mut construct_args);
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), args_array);
            let new_target =
                BytecodeRegisterAllocator::grow_register_list(Self::register_allocator(this), &raw mut construct_args);
            Self::visit_for_register_value_with_destination(
                this,
                SuperCallReference::new_target_var(super_) as *mut Expression,
                new_target,
            );
            Self::build_get_and_check_super_constructor(
                this,
                this_function,
                new_target,
                *constructor,
                &raw mut super_ctor_call_done,
            );
            // Now pass that array to %reflect_construct.
            BytecodeArrayBuilder::call_js_runtime(
                Self::builder(this),
                ContextField::REFLECT_CONSTRUCT_INDEX as i32,
                construct_args,
            );
        } else {
            let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(this));
            let mut args_regs = BytecodeRegisterAllocator::new_growable_register_list(Self::register_allocator(this));
            Self::visit_arguments(this, args, &raw mut args_regs);
            // The new target is loaded into the new_target register from the
            // {new.target} variable.
            let new_target = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            Self::visit_for_register_value_with_destination(
                this,
                SuperCallReference::new_target_var(super_) as *mut Expression,
                new_target,
            );
            let constructor = &raw const constructor_then_instance;
            Self::build_get_and_check_super_constructor(
                this,
                this_function,
                new_target,
                *constructor,
                &raw mut super_ctor_call_done,
            );
            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), new_target);
            BytecodeArrayBuilder::set_expression_position(Self::builder(this), &raw mut (*expr).base.base);
            let feedback_slot_index =
                Self::feedback_index(this, FeedbackVectorSpec::add_call_ic_slot(Self::feedback_spec(this)));
            if matches!(spread_position, SpreadPosition::HasFinalSpread) {
                BytecodeArrayBuilder::construct_with_spread(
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
                BytecodeArrayBuilder::construct(Self::builder(this), *constructor, args_regs, feedback_slot_index);
            }
        }
        // From here onwards, constructor_then_instance will hold the instance.
        let instance = &raw const constructor_then_instance;
        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), *instance);
        BytecodeArrayBuilder::bind(Self::builder(this), &raw mut super_ctor_call_done);
        Self::build_instance_initialization_after_super_call(this, this_function, *instance);
        BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), *instance);
    }

    pub unsafe fn build_instance_initialization_after_super_call(
        this: *mut Self,
        this_function: Register,
        instance: Register,
    ) {
        // Explicit calls to the super constructor using super() perform an
        // implicit binding assignment to the 'this' variable.
        //
        // Default constructors don't need have to do the assignment because
        // 'this' isn't accessed in default constructors.
        if !is_default_constructor(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(this)))) {
            let var = DeclarationScope::receiver(Scope::get_receiver_scope(Self::closure_scope(this) as *mut Scope));
            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), instance);
            Self::build_variable_assignment(
                this,
                var,
                TokenValue::Init,
                HoleCheckMode::Required,
                LookupHoistingMode::Normal,
            );
        }
        // The constructor scope always needs ScopeInfo, so we are certain that
        // the first constructor scope found in the outer scope chain is the
        // scope that we are looking for for this super() call.
        // Note that this doesn't necessarily mean that the constructor needs
        // a context, if it doesn't this would get handled specially in
        // build_private_brand_initialization().
        let constructor_scope =
            Scope::get_constructor_scope(UnoptimizedCompilationInfo::scope(Self::info(this)) as *mut Scope);
        // We can rely on the class_scope_has_private_brand bit to tell if the
        // constructor needs private brand initialization, and if that's
        // the case we are certain that its outer class scope requires a context to
        // keep the brand variable, so we can just get the brand variable
        // from the outer scope.
        if DeclarationScope::class_scope_has_private_brand(constructor_scope) {
            let class_scope = Scope::as_class_scope(Scope::outer_scope(constructor_scope as *const Scope));
            let brand = ClassScope::brand(class_scope);
            Self::build_private_brand_initialization(this, instance, brand);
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
            || !is_derived_constructor(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(this))))
        {
            Self::build_instance_member_initialization(this, this_function, instance);
        }
    }

    pub unsafe fn build_get_and_check_super_constructor(
        this: *mut Self,
        this_function: Register,
        new_target: Register,
        constructor: Register,
        super_ctor_call_done: *mut BytecodeLabel,
    ) {
        let omit_super_ctor = (*V8_FLAGS.p()).omit_default_ctors.to_bool()
            && is_derived_constructor(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(this))));
        if omit_super_ctor {
            Self::build_super_call_optimization(this, this_function, new_target, constructor, super_ctor_call_done);
        } else {
            BytecodeArrayBuilder::get_super_constructor(
                BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), this_function),
                constructor,
            );
        }
        // Check if the constructor is in fact a constructor.
        BytecodeArrayBuilder::throw_if_not_super_constructor(Self::builder(this), constructor);
    }

    pub unsafe fn build_super_call_optimization(
        this: *mut Self,
        this_function: Register,
        new_target: Register,
        constructor_then_instance: Register,
        super_ctor_call_done: *mut BytecodeLabel,
    ) {
        let output = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
        BytecodeArrayBuilder::find_non_default_constructor_or_construct(
            Self::builder(this),
            this_function,
            new_target,
            output,
        );
        BytecodeArrayBuilder::move_register(Self::builder(this), output.index(1), constructor_then_instance);
        BytecodeArrayBuilder::jump_if_true(
            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), output.index(0)),
            ToBooleanMode::AlreadyBoolean,
            super_ctor_call_done,
        );
    }

    pub unsafe fn visit_call_new(this: *mut Self, expr: *mut CallNew) {
        let mut args = BytecodeRegisterAllocator::new_growable_register_list(Self::register_allocator(this));
        // Load the constructor. It's in the first register in args for ease of
        // calling %reflect_construct if we have a non-final spread. For all other
        // cases it is popped before emitting the construct below.
        Self::visit_and_push_into_register_list(this, CallBase::expression(expr as *const CallBase), &raw mut args);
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
        if matches!(spread_position, SpreadPosition::HasNonFinalSpread) {
            Self::build_create_array_literal(
                this,
                CallBase::arguments(expr as *const CallBase),
                std::ptr::null_mut::<ArrayLiteral>(),
            );
            BytecodeArrayBuilder::set_expression_position(Self::builder(this), &raw mut (*expr).base.base);
            BytecodeArrayBuilder::call_js_runtime(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    Self::builder(this),
                    BytecodeRegisterAllocator::grow_register_list(Self::register_allocator(this), &raw mut args),
                ),
                ContextField::REFLECT_CONSTRUCT_INDEX as i32,
                args,
            );
            return;
        }
        let constructor = args.first_register();
        args = args.pop_left();
        Self::visit_arguments(this, CallBase::arguments(expr as *const CallBase), &raw mut args);
        // The accumulator holds new target which is the same as the
        // constructor for CallNew.
        BytecodeArrayBuilder::set_expression_position(Self::builder(this), &raw mut (*expr).base.base);
        BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), constructor);
        let feedback_slot_index =
            Self::feedback_index(this, FeedbackVectorSpec::add_call_ic_slot(Self::feedback_spec(this)));
        if matches!(spread_position, SpreadPosition::HasFinalSpread) {
            BytecodeArrayBuilder::construct_with_spread(Self::builder(this), constructor, args, feedback_slot_index);
        } else {
            BytecodeArrayBuilder::construct(Self::builder(this), constructor, args, feedback_slot_index);
        }
    }

    pub unsafe fn visit_super_call_forward_args(this: *mut Self, expr: *mut SuperCallForwardArgs) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
        let super_ = (*expr).expression();
        let this_function =
            Self::visit_for_register_value(this, SuperCallReference::this_function_var(super_) as *mut Expression);
        let new_target =
            Self::visit_for_register_value(this, SuperCallReference::new_target_var(super_) as *mut Expression);
        // This register initially holds the constructor, then the instance.
        let constructor_then_instance = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        let mut super_ctor_call_done = BytecodeLabel::new();
        let constructor = &raw const constructor_then_instance;
        Self::build_get_and_check_super_constructor(
            this,
            this_function,
            new_target,
            *constructor,
            &raw mut super_ctor_call_done,
        );
        BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), new_target);
        BytecodeArrayBuilder::set_expression_position(Self::builder(this), expr as *mut Expression);
        let feedback_slot_index =
            Self::feedback_index(this, FeedbackVectorSpec::add_call_ic_slot(Self::feedback_spec(this)));
        BytecodeArrayBuilder::construct_forward_all_args(Self::builder(this), *constructor, feedback_slot_index);
        // From here onwards, constructor_then_instance holds the instance.
        let instance = &raw const constructor_then_instance;
        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), *instance);
        BytecodeArrayBuilder::bind(Self::builder(this), &raw mut super_ctor_call_done);
        Self::build_instance_initialization_after_super_call(this, this_function, *instance);
        BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), *instance);
    }

    pub unsafe fn visit_call_runtime(this: *mut Self, expr: *mut CallRuntime) {
        // Evaluate all arguments to the runtime call.
        let mut args = BytecodeRegisterAllocator::new_growable_register_list(Self::register_allocator(this));
        Self::visit_arguments(this, CallRuntime::arguments(expr), &raw mut args);
        let function_id = (*CallRuntime::function(expr)).function_id;
        BytecodeArrayBuilder::call_runtime_with_args(Self::builder(this), function_id, args);
    }

    /// Dispatched from visit_unary_operation.
    pub unsafe fn visit_void(this: *mut Self, expr: *mut UnaryOperation) {
        Self::visit_for_effect(this, (*expr).expression());
        BytecodeArrayBuilder::load_undefined(Self::builder(this));
    }

    /// Visits a typeof expression for the value on which to perform the typeof.
    pub unsafe fn visit_for_type_of_value(this: *mut Self, expr: *mut Expression) {
        if (*expr).base.is_variable_proxy() {
            // Typeof does not throw a reference error on global variables, hence we
            // perform a non-contextual load in case the operand is a variable proxy.
            let proxy = AstNode::as_variable_proxy(expr as *mut AstNode);
            Self::build_variable_load_for_accumulator_value(
                this,
                VariableProxy::var(proxy),
                VariableProxy::hole_check_mode(proxy),
                TypeofMode::Inside,
            );
        } else {
            Self::visit_for_accumulator_value(this, expr);
        }
    }

    pub unsafe fn visit_type_of(this: *mut Self, expr: *mut UnaryOperation) {
        Self::visit_for_type_of_value(this, (*expr).expression());
        BytecodeArrayBuilder::type_of(
            Self::builder(this),
            Self::feedback_index(this, FeedbackVectorSpec::add_type_of_slot(Self::feedback_spec(this))),
        );
        ExpressionResultScope::set_result_is_internalized_string(Self::execution_result(this));
    }

    pub unsafe fn visit_not(this: *mut Self, expr: *mut UnaryOperation) {
        if ExpressionResultScope::is_effect(Self::execution_result(this)) {
            Self::visit_for_effect(this, (*expr).expression());
        } else if ExpressionResultScope::is_test(Self::execution_result(this)) {
            // No actual logical negation happening, we just swap the control flow, by
            // swapping the target labels and the fallthrough branch, and visit in the
            // same test result context.
            let test_result = ExpressionResultScope::as_test(Self::execution_result(this));
            TestResultScope::invert_control_flow(test_result);
            Self::visit_in_same_test_execution_scope(this, (*expr).expression());
        } else {
            let unary_op = AstNode::as_unary_operation((*expr).expression() as *mut AstNode);
            if !unary_op.is_null() && matches!((*unary_op).op(), TokenValue::Not) {
                // Shortcut repeated nots, to capture the `!!foo` pattern for converting
                // expressions to booleans.
                let type_hint = Self::visit_for_accumulator_value(this, (*unary_op).expression());
                BytecodeArrayBuilder::to_boolean(Self::builder(this), Self::to_boolean_mode_from_type_hint(type_hint));
            } else {
                let type_hint = Self::visit_for_accumulator_value(this, (*expr).expression());
                BytecodeArrayBuilder::logical_not(Self::builder(this), Self::to_boolean_mode_from_type_hint(type_hint));
            }
            // Always returns a boolean value.
            ExpressionResultScope::set_result_is_boolean(Self::execution_result(this));
        }
    }

    pub unsafe fn visit_unary_operation(this: *mut Self, expr: *mut UnaryOperation) {
        match (*expr).op() {
            TokenValue::Not => {
                Self::visit_not(this, expr);
            }
            TokenValue::TypeOf => {
                Self::visit_type_of(this, expr);
            }
            TokenValue::Void => {
                Self::visit_void(this, expr);
            }
            TokenValue::Delete => {
                Self::visit_delete(this, expr);
            }
            TokenValue::Add => {
                Self::visit_for_accumulator_value(this, (*expr).expression());
                BytecodeArrayBuilder::set_expression_position(Self::builder(this), expr as *mut Expression);
                BytecodeArrayBuilder::unary_operation(
                    Self::builder(this),
                    (*expr).op(),
                    Self::feedback_index(this, FeedbackVectorSpec::add_binary_op_ic_slot(Self::feedback_spec(this))),
                );
            }
            TokenValue::Sub | TokenValue::BitNot => {
                Self::visit_for_accumulator_value(this, (*expr).expression());
                BytecodeArrayBuilder::set_expression_position(Self::builder(this), expr as *mut Expression);
                BytecodeArrayBuilder::unary_operation(Self::builder(this), (*expr).op(), FEEDBACK_IS_EMBEDDED);
            }
            _ => {
                unreachable!();
            }
        }
    }

    pub unsafe fn visit_delete(this: *mut Self, unary: *mut UnaryOperation) {
        let expr = (*unary).expression();
        if (*expr).base.is_property() {
            // Delete of an object property is allowed both in sloppy
            // and strict modes.
            let property = AstNode::as_property(expr as *mut AstNode);
            if Property::is_super_access(property) {
                // Delete of super access is not allowed.
                Self::build_this_variable_load(this);
                Self::visit_for_effect(this, Property::key(property));
                BytecodeArrayBuilder::call_runtime(Self::builder(this), FunctionId::ThrowUnsupportedSuperError);
            } else {
                let object = Self::visit_for_register_value(this, Property::obj(property));
                Self::visit_for_accumulator_value(this, Property::key(property));
                BytecodeArrayBuilder::delete(Self::builder(this), object, Self::language_mode(this));
            }
        } else if (*expr).base.is_optional_chain() {
            let expr_inner = (*AstNode::as_optional_chain(expr as *mut AstNode)).expression();
            if (*expr_inner).base.is_property() {
                let property = AstNode::as_property(expr_inner as *mut AstNode);
                let mut done = BytecodeLabel::new();
                rt::object!(label_scope = OptionalChainNullLabelScope::construct(this));
                Self::visit_for_accumulator_value(this, Property::obj(property));
                if Property::is_optional_chain_link(property) {
                    let right_range = Self::allocate_block_coverage_slot_if_enabled(
                        this,
                        &raw mut (*property).base.base,
                        SourceRangeKind::Right,
                    );
                    BytecodeArrayBuilder::jump_if_undefined_or_null(
                        Self::builder(this),
                        BytecodeLabels::make(OptionalChainNullLabelScope::labels(label_scope)),
                    );
                    Self::build_increment_block_coverage_counter_if_enabled(this, right_range);
                }
                let object = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), object);
                if Property::is_optional_chain_link(property) {
                    Self::visit_in_hole_check_elision_scope_for_accumulator_value(this, Property::key(property));
                } else {
                    Self::visit_for_accumulator_value(this, Property::key(property));
                }
                BytecodeArrayBuilder::delete(Self::builder(this), object, Self::language_mode(this));
                BytecodeArrayBuilder::jump(Self::builder(this), &raw mut done);
                BytecodeLabels::bind(OptionalChainNullLabelScope::labels(label_scope), Self::builder(this));
                BytecodeArrayBuilder::load_true(Self::builder(this));
                BytecodeArrayBuilder::bind(Self::builder(this), &raw mut done);
            } else {
                Self::visit_for_effect(this, expr);
                BytecodeArrayBuilder::load_true(Self::builder(this));
            }
        } else if (*expr).base.is_variable_proxy()
            && !VariableProxy::is_new_target(AstNode::as_variable_proxy(expr as *mut AstNode))
        {
            // Delete of an unqualified identifier is allowed in sloppy mode but is
            // not allowed in strict mode.
            let variable = VariableProxy::var(AstNode::as_variable_proxy(expr as *mut AstNode));
            match Variable::location(variable) {
                VariableLocation::PARAMETER
                | VariableLocation::LOCAL
                | VariableLocation::CONTEXT
                | VariableLocation::REPL_GLOBAL => {
                    // Deleting local var/let/const, context variables, and arguments
                    // does not have any effect.
                    BytecodeArrayBuilder::load_false(Self::builder(this));
                }
                // TODO(adamk): Falling through to the runtime results in correct
                // behavior, but does unnecessary context-walking (since scope
                // analysis has already proven that the variable doesn't exist in
                // any non-global scope). Consider adding a DeleteGlobal bytecode
                // that knows how to deal with ScriptContexts as well as global
                // object properties.
                VariableLocation::UNALLOCATED | VariableLocation::LOOKUP => {
                    let name_reg = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                    BytecodeArrayBuilder::call_runtime_with_arg(
                        BytecodeArrayBuilder::store_accumulator_in_register(
                            BytecodeArrayBuilder::load_literal_ast_raw_string(
                                Self::builder(this),
                                Variable::raw_name(variable),
                            ),
                            name_reg,
                        ),
                        FunctionId::DeleteLookupSlot,
                        name_reg,
                    );
                }
                VariableLocation::MODULE => {
                    // Modules are always in strict mode and unqualified identifiers are not
                    // allowed in strict mode.
                    unreachable!();
                }
            }
        } else {
            // Delete of an unresolvable reference, new.target, and this returns true.
            Self::visit_for_effect(this, expr);
            BytecodeArrayBuilder::load_true(Self::builder(this));
        }
    }

    pub unsafe fn visit_count_operation(this: *mut Self, expr: *mut CountOperation) {
        // Left-hand side can only be a property, a global or a variable slot.
        let property = AstNode::as_property((*expr).expression() as *mut AstNode);
        let assign_type = Property::get_assign_type(property);
        let is_postfix = (*expr).is_postfix() && !ExpressionResultScope::is_effect(Self::execution_result(this));
        // Evaluate LHS expression and get old value.
        let mut object = Register::new(Register::INVALID_INDEX);
        let mut key = Register::new(Register::INVALID_INDEX);
        let mut old_value = Register::new(Register::INVALID_INDEX);
        let mut super_property_args = RegisterList::new();
        let mut name = std::ptr::null::<AstRawString>();
        match assign_type {
            AssignType::NON_PROPERTY => {
                let proxy = AstNode::as_variable_proxy((*expr).expression() as *mut AstNode);
                Self::build_variable_load_for_accumulator_value(
                    this,
                    VariableProxy::var(proxy),
                    VariableProxy::hole_check_mode(proxy),
                    TypeofMode::NotInside,
                );
            }
            AssignType::NAMED_PROPERTY => {
                object = Self::visit_for_register_value(this, Property::obj(property));
                name = Literal::as_raw_property_name(AstNode::as_literal(Property::key(property) as *mut AstNode));
                BytecodeArrayBuilder::load_named_property(
                    Self::builder(this),
                    object,
                    name,
                    Self::feedback_index(this, Self::get_cached_load_ic_slot(this, Property::obj(property), name)),
                );
            }
            AssignType::KEYED_PROPERTY => 'switch: {
                object = Self::visit_for_register_value(this, Property::obj(property));
                if (*V8_FLAGS.p()).private_field_bytecodes.to_bool() && Property::is_private_reference(property) {
                    let var = VariableProxy::var(AstNode::as_variable_proxy(Property::key(property) as *mut AstNode));
                    let mut depth = BytecodeGeneratorContextScope::context_chain_depth(
                        Self::execution_context(this),
                        Variable::scope(var),
                    );
                    let context = BytecodeGeneratorContextScope::previous(Self::execution_context(this), depth);
                    let context_reg: Register;
                    if !context.is_null() {
                        context_reg = BytecodeGeneratorContextScope::reg(context);
                        depth = 0;
                    } else {
                        context_reg = BytecodeGeneratorContextScope::reg(Self::execution_context(this));
                    }
                    BytecodeArrayBuilder::get_private_field(
                        Self::builder(this),
                        context_reg,
                        Variable::index(var),
                        depth,
                        object,
                        Self::feedback_index(
                            this,
                            FeedbackVectorSpec::add_keyed_load_ic_slot(Self::feedback_spec(this)),
                        ),
                    );
                    break 'switch;
                }
                // Use visit for accumulator here since we need the key in the accumulator
                // for the load_keyed_property.
                key = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                Self::visit_for_accumulator_value(this, Property::key(property));
                BytecodeArrayBuilder::load_keyed_property(
                    BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), key),
                    object,
                    Self::feedback_index(this, FeedbackVectorSpec::add_keyed_load_ic_slot(Self::feedback_spec(this))),
                );
            }
            AssignType::NAMED_SUPER_PROPERTY => {
                super_property_args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 4);
                let load_super_args = RegisterList::truncate(&raw mut super_property_args, 3);
                Self::build_this_variable_load(this);
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), load_super_args.index(0));
                Self::build_variable_load(
                    this,
                    VariableProxy::var(
                        (*AstNode::as_super_property_reference(Property::obj(property) as *mut AstNode)).home_object(),
                    ),
                    HoleCheckMode::Elided,
                    TypeofMode::NotInside,
                );
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), load_super_args.index(1));
                BytecodeArrayBuilder::call_runtime_with_args(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        BytecodeArrayBuilder::load_literal_ast_raw_string(
                            Self::builder(this),
                            Literal::as_raw_property_name(AstNode::as_literal(Property::key(property) as *mut AstNode)),
                        ),
                        load_super_args.index(2),
                    ),
                    FunctionId::LoadFromSuper,
                    load_super_args,
                );
            }
            AssignType::KEYED_SUPER_PROPERTY => {
                super_property_args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 4);
                let load_super_args = RegisterList::truncate(&raw mut super_property_args, 3);
                Self::build_this_variable_load(this);
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), load_super_args.index(0));
                Self::build_variable_load(
                    this,
                    VariableProxy::var(
                        (*AstNode::as_super_property_reference(Property::obj(property) as *mut AstNode)).home_object(),
                    ),
                    HoleCheckMode::Elided,
                    TypeofMode::NotInside,
                );
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), load_super_args.index(1));
                Self::visit_for_register_value_with_destination(
                    this,
                    Property::key(property),
                    load_super_args.index(2),
                );
                BytecodeArrayBuilder::call_runtime_with_args(
                    Self::builder(this),
                    FunctionId::LoadKeyedFromSuper,
                    load_super_args,
                );
            }
            AssignType::PRIVATE_METHOD => {
                object = Self::visit_for_register_value(this, Property::obj(property));
                Self::build_private_brand_check(this, property, object);
                Self::build_invalid_property_access(this, MessageTemplate::InvalidPrivateMethodWrite, property);
                return;
            }
            AssignType::PRIVATE_GETTER_ONLY => {
                object = Self::visit_for_register_value(this, Property::obj(property));
                Self::build_private_brand_check(this, property, object);
                Self::build_invalid_property_access(this, MessageTemplate::InvalidPrivateSetterAccess, property);
                return;
            }
            AssignType::PRIVATE_SETTER_ONLY => {
                object = Self::visit_for_register_value(this, Property::obj(property));
                Self::build_private_brand_check(this, property, object);
                Self::build_invalid_property_access(this, MessageTemplate::InvalidPrivateGetterAccess, property);
                return;
            }
            AssignType::PRIVATE_GETTER_AND_SETTER => {
                object = Self::visit_for_register_value(this, Property::obj(property));
                key = Self::visit_for_register_value(this, Property::key(property));
                Self::build_private_brand_check(this, property, object);
                Self::build_private_getter_access(this, object, key);
            }
            AssignType::PRIVATE_DEBUG_DYNAMIC => {
                object = Self::visit_for_register_value(this, Property::obj(property));
                Self::build_private_debug_dynamic_get(this, property, object);
            }
        }
        if is_postfix {
            // Save result for postfix expressions.
            let count_slot = FeedbackVectorSpec::add_binary_op_ic_slot(Self::feedback_spec(this));
            old_value = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            // Convert old value into a number before saving it.
            // TODO(ignition): Think about adding proper PostInc/PostDec bytecodes
            // instead of this ToNumeric + Inc/Dec dance.
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::to_numeric(Self::builder(this), Self::feedback_index(this, count_slot)),
                old_value,
            );
        }
        // Perform +1/-1 operation.
        BytecodeArrayBuilder::unary_operation(Self::builder(this), (*expr).op(), FEEDBACK_IS_EMBEDDED);
        // Store the value.
        BytecodeArrayBuilder::set_expression_position(Self::builder(this), expr as *mut Expression);
        match assign_type {
            AssignType::NON_PROPERTY => {
                let proxy = AstNode::as_variable_proxy((*expr).expression() as *mut AstNode);
                Self::build_variable_assignment(
                    this,
                    VariableProxy::var(proxy),
                    (*expr).op(),
                    VariableProxy::hole_check_mode(proxy),
                    LookupHoistingMode::Normal,
                );
            }
            AssignType::NAMED_PROPERTY => {
                let slot = Self::get_cached_store_ic_slot(this, Property::obj(property), name);
                let mut value = Register::new(Register::INVALID_INDEX);
                if !ExpressionResultScope::is_effect(Self::execution_result(this)) {
                    value = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                    BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), value);
                }
                BytecodeArrayBuilder::set_named_property_ast_raw_string(
                    Self::builder(this),
                    object,
                    name,
                    Self::feedback_index(this, slot),
                    Self::language_mode(this),
                );
                if !ExpressionResultScope::is_effect(Self::execution_result(this)) {
                    BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), value);
                }
            }
            AssignType::KEYED_PROPERTY => {
                let slot =
                    FeedbackVectorSpec::add_keyed_store_ic_slot(Self::feedback_spec(this), Self::language_mode(this));
                let mut value = Register::new(Register::INVALID_INDEX);
                if !ExpressionResultScope::is_effect(Self::execution_result(this)) {
                    value = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                    BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), value);
                }
                if (*V8_FLAGS.p()).private_field_bytecodes.to_bool() && Property::is_private_reference(property) {
                    let var = VariableProxy::var(AstNode::as_variable_proxy(Property::key(property) as *mut AstNode));
                    let mut depth = BytecodeGeneratorContextScope::context_chain_depth(
                        Self::execution_context(this),
                        Variable::scope(var),
                    );
                    let context = BytecodeGeneratorContextScope::previous(Self::execution_context(this), depth);
                    let context_reg: Register;
                    if !context.is_null() {
                        context_reg = BytecodeGeneratorContextScope::reg(context);
                        depth = 0;
                    } else {
                        context_reg = BytecodeGeneratorContextScope::reg(Self::execution_context(this));
                    }
                    BytecodeArrayBuilder::set_private_field(
                        Self::builder(this),
                        context_reg,
                        Variable::index(var),
                        depth,
                        object,
                        Self::feedback_index(this, slot),
                    );
                } else {
                    BytecodeArrayBuilder::set_keyed_property(
                        Self::builder(this),
                        object,
                        key,
                        Self::feedback_index(this, slot),
                        Self::language_mode(this),
                    );
                }
                if !ExpressionResultScope::is_effect(Self::execution_result(this)) {
                    BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), value);
                }
            }
            AssignType::NAMED_SUPER_PROPERTY => {
                BytecodeArrayBuilder::call_runtime_with_args(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        Self::builder(this),
                        super_property_args.index(3),
                    ),
                    FunctionId::StoreToSuper,
                    super_property_args,
                );
            }
            AssignType::KEYED_SUPER_PROPERTY => {
                BytecodeArrayBuilder::call_runtime_with_args(
                    BytecodeArrayBuilder::store_accumulator_in_register(
                        Self::builder(this),
                        super_property_args.index(3),
                    ),
                    FunctionId::StoreKeyedToSuper,
                    super_property_args,
                );
            }
            AssignType::PRIVATE_SETTER_ONLY | AssignType::PRIVATE_GETTER_ONLY | AssignType::PRIVATE_METHOD => {
                unreachable!();
            }
            AssignType::PRIVATE_GETTER_AND_SETTER => {
                let mut value = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), value);
                Self::build_private_setter_access(this, object, key, value);
                if !ExpressionResultScope::is_effect(Self::execution_result(this)) {
                    BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), value);
                }
            }
            AssignType::PRIVATE_DEBUG_DYNAMIC => {
                let mut value = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), value);
                Self::build_private_debug_dynamic_set(this, property, object, value);
            }
        }
        // Restore old value for postfix expressions.
        if is_postfix {
            BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), old_value);
        }
    }

    pub unsafe fn visit_binary_operation(this: *mut Self, binop: *mut BinaryOperation) {
        match BinaryOperation::op(binop) {
            TokenValue::Comma => {
                Self::visit_comma_expression(this, binop);
            }
            TokenValue::Or => {
                Self::visit_logical_or_expression(this, binop);
            }
            TokenValue::And => {
                Self::visit_logical_and_expression(this, binop);
            }
            TokenValue::Nullish => {
                Self::visit_nullish_expression(this, binop);
            }
            _ => {
                Self::visit_arithmetic_expression(this, binop);
            }
        }
    }

    pub unsafe fn visit_nary_operation(this: *mut Self, expr: *mut NaryOperation) {
        match NaryOperation::op(expr) {
            TokenValue::Comma => {
                Self::visit_nary_comma_expression(this, expr);
            }
            TokenValue::Or => {
                Self::visit_nary_logical_or_expression(this, expr);
            }
            TokenValue::And => {
                Self::visit_nary_logical_and_expression(this, expr);
            }
            TokenValue::Nullish => {
                Self::visit_nary_nullish_expression(this, expr);
            }
            _ => {
                Self::visit_nary_arithmetic_expression(this, expr);
            }
        }
    }

    pub unsafe fn build_literal_compare_nil(this: *mut Self, op: TokenValue, nil: NilValue) {
        if ExpressionResultScope::is_test(Self::execution_result(this)) {
            let test_result = ExpressionResultScope::as_test(Self::execution_result(this));
            match TestResultScope::fallthrough(test_result) {
                TestFallthrough::Then => {
                    BytecodeArrayBuilder::jump_if_not_nil(
                        Self::builder(this),
                        TestResultScope::new_else_label(test_result),
                        op,
                        nil,
                    );
                }
                TestFallthrough::Else => {
                    BytecodeArrayBuilder::jump_if_nil(
                        Self::builder(this),
                        TestResultScope::new_then_label(test_result),
                        op,
                        nil,
                    );
                }
                TestFallthrough::None => {
                    BytecodeArrayBuilder::jump(
                        BytecodeArrayBuilder::jump_if_nil(
                            Self::builder(this),
                            TestResultScope::new_then_label(test_result),
                            op,
                            nil,
                        ),
                        TestResultScope::new_else_label(test_result),
                    );
                }
            }
            TestResultScope::set_result_consumed_by_test(test_result);
        } else {
            BytecodeArrayBuilder::compare_nil(Self::builder(this), op, nil);
        }
    }

    pub unsafe fn build_literal_strict_compare_boolean(this: *mut Self, literal: *mut Literal) {
        let result = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), result);
        BytecodeArrayBuilder::load_boolean(Self::builder(this), (*literal).as_boolean_literal());
        BytecodeArrayBuilder::compare_reference(Self::builder(this), result);
    }

    pub unsafe fn is_local_variable_with_internalized_string_hint(this: *mut Self, expr: *mut Expression) -> bool {
        let proxy = AstNode::as_variable_proxy(expr as *mut AstNode);
        !proxy.is_null()
            && VariableProxy::is_resolved(proxy)
            && Variable::is_stack_local(VariableProxy::var(proxy))
            && Self::get_type_hint_for_local_variable(this, VariableProxy::var(proxy)) == Self::INTERNALIZED_STRING
    }
}

pub unsafe fn is_typeof(expr: *mut Expression) -> bool {
    let maybe_unary = AstNode::as_unary_operation(expr as *mut AstNode);
    !maybe_unary.is_null() && matches!((*maybe_unary).op(), TokenValue::TypeOf)
}

pub unsafe fn is_char_u(str_: *const AstRawString) -> bool {
    AstRawString::length(str_) == 1 && AstRawString::first_character(str_) == b'u' as u16
}

pub unsafe fn is_literal_compare_typeof(
    expr: *mut CompareOperation,
    sub_expr: *mut *mut Expression,
    flag: *mut LiteralFlag,
    negate: *mut bool,
    ast_constants: *const AstStringConstants,
) -> bool {
    // Note: The parser normalizes `typeof x !== 'string'` to
    // `!(typeof x === 'string')` at the AST level, so we only see Eq/EqStrict
    // here, never NotEq/NotEqStrict. The wrapping Not is handled by visit_not,
    // which applies invert_control_flow in test context.
    // See ParseBinaryContinuation in parser-base.h.
    if is_typeof(CompareOperation::left(expr)) && Expression::is_string_literal(CompareOperation::right(expr)) {
        let right_lit = AstNode::as_literal(CompareOperation::right(expr) as *mut AstNode);
        if Token::is_equality_op(CompareOperation::op(expr)) {
            // typeof(x) === 'string'
            *flag = TestTypeOfFlags::get_flag_for_literal(ast_constants, right_lit);
            *negate = false;
        } else if matches!(CompareOperation::op(expr), TokenValue::GreaterThan)
            && is_char_u(Literal::as_raw_string(right_lit))
        {
            // typeof(x) > 'u'
            // Minifier may convert `typeof(x) === 'undefined'` to this form,
            // since `undefined` is the only valid value that is greater than 'u'.
            // Check the test OnlyUndefinedGreaterThanU in bytecodes-unittest.cc
            *flag = LiteralFlag::Undefined;
            *negate = false;
        } else if matches!(CompareOperation::op(expr), TokenValue::LessThan)
            && is_char_u(Literal::as_raw_string(right_lit))
        {
            // typeof(x) < 'u'
            // Minifier may convert `typeof(x) !== 'undefined'` to this form,
            // since `undefined` is the only valid value that is greater than 'u'.
            *flag = LiteralFlag::Undefined;
            *negate = true;
        } else {
            return false;
        }
        *sub_expr = (*AstNode::as_unary_operation(CompareOperation::left(expr) as *mut AstNode)).expression();
        return true;
    }
    if is_typeof(CompareOperation::right(expr)) && Expression::is_string_literal(CompareOperation::left(expr)) {
        let left_lit = AstNode::as_literal(CompareOperation::left(expr) as *mut AstNode);
        if Token::is_equality_op(CompareOperation::op(expr)) {
            // 'string' === typeof(x)
            *flag = TestTypeOfFlags::get_flag_for_literal(ast_constants, left_lit);
            *negate = false;
        } else if matches!(CompareOperation::op(expr), TokenValue::LessThan)
            && is_char_u(Literal::as_raw_string(left_lit))
        {
            // 'u' < typeof(x)
            *flag = LiteralFlag::Undefined;
            *negate = false;
        } else if matches!(CompareOperation::op(expr), TokenValue::GreaterThan)
            && is_char_u(Literal::as_raw_string(left_lit))
        {
            // 'u' > typeof(x)
            *flag = LiteralFlag::Undefined;
            *negate = true;
        } else {
            return false;
        }
        *sub_expr = (*AstNode::as_unary_operation(CompareOperation::right(expr) as *mut AstNode)).expression();
        return true;
    }
    false
}

impl BytecodeGenerator {
    pub unsafe fn visit_compare_operation(this: *mut Self, expr: *mut CompareOperation) {
        let mut sub_expr = std::ptr::null_mut::<Expression>();
        let mut literal = std::ptr::null_mut::<Literal>();
        let mut flag = LiteralFlag::Number;
        let mut negate = false;
        if is_literal_compare_typeof(
            expr,
            &raw mut sub_expr,
            &raw mut flag,
            &raw mut negate,
            Self::ast_string_constants(this),
        ) {
            // Emit a fast literal comparison for expressions of the form:
            // typeof(x) === 'string'.
            Self::visit_for_type_of_value(this, sub_expr);
            BytecodeArrayBuilder::set_expression_position(Self::builder(this), expr as *mut Expression);
            if matches!(flag, LiteralFlag::Other) {
                BytecodeArrayBuilder::load_false(Self::builder(this));
            } else {
                BytecodeArrayBuilder::compare_type_of(Self::builder(this), flag);
                if negate {
                    if ExpressionResultScope::is_test(Self::execution_result(this)) {
                        TestResultScope::invert_control_flow(ExpressionResultScope::as_test(Self::execution_result(
                            this,
                        )));
                    } else {
                        BytecodeArrayBuilder::logical_not(Self::builder(this), ToBooleanMode::AlreadyBoolean);
                    }
                }
            }
        } else if CompareOperation::is_literal_strict_compare_boolean(expr, &raw mut sub_expr, &raw mut literal) {
            Self::visit_for_accumulator_value(this, sub_expr);
            BytecodeArrayBuilder::set_expression_position(Self::builder(this), expr as *mut Expression);
            Self::build_literal_strict_compare_boolean(this, literal);
        } else if CompareOperation::is_literal_compare_undefined(expr, &raw mut sub_expr) {
            Self::visit_for_accumulator_value(this, sub_expr);
            BytecodeArrayBuilder::set_expression_position(Self::builder(this), expr as *mut Expression);
            Self::build_literal_compare_nil(this, CompareOperation::op(expr), NilValue::UndefinedValue);
        } else if CompareOperation::is_literal_compare_null(expr, &raw mut sub_expr) {
            Self::visit_for_accumulator_value(this, sub_expr);
            BytecodeArrayBuilder::set_expression_position(Self::builder(this), expr as *mut Expression);
            Self::build_literal_compare_nil(this, CompareOperation::op(expr), NilValue::NullValue);
        } else if CompareOperation::is_literal_compare_equal_variable(expr, &raw mut sub_expr, &raw mut literal)
            && Self::is_local_variable_with_internalized_string_hint(this, sub_expr)
        {
            BytecodeArrayBuilder::load_literal_ast_raw_string(Self::builder(this), Literal::as_raw_string(literal));
            BytecodeArrayBuilder::compare_reference(
                Self::builder(this),
                Self::get_register_for_local_variable(
                    this,
                    VariableProxy::var(AstNode::as_variable_proxy(sub_expr as *mut AstNode)),
                ),
            );
        } else {
            if matches!(CompareOperation::op(expr), TokenValue::In)
                && Expression::is_private_name(CompareOperation::left(expr))
            {
                let var = VariableProxy::var(AstNode::as_variable_proxy(CompareOperation::left(expr) as *mut AstNode));
                if is_private_method_or_accessor_variable_mode(Variable::mode(var)) {
                    Self::build_private_method_in(this, var, CompareOperation::right(expr));
                    return;
                }
                if matches!(Variable::mode(var), VariableMode::Dynamic) {
                    Self::build_private_debug_dynamic_in(this, var, CompareOperation::right(expr));
                    return;
                }
                // For private fields, the code below does the right thing.
            }
            let lhs = Self::visit_for_register_value(this, CompareOperation::left(expr));
            Self::visit_for_accumulator_value(this, CompareOperation::right(expr));
            BytecodeArrayBuilder::set_expression_position(Self::builder(this), expr as *mut Expression);
            let mut slot = FeedbackSlot::new();
            if matches!(CompareOperation::op(expr), TokenValue::In) {
                slot = FeedbackVectorSpec::add_keyed_has_ic_slot(Self::feedback_spec(this));
            } else if matches!(CompareOperation::op(expr), TokenValue::InstanceOf) {
                slot = FeedbackVectorSpec::add_instance_of_slot(Self::feedback_spec(this));
            }
            // feedback is embedded for other compare operations

            BytecodeArrayBuilder::compare_operation(
                Self::builder(this),
                CompareOperation::op(expr),
                lhs,
                if slot.is_invalid() { FEEDBACK_IS_EMBEDDED } else { Self::feedback_index(this, slot) },
            );
        }
        // Always returns a boolean value.
        ExpressionResultScope::set_result_is_boolean(Self::execution_result(this));
    }

    /// Dispatched from visit_binary_operation.
    pub unsafe fn visit_arithmetic_expression(this: *mut Self, expr: *mut BinaryOperation) {
        let mut slot = FeedbackSlot::new();
        // We special-case string concatenation when the result is used as a property
        // key. In this case, we know it will eventually be internalized and it's
        // better to do so early.
        //
        // For now, we handle only the specialized situation in which one side is a
        // string constant.
        // TODO(jgruber): Generalize. ConsString literals, property-key but no
        // string-literal, string-literal but no property-key.
        let maybe_emit_specialized_string_add = matches!(BinaryOperation::op(expr), TokenValue::Add)
            && ExpressionResultScope::is_value_as_property_key(Self::execution_result(this))
            && (*V8_FLAGS.p()).cache_property_key_string_adds.to_bool();
        let mut emit_add_string_constant_internalize = false;
        let mut as_variant = AddStringConstantAndInternalizeVariant::LhsIsStringConstant;
        if maybe_emit_specialized_string_add {
            // Is lhs a string constant?
            emit_add_string_constant_internalize = (*BinaryOperation::left(expr)).base.is_literal()
                && (*AstNode::as_literal(BinaryOperation::left(expr) as *mut AstNode)).is_raw_string();
            if !emit_add_string_constant_internalize {
                // Is rhs a string constant?
                emit_add_string_constant_internalize = (*BinaryOperation::right(expr)).base.is_literal()
                    && (*AstNode::as_literal(BinaryOperation::right(expr) as *mut AstNode)).is_raw_string();
                if emit_add_string_constant_internalize {
                    as_variant = AddStringConstantAndInternalizeVariant::RhsIsStringConstant;
                }
            }
        }
        let mut subexpr = std::ptr::null_mut::<Expression>();
        let mut literal = TaggedSmi::new();
        if BinaryOperation::is_smi_literal_operation(expr, &raw mut subexpr, &raw mut literal) {
            let type_hint = Self::visit_for_accumulator_value(this, subexpr);
            BytecodeArrayBuilder::set_expression_position(Self::builder(this), expr as *mut Expression);
            BytecodeArrayBuilder::binary_operation_smi_literal(
                Self::builder(this),
                BinaryOperation::op(expr),
                literal,
                FEEDBACK_IS_EMBEDDED,
            );
            if matches!(BinaryOperation::op(expr), TokenValue::Add) && Self::is_string_type_hint(type_hint) {
                ExpressionResultScope::set_result_is_string(Self::execution_result(this));
            }
        } else {
            let lhs_type = Self::visit_for_accumulator_value(this, BinaryOperation::left(expr));
            let lhs = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), lhs);
            let rhs_type = Self::visit_for_accumulator_value(this, BinaryOperation::right(expr));
            if matches!(BinaryOperation::op(expr), TokenValue::Add)
                && (Self::is_string_type_hint(lhs_type) || Self::is_string_type_hint(rhs_type))
            {
                ExpressionResultScope::set_result_is_string(Self::execution_result(this));
            }
            if emit_add_string_constant_internalize {
                slot = FeedbackVectorSpec::add_string_add_and_internalize_ic_slot(Self::feedback_spec(this));
                // Subtle: Stack overflows can cause the AST to be visited only
                // partially. Visitation is eventually aborted and the resulting
                // bytecode discarded.
                BytecodeArrayBuilder::set_expression_position(Self::builder(this), expr as *mut Expression);
                BytecodeArrayBuilder::add_string_constant_internalize(
                    Self::builder(this),
                    BinaryOperation::op(expr),
                    lhs,
                    Self::feedback_index(this, slot),
                    as_variant,
                );
            } else {
                BytecodeArrayBuilder::set_expression_position(Self::builder(this), expr as *mut Expression);
                BytecodeArrayBuilder::binary_operation(
                    Self::builder(this),
                    BinaryOperation::op(expr),
                    lhs,
                    FEEDBACK_IS_EMBEDDED,
                );
            }
        }
    }

    /// Dispatched from visit_nary_operation.
    pub unsafe fn visit_nary_arithmetic_expression(this: *mut Self, expr: *mut NaryOperation) {
        // TODO(leszeks): Add support for lhs smi in commutative ops.
        let mut type_hint = Self::visit_for_accumulator_value(this, NaryOperation::first(expr));
        let mut i: usize = 0;
        while i < NaryOperation::subsequent_length(expr) {
            {
                let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
                if Expression::is_smi_literal(NaryOperation::subsequent(expr, i)) {
                    BytecodeArrayBuilder::set_expression_position_i32(
                        Self::builder(this),
                        NaryOperation::subsequent_op_position(expr, i),
                    );
                    BytecodeArrayBuilder::binary_operation_smi_literal(
                        Self::builder(this),
                        NaryOperation::op(expr),
                        (*AstNode::as_literal(NaryOperation::subsequent(expr, i) as *mut AstNode)).as_smi_literal(),
                        FEEDBACK_IS_EMBEDDED,
                    );
                } else {
                    let lhs = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                    BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), lhs);
                    let rhs_hint = Self::visit_for_accumulator_value(this, NaryOperation::subsequent(expr, i));
                    if Self::is_string_type_hint(rhs_hint) {
                        type_hint = Self::STRING;
                    }
                    BytecodeArrayBuilder::set_expression_position_i32(
                        Self::builder(this),
                        NaryOperation::subsequent_op_position(expr, i),
                    );
                    BytecodeArrayBuilder::binary_operation(
                        Self::builder(this),
                        NaryOperation::op(expr),
                        lhs,
                        FEEDBACK_IS_EMBEDDED,
                    );
                }
            }
            i += 1;
        }
        if Self::is_string_type_hint(type_hint) && matches!(NaryOperation::op(expr), TokenValue::Add) {
            // If any operand of an ADD is a String, a String is produced.
            ExpressionResultScope::set_result_is_string(Self::execution_result(this));
        }
    }

    /// Note: the actual spreading is performed by the surrounding expression's
    /// visitor.
    pub unsafe fn visit_spread(this: *mut Self, expr: *mut Spread) {
        Self::visit(this, Spread::expression(expr) as *mut AstNode);
    }

    pub unsafe fn visit_empty_parentheses(this: *mut Self, expr: *mut EmptyParentheses) { unreachable!() }

    pub unsafe fn visit_import_call_expression(this: *mut Self, expr: *mut ImportCallExpression) {
        let register_count: i32 = if !ImportCallExpression::import_options(expr).is_null() { 4 } else { 3 };
        // args is a list of [ function_closure, specifier, phase, import_options ].
        let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), register_count);
        BytecodeArrayBuilder::move_register(Self::builder(this), Register::function_closure(), args.index(0));
        Self::visit_for_register_value_with_destination(this, ImportCallExpression::specifier(expr), args.index(1));
        BytecodeArrayBuilder::store_accumulator_in_register(
            BytecodeArrayBuilder::load_literal(
                Self::builder(this),
                Smi::from_int(ImportCallExpression::phase(expr) as i32),
            ),
            args.index(2),
        );
        if !ImportCallExpression::import_options(expr).is_null() {
            Self::visit_for_register_value_with_destination(
                this,
                ImportCallExpression::import_options(expr),
                args.index(3),
            );
        }
        BytecodeArrayBuilder::call_runtime_with_args(Self::builder(this), FunctionId::DynamicImportCall, args);
    }

    pub unsafe fn build_get_iterator(this: *mut Self, hint: IteratorType) {
        if matches!(hint, IteratorType::Async) {
            let _scope = rt::scoped(RegisterAllocationScope::new(this));
            let obj = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            let method = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            // Set method to get_method(obj, @@asyncIterator)
            BytecodeArrayBuilder::load_async_iterator_property(
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), obj),
                obj,
                Self::feedback_index(this, FeedbackVectorSpec::add_load_ic_slot(Self::feedback_spec(this))),
            );
            let mut async_iterator_undefined = BytecodeLabel::new();
            let mut done = BytecodeLabel::new();
            BytecodeArrayBuilder::jump_if_undefined_or_null(Self::builder(this), &raw mut async_iterator_undefined);
            // Let iterator be Call(method, obj)
            BytecodeArrayBuilder::call_property(
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), method),
                method,
                RegisterList::with_r(obj),
                Self::feedback_index(this, FeedbackVectorSpec::add_call_ic_slot(Self::feedback_spec(this))),
            );
            // If Type(iterator) is not Object, throw a type_error exception.
            BytecodeArrayBuilder::jump_if_js_receiver(Self::builder(this), &raw mut done);
            BytecodeArrayBuilder::call_runtime(Self::builder(this), FunctionId::ThrowSymbolAsyncIteratorInvalid);
            BytecodeArrayBuilder::bind(Self::builder(this), &raw mut async_iterator_undefined);
            // If method is undefined,
            //     Let syncMethod be get_method(obj, @@iterator)
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_iterator_property(
                    Self::builder(this),
                    obj,
                    Self::feedback_index(this, FeedbackVectorSpec::add_load_ic_slot(Self::feedback_spec(this))),
                ),
                method,
            );
            //     Let syncIterator be Call(syncMethod, obj)
            BytecodeArrayBuilder::call_property(
                Self::builder(this),
                method,
                RegisterList::with_r(obj),
                Self::feedback_index(this, FeedbackVectorSpec::add_call_ic_slot(Self::feedback_spec(this))),
            );
            // Return CreateAsyncFromSyncIterator(syncIterator)
            // alias `method` register as it's no longer used
            let sync_iter = method;
            BytecodeArrayBuilder::call_runtime_with_arg(
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), sync_iter),
                FunctionId::InlineCreateAsyncFromSyncIterator,
                sync_iter,
            );
            BytecodeArrayBuilder::bind(Self::builder(this), &raw mut done);
        } else {
            {
                let _scope = rt::scoped(RegisterAllocationScope::new(this));
                let obj = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
                let load_feedback_index =
                    Self::feedback_index(this, FeedbackVectorSpec::add_load_ic_slot(Self::feedback_spec(this)));
                let call_feedback_index =
                    Self::feedback_index(this, FeedbackVectorSpec::add_call_ic_slot(Self::feedback_spec(this)));
                // Let method be get_method(obj, @@iterator) and
                // iterator be Call(method, obj). If iterator is
                // not JSReceiver, then throw type_error.
                BytecodeArrayBuilder::get_iterator(
                    BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), obj),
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
    pub unsafe fn build_get_iterator_record_register(
        this: *mut Self,
        next: Register,
        object: Register,
        hint: IteratorType,
    ) -> BytecodeGeneratorIteratorRecord {
        Self::build_get_iterator(this, hint);
        BytecodeArrayBuilder::store_accumulator_in_register(
            BytecodeArrayBuilder::load_named_property(
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), object),
                object,
                AstStringConstants::next_string(Self::ast_string_constants(this)),
                Self::feedback_index(this, FeedbackVectorSpec::add_load_ic_slot(Self::feedback_spec(this))),
            ),
            next,
        );
        BytecodeGeneratorIteratorRecord::new(object, next, hint)
    }

    /// Create an IteratorRecord allocating new registers to hold the next method
    /// and iterator object.
    pub unsafe fn build_get_iterator_record(this: *mut Self, hint: IteratorType) -> BytecodeGeneratorIteratorRecord {
        let next = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        let object = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        Self::build_get_iterator_record_register(this, next, object, hint)
    }

    pub unsafe fn build_iterator_next(
        this: *mut Self,
        iterator: *const BytecodeGeneratorIteratorRecord,
        next_result: Register,
    ) {
        BytecodeArrayBuilder::call_property(
            Self::builder(this),
            (*iterator).next(),
            RegisterList::with_r((*iterator).object()),
            Self::feedback_index(this, FeedbackVectorSpec::add_call_ic_slot(Self::feedback_spec(this))),
        );
        // TODO(408061015): Optimize AsyncArrayIterators by splitting the optimized
        // bytecode to get the next result, await the result, and then get value and
        // done.
        if matches!((*iterator).type_(), IteratorType::Async) {
            Self::build_await(this, NO_SOURCE_POSITION);
        }
        let mut is_object = BytecodeLabel::new();
        BytecodeArrayBuilder::bind(
            BytecodeArrayBuilder::call_runtime_with_arg(
                BytecodeArrayBuilder::jump_if_js_receiver(
                    BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), next_result),
                    &raw mut is_object,
                ),
                FunctionId::ThrowIteratorResultNotAnObject,
                next_result,
            ),
            &raw mut is_object,
        );
    }

    pub unsafe fn build_call_iterator_method(
        this: *mut Self,
        iterator: Register,
        method_name: *const AstRawString,
        receiver_and_args: RegisterList,
        if_called: *mut BytecodeLabel,
        if_notcalled: *mut BytecodeLabels,
    ) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
        let method = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        let slot = FeedbackVectorSpec::add_load_ic_slot(Self::feedback_spec(this));
        BytecodeArrayBuilder::jump(
            BytecodeArrayBuilder::call_property(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::jump_if_undefined_or_null(
                        BytecodeArrayBuilder::load_named_property(
                            Self::builder(this),
                            iterator,
                            method_name,
                            Self::feedback_index(this, slot),
                        ),
                        BytecodeLabels::make(if_notcalled),
                    ),
                    method,
                ),
                method,
                receiver_and_args,
                Self::feedback_index(this, FeedbackVectorSpec::add_call_ic_slot(Self::feedback_spec(this))),
            ),
            if_called,
        );
    }

    pub unsafe fn build_iterator_close(
        this: *mut Self,
        iterator: *const BytecodeGeneratorIteratorRecord,
        expr: *mut Expression,
    ) {
        let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
        rt::object!(done = BytecodeLabels::construct(Self::zone(this)));
        let mut if_called = BytecodeLabel::new();
        let args = RegisterList::with_r((*iterator).object());
        Self::build_call_iterator_method(
            this,
            (*iterator).object(),
            AstStringConstants::return_string(Self::ast_string_constants(this)),
            args,
            &raw mut if_called,
            done,
        );
        BytecodeArrayBuilder::bind(Self::builder(this), &raw mut if_called);
        if matches!((*iterator).type_(), IteratorType::Async) {
            Self::build_await(this, (*expr).base.position());
        }
        BytecodeArrayBuilder::jump_if_js_receiver(Self::builder(this), BytecodeLabels::make(done));
        {
            let _inner_register_scope = rt::scoped(RegisterAllocationScope::new(this));
            let return_result = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            BytecodeArrayBuilder::call_runtime_with_arg(
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), return_result),
                FunctionId::ThrowIteratorResultNotAnObject,
                return_result,
            );
        }
        BytecodeLabels::bind(done, Self::builder(this));
    }

    pub unsafe fn visit_get_template_object(this: *mut Self, expr: *mut GetTemplateObject) {
        BytecodeArrayBuilder::set_expression_position(Self::builder(this), expr as *mut Expression);
        let entry = BytecodeArrayBuilder::allocate_deferred_constant_pool_entry(Self::builder(this));
        ZoneVectorGetTemplateObject::push_back_move_3(
            &raw mut (*this).template_objects,
            &mut make_pair::<*mut GetTemplateObject, usize>(expr, entry),
        );
        let literal_slot = FeedbackVectorSpec::add_literal_slot(Self::feedback_spec(this));
        BytecodeArrayBuilder::get_template_object(Self::builder(this), entry, Self::feedback_index(this, literal_slot));
    }

    pub unsafe fn visit_template_literal(this: *mut Self, expr: *mut TemplateLiteral) {
        let parts = TemplateLiteral::string_parts(expr);
        let substitutions = TemplateLiteral::substitutions(expr);
        // Template strings with no substitutions are turned into StringLiterals.
        // Generate string concatenation.
        let last_part = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        let mut last_part_valid = false;
        BytecodeArrayBuilder::set_expression_position(Self::builder(this), expr as *mut Expression);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(substitutions) {
            if i != 0 {
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), last_part);
                last_part_valid = true;
            }
            if !AstRawString::is_empty(*ZoneList::<*const AstRawString>::index(parts, i)) {
                BytecodeArrayBuilder::load_literal_ast_raw_string(
                    Self::builder(this),
                    *ZoneList::<*const AstRawString>::index(parts, i),
                );
                if last_part_valid {
                    BytecodeArrayBuilder::binary_operation(
                        Self::builder(this),
                        TokenValue::Add,
                        last_part,
                        FEEDBACK_IS_EMBEDDED,
                    );
                }
                BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), last_part);
                last_part_valid = true;
            }
            let type_hint =
                Self::visit_for_accumulator_value(this, *ZoneList::<*mut Expression>::index(substitutions, i));
            if !Self::is_string_type_hint(type_hint) {
                BytecodeArrayBuilder::to_string(Self::builder(this));
            }
            if last_part_valid {
                BytecodeArrayBuilder::binary_operation(
                    Self::builder(this),
                    TokenValue::Add,
                    last_part,
                    FEEDBACK_IS_EMBEDDED,
                );
            }
            last_part_valid = false;
            i += 1;
        }
        if !AstRawString::is_empty(*ZoneList::<*const AstRawString>::last(parts)) {
            BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), last_part);
            BytecodeArrayBuilder::load_literal_ast_raw_string(
                Self::builder(this),
                *ZoneList::<*const AstRawString>::last(parts),
            );
            BytecodeArrayBuilder::binary_operation(
                Self::builder(this),
                TokenValue::Add,
                last_part,
                FEEDBACK_IS_EMBEDDED,
            );
        }
    }

    pub unsafe fn build_this_variable_load(this: *mut Self) {
        let receiver_scope = Scope::get_receiver_scope(Self::closure_scope(this) as *mut Scope);
        let var = DeclarationScope::receiver(receiver_scope);
        // TODO(littledan): implement 'this' hole check elimination.
        let hole_check_mode: HoleCheckMode = if is_derived_constructor(DeclarationScope::function_kind(receiver_scope))
        {
            HoleCheckMode::Required
        } else {
            HoleCheckMode::Elided
        };
        Self::build_variable_load(this, var, hole_check_mode, TypeofMode::NotInside);
    }

    pub unsafe fn visit_this_expression(this: *mut Self, expr: *mut ThisExpression) {
        Self::build_this_variable_load(this);
    }

    pub unsafe fn visit_super_call_reference(this: *mut Self, expr: *mut SuperCallReference) {
        // Handled by visit_call().
        unreachable!()
    }

    pub unsafe fn visit_super_property_reference(this: *mut Self, expr: *mut SuperPropertyReference) {
        // Handled by VisitAssignment(), visit_call(), visit_delete() and
        // visit_property_load().
        unreachable!()
    }

    pub unsafe fn visit_comma_expression(this: *mut Self, binop: *mut BinaryOperation) {
        Self::visit_for_effect(this, BinaryOperation::left(binop));
        BytecodeArrayBuilder::set_expression_as_statement_position(
            Self::builder(this),
            BinaryOperation::right(binop),
            true,
        );
        Self::visit(this, BinaryOperation::right(binop) as *mut AstNode);
    }

    pub unsafe fn visit_nary_comma_expression(this: *mut Self, expr: *mut NaryOperation) {
        Self::visit_for_effect(this, NaryOperation::first(expr));
        let mut i: usize = 0;
        while i < NaryOperation::subsequent_length(expr).wrapping_sub(1) {
            BytecodeArrayBuilder::set_expression_as_statement_position(
                Self::builder(this),
                NaryOperation::subsequent(expr, i),
                true,
            );
            Self::visit_for_effect(this, NaryOperation::subsequent(expr, i));
            i += 1;
        }
        BytecodeArrayBuilder::set_expression_as_statement_position(
            Self::builder(this),
            NaryOperation::subsequent(expr, NaryOperation::subsequent_length(expr).wrapping_sub(1)),
            true,
        );
        Self::visit(
            this,
            NaryOperation::subsequent(expr, NaryOperation::subsequent_length(expr).wrapping_sub(1)) as *mut AstNode,
        );
    }

    /// Visit a (non-RHS) test for a logical op, which falls through if the test
    /// fails or jumps to the appropriate labels if it succeeds.
    pub unsafe fn visit_logical_test_sub_expression(
        this: *mut Self,
        token: TokenValue,
        expr: *mut Expression,
        then_labels: *mut BytecodeLabels,
        else_labels: *mut BytecodeLabels,
        coverage_slot: i32,
    ) {
        rt::object!(test_next = BytecodeLabels::construct(Self::zone(this)));
        if matches!(token, TokenValue::Or) {
            Self::visit_for_test(this, expr, then_labels, test_next, TestFallthrough::Else);
        } else if matches!(token, TokenValue::And) {
            Self::visit_for_test(this, expr, test_next, else_labels, TestFallthrough::Then);
        } else {
            Self::visit_for_nullish_test(this, expr, then_labels, test_next, else_labels);
        }
        BytecodeLabels::bind(test_next, Self::builder(this));
        Self::build_increment_block_coverage_counter_if_enabled(this, coverage_slot);
    }

    /// Visit a logical OR/AND within a test context, rewiring the jumps based
    /// on the expression values.
    pub unsafe fn visit_logical_test(
        this: *mut Self,
        token: TokenValue,
        left: *mut Expression,
        right: *mut Expression,
        right_coverage_slot: i32,
    ) {
        let test_result = ExpressionResultScope::as_test(Self::execution_result(this));
        let then_labels = TestResultScope::then_labels(test_result);
        let else_labels = TestResultScope::else_labels(test_result);
        let fallthrough = TestResultScope::fallthrough(test_result);
        Self::visit_logical_test_sub_expression(this, token, left, then_labels, else_labels, right_coverage_slot);
        // The last test has the same then, else and fallthrough as the parent test.
        let _elider = rt::scoped(HoleCheckElisionScope::new(this));
        Self::visit_for_test(this, right, then_labels, else_labels, fallthrough);
    }

    pub unsafe fn visit_nary_logical_test(
        this: *mut Self,
        token: TokenValue,
        expr: *mut NaryOperation,
        coverage_slots: *const NaryCodeCoverageSlots,
    ) {
        let test_result = ExpressionResultScope::as_test(Self::execution_result(this));
        let then_labels = TestResultScope::then_labels(test_result);
        let else_labels = TestResultScope::else_labels(test_result);
        let fallthrough = TestResultScope::fallthrough(test_result);
        Self::visit_logical_test_sub_expression(
            this,
            token,
            NaryOperation::first(expr),
            then_labels,
            else_labels,
            NaryCodeCoverageSlots::get_slot_for(coverage_slots, 0),
        );
        let _elider = rt::scoped(HoleCheckElisionScope::new(this));
        let mut i: usize = 0;
        while i < NaryOperation::subsequent_length(expr).wrapping_sub(1) {
            Self::visit_logical_test_sub_expression(
                this,
                token,
                NaryOperation::subsequent(expr, i),
                then_labels,
                else_labels,
                NaryCodeCoverageSlots::get_slot_for(coverage_slots, i + 1),
            );
            i += 1;
        }
        // The last test has the same then, else and fallthrough as the parent test.
        Self::visit_for_test(
            this,
            NaryOperation::subsequent(expr, NaryOperation::subsequent_length(expr).wrapping_sub(1)),
            then_labels,
            else_labels,
            fallthrough,
        );
    }

    /// Helpers for binary and nary logical op value expressions.
    pub unsafe fn visit_logical_or_sub_expression(
        this: *mut Self,
        expr: *mut Expression,
        end_labels: *mut BytecodeLabels,
        coverage_slot: i32,
    ) -> bool {
        if Expression::to_boolean_is_true(expr) {
            Self::visit_for_accumulator_value(this, expr);
            BytecodeLabels::bind(end_labels, Self::builder(this));
            return true;
        } else if !Expression::to_boolean_is_false(expr) {
            let type_hint = Self::visit_for_accumulator_value(this, expr);
            BytecodeArrayBuilder::jump_if_true(
                Self::builder(this),
                Self::to_boolean_mode_from_type_hint(type_hint),
                BytecodeLabels::make(end_labels),
            );
        }
        Self::build_increment_block_coverage_counter_if_enabled(this, coverage_slot);
        false
    }

    pub unsafe fn visit_logical_and_sub_expression(
        this: *mut Self,
        expr: *mut Expression,
        end_labels: *mut BytecodeLabels,
        coverage_slot: i32,
    ) -> bool {
        if Expression::to_boolean_is_false(expr) {
            Self::visit_for_accumulator_value(this, expr);
            BytecodeLabels::bind(end_labels, Self::builder(this));
            return true;
        } else if !Expression::to_boolean_is_true(expr) {
            let type_hint = Self::visit_for_accumulator_value(this, expr);
            BytecodeArrayBuilder::jump_if_false(
                Self::builder(this),
                Self::to_boolean_mode_from_type_hint(type_hint),
                BytecodeLabels::make(end_labels),
            );
        }
        Self::build_increment_block_coverage_counter_if_enabled(this, coverage_slot);
        false
    }

    /// Helper for binary and nary nullish op value expressions.
    pub unsafe fn visit_nullish_sub_expression(
        this: *mut Self,
        expr: *mut Expression,
        end_labels: *mut BytecodeLabels,
        coverage_slot: i32,
    ) -> bool {
        if Expression::is_literal_but_not_null_or_undefined(expr) {
            Self::visit_for_accumulator_value(this, expr);
            BytecodeLabels::bind(end_labels, Self::builder(this));
            return true;
        } else if !Expression::is_null_or_undefined_literal(expr) {
            Self::visit_for_accumulator_value(this, expr);
            let mut is_null_or_undefined = BytecodeLabel::new();
            BytecodeArrayBuilder::jump(
                BytecodeArrayBuilder::jump_if_undefined_or_null(Self::builder(this), &raw mut is_null_or_undefined),
                BytecodeLabels::make(end_labels),
            );
            BytecodeArrayBuilder::bind(Self::builder(this), &raw mut is_null_or_undefined);
        }
        Self::build_increment_block_coverage_counter_if_enabled(this, coverage_slot);
        false
    }

    pub unsafe fn visit_logical_or_expression(this: *mut Self, binop: *mut BinaryOperation) {
        let left = BinaryOperation::left(binop);
        let right = BinaryOperation::right(binop);
        let right_coverage_slot =
            Self::allocate_block_coverage_slot_if_enabled(this, &raw mut (*binop).base.base, SourceRangeKind::Right);
        if ExpressionResultScope::is_test(Self::execution_result(this)) {
            let test_result = ExpressionResultScope::as_test(Self::execution_result(this));
            if Expression::to_boolean_is_true(left) {
                BytecodeArrayBuilder::jump(Self::builder(this), TestResultScope::new_then_label(test_result));
            } else if Expression::to_boolean_is_false(left) && Expression::to_boolean_is_false(right) {
                Self::build_increment_block_coverage_counter_if_enabled(this, right_coverage_slot);
                BytecodeArrayBuilder::jump(Self::builder(this), TestResultScope::new_else_label(test_result));
            } else {
                Self::visit_logical_test(this, TokenValue::Or, left, right, right_coverage_slot);
            }
            TestResultScope::set_result_consumed_by_test(test_result);
        } else {
            rt::object!(end_labels = BytecodeLabels::construct(Self::zone(this)));
            if Self::visit_logical_or_sub_expression(this, left, end_labels, right_coverage_slot) {
                return;
            }
            Self::visit_in_hole_check_elision_scope_for_accumulator_value(this, right);
            BytecodeLabels::bind(end_labels, Self::builder(this));
        }
    }

    pub unsafe fn visit_nary_logical_or_expression(this: *mut Self, expr: *mut NaryOperation) {
        let first = NaryOperation::first(expr);
        rt::object!(coverage_slots = NaryCodeCoverageSlots::construct(this, expr));
        if ExpressionResultScope::is_test(Self::execution_result(this)) {
            let test_result = ExpressionResultScope::as_test(Self::execution_result(this));
            if Expression::to_boolean_is_true(first) {
                BytecodeArrayBuilder::jump(Self::builder(this), TestResultScope::new_then_label(test_result));
            } else {
                Self::visit_nary_logical_test(this, TokenValue::Or, expr, coverage_slots);
            }
            TestResultScope::set_result_consumed_by_test(test_result);
        } else {
            rt::object!(end_labels = BytecodeLabels::construct(Self::zone(this)));
            if Self::visit_logical_or_sub_expression(
                this,
                first,
                end_labels,
                NaryCodeCoverageSlots::get_slot_for(coverage_slots, 0),
            ) {
                return;
            }
            let _elider = rt::scoped(HoleCheckElisionScope::new(this));
            let mut i: usize = 0;
            while i < NaryOperation::subsequent_length(expr).wrapping_sub(1) {
                if Self::visit_logical_or_sub_expression(
                    this,
                    NaryOperation::subsequent(expr, i),
                    end_labels,
                    NaryCodeCoverageSlots::get_slot_for(coverage_slots, i + 1),
                ) {
                    return;
                }
                i += 1;
            }
            // We have to visit the last value even if it's true, because we need its
            // actual value.
            Self::visit_for_accumulator_value(
                this,
                NaryOperation::subsequent(expr, NaryOperation::subsequent_length(expr).wrapping_sub(1)),
            );
            BytecodeLabels::bind(end_labels, Self::builder(this));
        }
    }

    pub unsafe fn visit_logical_and_expression(this: *mut Self, binop: *mut BinaryOperation) {
        let left = BinaryOperation::left(binop);
        let right = BinaryOperation::right(binop);
        let right_coverage_slot =
            Self::allocate_block_coverage_slot_if_enabled(this, &raw mut (*binop).base.base, SourceRangeKind::Right);
        if ExpressionResultScope::is_test(Self::execution_result(this)) {
            let test_result = ExpressionResultScope::as_test(Self::execution_result(this));
            if Expression::to_boolean_is_false(left) {
                BytecodeArrayBuilder::jump(Self::builder(this), TestResultScope::new_else_label(test_result));
            } else if Expression::to_boolean_is_true(left) && Expression::to_boolean_is_true(right) {
                Self::build_increment_block_coverage_counter_if_enabled(this, right_coverage_slot);
                BytecodeArrayBuilder::jump(Self::builder(this), TestResultScope::new_then_label(test_result));
            } else {
                Self::visit_logical_test(this, TokenValue::And, left, right, right_coverage_slot);
            }
            TestResultScope::set_result_consumed_by_test(test_result);
        } else {
            rt::object!(end_labels = BytecodeLabels::construct(Self::zone(this)));
            if Self::visit_logical_and_sub_expression(this, left, end_labels, right_coverage_slot) {
                return;
            }
            Self::visit_in_hole_check_elision_scope_for_accumulator_value(this, right);
            BytecodeLabels::bind(end_labels, Self::builder(this));
        }
    }

    pub unsafe fn visit_nary_logical_and_expression(this: *mut Self, expr: *mut NaryOperation) {
        let first = NaryOperation::first(expr);
        rt::object!(coverage_slots = NaryCodeCoverageSlots::construct(this, expr));
        if ExpressionResultScope::is_test(Self::execution_result(this)) {
            let test_result = ExpressionResultScope::as_test(Self::execution_result(this));
            if Expression::to_boolean_is_false(first) {
                BytecodeArrayBuilder::jump(Self::builder(this), TestResultScope::new_else_label(test_result));
            } else {
                Self::visit_nary_logical_test(this, TokenValue::And, expr, coverage_slots);
            }
            TestResultScope::set_result_consumed_by_test(test_result);
        } else {
            rt::object!(end_labels = BytecodeLabels::construct(Self::zone(this)));
            if Self::visit_logical_and_sub_expression(
                this,
                first,
                end_labels,
                NaryCodeCoverageSlots::get_slot_for(coverage_slots, 0),
            ) {
                return;
            }
            let _elider = rt::scoped(HoleCheckElisionScope::new(this));
            let mut i: usize = 0;
            while i < NaryOperation::subsequent_length(expr).wrapping_sub(1) {
                if Self::visit_logical_and_sub_expression(
                    this,
                    NaryOperation::subsequent(expr, i),
                    end_labels,
                    NaryCodeCoverageSlots::get_slot_for(coverage_slots, i + 1),
                ) {
                    return;
                }
                i += 1;
            }
            // We have to visit the last value even if it's false, because we need its
            // actual value.
            Self::visit_for_accumulator_value(
                this,
                NaryOperation::subsequent(expr, NaryOperation::subsequent_length(expr).wrapping_sub(1)),
            );
            BytecodeLabels::bind(end_labels, Self::builder(this));
        }
    }

    pub unsafe fn visit_nullish_expression(this: *mut Self, binop: *mut BinaryOperation) {
        let left = BinaryOperation::left(binop);
        let right = BinaryOperation::right(binop);
        let right_coverage_slot =
            Self::allocate_block_coverage_slot_if_enabled(this, &raw mut (*binop).base.base, SourceRangeKind::Right);
        if ExpressionResultScope::is_test(Self::execution_result(this)) {
            let test_result = ExpressionResultScope::as_test(Self::execution_result(this));
            if Expression::is_literal_but_not_null_or_undefined(left) && Expression::to_boolean_is_true(left) {
                BytecodeArrayBuilder::jump(Self::builder(this), TestResultScope::new_then_label(test_result));
            } else if Expression::is_null_or_undefined_literal(left) && Expression::is_null_or_undefined_literal(right)
            {
                Self::build_increment_block_coverage_counter_if_enabled(this, right_coverage_slot);
                BytecodeArrayBuilder::jump(Self::builder(this), TestResultScope::new_else_label(test_result));
            } else {
                Self::visit_logical_test(this, TokenValue::Nullish, left, right, right_coverage_slot);
            }
            TestResultScope::set_result_consumed_by_test(test_result);
        } else {
            rt::object!(end_labels = BytecodeLabels::construct(Self::zone(this)));
            if Self::visit_nullish_sub_expression(this, left, end_labels, right_coverage_slot) {
                return;
            }
            Self::visit_in_hole_check_elision_scope_for_accumulator_value(this, right);
            BytecodeLabels::bind(end_labels, Self::builder(this));
        }
    }

    pub unsafe fn visit_nary_nullish_expression(this: *mut Self, expr: *mut NaryOperation) {
        let first = NaryOperation::first(expr);
        rt::object!(coverage_slots = NaryCodeCoverageSlots::construct(this, expr));
        if ExpressionResultScope::is_test(Self::execution_result(this)) {
            let test_result = ExpressionResultScope::as_test(Self::execution_result(this));
            if Expression::is_literal_but_not_null_or_undefined(first) && Expression::to_boolean_is_true(first) {
                BytecodeArrayBuilder::jump(Self::builder(this), TestResultScope::new_then_label(test_result));
            } else {
                Self::visit_nary_logical_test(this, TokenValue::Nullish, expr, coverage_slots);
            }
            TestResultScope::set_result_consumed_by_test(test_result);
        } else {
            rt::object!(end_labels = BytecodeLabels::construct(Self::zone(this)));
            if Self::visit_nullish_sub_expression(
                this,
                first,
                end_labels,
                NaryCodeCoverageSlots::get_slot_for(coverage_slots, 0),
            ) {
                return;
            }
            let _elider = rt::scoped(HoleCheckElisionScope::new(this));
            let mut i: usize = 0;
            while i < NaryOperation::subsequent_length(expr).wrapping_sub(1) {
                if Self::visit_nullish_sub_expression(
                    this,
                    NaryOperation::subsequent(expr, i),
                    end_labels,
                    NaryCodeCoverageSlots::get_slot_for(coverage_slots, i + 1),
                ) {
                    return;
                }
                i += 1;
            }
            // We have to visit the last value even if it's nullish, because we need its
            // actual value.
            Self::visit_for_accumulator_value(
                this,
                NaryOperation::subsequent(expr, NaryOperation::subsequent_length(expr).wrapping_sub(1)),
            );
            BytecodeLabels::bind(end_labels, Self::builder(this));
        }
    }

    pub unsafe fn build_new_local_activation_context(this: *mut Self) {
        rt::object!(value_execution_result = ValueResultScope::construct(this));
        let scope = Self::closure_scope(this) as *mut Scope;
        let _cmp = cmp_eq_impl_scope(Self::current_scope(this), Self::closure_scope(this));
        rt::check!(_cmp, v8_fatal, c"current_scope() == closure_scope()");
        // Create the appropriate context.
        let slot_count = Scope::num_heap_slots(scope).wrapping_sub(ContextField::MIN_CONTEXT_SLOTS as i32);
        if slot_count <= ConstructorBuiltins::maximum_function_context_slots() {
            match Scope::scope_type(scope) {
                ScopeType::EVAL_SCOPE => {
                    BytecodeArrayBuilder::create_eval_context(Self::builder(this), scope, slot_count);
                }
                ScopeType::FUNCTION_SCOPE => {
                    BytecodeArrayBuilder::create_function_context(Self::builder(this), scope, slot_count);
                }
                _ => {
                    unreachable!();
                }
            }
        } else {
            let arg = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
            BytecodeArrayBuilder::call_runtime_with_arg(
                BytecodeArrayBuilder::store_accumulator_in_register(
                    BytecodeArrayBuilder::load_literal_scope(Self::builder(this), scope),
                    arg,
                ),
                FunctionId::NewFunctionContext,
                arg,
            );
            BytecodeRegisterAllocator::release_register(Self::register_allocator(this), arg);
        }
    }

    pub unsafe fn build_local_activation_context_initialization(this: *mut Self) {
        let scope = Self::closure_scope(this);
        if DeclarationScope::has_this_declaration(scope) && Variable::is_context_slot(DeclarationScope::receiver(scope))
        {
            let variable = DeclarationScope::receiver(scope);
            let receiver = BytecodeArrayBuilder::receiver(Self::builder(this));
            // Context variable (at bottom of the context chain).
            BytecodeArrayBuilder::store_context_slot(
                BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), receiver),
                BytecodeGeneratorContextScope::reg(Self::execution_context(this)),
                variable,
                0,
            );
        }
        // Copy parameters into context if necessary.
        let num_parameters = DeclarationScope::num_parameters(scope);
        for i in 0..num_parameters {
            let variable = DeclarationScope::parameter(scope, i);
            if !Variable::is_context_slot(variable) {
                continue;
            }
            let parameter = BytecodeArrayBuilder::parameter(Self::builder(this), i);
            // Context variable (at bottom of the context chain).
            BytecodeArrayBuilder::store_context_slot(
                BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), parameter),
                BytecodeGeneratorContextScope::reg(Self::execution_context(this)),
                variable,
                0,
            );
        }
    }

    pub unsafe fn build_new_local_block_context(this: *mut Self, scope: *mut Scope) {
        rt::object!(value_execution_result = ValueResultScope::construct(this));
        BytecodeArrayBuilder::create_block_context(Self::builder(this), scope);
    }

    pub unsafe fn build_new_local_with_context(this: *mut Self, scope: *mut Scope) {
        rt::object!(value_execution_result = ValueResultScope::construct(this));
        let extension_object = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        BytecodeArrayBuilder::to_object(Self::builder(this), extension_object);
        BytecodeArrayBuilder::create_with_context(Self::builder(this), extension_object, scope);
        BytecodeRegisterAllocator::release_register(Self::register_allocator(this), extension_object);
    }

    pub unsafe fn build_new_local_catch_context(this: *mut Self, scope: *mut Scope) {
        rt::object!(value_execution_result = ValueResultScope::construct(this));
        let exception = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), exception);
        BytecodeArrayBuilder::create_catch_context(Self::builder(this), exception, scope);
        BytecodeRegisterAllocator::release_register(Self::register_allocator(this), exception);
    }

    pub unsafe fn visit_literal_accessor(this: *mut Self, property: *mut LiteralProperty, value_out: Register) {
        if property.is_null() {
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_null(Self::builder(this)),
                value_out,
            );
        } else {
            Self::visit_for_register_value_with_destination(this, (*property).value(), value_out);
        }
    }

    pub unsafe fn visit_arguments_object(this: *mut Self, variable: *mut Variable) {
        if variable.is_null() {
            return;
        }
        // Allocate and initialize a new arguments object and assign to the
        // {arguments} variable.
        BytecodeArrayBuilder::create_arguments(
            Self::builder(this),
            DeclarationScope::get_arguments_type(Self::closure_scope(this)),
        );
        Self::build_variable_assignment(
            this,
            variable,
            TokenValue::Assign,
            HoleCheckMode::Elided,
            LookupHoistingMode::Normal,
        );
    }

    pub unsafe fn visit_rest_arguments_array(this: *mut Self, rest: *mut Variable) {
        if rest.is_null() {
            return;
        }
        // Allocate and initialize a new rest parameter and assign to the {rest}
        // variable.
        BytecodeArrayBuilder::create_arguments(Self::builder(this), CreateArgumentsType::RestParameter);
        Self::build_variable_assignment(
            this,
            rest,
            TokenValue::Assign,
            HoleCheckMode::Elided,
            LookupHoistingMode::Normal,
        );
    }

    pub unsafe fn visit_this_function_variable(this: *mut Self, variable: *mut Variable) {
        if variable.is_null() {
            return;
        }
        // Store the closure we were called with in the given variable.
        BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), Register::function_closure());
        Self::build_variable_assignment(
            this,
            variable,
            TokenValue::Init,
            HoleCheckMode::Elided,
            LookupHoistingMode::Normal,
        );
    }

    pub unsafe fn visit_new_target_variable(this: *mut Self, variable: *mut Variable) {
        if variable.is_null() {
            return;
        }
        // The generator resume trampoline abuses the new.target register
        // to pass in the generator object.  In ordinary calls, new.target is always
        // undefined because generator functions are non-constructible, so don't
        // assign anything to the new.target variable.
        if is_resumable_function(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(this)))) {
            return;
        }
        if matches!(Variable::location(variable), VariableLocation::LOCAL) {
            // The new.target register was already assigned by entry trampoline.
            return;
        }
        // Store the new target we were called with in the given variable.
        BytecodeArrayBuilder::load_accumulator_with_register(Self::builder(this), Self::incoming_new_target(this));
        Self::build_variable_assignment(
            this,
            variable,
            TokenValue::Init,
            HoleCheckMode::Elided,
            LookupHoistingMode::Normal,
        );
    }

    /// Create a generator object if necessary and initialize the
    /// {.generator_object} variable.
    pub unsafe fn build_generator_object_variable_initialization(this: *mut Self) {
        let generator_object_var = DeclarationScope::generator_object_var(Self::closure_scope(this));
        let _register_scope = rt::scoped(RegisterAllocationScope::new(this));
        let args = BytecodeRegisterAllocator::new_register_list(Self::register_allocator(this), 2);
        let function_id: FunctionId =
            if (is_async_function(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(this))))
                && !is_async_generator_function(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(
                    Self::info(this),
                ))))
                || is_module_with_top_level_await(FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(
                    Self::info(this),
                )))
            {
                FunctionId::InlineAsyncFunctionEnter
            } else {
                FunctionId::InlineCreateJSGeneratorObject
            };
        BytecodeArrayBuilder::store_accumulator_in_register(
            BytecodeArrayBuilder::call_runtime_with_args(
                BytecodeArrayBuilder::move_register(
                    BytecodeArrayBuilder::move_register(
                        Self::builder(this),
                        Register::function_closure(),
                        args.index(0),
                    ),
                    BytecodeArrayBuilder::receiver(Self::builder(this)),
                    args.index(1),
                ),
                function_id,
                args,
            ),
            Self::generator_object(this),
        );
        if matches!(Variable::location(generator_object_var), VariableLocation::LOCAL) {
            // The generator object register is already set to the variable's local
            // register.
        } else {
            Self::build_variable_assignment(
                this,
                generator_object_var,
                TokenValue::Init,
                HoleCheckMode::Elided,
                LookupHoistingMode::Normal,
            );
        }
    }

    pub unsafe fn build_push_undefined_into_register_list(this: *mut Self, reg_list: *mut RegisterList) {
        let reg = BytecodeRegisterAllocator::grow_register_list(Self::register_allocator(this), reg_list);
        BytecodeArrayBuilder::store_accumulator_in_register(
            BytecodeArrayBuilder::load_undefined(Self::builder(this)),
            reg,
        );
    }

    pub unsafe fn build_load_property_key(this: *mut Self, property: *mut LiteralProperty, out_reg: Register) {
        if Expression::is_string_literal((*property).key()) {
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::load_literal_ast_raw_string(
                    Self::builder(this),
                    Literal::as_raw_string(AstNode::as_literal((*property).key() as *mut AstNode)),
                ),
                out_reg,
            );
        } else {
            Self::visit_for_accumulator_value(this, (*property).key());
            BytecodeArrayBuilder::store_accumulator_in_register(
                BytecodeArrayBuilder::to_name(Self::builder(this)),
                out_reg,
            );
        }
    }

    pub unsafe fn allocate_block_coverage_slot_if_enabled(
        this: *mut Self,
        node: *mut AstNode,
        kind: SourceRangeKind,
    ) -> i32 {
        if (*this).block_coverage_builder.is_null() {
            BlockCoverageBuilder::NO_COVERAGE_ARRAY_SLOT
        } else {
            BlockCoverageBuilder::allocate_block_coverage_slot(
                (*this).block_coverage_builder,
                node as *mut ZoneObject,
                kind,
            )
        }
    }

    pub unsafe fn allocate_nary_block_coverage_slot_if_enabled(
        this: *mut Self,
        node: *mut NaryOperation,
        index: usize,
    ) -> i32 {
        if (*this).block_coverage_builder.is_null() {
            BlockCoverageBuilder::NO_COVERAGE_ARRAY_SLOT
        } else {
            BlockCoverageBuilder::allocate_nary_block_coverage_slot((*this).block_coverage_builder, node, index)
        }
    }

    pub unsafe fn allocate_conditional_chain_block_coverage_slot_if_enabled(
        this: *mut Self,
        node: *mut ConditionalChain,
        kind: SourceRangeKind,
        index: usize,
    ) -> i32 {
        if (*this).block_coverage_builder.is_null() {
            BlockCoverageBuilder::NO_COVERAGE_ARRAY_SLOT
        } else {
            BlockCoverageBuilder::allocate_conditional_chain_block_coverage_slot(
                (*this).block_coverage_builder,
                node,
                kind,
                index,
            )
        }
    }

    pub unsafe fn build_increment_block_coverage_counter_if_enabled_ast_node(
        this: *mut Self,
        node: *mut AstNode,
        kind: SourceRangeKind,
    ) {
        if (*this).block_coverage_builder.is_null() {
            return;
        }
        BlockCoverageBuilder::increment_block_counter_zone_object(
            (*this).block_coverage_builder,
            node as *mut ZoneObject,
            kind,
        );
    }

    pub unsafe fn build_increment_block_coverage_counter_if_enabled(this: *mut Self, coverage_array_slot: i32) {
        if !(*this).block_coverage_builder.is_null() {
            BlockCoverageBuilder::increment_block_counter((*this).block_coverage_builder, coverage_array_slot);
        }
    }

    /// Visitors for obtaining expression result in the accumulator, in a
    /// register, or just getting the effect. Some visitors return a TypeHint
    /// which specifies the type of the result of the visited expression.
    /// Visits the expression |expr| and places the result in the accumulator.
    pub unsafe fn visit_for_accumulator_value(this: *mut Self, expr: *mut Expression) -> TypeHint {
        rt::object!(accumulator_scope = ValueResultScope::construct(this));
        Self::visit_for_accumulator_value_impl(this, expr, accumulator_scope)
    }

    pub unsafe fn visit_for_accumulator_value_as_property_key(this: *mut Self, expr: *mut Expression) -> TypeHint {
        rt::object!(
            accumulator_scope =
                ValueResultScope::construct_with_kind(this, ExpressionResultScopeKind::ValueAsPropertyKey)
        );
        Self::visit_for_accumulator_value_impl(this, expr, accumulator_scope)
    }

    pub unsafe fn visit_for_accumulator_value_impl(
        this: *mut Self,
        expr: *mut Expression,
        accumulator_scope: *mut ValueResultScope,
    ) -> TypeHint {
        Self::visit(this, expr as *mut AstNode);
        // Record the type hint for the result of current expression in accumulator.
        let type_hint = ExpressionResultScope::type_hint(accumulator_scope as *const ExpressionResultScope);
        let optimizer = BytecodeArrayBuilder::get_register_optimizer(Self::builder(this));
        if !optimizer.is_null() && type_hint != Self::UNKNOWN {
            BytecodeRegisterOptimizer::set_type_hint_for_accumulator(optimizer, type_hint);
        }
        type_hint
    }

    pub unsafe fn visit_for_accumulator_value_or_the_hole(this: *mut Self, expr: *mut Expression) {
        if expr.is_null() {
            BytecodeArrayBuilder::load_the_hole(Self::builder(this));
        } else {
            Self::visit_for_accumulator_value(this, expr);
        }
    }

    /// Visits the expression |expr| and discards the result.
    pub unsafe fn visit_for_effect(this: *mut Self, expr: *mut Expression) {
        rt::object!(effect_scope = EffectResultScope::construct(this));
        Self::visit(this, expr as *mut AstNode);
    }

    /// Visits the expression |expr| and returns the register containing
    /// the expression result.
    pub unsafe fn visit_for_register_value(this: *mut Self, expr: *mut Expression) -> Register {
        Self::visit_for_accumulator_value(this, expr);
        let result = BytecodeRegisterAllocator::new_register(Self::register_allocator(this));
        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), result);
        result
    }

    /// Visits the expression |expr| and stores the expression result in
    /// |destination|.
    #[inline(always)]
    pub unsafe fn visit_for_register_value_with_destination(
        this: *mut Self,
        expr: *mut Expression,
        destination: Register,
    ) {
        rt::object!(register_scope = ValueResultScope::construct(this));
        Self::visit(this, expr as *mut AstNode);
        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), destination);
    }

    /// Visits the expression |expr| and pushes the result into a new register
    /// added to the end of |reg_list|.
    pub unsafe fn visit_and_push_into_register_list(
        this: *mut Self,
        expr: *mut Expression,
        reg_list: *mut RegisterList,
    ) {
        {
            rt::object!(register_scope = ValueResultScope::construct(this));
            Self::visit(this, expr as *mut AstNode);
        }
        // Grow the register list after visiting the expression to avoid reserving
        // the register across the expression evaluation, which could cause memory
        // leaks for deep expressions due to dead objects being kept alive by pointers
        // in registers.
        let destination = BytecodeRegisterAllocator::grow_register_list(Self::register_allocator(this), reg_list);
        BytecodeArrayBuilder::store_accumulator_in_register(Self::builder(this), destination);
    }

    pub unsafe fn build_test(
        this: *mut Self,
        mode: ToBooleanMode,
        then_labels: *mut BytecodeLabels,
        else_labels: *mut BytecodeLabels,
        fallthrough: TestFallthrough,
    ) {
        match fallthrough {
            TestFallthrough::Then => {
                BytecodeArrayBuilder::jump_if_false(Self::builder(this), mode, BytecodeLabels::make(else_labels));
            }
            TestFallthrough::Else => {
                BytecodeArrayBuilder::jump_if_true(Self::builder(this), mode, BytecodeLabels::make(then_labels));
            }
            TestFallthrough::None => {
                BytecodeArrayBuilder::jump_if_true(Self::builder(this), mode, BytecodeLabels::make(then_labels));
                BytecodeArrayBuilder::jump(Self::builder(this), BytecodeLabels::make(else_labels));
            }
        }
    }

    /// Visits the expression |expr| for testing its boolean value and jumping to the
    /// |then| or |other| label depending on value and short-circuit semantics
    pub unsafe fn visit_for_test(
        this: *mut Self,
        expr: *mut Expression,
        mut then_labels: *mut BytecodeLabels,
        mut else_labels: *mut BytecodeLabels,
        mut fallthrough: TestFallthrough,
    ) {
        let result_consumed: bool;
        let type_hint: TypeHint;
        {
            // To make sure that all temporary registers are returned before generating
            // jumps below, we ensure that the result scope is deleted before doing so.
            // Dead registers might be materialized otherwise.
            rt::object!(test_result = TestResultScope::construct(this, then_labels, else_labels, fallthrough));
            Self::visit(this, expr as *mut AstNode);
            result_consumed = TestResultScope::result_consumed_by_test(test_result);
            type_hint = ExpressionResultScope::type_hint(test_result as *const ExpressionResultScope);
            // Labels and fallthrough might have been mutated, so update based on
            // TestResultScope.
            then_labels = TestResultScope::then_labels(test_result);
            else_labels = TestResultScope::else_labels(test_result);
            fallthrough = TestResultScope::fallthrough(test_result);
        }
        if !result_consumed {
            Self::build_test(
                this,
                Self::to_boolean_mode_from_type_hint(type_hint),
                then_labels,
                else_labels,
                fallthrough,
            );
        }
    }

    /// Visits the expression |expr| for testing its nullish value and jumping to the
    /// |then| or |other| label depending on value and short-circuit semantics
    pub unsafe fn visit_for_nullish_test(
        this: *mut Self,
        expr: *mut Expression,
        then_labels: *mut BytecodeLabels,
        test_next_labels: *mut BytecodeLabels,
        else_labels: *mut BytecodeLabels,
    ) {
        // Nullish short circuits on undefined or null, otherwise we fall back to
        // build_test with no fallthrough.
        // TODO(joshualitt): We should do this in a TestResultScope.
        let type_hint = Self::visit_for_accumulator_value(this, expr);
        let mode = Self::to_boolean_mode_from_type_hint(type_hint);
        // Skip the nullish shortcircuit if we already have a boolean.
        if !matches!(mode, ToBooleanMode::AlreadyBoolean) {
            BytecodeArrayBuilder::jump_if_undefined_or_null(
                Self::builder(this),
                BytecodeLabels::make(test_next_labels),
            );
        }
        Self::build_test(this, mode, then_labels, else_labels, TestFallthrough::None);
    }

    pub unsafe fn visit_in_same_test_execution_scope(this: *mut Self, expr: *mut Expression) {
        {
            let _reg_scope = rt::scoped(RegisterAllocationScope::new(this));
            Self::visit(this, expr as *mut AstNode);
        }
        if !TestResultScope::result_consumed_by_test(ExpressionResultScope::as_test(Self::execution_result(this))) {
            let result_scope = ExpressionResultScope::as_test(Self::execution_result(this));
            Self::build_test(
                this,
                Self::to_boolean_mode_from_type_hint(ExpressionResultScope::type_hint(
                    result_scope as *const ExpressionResultScope,
                )),
                TestResultScope::then_labels(result_scope),
                TestResultScope::else_labels(result_scope),
                TestResultScope::fallthrough(result_scope),
            );
            TestResultScope::set_result_consumed_by_test(result_scope);
        }
    }

    /// Visit a statement and switch scopes, the context is in the accumulator.
    pub unsafe fn visit_in_scope(this: *mut Self, stmt: *mut Statement, scope: *mut Scope) {
        let _current_scope = rt::scoped(BytecodeGeneratorCurrentScope::new(this, scope));
        rt::object!(
            context_scope =
                BytecodeGeneratorContextScope::construct(this, scope, Register::new(Register::INVALID_INDEX))
        );
        Self::visit(this, stmt as *mut AstNode);
    }

    pub unsafe fn visit_in_hole_check_elision_scope_for_accumulator_value(
        this: *mut Self,
        expr: *mut Expression,
    ) -> TypeHint {
        let _elider = rt::scoped(HoleCheckElisionScope::new(this));
        Self::visit_for_accumulator_value(this, expr)
    }

    pub unsafe fn get_register_for_local_variable(this: *mut Self, variable: *mut Variable) -> Register {
        BytecodeArrayBuilder::local(Self::builder(this), Variable::index(variable))
    }

    pub unsafe fn get_type_hint_for_local_variable(this: *mut Self, variable: *mut Variable) -> TypeHint {
        let optimizer = BytecodeArrayBuilder::get_register_optimizer(Self::builder(this));
        if !optimizer.is_null() {
            let reg = Self::get_register_for_local_variable(this, variable);
            return BytecodeRegisterOptimizer::get_type_hint(optimizer, reg);
        }
        Self::ANY
    }

    #[inline]
    pub unsafe fn function_kind(this: *const Self) -> FunctionKind {
        FunctionLiteral::kind(UnoptimizedCompilationInfo::literal(Self::info(this)))
    }

    #[inline]
    pub unsafe fn language_mode(this: *const Self) -> LanguageMode { Scope::language_mode(Self::current_scope(this)) }

    #[inline]
    pub unsafe fn incoming_new_target(this: *const Self) -> Register {
        sbxcheck!((*this).incoming_new_target_or_generator.is_valid(), c"incoming_new_target_or_generator_.is_valid()");
        (*this).incoming_new_target_or_generator
    }

    #[inline]
    pub unsafe fn generator_object(this: *const Self) -> Register {
        sbxcheck!((*this).incoming_new_target_or_generator.is_valid(), c"incoming_new_target_or_generator_.is_valid()");
        (*this).incoming_new_target_or_generator
    }

    #[inline]
    pub unsafe fn feedback_spec(this: *mut Self) -> *mut FeedbackVectorSpec {
        UnoptimizedCompilationInfo::feedback_vector_spec(Self::info(this))
    }

    #[inline]
    pub unsafe fn feedback_index(this: *const Self, slot: FeedbackSlot) -> i32 { FeedbackVector::get_index(slot) }

    /// Returns a cached slot, or create and cache a new slot if one doesn't
    /// already exists.
    pub unsafe fn get_cached_load_global_ic_slot(
        this: *mut Self,
        typeof_mode: TypeofMode,
        variable: *mut Variable,
    ) -> FeedbackSlot {
        let slot_kind: SlotKind = if matches!(typeof_mode, TypeofMode::Inside) {
            SlotKind::LoadGlobalInsideTypeof
        } else {
            SlotKind::LoadGlobalNotInsideTypeof
        };
        let mut slot =
            FeedbackSlot::with_id(FeedbackSlotCache::get(Self::feedback_slot_cache(this), slot_kind, variable));
        if !slot.is_invalid() {
            return slot;
        }
        slot = FeedbackVectorSpec::add_load_global_ic_slot(Self::feedback_spec(this), typeof_mode);
        FeedbackSlotCache::put(Self::feedback_slot_cache(this), slot_kind, variable, Self::feedback_index(this, slot));
        slot
    }

    pub unsafe fn get_cached_store_global_ic_slot(
        this: *mut Self,
        language_mode: LanguageMode,
        variable: *mut Variable,
    ) -> FeedbackSlot {
        let slot_kind: SlotKind =
            if is_strict(language_mode) { SlotKind::StoreGlobalStrict } else { SlotKind::StoreGlobalSloppy };
        let mut slot =
            FeedbackSlot::with_id(FeedbackSlotCache::get(Self::feedback_slot_cache(this), slot_kind, variable));
        if !slot.is_invalid() {
            return slot;
        }
        slot = FeedbackVectorSpec::add_store_global_ic_slot(Self::feedback_spec(this), language_mode);
        FeedbackSlotCache::put(Self::feedback_slot_cache(this), slot_kind, variable, Self::feedback_index(this, slot));
        slot
    }

    pub unsafe fn get_cached_load_ic_slot(
        this: *mut Self,
        expr: *const Expression,
        name: *const AstRawString,
    ) -> FeedbackSlot {
        if !(*V8_FLAGS.p()).ignition_share_named_property_feedback.to_bool() {
            return FeedbackVectorSpec::add_load_ic_slot(Self::feedback_spec(this));
        }
        let slot_kind = SlotKind::LoadProperty;
        if !(*expr).base.is_variable_proxy() {
            return FeedbackVectorSpec::add_load_ic_slot(Self::feedback_spec(this));
        }
        let proxy = AstNode::as_variable_proxy_const(expr as *const AstNode);
        let mut slot = FeedbackSlot::with_id(FeedbackSlotCache::get_i32(
            Self::feedback_slot_cache(this),
            slot_kind,
            Variable::index(VariableProxy::var(proxy)),
            name,
        ));
        if !slot.is_invalid() {
            return slot;
        }
        slot = FeedbackVectorSpec::add_load_ic_slot(Self::feedback_spec(this));
        FeedbackSlotCache::put_i32(
            Self::feedback_slot_cache(this),
            slot_kind,
            Variable::index(VariableProxy::var(proxy)),
            name,
            Self::feedback_index(this, slot),
        );
        slot
    }

    pub unsafe fn get_cached_load_super_ic_slot(this: *mut Self, name: *const AstRawString) -> FeedbackSlot {
        if !(*V8_FLAGS.p()).ignition_share_named_property_feedback.to_bool() {
            return FeedbackVectorSpec::add_load_ic_slot(Self::feedback_spec(this));
        }
        let slot_kind = SlotKind::LoadSuperProperty;
        let mut slot = FeedbackSlot::with_id(FeedbackSlotCache::get_ast_raw_string(
            Self::feedback_slot_cache(this),
            slot_kind,
            name,
        ));
        if !slot.is_invalid() {
            return slot;
        }
        slot = FeedbackVectorSpec::add_load_ic_slot(Self::feedback_spec(this));
        FeedbackSlotCache::put_ast_raw_string(
            Self::feedback_slot_cache(this),
            slot_kind,
            name,
            Self::feedback_index(this, slot),
        );
        slot
    }

    pub unsafe fn get_cached_store_ic_slot(
        this: *mut Self,
        expr: *const Expression,
        name: *const AstRawString,
    ) -> FeedbackSlot {
        if !(*V8_FLAGS.p()).ignition_share_named_property_feedback.to_bool() {
            return FeedbackVectorSpec::add_store_ic_slot(Self::feedback_spec(this), Self::language_mode(this));
        }
        let slot_kind: SlotKind =
            if is_strict(Self::language_mode(this)) { SlotKind::SetNamedStrict } else { SlotKind::SetNamedSloppy };
        if !(*expr).base.is_variable_proxy() {
            return FeedbackVectorSpec::add_store_ic_slot(Self::feedback_spec(this), Self::language_mode(this));
        }
        let proxy = AstNode::as_variable_proxy_const(expr as *const AstNode);
        let mut slot = FeedbackSlot::with_id(FeedbackSlotCache::get_i32(
            Self::feedback_slot_cache(this),
            slot_kind,
            Variable::index(VariableProxy::var(proxy)),
            name,
        ));
        if !slot.is_invalid() {
            return slot;
        }
        slot = FeedbackVectorSpec::add_store_ic_slot(Self::feedback_spec(this), Self::language_mode(this));
        FeedbackSlotCache::put_i32(
            Self::feedback_slot_cache(this),
            slot_kind,
            Variable::index(VariableProxy::var(proxy)),
            name,
            Self::feedback_index(this, slot),
        );
        slot
    }

    pub unsafe fn get_new_closure_slot(this: *mut Self, literal: *mut FunctionLiteral) -> i32 {
        let index = FeedbackVectorSpec::add_create_closure_parameter_count(
            Self::feedback_spec(this),
            js_parameter_count(FunctionLiteral::parameter_count(literal)) as u16,
        );
        index
    }

    pub unsafe fn get_dummy_compare_ic_slot(this: *mut Self) -> FeedbackSlot {
        SharedFeedbackSlot::get(&raw mut (*this).dummy_feedback_slot)
    }
}
