// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/bytecode-graph-builder.cc, src/compiler/bytecode-graph-builder.h

use crate::include::v8_internal::kHeapObjectTag;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::fill_n::fill_n;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_31f13, reverse_iterator};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__tree::{__tree_iterator_b9ff, __tree_node_b798};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_i32_916d};
use crate::lib::stack::{stack_ExceptionHandler_4c0c, stack_IteratorsStates_0fee};
use crate::src::ast::ast::AggregateLiteral;
use crate::src::base::bit_field::{BitField_bool_0_1_u8, BitField_bool_1_1_u8, BitField_i32_0_5_u8, base_kShift_185f4};
use crate::src::base::flags::{Flags, base_op_and_T_T_da37f};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::codegen::bailout_reason::abort_reason;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::machine_type::machine_representation;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::source_position_table::{
    SourcePositionTableIterator, SourcePositionTableIterator_IndexAndPositionState,
};
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::codegen::tnode::TNode;
use crate::src::common::globals::{
    BranchHint, ContextMode, ConvertReceiverMode, CreateArgumentsType, EVAL_SCOPE, FUNCTION_SCOPE, LanguageMode,
    LookupHoistingMode, SpeculationMode, TypeofMode, add_string_constant_and_internalize_variant, branch_hint,
    call_feedback_content, context_mode, convert_receiver_mode, create_arguments_type, is_strict,
    kFunctionEntryBytecodeOffset, kSystemPointerSize, language_mode, lookup_hoisting_mode, speculation_mode,
    typeof_mode,
};
use crate::src::compiler::bytecode_analysis::{BytecodeAnalysis, BytecodeLoopAssignments, LoopInfo, ResumeJumpTarget};
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessState;
use crate::src::compiler::common_operator::{
    CommonOperatorBuilder, ParameterInfo, SparseInputMask, StartNode, branch_semantics,
};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::compiler_source_position_table::{SourcePositionTable, SourcePositionTable_Scope};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{FrameStateFunctionInfo, OutputFrameStateCombine, frame_state_type};
use crate::src::compiler::globals::{CallFeedbackRelation, call_feedback_relation, stack_check_kind};
use crate::src::compiler::heap_refs::{
    ArrayBoilerplateDescriptionRef, BytecodeArrayRef, FeedbackCellRef, FeedbackVectorRef, NameRef, NativeContextRef,
    ObjectBoilerplateDescriptionRef, ObjectRef, OptionalRef, ScopeInfoRef, SharedFunctionInfoRef, StringRef,
    TemplateObjectDescriptionRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{
    JSHeapBroker, MakeRefAssumeMemoryFence_ArrayBoilerplateDescription, MakeRefAssumeMemoryFence_Name,
    MakeRefAssumeMemoryFence_Object, MakeRefAssumeMemoryFence_ObjectBoilerplateDescription,
    MakeRefAssumeMemoryFence_ScopeInfo, MakeRefAssumeMemoryFence_SharedFunctionInfo, MakeRefAssumeMemoryFence_String_,
    MakeRefAssumeMemoryFence_TemplateObjectDescription,
};
use crate::src::compiler::js_operator::{
    CallFrequency, CreateFunctionContextParametersOf, ForInMode, JSCallOrConstructNode, JSOperatorBuilder, ScopeInfoOf,
    for_in_mode, to_object_mode,
};
use crate::src::compiler::js_type_hint_lowering::{JSTypeHintLowering, JSTypeHintLowering_LoweringResult};
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObserveNodeInfo;
use crate::src::compiler::node_origin_table::{NodeOrigin, NodeOriginTable};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::{OpParameter, Operator, compiler_OpEqualTo_686cf, compiler_OpHash_b52b5};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::processed_feedback::{CallFeedback, ProcessedFeedback};
use crate::src::compiler::simplified_operator::{SimplifiedOperatorBuilder, number_operation_hint};
use crate::src::compiler::state_values_utils::StateValuesCache;
use crate::src::compiler::turbofan_graph::{GraphDecorator, TFGraph};
use crate::src::compiler::turbofan_types::Type;
use crate::src::execution::frame_constants::UnoptimizedFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::interpreter::bytecode_array_iterator::{
    BytecodeArrayIterator, JumpTableTargetOffsets, JumpTableTargetOffsets_iterator,
};
use crate::src::interpreter::bytecode_flags_and_tokens::{TestTypeOfFlags, test_type_of_flags_literal_flag};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::bytecode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d4b93;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::Context;
use crate::src::objects::feedback_vector::{FeedbackVector, GetLanguageModeFromSlotKind};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::hole::Hole;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::literal_objects::{ArrayBoilerplateDescription, ObjectBoilerplateDescription};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{False, Null, True, Undefined};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::type_hints::for_in_hint;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot, SetOncePointer};
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{ZoneStack, ZoneVector, internal_ZoneMap_b5bd3};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphBuilder {
    pub broker_: *mut JSHeapBroker,
    pub local_isolate_: *mut LocalIsolate,
    pub local_zone_: *mut Zone,
    pub jsgraph_: *mut JSGraph,
    /// The native context for which we optimize.
    pub native_context_: NativeContextRef,
    pub shared_info_: SharedFunctionInfoRef,
    pub bytecode_array_: BytecodeArrayRef,
    pub feedback_cell_: FeedbackCellRef,
    pub feedback_vector_: FeedbackVectorRef,
    pub invocation_frequency_: CallFrequency,
    pub type_hint_lowering_: JSTypeHintLowering,
    pub frame_state_function_info_: *const FrameStateFunctionInfo,
    pub source_position_iterator_: SourcePositionTableIterator,
    pub bytecode_iterator_: BytecodeArrayIterator,
    pub bytecode_analysis_: BytecodeAnalysis,
    pub environment_: *mut BytecodeGraphBuilder_Environment,
    pub decorator_: *mut BytecodeGraphBuilder_BytecodePositionDecorator,
    pub osr_: bool,
    pub currently_peeled_loop_offset_: i32,
    pub skip_first_stack_and_tierup_check_: bool,
    /// Merge environments are snapshots of the environment at points where the
    /// control flow merges. This models a forward data flow propagation of all
    /// values from all predecessors of the merge in question. They are indexed by
    /// the bytecode offset
    pub merge_environments_: internal_ZoneMap_b5bd3<i32, *mut BytecodeGraphBuilder_Environment>,
    /// Generator merge environments are snapshots of the current resume
    /// environment, tracing back through loop headers to the resume switch of a
    /// generator. They allow us to model a single resume jump as several switch
    /// statements across loop headers, keeping those loop headers reducible,
    /// without having to merge the "executing" environments of the generator into
    /// the "resuming" ones. They are indexed by the suspend id of the resume.
    pub generator_merge_environments_: internal_ZoneMap_b5bd3<i32, *mut BytecodeGraphBuilder_Environment>,
    pub cached_parameters_: ZoneVector<*mut Node>,
    /// Exception handlers currently entered by the iteration.
    pub exception_handlers_: ZoneStack<BytecodeGraphBuilder_ExceptionHandler>,
    pub current_exception_handler_: u32,
    /// Temporary storage for building node input lists.
    pub input_buffer_size_: i32,
    pub input_buffer_: *mut *mut Node,
    pub code_kind_: CodeKind,
    pub feedback_vector_node_: *mut Node,
    pub native_context_node_: *mut Node,
    /// Optimization to only create checkpoints when the current position in the
    /// control-flow is not effect-dominated by another checkpoint already. All
    /// operations that do not have observable side-effects can be re-evaluated.
    pub needs_eager_checkpoint_: bool,
    /// Nodes representing values in the activation record.
    pub function_closure_: SetOncePointer<Node, *mut Node>,
    /// Control nodes that exit the function body.
    pub exit_controls_: ZoneVector<*mut Node>,
    pub state_values_cache_: StateValuesCache,
    /// The node origins table, to store bytecode origins.
    pub node_origins_: *mut NodeOriginTable,
    /// The source position table, to be populated.
    pub source_positions_: *mut SourcePositionTable,
    pub start_position_: SourcePosition,
    pub tick_counter_: *mut TickCounter,
    pub observe_node_info_: ObserveNodeInfo,
}

impl rt::Destroy for BytecodeGraphBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGraphBuilder) { BytecodeGraphBuilder::dtor(this) }
}

impl BytecodeGraphBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneStack::<BytecodeGraphBuilder_ExceptionHandler>::dtor::<32, 32>(&raw mut (*this).exception_handlers_);
        <internal_ZoneMap_b5bd3<i32, *mut BytecodeGraphBuilder_Environment>>::dtor(
            &raw mut (*this).generator_merge_environments_,
        );
        <internal_ZoneMap_b5bd3<i32, *mut BytecodeGraphBuilder_Environment>>::dtor(
            &raw mut (*this).merge_environments_,
        );
        BytecodeAnalysis::dtor(&raw mut (*this).bytecode_analysis_);
        BytecodeArrayIterator::dtor(&raw mut (*this).bytecode_iterator_);
    }

    #[inline]
    pub unsafe fn feedback_vector_node(this: *const Self) -> *mut Node { (*this).feedback_vector_node_ }

    #[inline]
    pub unsafe fn native_context_node(this: *const Self) -> *mut Node { (*this).native_context_node_ }

    #[inline]
    pub unsafe fn set_environment(this: *mut Self, env: *mut BytecodeGraphBuilder_Environment) {
        (*this).environment_ = env;
    }

    #[inline]
    pub unsafe fn environment(this: *mut Self) -> *mut BytecodeGraphBuilder_Environment { (*this).environment_ }

    /// Node creation helpers
    #[inline]
    pub unsafe fn NewNode(this: *mut Self, op: *const Operator, incomplete: bool) -> *mut Node {
        Self::MakeNode(this, op, 0, std::ptr::null::<*mut Node>(), incomplete)
    }

    #[inline]
    pub unsafe fn NewNode_Operator_ptr_Node_ptr_131(this: *mut Self, op: *const Operator, n0: *mut Node) -> *mut Node {
        let mut buffer: [*mut Node; 1] = [n0];
        Self::MakeNode(this, op, rt::len(&raw const buffer) as i32, &raw mut buffer as *const *mut Node, false)
    }

    #[inline]
    pub unsafe fn NewNode_Operator_ptr_Node_ptr_T_131<T: Copy>(
        this: *mut Self,
        op: *const Operator,
        n0: *mut Node,
        nodes: TNode<T>,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 2] = [n0, nodes.to_Node_ptr()];
        Self::MakeNode(this, op, rt::len(&raw const buffer) as i32, &raw mut buffer as *const *mut Node, false)
    }

    #[inline]
    pub unsafe fn NewNode_TNode_True_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        n0: *mut Node,
        nodes: TNode<True>,
        nodes_4: *mut Node,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 3] = [n0, nodes.to_Node_ptr(), nodes_4];
        Self::MakeNode(this, op, rt::len(&raw const buffer) as i32, &raw mut buffer as *const *mut Node, false)
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_d821(
        this: *mut Self,
        op: *const Operator,
        n0: *mut Node,
        nodes: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
        nodes_6: *mut Node,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 5] = [n0, nodes, nodes_4, nodes_5, nodes_6];
        Self::MakeNode(this, op, rt::len(&raw const buffer) as i32, &raw mut buffer as *const *mut Node, false)
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_Node_ptr_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        n0: *mut Node,
        nodes: *mut Node,
        nodes_4: *mut Node,
        nodes_5: *mut Node,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 4] = [n0, nodes, nodes_4, nodes_5];
        Self::MakeNode(this, op, rt::len(&raw const buffer) as i32, &raw mut buffer as *const *mut Node, false)
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_Node_ptr(
        this: *mut Self,
        op: *const Operator,
        n0: *mut Node,
        nodes: *mut Node,
        nodes_4: *mut Node,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 3] = [n0, nodes, nodes_4];
        Self::MakeNode(this, op, rt::len(&raw const buffer) as i32, &raw mut buffer as *const *mut Node, false)
    }

    #[inline]
    pub unsafe fn NewNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_131(
        this: *mut Self,
        op: *const Operator,
        n0: *mut Node,
        nodes: *mut Node,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 2] = [n0, nodes];
        Self::MakeNode(this, op, rt::len(&raw const buffer) as i32, &raw mut buffer as *const *mut Node, false)
    }

    /// Helpers to create new control nodes.
    #[inline]
    pub unsafe fn NewIfTrue(this: *mut Self) -> *mut Node {
        Self::NewNode(this, CommonOperatorBuilder::IfTrue(Self::common(this)), false)
    }

    #[inline]
    pub unsafe fn NewIfFalse(this: *mut Self) -> *mut Node {
        Self::NewNode(this, CommonOperatorBuilder::IfFalse(Self::common(this)), false)
    }

    #[inline]
    pub unsafe fn NewIfValue(this: *mut Self, value: i32) -> *mut Node {
        Self::NewNode(this, CommonOperatorBuilder::IfValue(Self::common(this), value, 0, branch_hint::kNone), false)
    }

    #[inline]
    pub unsafe fn NewIfDefault(this: *mut Self) -> *mut Node {
        Self::NewNode(this, CommonOperatorBuilder::IfDefault(Self::common(this), branch_hint::kNone), false)
    }

    #[inline]
    pub unsafe fn NewMerge(this: *mut Self) -> *mut Node {
        Self::NewNode(this, CommonOperatorBuilder::Merge(Self::common(this), 1), true)
    }

    #[inline]
    pub unsafe fn NewLoop(this: *mut Self, feedback: *const FeedbackSource) -> *mut Node {
        Self::NewNode(this, CommonOperatorBuilder::Loop(Self::common(this), 1, feedback), true)
    }

    #[inline]
    pub unsafe fn NewBranch(this: *mut Self, condition: *mut Node, hint: BranchHint) -> *mut Node {
        Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            CommonOperatorBuilder::Branch(Self::common(this), hint, branch_semantics::kUnspecified),
            condition,
        )
    }

    #[inline]
    pub unsafe fn NewSwitch(this: *mut Self, condition: *mut Node, control_output_count: i32) -> *mut Node {
        Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            CommonOperatorBuilder::Switch(Self::common(this), control_output_count as usize),
            condition,
        )
    }

    /// In the common case, frame states are conceptually "after" a given
    /// operation and at the current bytecode offset.
    #[inline]
    pub unsafe fn PrepareFrameState(this: *mut Self, node: *mut Node, combine: OutputFrameStateCombine) {
        if !OperatorProperties::HasFrameStateInput(Node::op(node)) {
            return;
        }
        let offset = BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this));
        Self::PrepareFrameState_BytecodeOffset(
            this,
            node,
            combine,
            BytecodeOffset::new(offset),
            BytecodeAnalysis::GetOutLivenessFor(Self::bytecode_analysis(this), offset),
        );
    }

    /// For function-entry stack checks, they're conceptually "before" the first
    /// bytecode and at a special marker bytecode offset.
    /// In the case of FE stack checks, the current bytecode is also the first
    /// bytecode, so we use a special marker bytecode offset to signify a virtual
    /// bytecode before the first physical bytecode.
    #[inline]
    pub unsafe fn PrepareFrameStateForFunctionEntryStackCheck(this: *mut Self, node: *mut Node) {
        Self::PrepareFrameState_BytecodeOffset(
            this,
            node,
            OutputFrameStateCombine::Ignore(),
            BytecodeOffset::new(kFunctionEntryBytecodeOffset),
            BytecodeAnalysis::GetInLivenessFor(Self::bytecode_analysis(this), 0),
        );
    }

    /// For OSR-entry stack checks, they're conceptually "before" the first
    /// bytecode of the current loop. We implement this in a similar manner to
    /// function-entry (FE) stack checks above, i.e. we deopt at the predecessor
    /// of the current bytecode.
    /// In the case of OSR-entry stack checks, a physical predecessor bytecode
    /// exists: the JumpLoop bytecode. We attach to JumpLoop by using
    /// `bytecode_analysis().osr_bailout_id()` instead of current_offset (the
    /// former points at JumpLoop, the latter at the loop header, i.e. the target
    /// of JumpLoop).
    #[inline]
    pub unsafe fn PrepareFrameStateForOSREntryStackCheck(this: *mut Self, node: *mut Node) {
        let offset = BytecodeAnalysis::osr_bailout_id(Self::bytecode_analysis(this)).ToInt();
        Self::PrepareFrameState_BytecodeOffset(
            this,
            node,
            OutputFrameStateCombine::Ignore(),
            BytecodeOffset::new(offset),
            BytecodeAnalysis::GetOutLivenessFor(Self::bytecode_analysis(this), offset),
        );
    }
}

pub type BytecodeGraphBuilder_NamedStoreMode = i32;
pub mod bytecode_graph_builder_named_store_mode {
    /// Check the prototype chain before storing.
    pub const kSet: i32 = 0;
    /// Define value to the receiver without checking the prototype chain.
    pub const kDefineOwn: i32 = 1;
    /// Like kDefineOwn, but inside an object literal
    pub const kDefineOwnInLiteral: i32 = 2;
}

impl BytecodeGraphBuilder {
    #[inline]
    pub unsafe fn BuildCall(
        this: *mut Self,
        receiver_mode: ConvertReceiverMode,
        args: initializer_list<*mut Node>,
        source: FeedbackSource,
    ) {
        Self::BuildCall_Node_ptr_ptr(this, receiver_mode, args.begin(), args.size(), source);
    }

    /// Growth increment for the temporary buffer used to construct input lists to
    /// new nodes.
    pub const kInputBufferSizeIncrement: i32 = 64;
}

/// An abstract representation for an exception handler that is being
/// entered and exited while the graph builder is iterating over the
/// underlying bytecode. The exception handlers within the bytecode are
/// well scoped, hence will form a stack during iteration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphBuilder_ExceptionHandler {
    /// Start offset of the handled area in the bytecode.
    pub start_offset_: i32,
    /// End offset of the handled area in the bytecode.
    pub end_offset_: i32,
    /// Handler entry offset within the bytecode.
    pub handler_offset_: i32,
    /// Index of register holding handler context.
    pub context_register_: i32,
}

impl BytecodeGraphBuilder {
    #[inline]
    pub unsafe fn MakeRefForConstantPoolOperand_ArrayBoilerplateDescription(
        this: *mut Self,
        operand_index: i32,
    ) -> ArrayBoilerplateDescriptionRef {
        // The BytecodeArray itself was fetched by using a barrier so all reads
        // from the constant pool are safe.
        MakeRefAssumeMemoryFence_ArrayBoilerplateDescription(
            Self::broker(this),
            JSHeapBroker::CanonicalPersistentHandle_325::<ArrayBoilerplateDescription>(
                Self::broker(this),
                internal_Cast_T_SourceLocation_520_d4b93::<Object, ArrayBoilerplateDescription>(
                    BytecodeArrayIterator::GetConstantForOperand_LocalIsolate_ptr(
                        Self::bytecode_iterator(this),
                        operand_index,
                        (*this).local_isolate_,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn MakeRefForConstantPoolOperand_Name(this: *mut Self, operand_index: i32) -> NameRef {
        // The BytecodeArray itself was fetched by using a barrier so all reads
        // from the constant pool are safe.
        MakeRefAssumeMemoryFence_Name(
            Self::broker(this),
            JSHeapBroker::CanonicalPersistentHandle_325::<Name>(
                Self::broker(this),
                internal_Cast_T_SourceLocation_520_d4b93::<Object, Name>(
                    BytecodeArrayIterator::GetConstantForOperand_LocalIsolate_ptr(
                        Self::bytecode_iterator(this),
                        operand_index,
                        (*this).local_isolate_,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn MakeRefForConstantPoolOperand_Object(this: *mut Self, operand_index: i32) -> ObjectRef {
        // The BytecodeArray itself was fetched by using a barrier so all reads
        // from the constant pool are safe.
        MakeRefAssumeMemoryFence_Object(
            Self::broker(this),
            JSHeapBroker::CanonicalPersistentHandle_Object(
                Self::broker(this),
                internal_Cast_T_SourceLocation_520_d4b93::<Object, Object>(
                    BytecodeArrayIterator::GetConstantForOperand_LocalIsolate_ptr(
                        Self::bytecode_iterator(this),
                        operand_index,
                        (*this).local_isolate_,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn MakeRefForConstantPoolOperand_ObjectBoilerplateDescription(
        this: *mut Self,
        operand_index: i32,
    ) -> ObjectBoilerplateDescriptionRef {
        // The BytecodeArray itself was fetched by using a barrier so all reads
        // from the constant pool are safe.
        MakeRefAssumeMemoryFence_ObjectBoilerplateDescription(
            Self::broker(this),
            JSHeapBroker::CanonicalPersistentHandle_325::<ObjectBoilerplateDescription>(
                Self::broker(this),
                internal_Cast_T_SourceLocation_520_d4b93::<Object, ObjectBoilerplateDescription>(
                    BytecodeArrayIterator::GetConstantForOperand_LocalIsolate_ptr(
                        Self::bytecode_iterator(this),
                        operand_index,
                        (*this).local_isolate_,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn MakeRefForConstantPoolOperand_ScopeInfo(this: *mut Self, operand_index: i32) -> ScopeInfoRef {
        // The BytecodeArray itself was fetched by using a barrier so all reads
        // from the constant pool are safe.
        MakeRefAssumeMemoryFence_ScopeInfo(
            Self::broker(this),
            JSHeapBroker::CanonicalPersistentHandle_325::<ScopeInfo>(
                Self::broker(this),
                internal_Cast_T_SourceLocation_520_d4b93::<Object, ScopeInfo>(
                    BytecodeArrayIterator::GetConstantForOperand_LocalIsolate_ptr(
                        Self::bytecode_iterator(this),
                        operand_index,
                        (*this).local_isolate_,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn MakeRefForConstantPoolOperand_SharedFunctionInfo(
        this: *mut Self,
        operand_index: i32,
    ) -> SharedFunctionInfoRef {
        // The BytecodeArray itself was fetched by using a barrier so all reads
        // from the constant pool are safe.
        MakeRefAssumeMemoryFence_SharedFunctionInfo(
            Self::broker(this),
            JSHeapBroker::CanonicalPersistentHandle_325::<SharedFunctionInfo>(
                Self::broker(this),
                internal_Cast_T_SourceLocation_520_d4b93::<Object, SharedFunctionInfo>(
                    BytecodeArrayIterator::GetConstantForOperand_LocalIsolate_ptr(
                        Self::bytecode_iterator(this),
                        operand_index,
                        (*this).local_isolate_,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn MakeRefForConstantPoolOperand_String_(this: *mut Self, operand_index: i32) -> StringRef {
        // The BytecodeArray itself was fetched by using a barrier so all reads
        // from the constant pool are safe.
        MakeRefAssumeMemoryFence_String_(
            Self::broker(this),
            JSHeapBroker::CanonicalPersistentHandle_325::<String_>(
                Self::broker(this),
                internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(
                    BytecodeArrayIterator::GetConstantForOperand_LocalIsolate_ptr(
                        Self::bytecode_iterator(this),
                        operand_index,
                        (*this).local_isolate_,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn MakeRefForConstantPoolOperand_TemplateObjectDescription(
        this: *mut Self,
        operand_index: i32,
    ) -> TemplateObjectDescriptionRef {
        // The BytecodeArray itself was fetched by using a barrier so all reads
        // from the constant pool are safe.
        MakeRefAssumeMemoryFence_TemplateObjectDescription(
            Self::broker(this),
            JSHeapBroker::CanonicalPersistentHandle_325::<TemplateObjectDescription>(
                Self::broker(this),
                internal_Cast_T_SourceLocation_520_d4b93::<Object, TemplateObjectDescription>(
                    BytecodeArrayIterator::GetConstantForOperand_LocalIsolate_ptr(
                        Self::bytecode_iterator(this),
                        operand_index,
                        (*this).local_isolate_,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph((*this).jsgraph_ as *const MachineGraph)
    }

    #[inline]
    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common((*this).jsgraph_ as *const MachineGraph)
    }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { TFGraph::zone(Self::graph(this)) }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn javascript(this: *const Self) -> *mut JSOperatorBuilder { JSGraph::javascript((*this).jsgraph_) }

    #[inline]
    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified((*this).jsgraph_)
    }

    #[inline]
    pub unsafe fn local_zone(this: *const Self) -> *mut Zone { (*this).local_zone_ }

    #[inline]
    pub unsafe fn bytecode_array(this: *const Self) -> BytecodeArrayRef { (*this).bytecode_array_ }

    #[inline]
    pub unsafe fn feedback_vector(this: *const Self) -> FeedbackVectorRef { (*this).feedback_vector_ }

    #[inline]
    pub unsafe fn type_hint_lowering(this: *const Self) -> *const JSTypeHintLowering {
        &raw const (*this).type_hint_lowering_
    }

    #[inline]
    pub unsafe fn frame_state_function_info(this: *const Self) -> *const FrameStateFunctionInfo {
        (*this).frame_state_function_info_
    }

    #[inline]
    pub unsafe fn source_position_iterator(this: *mut Self) -> *mut SourcePositionTableIterator {
        &raw mut (*this).source_position_iterator_
    }

    #[inline]
    pub unsafe fn bytecode_iterator(this: *mut Self) -> *mut BytecodeArrayIterator {
        &raw mut (*this).bytecode_iterator_
    }

    #[inline]
    pub unsafe fn bytecode_analysis(this: *const Self) -> *const BytecodeAnalysis {
        &raw const (*this).bytecode_analysis_
    }

    #[inline]
    pub unsafe fn set_currently_peeled_loop_offset(this: *mut Self, offset: i32) {
        (*this).currently_peeled_loop_offset_ = offset;
    }

    #[inline]
    pub unsafe fn skip_first_stack_check(this: *const Self) -> bool { (*this).skip_first_stack_and_tierup_check_ }

    #[inline]
    pub unsafe fn current_exception_handler(this: *const Self) -> u32 { (*this).current_exception_handler_ }

    #[inline]
    pub unsafe fn set_current_exception_handler(this: *mut Self, index: u32) {
        (*this).current_exception_handler_ = index;
    }

    #[inline]
    pub unsafe fn needs_eager_checkpoint(this: *const Self) -> bool { (*this).needs_eager_checkpoint_ }

    #[inline]
    pub unsafe fn mark_as_needing_eager_checkpoint(this: *mut Self, value: bool) {
        (*this).needs_eager_checkpoint_ = value;
    }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }

    #[inline]
    pub unsafe fn native_context(this: *const Self) -> NativeContextRef { (*this).native_context_ }

    #[inline]
    pub unsafe fn shared_info(this: *const Self) -> SharedFunctionInfoRef { (*this).shared_info_ }

    pub const kBinaryOperationHintIndex: i32 = 1;

    pub const kCompareOperationHintIndex: i32 = 1;
}

/// The abstract execution environment simulates the content of the interpreter
/// register file. The environment performs SSA-renaming of all tracked nodes at
/// split and merge points in the control flow.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphBuilder_Environment {
    pub builder_: *mut BytecodeGraphBuilder,
    pub register_count_: i32,
    pub parameter_count_: i32,
    pub context_: *mut Node,
    pub control_dependency_: *mut Node,
    pub effect_dependency_: *mut Node,
    pub values_: ZoneVector<*mut Node>,
    pub parameters_state_values_: *mut Node,
    pub generator_state_: *mut Node,
    pub register_base_: i32,
    pub accumulator_base_: i32,
}

/// Specifies whether environment binding methods should attach frame state
/// inputs to nodes representing the value being bound. This is done because
/// the {OutputFrameStateCombine} is closely related to the binding method.
pub type BytecodeGraphBuilder_Environment_FrameStateAttachmentMode = u32;
impl BytecodeGraphBuilder_Environment {
    pub const kAttachFrameState: BytecodeGraphBuilder_Environment_FrameStateAttachmentMode = 0;
    pub const kDontAttachFrameState: BytecodeGraphBuilder_Environment_FrameStateAttachmentMode = 1;

    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> i32 { (*this).parameter_count_ }

    #[inline]
    pub unsafe fn register_count(this: *const Self) -> i32 { (*this).register_count_ }

    /// Effect dependency tracked by this environment.
    #[inline]
    pub unsafe fn GetEffectDependency(this: *mut Self) -> *mut Node { (*this).effect_dependency_ }

    #[inline]
    pub unsafe fn UpdateEffectDependency(this: *mut Self, dependency: *mut Node) {
        (*this).effect_dependency_ = dependency;
    }

    /// Control dependency tracked by this environment.
    #[inline]
    pub unsafe fn GetControlDependency(this: *const Self) -> *mut Node { (*this).control_dependency_ }

    #[inline]
    pub unsafe fn UpdateControlDependency(this: *mut Self, dependency: *mut Node) {
        (*this).control_dependency_ = dependency;
    }

    #[inline]
    pub unsafe fn Context(this: *const Self) -> *mut Node { (*this).context_ }

    #[inline]
    pub unsafe fn SetContext(this: *mut Self, new_context: *mut Node) { (*this).context_ = new_context; }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { BytecodeGraphBuilder::local_zone((*this).builder_) }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { BytecodeGraphBuilder::graph((*this).builder_) }

    #[inline]
    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder {
        BytecodeGraphBuilder::common((*this).builder_)
    }

    #[inline]
    pub unsafe fn builder(this: *const Self) -> *mut BytecodeGraphBuilder { (*this).builder_ }

    #[inline]
    pub unsafe fn values_const(this: *const Self) -> *const ZoneVector<*mut Node> { &raw const (*this).values_ }

    #[inline]
    pub unsafe fn values(this: *mut Self) -> *mut ZoneVector<*mut Node> { &raw mut (*this).values_ }

    #[inline]
    pub unsafe fn register_base(this: *const Self) -> i32 { (*this).register_base_ }

    #[inline]
    pub unsafe fn accumulator_base(this: *const Self) -> i32 { (*this).accumulator_base_ }
}

/// A helper for creating a temporary sub-environment for simple branches.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphBuilder_SubEnvironment {
    pub builder_: *mut BytecodeGraphBuilder,
    pub parent_: *mut BytecodeGraphBuilder_Environment,
}

impl rt::Destroy for BytecodeGraphBuilder_SubEnvironment {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGraphBuilder_SubEnvironment) {
        BytecodeGraphBuilder_SubEnvironment::dtor(this)
    }
}

impl BytecodeGraphBuilder_SubEnvironment {
    #[inline]
    pub unsafe fn new(builder: *mut BytecodeGraphBuilder) -> Self {
        Self {
            builder_: builder,
            parent_: BytecodeGraphBuilder_Environment::Copy_(BytecodeGraphBuilder::environment(builder)),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeGraphBuilder::set_environment((*this).builder_, (*this).parent_); }
}

impl BytecodeGraphBuilder_Environment {
    /// Issues:
    /// - Scopes - intimately tied to AST. Need to eval what is needed.
    /// - Need to resolve closure parameter treatment.
    pub unsafe fn ctor_BytecodeGraphBuilder_ptr(
        this: *mut Self,
        builder: *mut BytecodeGraphBuilder,
        register_count: i32,
        parameter_count: i32,
        incoming_new_target_or_generator: Register,
        control_dependency: *mut Node,
    ) {
        (*this).builder_ = builder;
        (*this).register_count_ = register_count;
        (*this).parameter_count_ = parameter_count;
        (*this).control_dependency_ = control_dependency;
        (*this).effect_dependency_ = control_dependency;
        (*this).values_ = ZoneVector::<*mut Node>::new(BytecodeGraphBuilder::local_zone(builder));
        (*this).parameters_state_values_ = std::ptr::null_mut::<Node>();
        (*this).generator_state_ = std::ptr::null_mut::<Node>();
        // The layout of values_ is:
        //
        // [receiver] [parameters] [registers] [accumulator]
        //
        // parameter[0] is the receiver (this), parameters 1..N are the
        // parameters supplied to the method (arg0..argN-1). The accumulator
        // is stored separately.

        // Parameters including the receiver
        for i in 0..parameter_count {
            let debug_name: *const i8 = if i == 0 { c"%this".as_ptr() } else { std::ptr::null::<i8>() };
            let parameter = BytecodeGraphBuilder::GetParameter(builder, i, debug_name);
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(Self::values(this), &raw const parameter);
        }
        // Registers
        (*this).register_base_ = ZoneVector::<*mut Node>::size(Self::values(this)) as i32;
        let undefined_constant = JSGraph::UndefinedConstant(BytecodeGraphBuilder::jsgraph(builder)).to_Node_ptr();
        ZoneVector::<*mut Node>::insert(
            Self::values(this),
            ZoneVector::<*mut Node>::end(Self::values(this)),
            register_count as usize,
            &raw const undefined_constant,
        );
        // Accumulator
        (*this).accumulator_base_ = ZoneVector::<*mut Node>::size(Self::values(this)) as i32;
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(Self::values(this), &raw const undefined_constant);
        // Context
        let context_index = Linkage::GetJSCallContextParamIndex(parameter_count);
        (*this).context_ = BytecodeGraphBuilder::GetParameter(builder, context_index, c"%context".as_ptr());
        // Incoming new.target or generator register
        if incoming_new_target_or_generator.is_valid() {
            let new_target_index = Linkage::GetJSCallNewTargetParamIndex(parameter_count);
            let new_target_node =
                BytecodeGraphBuilder::GetParameter(builder, new_target_index, c"%new.target".as_ptr());
            let values_index = Self::RegisterToValuesIndex(this, incoming_new_target_or_generator);
            *ZoneVector::<*mut Node>::at(Self::values(this), values_index as usize) = new_target_node;
        }
    }

    pub unsafe fn ctor(this: *mut Self, other: *const Self) {
        (*this).builder_ = (*other).builder_;
        (*this).register_count_ = (*other).register_count_;
        (*this).parameter_count_ = (*other).parameter_count_;
        (*this).context_ = (*other).context_;
        (*this).control_dependency_ = (*other).control_dependency_;
        (*this).effect_dependency_ = (*other).effect_dependency_;
        (*this).values_ = ZoneVector::<*mut Node>::new(Self::zone(other));
        (*this).parameters_state_values_ = (*other).parameters_state_values_;
        (*this).generator_state_ = (*other).generator_state_;
        (*this).register_base_ = (*other).register_base_;
        (*this).accumulator_base_ = (*other).accumulator_base_;
        ZoneVector::<*mut Node>::internal_op_assign_T_fa537(&raw mut (*this).values_, &raw const (*other).values_);
    }

    pub unsafe fn RegisterToValuesIndex(this: *const Self, the_register: Register) -> i32 {
        if the_register.is_parameter() {
            the_register.ToParameterIndex()
        } else {
            the_register.index().wrapping_add(Self::register_base(this))
        }
    }

    pub unsafe fn LookupAccumulator(this: *const Self) -> *mut Node {
        *ZoneVector::<*mut Node>::at_const(Self::values_const(this), (*this).accumulator_base_ as usize)
    }

    pub unsafe fn LookupGeneratorState(this: *const Self) -> *mut Node { (*this).generator_state_ }

    pub unsafe fn LookupRegister(this: *const Self, the_register: Register) -> *mut Node {
        if the_register.is_current_context() {
            Self::Context(this)
        } else if the_register.is_function_closure() {
            BytecodeGraphBuilder::GetFunctionClosure(Self::builder(this))
        } else {
            let values_index = Self::RegisterToValuesIndex(this, the_register);
            *ZoneVector::<*mut Node>::at_const(Self::values_const(this), values_index as usize)
        }
    }

    pub unsafe fn BindAccumulator(
        this: *mut Self,
        node: *mut Node,
        mode: BytecodeGraphBuilder_Environment_FrameStateAttachmentMode,
    ) {
        if mode == Self::kAttachFrameState {
            BytecodeGraphBuilder::PrepareFrameState(Self::builder(this), node, OutputFrameStateCombine::PokeAt(0));
        }
        *ZoneVector::<*mut Node>::at(Self::values(this), (*this).accumulator_base_ as usize) = node;
    }

    pub unsafe fn BindGeneratorState(this: *mut Self, node: *mut Node) { (*this).generator_state_ = node; }

    pub unsafe fn BindRegister(
        this: *mut Self,
        the_register: Register,
        node: *mut Node,
        mode: BytecodeGraphBuilder_Environment_FrameStateAttachmentMode,
    ) {
        let values_index = Self::RegisterToValuesIndex(this, the_register);
        if mode == Self::kAttachFrameState {
            BytecodeGraphBuilder::PrepareFrameState(
                Self::builder(this),
                node,
                OutputFrameStateCombine::PokeAt((*this).accumulator_base_.wrapping_sub(values_index) as usize),
            );
        }
        *ZoneVector::<*mut Node>::at(Self::values(this), values_index as usize) = node;
    }

    pub unsafe fn BindRegistersToProjections(
        this: *mut Self,
        first_reg: Register,
        node: *mut Node,
        mode: BytecodeGraphBuilder_Environment_FrameStateAttachmentMode,
    ) {
        let values_index = Self::RegisterToValuesIndex(this, first_reg);
        if mode == Self::kAttachFrameState {
            BytecodeGraphBuilder::PrepareFrameState(
                Self::builder(this),
                node,
                OutputFrameStateCombine::PokeAt((*this).accumulator_base_.wrapping_sub(values_index) as usize),
            );
        }
        let mut i: i32 = 0;
        while i < Operator::ValueOutputCount(Node::op(node)) {
            *ZoneVector::<*mut Node>::at(Self::values(this), values_index.wrapping_add(i) as usize) =
                BytecodeGraphBuilder::NewNode_Operator_ptr_Node_ptr_131(
                    Self::builder(this),
                    CommonOperatorBuilder::Projection(Self::common(this), i as usize),
                    node,
                );
            i += 1;
        }
    }

    pub unsafe fn RecordAfterState(
        this: *mut Self,
        node: *mut Node,
        mode: BytecodeGraphBuilder_Environment_FrameStateAttachmentMode,
    ) {
        if mode == Self::kAttachFrameState {
            BytecodeGraphBuilder::PrepareFrameState(Self::builder(this), node, OutputFrameStateCombine::Ignore());
        }
    }

    pub unsafe fn Copy_(this: *mut Self) -> *mut Self { Zone::New_Environment(Self::zone(this), this) }

    pub unsafe fn Merge(this: *mut Self, other: *mut Self, liveness: *const BytecodeLivenessState) {
        // Create a merge of the control dependencies of both environments and update
        // the current environment's control dependency accordingly.
        let control = BytecodeGraphBuilder::MergeControl(
            Self::builder(this),
            Self::GetControlDependency(this),
            Self::GetControlDependency(other),
        );
        Self::UpdateControlDependency(this, control);
        // Create a merge of the effect dependencies of both environments and update
        // the current environment's effect dependency accordingly.
        let effect = BytecodeGraphBuilder::MergeEffect(
            Self::builder(this),
            Self::GetEffectDependency(this),
            Self::GetEffectDependency(other),
            control,
        );
        Self::UpdateEffectDependency(this, effect);
        // Introduce Phi nodes for values that are live and have differing inputs at
        // the merge point, potentially extending an existing Phi node if possible.
        (*this).context_ =
            BytecodeGraphBuilder::MergeValue(Self::builder(this), (*this).context_, (*other).context_, control);
        let mut i: i32 = 0;
        while i < Self::parameter_count(this) {
            *ZoneVector::<*mut Node>::op_index(&raw mut (*this).values_, i as usize) = BytecodeGraphBuilder::MergeValue(
                Self::builder(this),
                *ZoneVector::<*mut Node>::op_index(&raw mut (*this).values_, i as usize),
                *ZoneVector::<*mut Node>::op_index(&raw mut (*other).values_, i as usize),
                control,
            );
            i += 1;
        }
        let mut i: i32 = 0;
        while i < Self::register_count(this) {
            let index = Self::register_base(this).wrapping_add(i);
            if liveness.is_null() || BytecodeLivenessState::RegisterIsLive(liveness, i) {
                *ZoneVector::<*mut Node>::op_index(&raw mut (*this).values_, index as usize) =
                    BytecodeGraphBuilder::MergeValue(
                        Self::builder(this),
                        *ZoneVector::<*mut Node>::op_index(&raw mut (*this).values_, index as usize),
                        *ZoneVector::<*mut Node>::op_index(&raw mut (*other).values_, index as usize),
                        control,
                    );
            } else {
                *ZoneVector::<*mut Node>::op_index(&raw mut (*this).values_, index as usize) =
                    JSGraph::OptimizedOutConstant(BytecodeGraphBuilder::jsgraph(Self::builder(this))).to_Node_ptr();
            }
            i += 1;
        }
        if liveness.is_null() || BytecodeLivenessState::AccumulatorIsLive(liveness) {
            *ZoneVector::<*mut Node>::op_index(&raw mut (*this).values_, Self::accumulator_base(this) as usize) =
                BytecodeGraphBuilder::MergeValue(
                    Self::builder(this),
                    *ZoneVector::<*mut Node>::op_index(&raw mut (*this).values_, Self::accumulator_base(this) as usize),
                    *ZoneVector::<*mut Node>::op_index(
                        &raw mut (*other).values_,
                        Self::accumulator_base(this) as usize,
                    ),
                    control,
                );
        } else {
            *ZoneVector::<*mut Node>::op_index(&raw mut (*this).values_, Self::accumulator_base(this) as usize) =
                JSGraph::OptimizedOutConstant(BytecodeGraphBuilder::jsgraph(Self::builder(this))).to_Node_ptr();
        }
        if !(*this).generator_state_.is_null() {
            (*this).generator_state_ = BytecodeGraphBuilder::MergeValue(
                Self::builder(this),
                (*this).generator_state_,
                (*other).generator_state_,
                control,
            );
        }
    }

    pub unsafe fn PrepareForLoop(
        this: *mut Self,
        assignments: *const BytecodeLoopAssignments,
        liveness: *const BytecodeLivenessState,
        feedback: *const FeedbackSource,
    ) {
        // Create a control node for the loop header.
        let control = BytecodeGraphBuilder::NewLoop(Self::builder(this), feedback);
        // Create a Phi for external effects.
        let effect =
            BytecodeGraphBuilder::NewEffectPhi(Self::builder(this), 1, Self::GetEffectDependency(this), control);
        Self::UpdateEffectDependency(this, effect);
        // Create Phis for any values that are live on entry to the loop and may be
        // updated by the end of the loop.
        (*this).context_ = BytecodeGraphBuilder::NewPhi(Self::builder(this), 1, (*this).context_, control);
        let mut i: i32 = 0;
        while i < Self::parameter_count(this) {
            if BytecodeLoopAssignments::ContainsParameter(assignments, i) {
                *ZoneVector::<*mut Node>::op_index(&raw mut (*this).values_, i as usize) = BytecodeGraphBuilder::NewPhi(
                    Self::builder(this),
                    1,
                    *ZoneVector::<*mut Node>::op_index(&raw mut (*this).values_, i as usize),
                    control,
                );
            }
            i += 1;
        }
        let mut i: i32 = 0;
        while i < Self::register_count(this) {
            if BytecodeLoopAssignments::ContainsLocal(assignments, i)
                && (liveness.is_null() || BytecodeLivenessState::RegisterIsLive(liveness, i))
            {
                let index = Self::register_base(this).wrapping_add(i);
                *ZoneVector::<*mut Node>::op_index(&raw mut (*this).values_, index as usize) =
                    BytecodeGraphBuilder::NewPhi(
                        Self::builder(this),
                        1,
                        *ZoneVector::<*mut Node>::op_index(&raw mut (*this).values_, index as usize),
                        control,
                    );
            }
            i += 1;
        }
        // The accumulator should not be live on entry.
        if !(*this).generator_state_.is_null() {
            (*this).generator_state_ =
                BytecodeGraphBuilder::NewPhi(Self::builder(this), 1, (*this).generator_state_, control);
        }
        // Connect to the loop end.
        let terminate = TFGraph::NewNode_Node_ptr_Node_ptr(
            BytecodeGraphBuilder::graph(Self::builder(this)),
            CommonOperatorBuilder::Terminate(BytecodeGraphBuilder::common(Self::builder(this))),
            effect,
            control,
        );
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
            &raw mut (*Self::builder(this)).exit_controls_,
            &raw const terminate,
        );
    }

    pub unsafe fn FillWithOsrValues(this: *mut Self) {
        let start = TFGraph::start(Self::graph(this));
        // Create OSR values for each environment value.
        Self::SetContext(
            this,
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::OsrValue(Self::common(this), Linkage::kOsrContextSpillSlotIndex),
                start,
            ),
        );
        let size = ZoneVector::<*mut Node>::size(Self::values(this)) as i32;
        for i in 0..size {
            let mut idx = i; // Indexing scheme follows {StandardFrame}, adapt accordingly.
            if i >= Self::register_base(this) {
                idx = idx.wrapping_add(UnoptimizedFrameConstants::kExtraSlotCount);
            }
            if i >= Self::accumulator_base(this) {
                idx = Linkage::kOsrAccumulatorRegisterIndex;
            }
            *ZoneVector::<*mut Node>::at(Self::values(this), i as usize) =
                TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    CommonOperatorBuilder::OsrValue(Self::common(this), idx),
                    start,
                );
        }
    }

    pub unsafe fn StateValuesRequireUpdate(
        this: *mut Self,
        state_values: *mut *mut Node,
        values: *mut *mut Node,
        count: i32,
    ) -> bool {
        if (*state_values).is_null() {
            return true;
        }
        let inputs = Node::inputs(*state_values);
        if inputs.count() != count {
            return true;
        }
        for i in 0..count {
            if inputs.op_index(i) != *values.offset(i as isize) {
                return true;
            }
        }
        false
    }

    pub unsafe fn PrepareForLoopExit(
        this: *mut Self,
        loop_: *mut Node,
        assignments: *const BytecodeLoopAssignments,
        liveness: *const BytecodeLivenessState,
    ) {
        let control = Self::GetControlDependency(this);
        // Create the loop exit node.
        let loop_exit = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::LoopExit(Self::common(this)),
            control,
            loop_,
        );
        Self::UpdateControlDependency(this, loop_exit);
        // Rename the effect.
        let effect_rename = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::LoopExitEffect(Self::common(this)),
            Self::GetEffectDependency(this),
            loop_exit,
        );
        Self::UpdateEffectDependency(this, effect_rename);
        // TODO(jarin) We should also rename context here. However, unconditional
        // renaming confuses global object and native context specialization.
        // We should only rename if the context is assigned in the loop.

        // Rename the environment values if they were assigned in the loop and are
        // live after exiting the loop.
        let mut i: i32 = 0;
        while i < Self::parameter_count(this) {
            if BytecodeLoopAssignments::ContainsParameter(assignments, i) {
                let rename = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                    *ZoneVector::<*mut Node>::op_index(&raw mut (*this).values_, i as usize),
                    loop_exit,
                );
                *ZoneVector::<*mut Node>::op_index(&raw mut (*this).values_, i as usize) = rename;
            }
            i += 1;
        }
        let mut i: i32 = 0;
        while i < Self::register_count(this) {
            if BytecodeLoopAssignments::ContainsLocal(assignments, i)
                && (liveness.is_null() || BytecodeLivenessState::RegisterIsLive(liveness, i))
            {
                let rename = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                    *ZoneVector::<*mut Node>::op_index(
                        &raw mut (*this).values_,
                        Self::register_base(this).wrapping_add(i) as usize,
                    ),
                    loop_exit,
                );
                *ZoneVector::<*mut Node>::op_index(
                    &raw mut (*this).values_,
                    Self::register_base(this).wrapping_add(i) as usize,
                ) = rename;
            }
            i += 1;
        }
        if liveness.is_null() || BytecodeLivenessState::AccumulatorIsLive(liveness) {
            let rename = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                *ZoneVector::<*mut Node>::op_index(&raw mut (*this).values_, Self::accumulator_base(this) as usize),
                loop_exit,
            );
            *ZoneVector::<*mut Node>::op_index(&raw mut (*this).values_, Self::accumulator_base(this) as usize) =
                rename;
        }
        if !(*this).generator_state_.is_null() {
            (*this).generator_state_ = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::LoopExitValue(Self::common(this), machine_representation::kTagged),
                (*this).generator_state_,
                loop_exit,
            );
        }
    }

    pub unsafe fn UpdateStateValues(this: *mut Self, state_values: *mut *mut Node, values: *mut *mut Node, count: i32) {
        if Self::StateValuesRequireUpdate(this, state_values, values, count) {
            let op = CommonOperatorBuilder::StateValues(Self::common(this), count, SparseInputMask::Dense());
            *state_values = TFGraph::NewNode_i32(Self::graph(this), op, count, values, false);
        }
    }

    pub unsafe fn GetStateValuesFromCache(
        this: *mut Self,
        values: *mut *mut Node,
        count: i32,
        liveness: *const BytecodeLivenessState,
    ) -> *mut Node {
        StateValuesCache::GetNodeForValues(
            &raw mut (*(*this).builder_).state_values_cache_,
            values,
            count as usize,
            liveness,
        )
    }

    /// Preserve a checkpoint of the environment for the IR graph. Any
    /// further mutation of the environment will not affect checkpoints.
    pub unsafe fn Checkpoint(
        this: *mut Self,
        bailout_id: BytecodeOffset,
        combine: OutputFrameStateCombine,
        liveness: *const BytecodeLivenessState,
    ) -> *mut Node {
        if Self::parameter_count(this) == Self::register_count(this) {
            // Reuse the state-value cache if the number of local registers happens
            // to match the parameter count.
            (*this).parameters_state_values_ = Self::GetStateValuesFromCache(
                this,
                ZoneVector::<*mut Node>::at(Self::values(this), 0),
                Self::parameter_count(this),
                std::ptr::null::<BytecodeLivenessState>(),
            );
        } else {
            Self::UpdateStateValues(
                this,
                &raw mut (*this).parameters_state_values_,
                ZoneVector::<*mut Node>::at(Self::values(this), 0),
                Self::parameter_count(this),
            );
        }
        let registers_state_values = Self::GetStateValuesFromCache(
            this,
            ZoneVector::<*mut Node>::at(Self::values(this), Self::register_base(this) as usize),
            Self::register_count(this),
            liveness,
        );
        let accumulator_is_live = liveness.is_null() || BytecodeLivenessState::AccumulatorIsLive(liveness);
        let accumulator_state_value: *mut Node =
            if accumulator_is_live && combine.op_ne(OutputFrameStateCombine::PokeAt(0)) {
                *ZoneVector::<*mut Node>::at(Self::values(this), Self::accumulator_base(this) as usize)
            } else {
                JSGraph::OptimizedOutConstant(BytecodeGraphBuilder::jsgraph(Self::builder(this))).to_Node_ptr()
            };
        let op = CommonOperatorBuilder::FrameState(
            Self::common(this),
            bailout_id,
            combine,
            BytecodeGraphBuilder::frame_state_function_info(Self::builder(this)),
        );
        let result = TFGraph::NewNode_Node_ptr_8d33(
            Self::graph(this),
            op,
            (*this).parameters_state_values_,
            registers_state_values,
            accumulator_state_value,
            Self::Context(this),
            BytecodeGraphBuilder::GetFunctionClosure(Self::builder(this)),
            TFGraph::start(BytecodeGraphBuilder::graph(Self::builder(this))),
        );
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphBuilder_BytecodePositionDecorator {
    pub base: GraphDecorator,
    pub node_origins_: *mut NodeOriginTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphBuilder_BytecodePositionDecorator_vtable {
    pub destroy: unsafe fn(*mut BytecodeGraphBuilder_BytecodePositionDecorator),
    pub delete: unsafe fn(*mut BytecodeGraphBuilder_BytecodePositionDecorator),
    pub Decorate: unsafe fn(*mut BytecodeGraphBuilder_BytecodePositionDecorator, *mut Node),
}

pub static BytecodeGraphBuilder_BytecodePositionDecorator_VTABLE: rt::Const<(
    rt::VTable<BytecodeGraphBuilder_BytecodePositionDecorator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeGraphBuilder_BytecodePositionDecorator_vtable {
        destroy: BytecodeGraphBuilder_BytecodePositionDecorator::dtor,
        delete: |p0| unsafe {
            BytecodeGraphBuilder_BytecodePositionDecorator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<BytecodeGraphBuilder_BytecodePositionDecorator>());
        },
        Decorate: BytecodeGraphBuilder_BytecodePositionDecorator::Decorate,
    },
},));

impl BytecodeGraphBuilder_BytecodePositionDecorator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphDecorator::dtor(this as *mut GraphDecorator); }

    #[inline]
    pub unsafe fn new(node_origins: *mut NodeOriginTable) -> Self {
        let mut this = Self { base: GraphDecorator::new(), node_origins_: node_origins };
        this.base.vptr = &raw const BytecodeGraphBuilder_BytecodePositionDecorator_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Decorate(this: *mut Self, node: *mut Node) {
        NodeOriginTable::SetNodeOrigin_OriginKind(
            (*this).node_origins_,
            Node::id(node),
            NodeOrigin::kJSBytecode,
            NodeOriginTable::GetCurrentBytecodePosition((*this).node_origins_) as u32,
        );
    }
}

impl BytecodeGraphBuilder {
    pub unsafe fn ctor(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        local_zone: *mut Zone,
        native_context: NativeContextRef,
        shared_info: SharedFunctionInfoRef,
        bytecode: BytecodeArrayRef,
        feedback_cell: FeedbackCellRef,
        osr_offset: BytecodeOffset,
        jsgraph: *mut JSGraph,
        invocation_frequency: *const CallFrequency,
        source_positions: *mut SourcePositionTable,
        node_origins: *mut NodeOriginTable,
        inlining_id: i32,
        code_kind: CodeKind,
        flags: Flags<u8>,
        tick_counter: *mut TickCounter,
        observe_node_info: *const ObserveNodeInfo,
    ) {
        (*this).broker_ = broker;
        (*this).local_isolate_ = if !JSHeapBroker::local_isolate((*this).broker_).is_null() {
            JSHeapBroker::local_isolate((*this).broker_)
        } else {
            Isolate::AsLocalIsolate(JSHeapBroker::isolate((*this).broker_))
        };
        (*this).local_zone_ = local_zone;
        (*this).jsgraph_ = jsgraph;
        (*this).native_context_ = native_context;
        (*this).shared_info_ = shared_info;
        (*this).bytecode_array_ = bytecode;
        (*this).feedback_cell_ = feedback_cell;
        (*this).feedback_vector_ =
            FeedbackCellRef::feedback_vector(&raw const feedback_cell, broker).compiler_value_const_6f6c0();
        (*this).invocation_frequency_ = *invocation_frequency;
        JSTypeHintLowering::ctor(
            &raw mut (*this).type_hint_lowering_,
            broker,
            jsgraph,
            (*this).feedback_vector_,
            <Flags<u32>>::base_new_T_a7beb(
                if base_op_and_T_T_da37f(flags, bytecode_graph_builder_flag::kBailoutOnUninitialized)
                    .base_to_u8_const_a53a3()
                    != 0
                {
                    JSTypeHintLowering::kBailoutOnUninitialized
                } else {
                    JSTypeHintLowering::kNoFlags
                },
            ),
        );
        (*this).frame_state_function_info_ = CommonOperatorBuilder::CreateFrameStateFunctionInfo(
            Self::common(this),
            frame_state_type::kUnoptimizedFunction,
            BytecodeArrayRef::parameter_count(&Self::bytecode_array(this)),
            BytecodeArrayRef::max_arguments(&Self::bytecode_array(this)),
            BytecodeArrayRef::register_count(&Self::bytecode_array(this)),
            SharedFunctionInfoRef::object(&raw const shared_info),
            BytecodeArrayRef::object(&Self::bytecode_array(this)),
        );
        SourcePositionTableIterator::ctor_Handle_TrustedByteArray(
            &raw mut (*this).source_position_iterator_,
            BytecodeArrayRef::SourcePositionTable(&Self::bytecode_array(this), broker),
            SourcePositionTableIterator::kJavaScriptOnly,
            SourcePositionTableIterator::kSkipFunctionEntry,
        );
        BytecodeArrayIterator::ctor(
            &raw mut (*this).bytecode_iterator_,
            BytecodeArrayRef::object(&Self::bytecode_array(this)),
            0,
        );
        BytecodeAnalysis::ctor(
            &raw mut (*this).bytecode_analysis_,
            BytecodeArrayRef::object(&Self::bytecode_array(this)),
            local_zone,
            osr_offset,
            base_op_and_T_T_da37f(flags, bytecode_graph_builder_flag::kAnalyzeEnvironmentLiveness)
                .base_to_u8_const_a53a3()
                != 0,
        );
        (*this).environment_ = std::ptr::null_mut::<BytecodeGraphBuilder_Environment>();
        (*this).decorator_ = std::ptr::null_mut::<BytecodeGraphBuilder_BytecodePositionDecorator>();
        (*this).osr_ = !osr_offset.IsNone();
        (*this).currently_peeled_loop_offset_ = -1;
        (*this).skip_first_stack_and_tierup_check_ =
            base_op_and_T_T_da37f(flags, bytecode_graph_builder_flag::kSkipFirstStackAndTierupCheck)
                .base_to_u8_const_a53a3()
                != 0;
        <internal_ZoneMap_b5bd3<i32, *mut BytecodeGraphBuilder_Environment>>::ctor(
            &raw mut (*this).merge_environments_,
            local_zone,
        );
        <internal_ZoneMap_b5bd3<i32, *mut BytecodeGraphBuilder_Environment>>::ctor(
            &raw mut (*this).generator_merge_environments_,
            local_zone,
        );
        (*this).cached_parameters_ = ZoneVector::<*mut Node>::new(local_zone);
        (*this).exception_handlers_ = ZoneStack::<BytecodeGraphBuilder_ExceptionHandler>::new(local_zone);
        (*this).current_exception_handler_ = 0;
        (*this).input_buffer_size_ = 0;
        (*this).input_buffer_ = std::ptr::null_mut::<*mut Node>();
        (*this).code_kind_ = code_kind;
        (*this).feedback_vector_node_ = std::ptr::null_mut::<Node>();
        (*this).native_context_node_ = std::ptr::null_mut::<Node>();
        (*this).needs_eager_checkpoint_ = true;
        (*this).function_closure_ = SetOncePointer::<Node, *mut Node>::internal_new_4c5be();
        (*this).exit_controls_ = ZoneVector::<*mut Node>::new(local_zone);
        StateValuesCache::ctor(&raw mut (*this).state_values_cache_, jsgraph);
        (*this).node_origins_ = node_origins;
        (*this).source_positions_ = source_positions;
        (*this).start_position_ =
            SourcePosition::new(SharedFunctionInfoRef::StartPosition(&raw const shared_info), inlining_id);
        (*this).tick_counter_ = tick_counter;
        (*this).observe_node_info_ = *observe_node_info;
    }

    /// Get or create the node that represents the outer function closure.
    pub unsafe fn GetFunctionClosure(this: *mut Self) -> *mut Node {
        if !(*this).function_closure_.internal_is_set_const_c61d0() {
            let index = Linkage::kJSCallClosureParamIndex;
            let node = Self::GetParameter(this, index, c"%closure".as_ptr());
            SetOncePointer::<Node, *mut Node>::set(&raw mut (*this).function_closure_, node);
        }
        (*this).function_closure_.get()
    }

    /// Get or create the node for this parameter index. If such a node is
    /// already cached, it is returned directly and the {debug_name_hint} is
    /// ignored.
    pub unsafe fn GetParameter(this: *mut Self, parameter_index: i32, debug_name_hint: *const i8) -> *mut Node {
        // We use negative indices for some parameters.
        let index = parameter_index.wrapping_sub(ParameterInfo::kMinIndex) as usize;
        if ZoneVector::<*mut Node>::size(&raw const (*this).cached_parameters_) <= index {
            ZoneVector::<*mut Node>::internal_resize_usize_T_6a373(
                &raw mut (*this).cached_parameters_,
                index.wrapping_add(1),
                &std::ptr::null_mut::<Node>(),
            );
        }
        if (*ZoneVector::<*mut Node>::op_index(&raw mut (*this).cached_parameters_, index)).is_null() {
            *ZoneVector::<*mut Node>::op_index(&raw mut (*this).cached_parameters_, index) =
                Self::NewNode_Operator_ptr_Node_ptr_131(
                    this,
                    CommonOperatorBuilder::Parameter(Self::common(this), parameter_index, debug_name_hint),
                    TFGraph::start(Self::graph(this)),
                );
        }
        *ZoneVector::<*mut Node>::op_index(&raw mut (*this).cached_parameters_, index)
    }

    /// The node representing the current feedback vector is generated once prior
    /// to visiting bytecodes, and is later passed as input to other nodes that
    /// may need it.
    /// TODO(jgruber): Remove feedback_vector() and rename feedback_vector_node()
    /// to feedback_vector() once all uses of the direct heap object reference
    /// have been replaced with a Node* reference.
    pub unsafe fn CreateFeedbackVectorNode(this: *mut Self) {
        (*this).feedback_vector_node_ = JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            Self::feedback_vector(this).base.base,
            Self::broker(this),
        );
    }

    pub unsafe fn BuildLoadFeedbackCell(this: *mut Self, index: i32) -> *mut Node {
        JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            FeedbackVectorRef::GetClosureFeedbackCell(&Self::feedback_vector(this), Self::broker(this), index)
                .base
                .base,
            Self::broker(this),
        )
    }

    /// Same as above for the feedback vector node.
    pub unsafe fn CreateNativeContextNode(this: *mut Self) {
        (*this).native_context_node_ = JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            Self::native_context(this).base.base.base,
            Self::broker(this),
        );
    }

    /// Builder for loading a native context field.
    pub unsafe fn BuildLoadNativeContextField(this: *mut Self, index: i32) -> *mut Node {
        let result = Self::NewNode(
            this,
            JSOperatorBuilder::LoadContextNoCell(Self::javascript(this), 0, index as usize, true),
            false,
        );
        NodeProperties::ReplaceContextInput(result, Self::native_context_node(this));
        result
    }

    /// Helper function for creating a feedback source containing type feedback
    /// vector and a feedback slot.
    pub unsafe fn CreateFeedbackSource(this: *mut Self, slot_id: i32) -> FeedbackSource {
        Self::CreateFeedbackSource_FeedbackSlot(this, FeedbackVector::ToSlot(slot_id as isize))
    }

    pub unsafe fn CreateFeedbackSource_FeedbackSlot(this: *mut Self, slot: FeedbackSlot) -> FeedbackSource {
        rt::local!(v_1, FeedbackSource);
        FeedbackSource::ctor(v_1, Self::feedback_vector(this), slot);
        *v_1
    }

    pub unsafe fn CreateFeedbackSourceForOperand(this: *mut Self, operand_index: i32) -> FeedbackSource {
        Self::CreateFeedbackSource(
            this,
            BytecodeArrayIterator::GetFeedbackSlotOperand(Self::bytecode_iterator(this), operand_index) as i32,
        )
    }

    /// Creates a graph by visiting bytecodes.
    pub unsafe fn CreateGraph(this: *mut Self) {
        let _pos_scope = rt::scoped(SourcePositionTable_Scope::new((*this).source_positions_, (*this).start_position_));
        if !(*this).node_origins_.is_null() {
            Self::AddBytecodePositionDecorator(this);
        }
        // Set up the basic structure of the graph. Outputs for {Start} are the formal
        // parameters (including the receiver) plus new target, number of arguments,
        // context and closure.
        let start_output_arity = StartNode::OutputArityForFormalParameterCount(BytecodeArrayRef::parameter_count(
            &Self::bytecode_array(this),
        ) as i32);
        TFGraph::SetStart(
            Self::graph(this),
            TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::Start(Self::common(this), start_output_arity)),
        );
        rt::local!(env, BytecodeGraphBuilder_Environment);
        BytecodeGraphBuilder_Environment::ctor_BytecodeGraphBuilder_ptr(
            env,
            this,
            BytecodeArrayRef::register_count(&Self::bytecode_array(this)),
            BytecodeArrayRef::parameter_count(&Self::bytecode_array(this)) as i32,
            BytecodeArrayRef::incoming_new_target_or_generator_register(&Self::bytecode_array(this)),
            TFGraph::start(Self::graph(this)),
        );
        Self::set_environment(this, env);
        Self::CreateFeedbackVectorNode(this);
        Self::CreateNativeContextNode(this);
        Self::VisitBytecodes(this);
        // Finish the basic structure of the graph.
        let input_count = ZoneVector::<*mut Node>::size(&raw const (*this).exit_controls_) as i32;
        let inputs = ZoneVector::<*mut Node>::front(&raw mut (*this).exit_controls_);
        let end = TFGraph::NewNode_i32(
            Self::graph(this),
            CommonOperatorBuilder::End(Self::common(this), input_count as usize),
            input_count,
            inputs,
            false,
        );
        TFGraph::SetEnd(Self::graph(this), end);
        if !(*this).node_origins_.is_null() {
            Self::RemoveBytecodePositionDecorator(this);
        }
    }

    /// Prepare information for eager deoptimization. This information is carried
    /// by dedicated {Checkpoint} nodes that are wired into the effect chain.
    /// Conceptually this frame state is "before" a given operation.
    pub unsafe fn PrepareEagerCheckpoint(this: *mut Self) {
        if Self::needs_eager_checkpoint(this) {
            // Create an explicit checkpoint node for before the operation. This only
            // needs to happen if we aren't effect-dominated by a {Checkpoint} already.
            Self::mark_as_needing_eager_checkpoint(this, false);
            let node = Self::NewNode(this, CommonOperatorBuilder::Checkpoint(Self::common(this)), false);
            let bailout_id = BytecodeOffset::new(BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)));
            let liveness_before = BytecodeAnalysis::GetInLivenessFor(
                Self::bytecode_analysis(this),
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            );
            let frame_state_before = BytecodeGraphBuilder_Environment::Checkpoint(
                Self::environment(this),
                bailout_id,
                OutputFrameStateCombine::Ignore(),
                liveness_before,
            );
            NodeProperties::ReplaceFrameStateInput(node, frame_state_before);
        }
    }

    /// Prepare information for lazy deoptimization. This information is attached
    /// to the given node and the output value produced by the node is combined.
    ///
    /// The low-level chokepoint - use the variants below instead.
    pub unsafe fn PrepareFrameState_BytecodeOffset(
        this: *mut Self,
        node: *mut Node,
        combine: OutputFrameStateCombine,
        bailout_id: BytecodeOffset,
        liveness: *const BytecodeLivenessState,
    ) {
        if OperatorProperties::HasFrameStateInput(Node::op(node)) {
            // Add the frame state for after the operation. The node in question has
            // already been created and had a {Dead} frame state input up until now.
            let frame_state_after =
                BytecodeGraphBuilder_Environment::Checkpoint(Self::environment(this), bailout_id, combine, liveness);
            NodeProperties::ReplaceFrameStateInput(node, frame_state_after);
        }
    }

    /// Advance {bytecode_iterator} to the given offset. If possible, also advance
    /// {source_position_iterator} while updating the source position table.
    pub unsafe fn AdvanceIteratorsTo(this: *mut Self, bytecode_offset: i32) {
        while BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)) != bytecode_offset {
            let current_offset = BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this));
            Self::UpdateSourceAndBytecodePosition(this, current_offset);
            BytecodeArrayIterator::Advance(Self::bytecode_iterator(this));
        }
    }
}

/// Stores the state of the SourcePosition iterator, and the index to the
/// current exception handlers stack. We need, during the OSR graph generation,
/// to backup the states of these iterators at the LoopHeader offset of each
/// outer loop which contains the OSR loop. The iterators are then restored when
/// peeling the loops, so that both exception handling and synchronisation with
/// the source position can be achieved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphBuilder_OsrIteratorState {
    pub graph_builder_: *mut BytecodeGraphBuilder,
    pub saved_states_: ZoneStack<BytecodeGraphBuilder_OsrIteratorState_IteratorsStates>,
}

impl rt::Destroy for BytecodeGraphBuilder_OsrIteratorState {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGraphBuilder_OsrIteratorState) {
        BytecodeGraphBuilder_OsrIteratorState::dtor(this)
    }
}

impl BytecodeGraphBuilder_OsrIteratorState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneStack::<BytecodeGraphBuilder_OsrIteratorState_IteratorsStates>::dtor::<12, 12>(
            &raw mut (*this).saved_states_,
        );
    }

    #[inline]
    pub unsafe fn new(graph_builder: *mut BytecodeGraphBuilder) -> Self {
        Self {
            graph_builder_: graph_builder,
            saved_states_: ZoneStack::<BytecodeGraphBuilder_OsrIteratorState_IteratorsStates>::new(
                BytecodeGraphBuilder::local_zone(graph_builder),
            ),
        }
    }

    #[inline]
    pub unsafe fn ProcessOsrPrelude(this: *mut Self) {
        let mut outer_loop_offsets = ZoneVector::<i32>::new(BytecodeGraphBuilder::local_zone((*this).graph_builder_));
        let osr_entry =
            BytecodeAnalysis::osr_entry_point(BytecodeGraphBuilder::bytecode_analysis((*this).graph_builder_));
        // We find here the outermost loop which contains the OSR loop.
        let mut outermost_loop_offset = osr_entry;
        while {
            outermost_loop_offset = LoopInfo::parent_offset(BytecodeAnalysis::GetLoopInfoFor(
                BytecodeGraphBuilder::bytecode_analysis((*this).graph_builder_),
                outermost_loop_offset,
            ));
            outermost_loop_offset
        } != -1
        {
            ZoneVector::<i32>::internal_push_back_T_8c5cf(
                &raw mut outer_loop_offsets,
                &raw const outermost_loop_offset,
            );
        }
        outermost_loop_offset = if ZoneVector::<i32>::empty(&raw const outer_loop_offsets) {
            osr_entry
        } else {
            *ZoneVector::<i32>::back(&raw mut outer_loop_offsets)
        };
        BytecodeGraphBuilder::AdvanceIteratorsTo((*this).graph_builder_, outermost_loop_offset);
        // We save some iterators states at the offsets of the loop headers of the
        // outer loops (the ones containing the OSR loop). They will be used for
        // jumping back in the bytecode.
        let mut it = ZoneVector::<i32>::crbegin(&raw const outer_loop_offsets);
        while __Cr_op_ne_T_T_222_31f13::<i32>(it, ZoneVector::<i32>::crend(&raw const outer_loop_offsets)) {
            BytecodeGraphBuilder::AdvanceIteratorsTo((*this).graph_builder_, *it.__Cr_op_deref_const_6831b());
            BytecodeGraphBuilder::ExitThenEnterExceptionHandlers(
                (*this).graph_builder_,
                BytecodeArrayIterator::current_offset(BytecodeGraphBuilder::bytecode_iterator((*this).graph_builder_)),
            );
            stack_IteratorsStates_0fee::__Cr_push_T_bdb95::<12>(
                &raw mut (*this).saved_states_.base,
                &mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates::new(
                    BytecodeGraphBuilder::current_exception_handler((*this).graph_builder_),
                    SourcePositionTableIterator::GetState(BytecodeGraphBuilder::source_position_iterator(
                        (*this).graph_builder_,
                    )),
                ),
            );
            reverse_iterator::<*const i32>::__Cr_op_inc_f7f1b(&raw mut it);
        }
        // Finishing by advancing to the OSR entry
        BytecodeGraphBuilder::AdvanceIteratorsTo((*this).graph_builder_, osr_entry);
        // Enters all remaining exception handler which end before the OSR loop
        // so that on next call of VisitSingleBytecode they will get popped from
        // the exception handlers stack.
        BytecodeGraphBuilder::ExitThenEnterExceptionHandlers((*this).graph_builder_, osr_entry);
        BytecodeGraphBuilder::set_currently_peeled_loop_offset(
            (*this).graph_builder_,
            LoopInfo::parent_offset(BytecodeAnalysis::GetLoopInfoFor(
                BytecodeGraphBuilder::bytecode_analysis((*this).graph_builder_),
                osr_entry,
            )),
        );
    }

    #[inline]
    pub unsafe fn RestoreState(this: *mut Self, target_offset: i32, new_parent_offset: i32) {
        BytecodeArrayIterator::SetOffset(
            BytecodeGraphBuilder::bytecode_iterator((*this).graph_builder_),
            target_offset,
        );
        // In case of a return, we must not build loop exits for
        // not-yet-built outer loops.
        BytecodeGraphBuilder::set_currently_peeled_loop_offset((*this).graph_builder_, new_parent_offset);
        let saved_state = *stack_IteratorsStates_0fee::__Cr_top_ce181::<12>(&raw mut (*this).saved_states_.base);
        SourcePositionTableIterator::RestoreState(
            BytecodeGraphBuilder::source_position_iterator((*this).graph_builder_),
            &raw const saved_state.source_iterator_state_,
        );
        BytecodeGraphBuilder::set_current_exception_handler(
            (*this).graph_builder_,
            saved_state.exception_handler_index_,
        );
        stack_IteratorsStates_0fee::__Cr_pop_ab3a7::<12>(&raw mut (*this).saved_states_.base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
    pub exception_handler_index_: u32,
    pub source_iterator_state_: SourcePositionTableIterator_IndexAndPositionState,
}

impl BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
    #[inline]
    pub unsafe fn new(
        exception_handler_index: u32,
        source_iterator_state: SourcePositionTableIterator_IndexAndPositionState,
    ) -> Self {
        Self { exception_handler_index_: exception_handler_index, source_iterator_state_: source_iterator_state }
    }
}

impl BytecodeGraphBuilder {
    pub unsafe fn RemoveMergeEnvironmentsBeforeOffset(this: *mut Self, limit_offset: i32) {
        if !map_i32_916d::empty(&raw const (*this).merge_environments_.base) {
            let mut it = map_i32_916d::begin(&raw mut (*this).merge_environments_.base);
            let stop_it = map_i32_916d::end(&raw mut (*this).merge_environments_.base);
            while __Cr_op_ne_T_T_c0603::<i32, *mut BytecodeGraphBuilder_Environment, __tree_node_b798>(it, stop_it)
                && (*__map_iterator::<__tree_iterator_b9ff>::__Cr_op_arrow_const_f7497(&raw const it)).first
                    <= limit_offset
            {
                it = map_i32_916d::erase(&raw mut (*this).merge_environments_.base, it);
            }
        }
    }

    /// Helpers for building the implicit FunctionEntry and IterationBody
    /// StackChecks.
    pub unsafe fn BuildFunctionEntryStackCheck(this: *mut Self) {
        if !Self::skip_first_stack_check(this) {
            let node = Self::NewNode(
                this,
                JSOperatorBuilder::StackCheck(Self::javascript(this), stack_check_kind::kJSFunctionEntry),
                false,
            );
            Self::PrepareFrameStateForFunctionEntryStackCheck(this, node);
        }
    }

    pub unsafe fn BuildIterationBodyStackCheck(this: *mut Self) {
        if (*v8_flags.p()).disable_loop_stack_checks.to_bool() {
            return;
        }
        let node = Self::NewNode(
            this,
            JSOperatorBuilder::StackCheck(Self::javascript(this), stack_check_kind::kJSIterationBody),
            false,
        );
        BytecodeGraphBuilder_Environment::RecordAfterState(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn BuildOSREntryStackCheck(this: *mut Self) {
        let node = Self::NewNode(
            this,
            JSOperatorBuilder::StackCheck(Self::javascript(this), stack_check_kind::kJSFunctionEntry),
            false,
        );
        Self::PrepareFrameStateForOSREntryStackCheck(this, node);
    }

    /// We will iterate through the OSR loop, then its parent, and so on
    /// until we have reached the outmost loop containing the OSR loop. We do
    /// not generate nodes for anything before the outermost loop.
    pub unsafe fn AdvanceToOsrEntryAndPeelLoops(this: *mut Self) {
        BytecodeGraphBuilder_Environment::FillWithOsrValues(Self::environment(this));
        // The entry stack check has to happen *before* initialising the OSR prelude;
        // it has to happen before setting up exception handlers, so that the
        // optimized code can't accidentally catch a failingstack with a OSR-ed loop
        // inside a try-catch, e.g.
        //
        //   try {
        //     loop { OSR(); }
        //   } catch {
        //     // Ignore failed stack check.
        //   }
        Self::BuildOSREntryStackCheck(this);
        let mut iterator_states = BytecodeGraphBuilder_OsrIteratorState::new(this);
        let _iterator_states = rt::guard(&raw mut iterator_states);
        BytecodeGraphBuilder_OsrIteratorState::ProcessOsrPrelude(&raw mut iterator_states);
        let osr_entry = BytecodeAnalysis::osr_entry_point(Self::bytecode_analysis(this));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            osr_entry,
        );
        rt::check!(_cmp, V8_Fatal, c"bytecode_iterator().current_offset() == osr_entry");
        // Suppose we have n nested loops, loop_0 being the outermost one, and
        // loop_n being the OSR loop. We start iterating the bytecode at the header
        // of loop_n (the OSR loop), and then we peel the part of the body of
        // loop_{n-1} following the end of loop_n. We then rewind the iterator to
        // the header of loop_{n-1}, and so on until we have partly peeled loop 0.
        // The full loop_0 body will be generating with the rest of the function,
        // outside the OSR generation.

        // To do so, if we are visiting a loop, we continue to visit what's left
        // of its parent, and then when reaching the parent's JumpLoop, we do not
        // create any jump for that but rewind the bytecode iterator to visit the
        // parent loop entirely, and so on.

        let mut current_parent_offset =
            LoopInfo::parent_offset(BytecodeAnalysis::GetLoopInfoFor(Self::bytecode_analysis(this), osr_entry));
        while current_parent_offset != -1 {
            let current_parent_loop =
                BytecodeAnalysis::GetLoopInfoFor(Self::bytecode_analysis(this), current_parent_offset);
            // We iterate until the back edge of the parent loop, which we detect by
            // the offset that the JumpLoop targets.
            while !BytecodeArrayIterator::done(Self::bytecode_iterator(this)) {
                if BytecodeArrayIterator::current_bytecode(Self::bytecode_iterator(this)) == bytecode::kJumpLoop
                    && BytecodeArrayIterator::GetJumpTargetOffset(Self::bytecode_iterator(this))
                        == current_parent_offset
                {
                    // Reached the end of the current parent loop.
                    break;
                }
                Self::VisitSingleBytecode(this);
                BytecodeArrayIterator::Advance(Self::bytecode_iterator(this));
            }
            // We also need to take care of the merge environments and exceptions
            // handlers here because the omitted JumpLoop bytecode can still be the
            // target of jumps or the first bytecode after a try block.
            Self::ExitThenEnterExceptionHandlers(
                this,
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            );
            Self::SwitchToMergeEnvironment(this, BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)));
            // This jump is the jump of our parent loop, which is not yet created.
            // So we do not build the jump nodes, but restore the bytecode and the
            // SourcePosition iterators to the values they had when we were visiting
            // the offset pointed at by the JumpLoop we've just reached.
            // We have already built nodes for inner loops, but now we will
            // iterate again over them and build new nodes corresponding to the same
            // bytecode offsets. Any jump or reference to this inner loops must now
            // point to the new nodes we will build, hence we clear the relevant part
            // of the environment.
            // Completely clearing the environment is not possible because merge
            // environments for forward jumps out of the loop need to be preserved
            // (e.g. a return or a labeled break in the middle of a loop).
            Self::RemoveMergeEnvironmentsBeforeOffset(
                this,
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            );
            BytecodeGraphBuilder_OsrIteratorState::RestoreState(
                &raw mut iterator_states,
                current_parent_offset,
                LoopInfo::parent_offset(current_parent_loop),
            );
            current_parent_offset = LoopInfo::parent_offset(current_parent_loop);
        }
    }

    pub unsafe fn VisitSingleBytecode(this: *mut Self) {
        TickCounter::TickAndMaybeEnterSafepoint((*this).tick_counter_);
        let current_offset = BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this));
        Self::UpdateSourceAndBytecodePosition(this, current_offset);
        Self::ExitThenEnterExceptionHandlers(this, current_offset);
        Self::SwitchToMergeEnvironment(this, current_offset);
        if !Self::environment(this).is_null() {
            Self::BuildLoopHeaderEnvironment(this, current_offset);
            match BytecodeArrayIterator::current_bytecode(Self::bytecode_iterator(this)) {
                bytecode::kWide => {
                    Self::VisitWide(this);
                }
                bytecode::kExtraWide => {
                    Self::VisitExtraWide(this);
                }
                bytecode::kDebugBreakWide => {
                    Self::VisitDebugBreakWide(this);
                }
                bytecode::kDebugBreakExtraWide => {
                    Self::VisitDebugBreakExtraWide(this);
                }
                bytecode::kDebugBreak0 => {
                    Self::VisitDebugBreak0(this);
                }
                bytecode::kDebugBreak1 => {
                    Self::VisitDebugBreak1(this);
                }
                bytecode::kDebugBreak2 => {
                    Self::VisitDebugBreak2(this);
                }
                bytecode::kDebugBreak3 => {
                    Self::VisitDebugBreak3(this);
                }
                bytecode::kDebugBreak4 => {
                    Self::VisitDebugBreak4(this);
                }
                bytecode::kDebugBreak5 => {
                    Self::VisitDebugBreak5(this);
                }
                bytecode::kDebugBreak6 => {
                    Self::VisitDebugBreak6(this);
                }
                bytecode::kLdar => {
                    Self::VisitLdar(this);
                }
                bytecode::kLdaZero => {
                    Self::VisitLdaZero(this);
                }
                bytecode::kLdaSmi => {
                    Self::VisitLdaSmi(this);
                }
                bytecode::kLdaUndefined => {
                    Self::VisitLdaUndefined(this);
                }
                bytecode::kLdaNull => {
                    Self::VisitLdaNull(this);
                }
                bytecode::kLdaTheHole => {
                    Self::VisitLdaTheHole(this);
                }
                bytecode::kLdaTdzHole => {
                    Self::VisitLdaTdzHole(this);
                }
                bytecode::kLdaTrue => {
                    Self::VisitLdaTrue(this);
                }
                bytecode::kLdaFalse => {
                    Self::VisitLdaFalse(this);
                }
                bytecode::kLdaConstant => {
                    Self::VisitLdaConstant(this);
                }
                bytecode::kLdaContextSlotNoCell => {
                    Self::VisitLdaContextSlotNoCell(this);
                }
                bytecode::kLdaContextSlot => {
                    Self::VisitLdaContextSlot(this);
                }
                bytecode::kLdaImmutableContextSlot => {
                    Self::VisitLdaImmutableContextSlot(this);
                }
                bytecode::kLdaCurrentContextSlotNoCell => {
                    Self::VisitLdaCurrentContextSlotNoCell(this);
                }
                bytecode::kLdaCurrentContextSlot => {
                    Self::VisitLdaCurrentContextSlot(this);
                }
                bytecode::kLdaImmutableCurrentContextSlot => {
                    Self::VisitLdaImmutableCurrentContextSlot(this);
                }
                bytecode::kStar => {
                    Self::VisitStar(this);
                }
                bytecode::kMov => {
                    Self::VisitMov(this);
                }
                bytecode::kPushContext => {
                    Self::VisitPushContext(this);
                }
                bytecode::kPopContext => {
                    Self::VisitPopContext(this);
                }
                bytecode::kTestReferenceEqual => {
                    Self::VisitTestReferenceEqual(this);
                }
                bytecode::kTestUndetectable => {
                    Self::VisitTestUndetectable(this);
                }
                bytecode::kTestNull => {
                    Self::VisitTestNull(this);
                }
                bytecode::kTestUndefined => {
                    Self::VisitTestUndefined(this);
                }
                bytecode::kTestTypeOf => {
                    Self::VisitTestTypeOf(this);
                }
                bytecode::kLdaGlobal => {
                    Self::VisitLdaGlobal(this);
                }
                bytecode::kLdaGlobalInsideTypeof => {
                    Self::VisitLdaGlobalInsideTypeof(this);
                }
                bytecode::kStaGlobal => {
                    Self::VisitStaGlobal(this);
                }
                bytecode::kStaContextSlotNoCell => {
                    Self::VisitStaContextSlotNoCell(this);
                }
                bytecode::kStaCurrentContextSlotNoCell => {
                    Self::VisitStaCurrentContextSlotNoCell(this);
                }
                bytecode::kStaContextSlot => {
                    Self::VisitStaContextSlot(this);
                }
                bytecode::kStaCurrentContextSlot => {
                    Self::VisitStaCurrentContextSlot(this);
                }
                bytecode::kLdaLookupSlot => {
                    Self::VisitLdaLookupSlot(this);
                }
                bytecode::kLdaLookupContextSlotNoCell => {
                    Self::VisitLdaLookupContextSlotNoCell(this);
                }
                bytecode::kLdaLookupContextSlot => {
                    Self::VisitLdaLookupContextSlot(this);
                }
                bytecode::kLdaLookupGlobalSlot => {
                    Self::VisitLdaLookupGlobalSlot(this);
                }
                bytecode::kLdaLookupSlotInsideTypeof => {
                    Self::VisitLdaLookupSlotInsideTypeof(this);
                }
                bytecode::kLdaLookupContextSlotNoCellInsideTypeof => {
                    Self::VisitLdaLookupContextSlotNoCellInsideTypeof(this);
                }
                bytecode::kLdaLookupContextSlotInsideTypeof => {
                    Self::VisitLdaLookupContextSlotInsideTypeof(this);
                }
                bytecode::kLdaLookupGlobalSlotInsideTypeof => {
                    Self::VisitLdaLookupGlobalSlotInsideTypeof(this);
                }
                bytecode::kStaLookupSlot => {
                    Self::VisitStaLookupSlot(this);
                }
                bytecode::kGetNamedProperty => {
                    Self::VisitGetNamedProperty(this);
                }
                bytecode::kGetNamedPropertyFromSuper => {
                    Self::VisitGetNamedPropertyFromSuper(this);
                }
                bytecode::kGetKeyedProperty => {
                    Self::VisitGetKeyedProperty(this);
                }
                bytecode::kGetEnumeratedKeyedProperty => {
                    Self::VisitGetEnumeratedKeyedProperty(this);
                }
                bytecode::kGetPrivateField => {
                    Self::VisitGetPrivateField(this);
                }
                bytecode::kLdaModuleVariable => {
                    Self::VisitLdaModuleVariable(this);
                }
                bytecode::kStaModuleVariable => {
                    Self::VisitStaModuleVariable(this);
                }
                bytecode::kSetNamedProperty => {
                    Self::VisitSetNamedProperty(this);
                }
                bytecode::kDefineNamedOwnProperty => {
                    Self::VisitDefineNamedOwnProperty(this);
                }
                bytecode::kDefineNamedOwnPropertyInLiteral => {
                    Self::VisitDefineNamedOwnPropertyInLiteral(this);
                }
                bytecode::kSetKeyedProperty => {
                    Self::VisitSetKeyedProperty(this);
                }
                bytecode::kDefineKeyedOwnProperty => {
                    Self::VisitDefineKeyedOwnProperty(this);
                }
                bytecode::kStaInArrayLiteral => {
                    Self::VisitStaInArrayLiteral(this);
                }
                bytecode::kDefineKeyedOwnPropertyInLiteral => {
                    Self::VisitDefineKeyedOwnPropertyInLiteral(this);
                }
                bytecode::kSetPrototypeProperties => {
                    Self::VisitSetPrototypeProperties(this);
                }
                bytecode::kSetPrivateField => {
                    Self::VisitSetPrivateField(this);
                }
                bytecode::kAdd => {
                    Self::VisitAdd(this);
                }
                bytecode::kSub => {
                    Self::VisitSub(this);
                }
                bytecode::kMul => {
                    Self::VisitMul(this);
                }
                bytecode::kDiv => {
                    Self::VisitDiv(this);
                }
                bytecode::kMod => {
                    Self::VisitMod(this);
                }
                bytecode::kExp => {
                    Self::VisitExp(this);
                }
                bytecode::kBitwiseOr => {
                    Self::VisitBitwiseOr(this);
                }
                bytecode::kBitwiseXor => {
                    Self::VisitBitwiseXor(this);
                }
                bytecode::kBitwiseAnd => {
                    Self::VisitBitwiseAnd(this);
                }
                bytecode::kShiftLeft => {
                    Self::VisitShiftLeft(this);
                }
                bytecode::kShiftRight => {
                    Self::VisitShiftRight(this);
                }
                bytecode::kShiftRightLogical => {
                    Self::VisitShiftRightLogical(this);
                }
                bytecode::kAdd_StringConstant_Internalize => {
                    Self::VisitAdd_StringConstant_Internalize(this);
                }
                bytecode::kAddSmi => {
                    Self::VisitAddSmi(this);
                }
                bytecode::kSubSmi => {
                    Self::VisitSubSmi(this);
                }
                bytecode::kMulSmi => {
                    Self::VisitMulSmi(this);
                }
                bytecode::kDivSmi => {
                    Self::VisitDivSmi(this);
                }
                bytecode::kModSmi => {
                    Self::VisitModSmi(this);
                }
                bytecode::kExpSmi => {
                    Self::VisitExpSmi(this);
                }
                bytecode::kBitwiseOrSmi => {
                    Self::VisitBitwiseOrSmi(this);
                }
                bytecode::kBitwiseXorSmi => {
                    Self::VisitBitwiseXorSmi(this);
                }
                bytecode::kBitwiseAndSmi => {
                    Self::VisitBitwiseAndSmi(this);
                }
                bytecode::kShiftLeftSmi => {
                    Self::VisitShiftLeftSmi(this);
                }
                bytecode::kShiftRightSmi => {
                    Self::VisitShiftRightSmi(this);
                }
                bytecode::kShiftRightLogicalSmi => {
                    Self::VisitShiftRightLogicalSmi(this);
                }
                bytecode::kInc => {
                    Self::VisitInc(this);
                }
                bytecode::kDec => {
                    Self::VisitDec(this);
                }
                bytecode::kNegate => {
                    Self::VisitNegate(this);
                }
                bytecode::kBitwiseNot => {
                    Self::VisitBitwiseNot(this);
                }
                bytecode::kToBooleanLogicalNot => {
                    Self::VisitToBooleanLogicalNot(this);
                }
                bytecode::kLogicalNot => {
                    Self::VisitLogicalNot(this);
                }
                bytecode::kTypeOf => {
                    Self::VisitTypeOf(this);
                }
                bytecode::kDeletePropertyStrict => {
                    Self::VisitDeletePropertyStrict(this);
                }
                bytecode::kDeletePropertySloppy => {
                    Self::VisitDeletePropertySloppy(this);
                }
                bytecode::kGetSuperConstructor => {
                    Self::VisitGetSuperConstructor(this);
                }
                bytecode::kFindNonDefaultConstructorOrConstruct => {
                    Self::VisitFindNonDefaultConstructorOrConstruct(this);
                }
                bytecode::kCallAnyReceiver => {
                    Self::VisitCallAnyReceiver(this);
                }
                bytecode::kCallProperty => {
                    Self::VisitCallProperty(this);
                }
                bytecode::kCallProperty0 => {
                    Self::VisitCallProperty0(this);
                }
                bytecode::kCallProperty1 => {
                    Self::VisitCallProperty1(this);
                }
                bytecode::kCallProperty2 => {
                    Self::VisitCallProperty2(this);
                }
                bytecode::kCallUndefinedReceiver => {
                    Self::VisitCallUndefinedReceiver(this);
                }
                bytecode::kCallUndefinedReceiver0 => {
                    Self::VisitCallUndefinedReceiver0(this);
                }
                bytecode::kCallUndefinedReceiver1 => {
                    Self::VisitCallUndefinedReceiver1(this);
                }
                bytecode::kCallUndefinedReceiver2 => {
                    Self::VisitCallUndefinedReceiver2(this);
                }
                bytecode::kCallWithSpread => {
                    Self::VisitCallWithSpread(this);
                }
                bytecode::kCallRuntime => {
                    Self::VisitCallRuntime(this);
                }
                bytecode::kCallRuntimeForPair => {
                    Self::VisitCallRuntimeForPair(this);
                }
                bytecode::kCallJSRuntime => {
                    Self::VisitCallJSRuntime(this);
                }
                bytecode::kInvokeIntrinsic => {
                    Self::VisitInvokeIntrinsic(this);
                }
                bytecode::kConstruct => {
                    Self::VisitConstruct(this);
                }
                bytecode::kConstructWithSpread => {
                    Self::VisitConstructWithSpread(this);
                }
                bytecode::kConstructForwardAllArgs => {
                    Self::VisitConstructForwardAllArgs(this);
                }
                bytecode::kTestEqual => {
                    Self::VisitTestEqual(this);
                }
                bytecode::kTestEqualStrict => {
                    Self::VisitTestEqualStrict(this);
                }
                bytecode::kTestLessThan => {
                    Self::VisitTestLessThan(this);
                }
                bytecode::kTestGreaterThan => {
                    Self::VisitTestGreaterThan(this);
                }
                bytecode::kTestLessThanOrEqual => {
                    Self::VisitTestLessThanOrEqual(this);
                }
                bytecode::kTestGreaterThanOrEqual => {
                    Self::VisitTestGreaterThanOrEqual(this);
                }
                bytecode::kTestInstanceOf => {
                    Self::VisitTestInstanceOf(this);
                }
                bytecode::kTestIn => {
                    Self::VisitTestIn(this);
                }
                bytecode::kToName => {
                    Self::VisitToName(this);
                }
                bytecode::kToNumber => {
                    Self::VisitToNumber(this);
                }
                bytecode::kToNumeric => {
                    Self::VisitToNumeric(this);
                }
                bytecode::kToObject => {
                    Self::VisitToObject(this);
                }
                bytecode::kToString => {
                    Self::VisitToString(this);
                }
                bytecode::kToBoolean => {
                    Self::VisitToBoolean(this);
                }
                bytecode::kCreateRegExpLiteral => {
                    Self::VisitCreateRegExpLiteral(this);
                }
                bytecode::kCreateArrayLiteral => {
                    Self::VisitCreateArrayLiteral(this);
                }
                bytecode::kCreateArrayFromIterable => {
                    Self::VisitCreateArrayFromIterable(this);
                }
                bytecode::kCreateEmptyArrayLiteral => {
                    Self::VisitCreateEmptyArrayLiteral(this);
                }
                bytecode::kCreateObjectLiteral => {
                    Self::VisitCreateObjectLiteral(this);
                }
                bytecode::kCreateEmptyObjectLiteral => {
                    Self::VisitCreateEmptyObjectLiteral(this);
                }
                bytecode::kCloneObject => {
                    Self::VisitCloneObject(this);
                }
                bytecode::kGetTemplateObject => {
                    Self::VisitGetTemplateObject(this);
                }
                bytecode::kCreateClosure => {
                    Self::VisitCreateClosure(this);
                }
                bytecode::kCreateBlockContext => {
                    Self::VisitCreateBlockContext(this);
                }
                bytecode::kCreateCatchContext => {
                    Self::VisitCreateCatchContext(this);
                }
                bytecode::kCreateFunctionContext => {
                    Self::VisitCreateFunctionContext(this);
                }
                bytecode::kCreateFunctionContextWithCells => {
                    Self::VisitCreateFunctionContextWithCells(this);
                }
                bytecode::kCreateEvalContext => {
                    Self::VisitCreateEvalContext(this);
                }
                bytecode::kCreateWithContext => {
                    Self::VisitCreateWithContext(this);
                }
                bytecode::kCreateMappedArguments => {
                    Self::VisitCreateMappedArguments(this);
                }
                bytecode::kCreateUnmappedArguments => {
                    Self::VisitCreateUnmappedArguments(this);
                }
                bytecode::kCreateRestParameter => {
                    Self::VisitCreateRestParameter(this);
                }
                bytecode::kJumpLoop => {
                    Self::VisitJumpLoop(this);
                }
                bytecode::kJump => {
                    Self::VisitJump(this);
                }
                bytecode::kJumpConstant => {
                    Self::VisitJumpConstant(this);
                }
                bytecode::kJumpIfNullConstant => {
                    Self::VisitJumpIfNullConstant(this);
                }
                bytecode::kJumpIfNotNullConstant => {
                    Self::VisitJumpIfNotNullConstant(this);
                }
                bytecode::kJumpIfUndefinedConstant => {
                    Self::VisitJumpIfUndefinedConstant(this);
                }
                bytecode::kJumpIfNotUndefinedConstant => {
                    Self::VisitJumpIfNotUndefinedConstant(this);
                }
                bytecode::kJumpIfUndefinedOrNullConstant => {
                    Self::VisitJumpIfUndefinedOrNullConstant(this);
                }
                bytecode::kJumpIfTrueConstant => {
                    Self::VisitJumpIfTrueConstant(this);
                }
                bytecode::kJumpIfFalseConstant => {
                    Self::VisitJumpIfFalseConstant(this);
                }
                bytecode::kJumpIfJSReceiverConstant => {
                    Self::VisitJumpIfJSReceiverConstant(this);
                }
                bytecode::kJumpIfForInDoneConstant => {
                    Self::VisitJumpIfForInDoneConstant(this);
                }
                bytecode::kJumpIfToBooleanTrueConstant => {
                    Self::VisitJumpIfToBooleanTrueConstant(this);
                }
                bytecode::kJumpIfToBooleanFalseConstant => {
                    Self::VisitJumpIfToBooleanFalseConstant(this);
                }
                bytecode::kJumpIfToBooleanTrue => {
                    Self::VisitJumpIfToBooleanTrue(this);
                }
                bytecode::kJumpIfToBooleanFalse => {
                    Self::VisitJumpIfToBooleanFalse(this);
                }
                bytecode::kJumpIfTrue => {
                    Self::VisitJumpIfTrue(this);
                }
                bytecode::kJumpIfFalse => {
                    Self::VisitJumpIfFalse(this);
                }
                bytecode::kJumpIfNull => {
                    Self::VisitJumpIfNull(this);
                }
                bytecode::kJumpIfNotNull => {
                    Self::VisitJumpIfNotNull(this);
                }
                bytecode::kJumpIfUndefined => {
                    Self::VisitJumpIfUndefined(this);
                }
                bytecode::kJumpIfNotUndefined => {
                    Self::VisitJumpIfNotUndefined(this);
                }
                bytecode::kJumpIfUndefinedOrNull => {
                    Self::VisitJumpIfUndefinedOrNull(this);
                }
                bytecode::kJumpIfJSReceiver => {
                    Self::VisitJumpIfJSReceiver(this);
                }
                bytecode::kJumpIfForInDone => {
                    Self::VisitJumpIfForInDone(this);
                }
                bytecode::kSwitchOnSmiNoFeedback => {
                    Self::VisitSwitchOnSmiNoFeedback(this);
                }
                bytecode::kForInEnumerate => {
                    Self::VisitForInEnumerate(this);
                }
                bytecode::kForInPrepare => {
                    Self::VisitForInPrepare(this);
                }
                bytecode::kForInNext => {
                    Self::VisitForInNext(this);
                }
                bytecode::kForInStep => {
                    Self::VisitForInStep(this);
                }
                bytecode::kForOfNext => {
                    Self::VisitForOfNext(this);
                }
                bytecode::kSetPendingMessage => {
                    Self::VisitSetPendingMessage(this);
                }
                bytecode::kThrow => {
                    Self::VisitThrow(this);
                }
                bytecode::kReThrow => {
                    Self::VisitReThrow(this);
                }
                bytecode::kReturn => {
                    Self::VisitReturn(this);
                }
                bytecode::kThrowReferenceErrorIfTdzHole => {
                    Self::VisitThrowReferenceErrorIfTdzHole(this);
                }
                bytecode::kThrowSuperNotCalledIfTdzHole => {
                    Self::VisitThrowSuperNotCalledIfTdzHole(this);
                }
                bytecode::kThrowSuperAlreadyCalledIfNotTdzHole => {
                    Self::VisitThrowSuperAlreadyCalledIfNotTdzHole(this);
                }
                bytecode::kThrowIfNotSuperConstructor => {
                    Self::VisitThrowIfNotSuperConstructor(this);
                }
                bytecode::kSwitchOnGeneratorState => {
                    Self::VisitSwitchOnGeneratorState(this);
                }
                bytecode::kSuspendGenerator => {
                    Self::VisitSuspendGenerator(this);
                }
                bytecode::kResumeGenerator => {
                    Self::VisitResumeGenerator(this);
                }
                bytecode::kGetIterator => {
                    Self::VisitGetIterator(this);
                }
                bytecode::kArrayDestructure => {
                    Self::VisitArrayDestructure(this);
                }
                bytecode::kDebugger => {
                    Self::VisitDebugger(this);
                }
                bytecode::kIncBlockCounter => {
                    Self::VisitIncBlockCounter(this);
                }
                bytecode::kAbort => {
                    Self::VisitAbort(this);
                }
                bytecode::kStar15 => {
                    Self::VisitStar15(this);
                }
                bytecode::kStar14 => {
                    Self::VisitStar14(this);
                }
                bytecode::kStar13 => {
                    Self::VisitStar13(this);
                }
                bytecode::kStar12 => {
                    Self::VisitStar12(this);
                }
                bytecode::kStar11 => {
                    Self::VisitStar11(this);
                }
                bytecode::kStar10 => {
                    Self::VisitStar10(this);
                }
                bytecode::kStar9 => {
                    Self::VisitStar9(this);
                }
                bytecode::kStar8 => {
                    Self::VisitStar8(this);
                }
                bytecode::kStar7 => {
                    Self::VisitStar7(this);
                }
                bytecode::kStar6 => {
                    Self::VisitStar6(this);
                }
                bytecode::kStar5 => {
                    Self::VisitStar5(this);
                }
                bytecode::kStar4 => {
                    Self::VisitStar4(this);
                }
                bytecode::kStar3 => {
                    Self::VisitStar3(this);
                }
                bytecode::kStar2 => {
                    Self::VisitStar2(this);
                }
                bytecode::kStar1 => {
                    Self::VisitStar1(this);
                }
                bytecode::kStar0 => {
                    Self::VisitStar0(this);
                }
                bytecode::kIllegal => {
                    Self::VisitIllegal(this);
                }
                _ => {}
            }
        }
    }

    pub unsafe fn VisitBytecodes(this: *mut Self) {
        if !ZoneVector::<ResumeJumpTarget>::empty(BytecodeAnalysis::resume_jump_targets(Self::bytecode_analysis(this)))
        {
            BytecodeGraphBuilder_Environment::BindGeneratorState(
                Self::environment(this),
                JSGraph::SmiConstant(Self::jsgraph(this), JSGeneratorObject::kGeneratorExecuting),
            );
        }
        if (*this).osr_ {
            // Make sure we're at a valid OSR entrypoint.
            // This is also a defense-in-depth check to make sure that we're not
            // compiling invalid bytecode if the OSR offset is wrong (e.g. because it
            // belongs to different bytecode).
            let osr_offset = BytecodeAnalysis::osr_bailout_id(Self::bytecode_analysis(this)).ToInt();
            let osr_entry = BytecodeAnalysis::osr_entry_point(Self::bytecode_analysis(this));
            rt::local!(it, BytecodeArrayIterator);
            BytecodeArrayIterator::ctor(it, BytecodeArrayRef::object(&Self::bytecode_array(this)), 0);
            let _it = rt::guard(it);
            BytecodeArrayIterator::AdvanceTo(it, osr_offset);
            rt::check!(
                BytecodeArrayIterator::CurrentBytecodeIsValidOSREntry(it),
                V8_Fatal,
                c"it.CurrentBytecodeIsValidOSREntry()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(osr_entry, BytecodeArrayIterator::GetJumpTargetOffset(it));
            rt::check!(_cmp, V8_Fatal, c"osr_entry == it.GetJumpTargetOffset()");
            // We peel the OSR loop and any outer loop containing it except that we
            // leave the nodes corresponding to the whole outermost loop (including
            // the last copies of the loops it contains) to be generated by the normal
            // bytecode iteration below.
            Self::AdvanceToOsrEntryAndPeelLoops(this);
        } else {
            Self::BuildFunctionEntryStackCheck(this);
        }
        while !BytecodeArrayIterator::done(Self::bytecode_iterator(this)) {
            Self::VisitSingleBytecode(this);
            BytecodeArrayIterator::Advance(Self::bytecode_iterator(this));
        }
    }

    pub unsafe fn AddBytecodePositionDecorator(this: *mut Self) {
        (*this).decorator_ = Zone::internal_New_T_102_41a51::<BytecodeGraphBuilder_BytecodePositionDecorator>(
            Self::graph_zone(this),
            BytecodeGraphBuilder_BytecodePositionDecorator::new((*this).node_origins_),
        );
        TFGraph::AddDecorator(Self::graph(this), (*this).decorator_ as *mut GraphDecorator);
    }

    pub unsafe fn RemoveBytecodePositionDecorator(this: *mut Self) {
        TFGraph::RemoveDecorator(Self::graph(this), (*this).decorator_ as *mut GraphDecorator);
        (*this).decorator_ = std::ptr::null_mut::<BytecodeGraphBuilder_BytecodePositionDecorator>();
    }

    pub unsafe fn VisitLdaZero(this: *mut Self) {
        let node = JSGraph::ZeroConstant(Self::jsgraph(this)).to_Node_ptr();
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitLdaSmi(this: *mut Self) {
        let node = JSGraph::ConstantNoHole(
            Self::jsgraph(this),
            BytecodeArrayIterator::GetImmediateOperand(Self::bytecode_iterator(this), 0) as f64,
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitLdaConstant(this: *mut Self) {
        let object = Self::MakeRefForConstantPoolOperand_Object(this, 0);
        let node = JSGraph::ConstantNoHole_ObjectRef(Self::jsgraph(this), object, Self::broker(this));
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitLdaUndefined(this: *mut Self) {
        let node = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitLdaNull(this: *mut Self) {
        let node = JSGraph::NullConstant(Self::jsgraph(this)).to_Node_ptr();
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitLdaTheHole(this: *mut Self) {
        let node = JSGraph::TheHoleConstant(Self::jsgraph(this)).to_Node_ptr();
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitLdaTdzHole(this: *mut Self) {
        let node = JSGraph::TdzHoleConstant(Self::jsgraph(this)).to_Node_ptr();
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitLdaTrue(this: *mut Self) {
        let node = JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr();
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitLdaFalse(this: *mut Self) {
        let node = JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr();
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitLdar(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitStar(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitStar0(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            Register::FromShortStar(bytecode::kStar0),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitStar1(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            Register::FromShortStar(bytecode::kStar1),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitStar10(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            Register::FromShortStar(bytecode::kStar10),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitStar11(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            Register::FromShortStar(bytecode::kStar11),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitStar12(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            Register::FromShortStar(bytecode::kStar12),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitStar13(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            Register::FromShortStar(bytecode::kStar13),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitStar14(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            Register::FromShortStar(bytecode::kStar14),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitStar15(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            Register::FromShortStar(bytecode::kStar15),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitStar2(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            Register::FromShortStar(bytecode::kStar2),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitStar3(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            Register::FromShortStar(bytecode::kStar3),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitStar4(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            Register::FromShortStar(bytecode::kStar4),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitStar5(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            Register::FromShortStar(bytecode::kStar5),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitStar6(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            Register::FromShortStar(bytecode::kStar6),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitStar7(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            Register::FromShortStar(bytecode::kStar7),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitStar8(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            Register::FromShortStar(bytecode::kStar8),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitStar9(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            Register::FromShortStar(bytecode::kStar9),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitMov(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn BuildLoadGlobal(
        this: *mut Self,
        name: NameRef,
        feedback_slot_index: u32,
        typeof_mode: TypeofMode,
    ) -> *mut Node {
        let feedback = Self::CreateFeedbackSource(this, feedback_slot_index as i32);
        let op = JSOperatorBuilder::LoadGlobal(Self::javascript(this), name, &raw const feedback, typeof_mode);
        Self::NewNode_Operator_ptr_Node_ptr_131(this, op, Self::feedback_vector_node(this))
    }

    pub unsafe fn VisitLdaGlobal(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let name = Self::MakeRefForConstantPoolOperand_Name(this, 0);
        let feedback_slot_index = BytecodeArrayIterator::GetFeedbackSlotOperand(Self::bytecode_iterator(this), 1);
        let node = Self::BuildLoadGlobal(this, name, feedback_slot_index, typeof_mode::kNotInside);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitLdaGlobalInsideTypeof(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let name = Self::MakeRefForConstantPoolOperand_Name(this, 0);
        let feedback_slot_index = BytecodeArrayIterator::GetFeedbackSlotOperand(Self::bytecode_iterator(this), 1);
        let node = Self::BuildLoadGlobal(this, name, feedback_slot_index, typeof_mode::kInside);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitStaGlobal(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let name = Self::MakeRefForConstantPoolOperand_Name(this, 0);
        let feedback = Self::CreateFeedbackSourceForOperand(this, 1);
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let language_mode =
            GetLanguageModeFromSlotKind(JSHeapBroker::GetFeedbackSlotKind(Self::broker(this), &raw const feedback));
        let op = JSOperatorBuilder::StoreGlobal(Self::javascript(this), language_mode, name, &raw const feedback);
        let node = Self::NewNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_131(
            this,
            op,
            value,
            Self::feedback_vector_node(this),
        );
        BytecodeGraphBuilder_Environment::RecordAfterState(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitStaInArrayLiteral(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let array = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let index = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1),
        );
        let feedback = Self::CreateFeedbackSourceForOperand(this, 2);
        let op = JSOperatorBuilder::StoreInArrayLiteral(Self::javascript(this), &raw const feedback);
        let lowering = Self::TryBuildSimplifiedStoreKeyed(this, op, array, index, value, feedback.slot);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::NewNode_Node_ptr_Node_ptr_Node_ptr(this, op, array, index, value, Self::feedback_vector_node(this))
        };
        BytecodeGraphBuilder_Environment::RecordAfterState(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitDefineKeyedOwnPropertyInLiteral(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let object = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let name = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1),
        );
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let flags = BytecodeArrayIterator::GetFlag8Operand(Self::bytecode_iterator(this), 2) as i32;
        let feedback = Self::CreateFeedbackSourceForOperand(this, 3);
        let op = JSOperatorBuilder::DefineKeyedOwnPropertyInLiteral(Self::javascript(this), &raw const feedback);
        let lowering = Self::TryBuildSimplifiedStoreKeyed(this, op, object, name, value, feedback.slot);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::NewNode_Node_ptr_d821(
                this,
                op,
                object,
                name,
                value,
                JSGraph::ConstantNoHole(Self::jsgraph(this), flags as f64),
                Self::feedback_vector_node(this),
            )
        };
        BytecodeGraphBuilder_Environment::RecordAfterState(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitLdaContextSlotNoCell(this: *mut Self) {
        let op = JSOperatorBuilder::LoadContextNoCell(
            Self::javascript(this),
            BytecodeArrayIterator::GetUnsignedImmediateOperand(Self::bytecode_iterator(this), 2) as usize,
            BytecodeArrayIterator::GetContextSlotOperand(Self::bytecode_iterator(this), 1) as usize,
            false,
        );
        let node = Self::NewNode(this, op, false);
        let context = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        NodeProperties::ReplaceContextInput(node, context);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitLdaContextSlot(this: *mut Self) {
        let op = JSOperatorBuilder::LoadContext(
            Self::javascript(this),
            BytecodeArrayIterator::GetUnsignedImmediateOperand(Self::bytecode_iterator(this), 2) as usize,
            BytecodeArrayIterator::GetContextSlotOperand(Self::bytecode_iterator(this), 1) as usize,
        );
        let node = Self::NewNode(this, op, false);
        let context = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        NodeProperties::ReplaceContextInput(node, context);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitLdaImmutableContextSlot(this: *mut Self) {
        // LdaImmutableContextSlot is emitted for kNotAssigned context slots, which
        // the debugger may still mutate at runtime.
        let immutable = !Isolate::is_context_slot_not_assigned_unreliable(JSHeapBroker::isolate(Self::broker(this)));
        let op = JSOperatorBuilder::LoadContextNoCell(
            Self::javascript(this),
            BytecodeArrayIterator::GetUnsignedImmediateOperand(Self::bytecode_iterator(this), 2) as usize,
            BytecodeArrayIterator::GetContextSlotOperand(Self::bytecode_iterator(this), 1) as usize,
            immutable,
        );
        let node = Self::NewNode(this, op, false);
        let context = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        NodeProperties::ReplaceContextInput(node, context);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitLdaCurrentContextSlotNoCell(this: *mut Self) {
        let op = JSOperatorBuilder::LoadContextNoCell(
            Self::javascript(this),
            0,
            BytecodeArrayIterator::GetContextSlotOperand(Self::bytecode_iterator(this), 0) as usize,
            false,
        );
        let node = Self::NewNode(this, op, false);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitLdaCurrentContextSlot(this: *mut Self) {
        let op = JSOperatorBuilder::LoadContext(
            Self::javascript(this),
            0,
            BytecodeArrayIterator::GetContextSlotOperand(Self::bytecode_iterator(this), 0) as usize,
        );
        let node = Self::NewNode(this, op, false);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitLdaImmutableCurrentContextSlot(this: *mut Self) {
        // LdaImmutableCurrentContextSlot is emitted for kNotAssigned context slots,
        // which the debugger may still mutate at runtime.
        let immutable = !Isolate::is_context_slot_not_assigned_unreliable(JSHeapBroker::isolate(Self::broker(this)));
        let op = JSOperatorBuilder::LoadContextNoCell(
            Self::javascript(this),
            0,
            BytecodeArrayIterator::GetContextSlotOperand(Self::bytecode_iterator(this), 0) as usize,
            immutable,
        );
        let node = Self::NewNode(this, op, false);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitStaContextSlotNoCell(this: *mut Self) {
        let op = JSOperatorBuilder::StoreContextNoCell(
            Self::javascript(this),
            BytecodeArrayIterator::GetUnsignedImmediateOperand(Self::bytecode_iterator(this), 2) as usize,
            BytecodeArrayIterator::GetContextSlotOperand(Self::bytecode_iterator(this), 1) as usize,
        );
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let node = Self::NewNode_Operator_ptr_Node_ptr_131(this, op, value);
        let context = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        NodeProperties::ReplaceContextInput(node, context);
    }

    pub unsafe fn VisitStaCurrentContextSlotNoCell(this: *mut Self) {
        let op = JSOperatorBuilder::StoreContextNoCell(
            Self::javascript(this),
            0,
            BytecodeArrayIterator::GetContextSlotOperand(Self::bytecode_iterator(this), 0) as usize,
        );
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        Self::NewNode_Operator_ptr_Node_ptr_131(this, op, value);
    }

    pub unsafe fn VisitStaContextSlot(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let op = JSOperatorBuilder::StoreContext(
            Self::javascript(this),
            BytecodeArrayIterator::GetUnsignedImmediateOperand(Self::bytecode_iterator(this), 2) as usize,
            BytecodeArrayIterator::GetContextSlotOperand(Self::bytecode_iterator(this), 1) as usize,
        );
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let node = Self::NewNode_Operator_ptr_Node_ptr_131(this, op, value);
        let context = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        NodeProperties::ReplaceContextInput(node, context);
        BytecodeGraphBuilder_Environment::RecordAfterState(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitStaCurrentContextSlot(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let op = JSOperatorBuilder::StoreContext(
            Self::javascript(this),
            0,
            BytecodeArrayIterator::GetContextSlotOperand(Self::bytecode_iterator(this), 0) as usize,
        );
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let store = Self::NewNode_Operator_ptr_Node_ptr_131(this, op, value);
        BytecodeGraphBuilder_Environment::RecordAfterState(
            Self::environment(this),
            store,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn BuildLdaLookupSlot(this: *mut Self, typeof_mode: TypeofMode) {
        Self::PrepareEagerCheckpoint(this);
        let name = JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            Self::MakeRefForConstantPoolOperand_Object(this, 0),
            Self::broker(this),
        );
        let op = JSOperatorBuilder::CallRuntime(
            Self::javascript(this),
            if typeof_mode == typeof_mode::kNotInside {
                Runtime::kLoadLookupSlot
            } else {
                Runtime::kLoadLookupSlotInsideTypeof
            },
        );
        let value = Self::NewNode_Operator_ptr_Node_ptr_131(this, op, name);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            value,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitLdaLookupSlot(this: *mut Self) { Self::BuildLdaLookupSlot(this, typeof_mode::kNotInside); }

    pub unsafe fn VisitLdaLookupSlotInsideTypeof(this: *mut Self) {
        Self::BuildLdaLookupSlot(this, typeof_mode::kInside);
    }

    /// Helper function to create a context extension check.
    pub unsafe fn CheckContextExtensionAtDepth(
        this: *mut Self,
        mut slow_environment: *mut BytecodeGraphBuilder_Environment,
        depth: u32,
        context_mode: ContextMode,
    ) -> *mut BytecodeGraphBuilder_Environment {
        let extension_slot = Self::NewNode(
            this,
            if context_mode == context_mode::kHasContextCells {
                JSOperatorBuilder::LoadContext(
                    Self::javascript(this),
                    depth as usize,
                    Context::EXTENSION_INDEX as usize,
                )
            } else {
                JSOperatorBuilder::LoadContextNoCell(
                    Self::javascript(this),
                    depth as usize,
                    Context::EXTENSION_INDEX as usize,
                    false,
                )
            },
            false,
        );
        let check_no_extension = Self::NewNode_Operator_ptr_Node_ptr_T_131::<Undefined>(
            this,
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            extension_slot,
            JSGraph::UndefinedConstant(Self::jsgraph(this)),
        );
        Self::NewBranch(this, check_no_extension, branch_hint::kNone);
        {
            let _sub_environment = rt::scoped(BytecodeGraphBuilder_SubEnvironment::new(this));
            Self::NewIfFalse(this);
            // If there is an extension, merge into the slow path.
            if slow_environment.is_null() {
                slow_environment = Self::environment(this);
                Self::NewMerge(this);
            } else {
                BytecodeGraphBuilder_Environment::Merge(
                    slow_environment,
                    Self::environment(this),
                    BytecodeAnalysis::GetInLivenessFor(
                        Self::bytecode_analysis(this),
                        BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
                    ),
                );
            }
        }
        Self::NewIfTrue(this);
        // Do nothing on if there is no extension, eventually falling through to
        // the fast path.
        slow_environment
    }

    /// Helper function that tries to get the current scope info.
    pub unsafe fn TryGetScopeInfo(this: *mut Self) -> OptionalRef<ScopeInfoRef> {
        let context = BytecodeGraphBuilder_Environment::Context(Self::environment(this));
        match Node::opcode(context) {
            IrOpcode::kJSCreateFunctionContext => OptionalRef::<ScopeInfoRef>::new_ScopeInfoRef(
                (*CreateFunctionContextParametersOf(Node::op(context))).scope_info(),
            ),
            IrOpcode::kJSCreateBlockContext | IrOpcode::kJSCreateCatchContext | IrOpcode::kJSCreateWithContext => {
                OptionalRef::<ScopeInfoRef>::new_ScopeInfoRef(ScopeInfoOf(Node::op(context)))
            }
            IrOpcode::kParameter => {
                let mut scope_info =
                    SharedFunctionInfoRef::scope_info(&raw const (*this).shared_info_, Self::broker(this));
                if ScopeInfoRef::HasOuterScopeInfo(&raw const scope_info) {
                    scope_info = ScopeInfoRef::OuterScopeInfo(&raw const scope_info, Self::broker(this));
                }
                OptionalRef::<ScopeInfoRef>::new_ScopeInfoRef(scope_info)
            }
            _ => OptionalRef::<ScopeInfoRef>::new_nullopt_t(nullopt),
        }
    }

    /// Check the context chain for extensions, for lookup fast paths.
    pub unsafe fn CheckContextExtensions(this: *mut Self, depth: u32) -> *mut BytecodeGraphBuilder_Environment {
        let maybe_scope_info = Self::TryGetScopeInfo(this);
        if !maybe_scope_info.has_value() {
            return Self::CheckContextExtensionsSlowPath(this, depth);
        }
        let mut scope_info = maybe_scope_info.compiler_value_const_3367b();
        // We only need to check up to the last-but-one depth, because an eval
        // in the same scope as the variable itself has no way of shadowing it.
        let mut slow_environment: *mut BytecodeGraphBuilder_Environment =
            std::ptr::null_mut::<BytecodeGraphBuilder_Environment>();
        for d in 0..depth {
            if ScopeInfoRef::HasContextExtensionSlot(&raw const scope_info)
                && !CompilationDependencies::DependOnEmptyContextExtension(
                    JSHeapBroker::dependencies(Self::broker(this)),
                    scope_info,
                )
            {
                // Using EmptyContextExtension dependency is not possible for this
                // scope_info, so generate dynamic checks.
                // The extension slot is never a context cell.
                slow_environment =
                    Self::CheckContextExtensionAtDepth(this, slow_environment, d, context_mode::kNoContextCells);
            }
            if ScopeInfoRef::HasOuterScopeInfo(&raw const scope_info) {
                scope_info = ScopeInfoRef::OuterScopeInfo(&raw const scope_info, Self::broker(this));
            }
        }
        // There should have been at least one slow path generated, otherwise we
        // could have already skipped the lookup in the bytecode. The only exception
        // is if we replaced all the dynamic checks with code dependencies.
        slow_environment
    }

    /// Slow path taken when we cannot figure out the current scope info.
    pub unsafe fn CheckContextExtensionsSlowPath(this: *mut Self, depth: u32) -> *mut BytecodeGraphBuilder_Environment {
        // Output environment where the context has an extension
        let mut slow_environment: *mut BytecodeGraphBuilder_Environment =
            std::ptr::null_mut::<BytecodeGraphBuilder_Environment>();
        // We only need to check up to the last-but-one depth, because an eval
        // in the same scope as the variable itself has no way of shadowing it.
        for d in 0..depth {
            let has_extension =
                Self::NewNode(this, JSOperatorBuilder::HasContextExtension(Self::javascript(this), d as usize), false);
            Self::NewBranch(this, has_extension, branch_hint::kNone);
            let undefined_extension_env: *mut BytecodeGraphBuilder_Environment = {
                let _sub_environment = rt::scoped(BytecodeGraphBuilder_SubEnvironment::new(this));
                Self::NewIfTrue(this);
                // We don't know if the context has a context extension. If it doesn't,
                // the context extension offset might contain a context cell and even
                // though this code will not be executed it might still trigger a DCHECK
                // at later phases after context specialization which guards against using
                // LoadContextNoCell for contexts having ContextCells.
                slow_environment =
                    Self::CheckContextExtensionAtDepth(this, slow_environment, d, context_mode::kHasContextCells);
                Self::environment(this)
            };
            Self::NewIfFalse(this);
            BytecodeGraphBuilder_Environment::Merge(
                Self::environment(this),
                undefined_extension_env,
                BytecodeAnalysis::GetInLivenessFor(
                    Self::bytecode_analysis(this),
                    BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
                ),
            );
            Self::mark_as_needing_eager_checkpoint(this, true);
            // Do nothing on if there is no extension, eventually falling through to
            // the fast path.
        }
        // There should have been at least one slow path generated, otherwise we could
        // have already skipped the lookup in the bytecode.
        slow_environment
    }

    pub unsafe fn BuildLdaLookupContextSlot(this: *mut Self, context_mode: ContextMode, typeof_mode: TypeofMode) {
        let depth = BytecodeArrayIterator::GetUnsignedImmediateOperand(Self::bytecode_iterator(this), 2);
        // Check if any context in the depth has an extension.
        let slow_environment = Self::CheckContextExtensions(this, depth);
        // Fast path, do a context load.
        let slot_index = BytecodeArrayIterator::GetContextSlotOperand(Self::bytecode_iterator(this), 1);
        let op: *const Operator = if context_mode == context_mode::kHasContextCells {
            JSOperatorBuilder::LoadContext(Self::javascript(this), depth as usize, slot_index as usize)
        } else {
            JSOperatorBuilder::LoadContextNoCell(Self::javascript(this), depth as usize, slot_index as usize, false)
        };
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            Self::NewNode(this, op, false),
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
        if slow_environment.is_null() {
            // The slow path was fully replaced by a set of compilation dependencies.
            return;
        }
        // Add a merge to the fast environment.
        Self::NewMerge(this);
        let fast_environment = Self::environment(this);
        // Slow path, do a runtime load lookup.
        Self::set_environment(this, slow_environment);
        let name = JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            Self::MakeRefForConstantPoolOperand_Object(this, 0),
            Self::broker(this),
        );
        let op = JSOperatorBuilder::CallRuntime(
            Self::javascript(this),
            if typeof_mode == typeof_mode::kNotInside {
                Runtime::kLoadLookupSlot
            } else {
                Runtime::kLoadLookupSlotInsideTypeof
            },
        );
        let value = Self::NewNode_Operator_ptr_Node_ptr_131(this, op, name);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            value,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
        BytecodeGraphBuilder_Environment::Merge(
            fast_environment,
            Self::environment(this),
            BytecodeAnalysis::GetOutLivenessFor(
                Self::bytecode_analysis(this),
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            ),
        );
        Self::set_environment(this, fast_environment);
        Self::mark_as_needing_eager_checkpoint(this, true);
    }

    pub unsafe fn VisitLdaLookupContextSlotNoCell(this: *mut Self) {
        Self::BuildLdaLookupContextSlot(this, context_mode::kNoContextCells, typeof_mode::kNotInside);
    }

    pub unsafe fn VisitLdaLookupContextSlot(this: *mut Self) {
        Self::BuildLdaLookupContextSlot(this, context_mode::kHasContextCells, typeof_mode::kNotInside);
    }

    pub unsafe fn VisitLdaLookupContextSlotNoCellInsideTypeof(this: *mut Self) {
        Self::BuildLdaLookupContextSlot(this, context_mode::kNoContextCells, typeof_mode::kInside);
    }

    pub unsafe fn VisitLdaLookupContextSlotInsideTypeof(this: *mut Self) {
        Self::BuildLdaLookupContextSlot(this, context_mode::kHasContextCells, typeof_mode::kInside);
    }

    pub unsafe fn BuildLdaLookupGlobalSlot(this: *mut Self, typeof_mode: TypeofMode) {
        let depth = BytecodeArrayIterator::GetUnsignedImmediateOperand(Self::bytecode_iterator(this), 2);
        // Check if any context in the depth has an extension.
        let slow_environment = Self::CheckContextExtensions(this, depth);
        // Fast path, do a global load.
        Self::PrepareEagerCheckpoint(this);
        let name = Self::MakeRefForConstantPoolOperand_Name(this, 0);
        let feedback_slot_index = BytecodeArrayIterator::GetFeedbackSlotOperand(Self::bytecode_iterator(this), 1);
        let node = Self::BuildLoadGlobal(this, name, feedback_slot_index, typeof_mode);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
        if slow_environment.is_null() {
            // The slow path was fully replaced by a set of compilation dependencies.
            return;
        }
        // Add a merge to the fast environment.
        Self::NewMerge(this);
        let fast_environment = Self::environment(this);
        // Slow path, do a runtime load lookup.
        Self::set_environment(this, slow_environment);
        let name = JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            Self::MakeRefForConstantPoolOperand_Name(this, 0).base.base,
            Self::broker(this),
        );
        let op = JSOperatorBuilder::CallRuntime(
            Self::javascript(this),
            if typeof_mode == typeof_mode::kNotInside {
                Runtime::kLoadLookupSlot
            } else {
                Runtime::kLoadLookupSlotInsideTypeof
            },
        );
        let value = Self::NewNode_Operator_ptr_Node_ptr_131(this, op, name);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            value,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
        BytecodeGraphBuilder_Environment::Merge(
            fast_environment,
            Self::environment(this),
            BytecodeAnalysis::GetOutLivenessFor(
                Self::bytecode_analysis(this),
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            ),
        );
        Self::set_environment(this, fast_environment);
        Self::mark_as_needing_eager_checkpoint(this, true);
    }

    pub unsafe fn VisitLdaLookupGlobalSlot(this: *mut Self) {
        Self::BuildLdaLookupGlobalSlot(this, typeof_mode::kNotInside);
    }

    pub unsafe fn VisitLdaLookupGlobalSlotInsideTypeof(this: *mut Self) {
        Self::BuildLdaLookupGlobalSlot(this, typeof_mode::kInside);
    }

    pub unsafe fn VisitStaLookupSlot(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let name = JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            Self::MakeRefForConstantPoolOperand_Object(this, 0),
            Self::broker(this),
        );
        let bytecode_flags = BytecodeArrayIterator::GetFlag8Operand(Self::bytecode_iterator(this), 1) as i32;
        let language_mode = BitField_bool_0_1_u8::base_decode_u8_9a98b::<{ BitField_bool_0_1_u8::base_kMask_78c06 }>(
            bytecode_flags as u8,
        );
        let lookup_hoisting_mode = BitField_bool_1_1_u8::base_decode_u8_9a98b::<
            { BitField_bool_1_1_u8::base_kMask_66d35 },
        >(bytecode_flags as u8) as LookupHoistingMode;
        let op = JSOperatorBuilder::CallRuntime(
            Self::javascript(this),
            if is_strict(language_mode) {
                Runtime::kStoreLookupSlot_Strict
            } else if lookup_hoisting_mode == lookup_hoisting_mode::kLegacySloppy {
                Runtime::kStoreLookupSlot_SloppyHoisting
            } else {
                Runtime::kStoreLookupSlot_Sloppy
            },
        );
        let store = Self::NewNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_131(this, op, name, value);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            store,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitGetNamedProperty(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let object = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let name = Self::MakeRefForConstantPoolOperand_Name(this, 1);
        let feedback = Self::CreateFeedbackSourceForOperand(this, 2);
        let op = JSOperatorBuilder::LoadNamed(Self::javascript(this), name, &raw const feedback);
        let lowering = Self::TryBuildSimplifiedLoadNamed(this, op, feedback.slot);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::NewNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_131(
                this,
                op,
                object,
                Self::feedback_vector_node(this),
            )
        };
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitGetNamedPropertyFromSuper(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let receiver = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let home_object = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let name = Self::MakeRefForConstantPoolOperand_Name(this, 1);
        let feedback = Self::CreateFeedbackSourceForOperand(this, 2);
        let op = JSOperatorBuilder::LoadNamedFromSuper(Self::javascript(this), name, &raw const feedback);
        let lowering = Self::TryBuildSimplifiedLoadNamed(this, op, feedback.slot);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::NewNode_Node_ptr_Node_ptr(this, op, receiver, home_object, Self::feedback_vector_node(this))
        };
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitGetKeyedProperty(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let key = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let object = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let feedback = Self::CreateFeedbackSourceForOperand(this, 1);
        let op = JSOperatorBuilder::LoadProperty(Self::javascript(this), &raw const feedback);
        let lowering = Self::TryBuildSimplifiedLoadKeyed(this, op, object, key, feedback.slot);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::NewNode_Node_ptr_Node_ptr(this, op, object, key, Self::feedback_vector_node(this))
        };
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitGetEnumeratedKeyedProperty(this: *mut Self) {
        // GetEnumeratedKeyedProperty <object> <enum_index> <cache_type> <slot>
        Self::PrepareEagerCheckpoint(this);
        let key = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let object = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let feedback = Self::CreateFeedbackSourceForOperand(this, 3);
        let op = JSOperatorBuilder::LoadProperty(Self::javascript(this), &raw const feedback);
        let node = Self::NewNode_Node_ptr_Node_ptr(this, op, object, key, Self::feedback_vector_node(this));
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn BuildNamedStore(this: *mut Self, store_mode: BytecodeGraphBuilder_NamedStoreMode) {
        Self::PrepareEagerCheckpoint(this);
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let object = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let name = Self::MakeRefForConstantPoolOperand_Name(this, 1);
        let feedback = Self::CreateFeedbackSourceForOperand(this, 2);
        let op: *const Operator = if store_mode == bytecode_graph_builder_named_store_mode::kDefineOwn {
            JSOperatorBuilder::DefineNamedOwnProperty(Self::javascript(this), false, name, &raw const feedback)
        } else if store_mode == bytecode_graph_builder_named_store_mode::kDefineOwnInLiteral {
            JSOperatorBuilder::DefineNamedOwnProperty(Self::javascript(this), true, name, &raw const feedback)
        } else {
            let language_mode =
                GetLanguageModeFromSlotKind(JSHeapBroker::GetFeedbackSlotKind(Self::broker(this), &raw const feedback));
            JSOperatorBuilder::SetNamedProperty(Self::javascript(this), language_mode, name, &raw const feedback)
        };
        let lowering = Self::TryBuildSimplifiedStoreNamed(this, op, object, value, feedback.slot);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::NewNode_Node_ptr_Node_ptr(this, op, object, value, Self::feedback_vector_node(this))
        };
        BytecodeGraphBuilder_Environment::RecordAfterState(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitGetPrivateField(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let lda = JSOperatorBuilder::LoadContextNoCell(
            Self::javascript(this),
            BytecodeArrayIterator::GetUnsignedImmediateOperand(Self::bytecode_iterator(this), 2) as usize,
            BytecodeArrayIterator::GetContextSlotOperand(Self::bytecode_iterator(this), 1) as usize,
            true,
        );
        let key = Self::NewNode(this, lda, false);
        let context = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        NodeProperties::ReplaceContextInput(key, context);
        let object = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 3),
        );
        let feedback = Self::CreateFeedbackSourceForOperand(this, 4);
        let op = JSOperatorBuilder::LoadProperty(Self::javascript(this), &raw const feedback);
        let lowering = Self::TryBuildSimplifiedLoadKeyed(this, op, object, key, feedback.slot);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::NewNode_Node_ptr_Node_ptr(this, op, object, key, Self::feedback_vector_node(this))
        };
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitSetPrivateField(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let context = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let lda = JSOperatorBuilder::LoadContextNoCell(
            Self::javascript(this),
            BytecodeArrayIterator::GetUnsignedImmediateOperand(Self::bytecode_iterator(this), 2) as usize,
            BytecodeArrayIterator::GetContextSlotOperand(Self::bytecode_iterator(this), 1) as usize,
            true,
        );
        let key = Self::NewNode(this, lda, false);
        NodeProperties::ReplaceContextInput(key, context);
        let object = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 3),
        );
        let source = Self::CreateFeedbackSourceForOperand(this, 4);
        let language_mode =
            GetLanguageModeFromSlotKind(JSHeapBroker::GetFeedbackSlotKind(Self::broker(this), &raw const source));
        let op = JSOperatorBuilder::SetKeyedProperty(Self::javascript(this), language_mode, &raw const source);
        let lowering = Self::TryBuildSimplifiedStoreKeyed(this, op, object, key, value, source.slot);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::NewNode_Node_ptr_Node_ptr_Node_ptr(this, op, object, key, value, Self::feedback_vector_node(this))
        };
        BytecodeGraphBuilder_Environment::RecordAfterState(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitSetPrototypeProperties(this: *mut Self) {
        // VisitSetPrototypeProperties <name_index>
        let acc = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let constant_properties = Self::MakeRefForConstantPoolOperand_ObjectBoilerplateDescription(this, 0);
        let source = Self::CreateFeedbackSourceForOperand(this, 1);
        let op = JSOperatorBuilder::SetPrototypeProperties(Self::javascript(this), constant_properties, source);
        let node = Self::NewNode_Operator_ptr_Node_ptr_131(this, op, acc);
        BytecodeGraphBuilder_Environment::RecordAfterState(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitSetNamedProperty(this: *mut Self) {
        Self::BuildNamedStore(this, bytecode_graph_builder_named_store_mode::kSet);
    }

    pub unsafe fn VisitDefineNamedOwnProperty(this: *mut Self) {
        Self::BuildNamedStore(this, bytecode_graph_builder_named_store_mode::kDefineOwn);
    }

    pub unsafe fn VisitDefineNamedOwnPropertyInLiteral(this: *mut Self) {
        Self::BuildNamedStore(this, bytecode_graph_builder_named_store_mode::kDefineOwnInLiteral);
    }

    pub unsafe fn VisitSetKeyedProperty(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let object = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let key = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1),
        );
        let source = Self::CreateFeedbackSourceForOperand(this, 2);
        let language_mode =
            GetLanguageModeFromSlotKind(JSHeapBroker::GetFeedbackSlotKind(Self::broker(this), &raw const source));
        let op = JSOperatorBuilder::SetKeyedProperty(Self::javascript(this), language_mode, &raw const source);
        let lowering = Self::TryBuildSimplifiedStoreKeyed(this, op, object, key, value, source.slot);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::NewNode_Node_ptr_Node_ptr_Node_ptr(this, op, object, key, value, Self::feedback_vector_node(this))
        };
        BytecodeGraphBuilder_Environment::RecordAfterState(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitDefineKeyedOwnProperty(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let object = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let key = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1),
        );
        let flags = BytecodeArrayIterator::GetFlag8Operand(Self::bytecode_iterator(this), 2) as i32;
        let source = Self::CreateFeedbackSourceForOperand(this, 3);
        let language_mode =
            GetLanguageModeFromSlotKind(JSHeapBroker::GetFeedbackSlotKind(Self::broker(this), &raw const source));
        let op = JSOperatorBuilder::DefineKeyedOwnProperty(Self::javascript(this), language_mode, &raw const source);
        let lowering = Self::TryBuildSimplifiedStoreKeyed(this, op, object, key, value, source.slot);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::NewNode_Node_ptr_d821(
                this,
                op,
                object,
                key,
                value,
                JSGraph::ConstantNoHole(Self::jsgraph(this), flags as f64),
                Self::feedback_vector_node(this),
            )
        };
        BytecodeGraphBuilder_Environment::RecordAfterState(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitLdaModuleVariable(this: *mut Self) {
        let cell_index = BytecodeArrayIterator::GetImmediateOperand(Self::bytecode_iterator(this), 0);
        let depth = BytecodeArrayIterator::GetUnsignedImmediateOperand(Self::bytecode_iterator(this), 1);
        let module = Self::NewNode(
            this,
            JSOperatorBuilder::LoadContextNoCell(
                Self::javascript(this),
                depth as usize,
                Context::EXTENSION_INDEX as usize,
                true,
            ),
            false,
        );
        let value = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            JSOperatorBuilder::LoadModule(Self::javascript(this), cell_index),
            module,
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            value,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitStaModuleVariable(this: *mut Self) {
        let cell_index = BytecodeArrayIterator::GetImmediateOperand(Self::bytecode_iterator(this), 0);
        let depth = BytecodeArrayIterator::GetUnsignedImmediateOperand(Self::bytecode_iterator(this), 1);
        let module = Self::NewNode(
            this,
            JSOperatorBuilder::LoadContextNoCell(
                Self::javascript(this),
                depth as usize,
                Context::EXTENSION_INDEX as usize,
                true,
            ),
            false,
        );
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        Self::NewNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_131(
            this,
            JSOperatorBuilder::StoreModule(Self::javascript(this), cell_index),
            module,
            value,
        );
    }

    pub unsafe fn VisitPushContext(this: *mut Self) {
        let new_context = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
            BytecodeGraphBuilder_Environment::Context(Self::environment(this)),
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
        BytecodeGraphBuilder_Environment::SetContext(Self::environment(this), new_context);
    }

    pub unsafe fn VisitPopContext(this: *mut Self) {
        let context = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        BytecodeGraphBuilder_Environment::SetContext(Self::environment(this), context);
    }

    pub unsafe fn VisitCreateClosure(this: *mut Self) {
        let shared_info = Self::MakeRefForConstantPoolOperand_SharedFunctionInfo(this, 0);
        let op = JSOperatorBuilder::CreateClosure(Self::javascript(this), shared_info);
        let closure = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            op,
            Self::BuildLoadFeedbackCell(
                this,
                BytecodeArrayIterator::GetFeedbackSlotOperand(Self::bytecode_iterator(this), 1) as i32,
            ),
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            closure,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitCreateBlockContext(this: *mut Self) {
        let scope_info = Self::MakeRefForConstantPoolOperand_ScopeInfo(this, 0);
        let op = JSOperatorBuilder::CreateBlockContext(Self::javascript(this), scope_info);
        let context = Self::NewNode(this, op, false);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            context,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitCreateFunctionContext(this: *mut Self) {
        let scope_info = Self::MakeRefForConstantPoolOperand_ScopeInfo(this, 0);
        let slots = BytecodeArrayIterator::GetUnsignedImmediateOperand(Self::bytecode_iterator(this), 1);
        let op =
            JSOperatorBuilder::CreateFunctionContext(Self::javascript(this), scope_info, slots as i32, FUNCTION_SCOPE);
        let context = Self::NewNode(this, op, false);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            context,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitCreateFunctionContextWithCells(this: *mut Self) { Self::VisitCreateFunctionContext(this); }

    pub unsafe fn VisitCreateEvalContext(this: *mut Self) {
        let scope_info = Self::MakeRefForConstantPoolOperand_ScopeInfo(this, 0);
        let slots = BytecodeArrayIterator::GetUnsignedImmediateOperand(Self::bytecode_iterator(this), 1);
        let op = JSOperatorBuilder::CreateFunctionContext(Self::javascript(this), scope_info, slots as i32, EVAL_SCOPE);
        let context = Self::NewNode(this, op, false);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            context,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitCreateCatchContext(this: *mut Self) {
        let reg = BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0);
        let exception = BytecodeGraphBuilder_Environment::LookupRegister(Self::environment(this), reg);
        let scope_info = Self::MakeRefForConstantPoolOperand_ScopeInfo(this, 1);
        let op = JSOperatorBuilder::CreateCatchContext(Self::javascript(this), scope_info);
        let context = Self::NewNode_Operator_ptr_Node_ptr_131(this, op, exception);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            context,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitCreateWithContext(this: *mut Self) {
        let object = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let scope_info = Self::MakeRefForConstantPoolOperand_ScopeInfo(this, 1);
        let op = JSOperatorBuilder::CreateWithContext(Self::javascript(this), scope_info);
        let context = Self::NewNode_Operator_ptr_Node_ptr_131(this, op, object);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            context,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn BuildCreateArguments(this: *mut Self, type_: CreateArgumentsType) {
        let op = JSOperatorBuilder::CreateArguments(Self::javascript(this), type_);
        let object = Self::NewNode_Operator_ptr_Node_ptr_131(this, op, Self::GetFunctionClosure(this));
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            object,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitCreateMappedArguments(this: *mut Self) {
        Self::BuildCreateArguments(this, create_arguments_type::kMappedArguments);
    }

    pub unsafe fn VisitCreateUnmappedArguments(this: *mut Self) {
        Self::BuildCreateArguments(this, create_arguments_type::kUnmappedArguments);
    }

    pub unsafe fn VisitCreateRestParameter(this: *mut Self) {
        Self::BuildCreateArguments(this, create_arguments_type::kRestParameter);
    }

    pub unsafe fn VisitCreateRegExpLiteral(this: *mut Self) {
        let constant_pattern = Self::MakeRefForConstantPoolOperand_String_(this, 0);
        let pair = Self::CreateFeedbackSourceForOperand(this, 1);
        let literal_flags = BytecodeArrayIterator::GetFlag16Operand(Self::bytecode_iterator(this), 2) as i32;
        let op = JSOperatorBuilder::CreateLiteralRegExp(
            Self::javascript(this),
            constant_pattern,
            &raw const pair,
            literal_flags,
        );
        let literal = Self::NewNode_Operator_ptr_Node_ptr_131(this, op, Self::feedback_vector_node(this));
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            literal,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitCreateArrayLiteral(this: *mut Self) {
        let array_boilerplate_description = Self::MakeRefForConstantPoolOperand_ArrayBoilerplateDescription(this, 0);
        let pair = Self::CreateFeedbackSourceForOperand(this, 1);
        let bytecode_flags = BytecodeArrayIterator::GetFlag8Operand(Self::bytecode_iterator(this), 2) as i32;
        let mut literal_flags = BitField_i32_0_5_u8::base_decode_u8_e2b2f::<
            { BitField_i32_0_5_u8::base_kMask_37cc6 },
            { base_kShift_185f4 },
        >(bytecode_flags as u8);
        // Disable allocation site tracking. Only unoptimized code will collect
        // feedback about allocation site. Once the code is optimized we expect the
        // data to converge. So, we disable allocation site tracking in optimized
        // code. We can revisit this when we have data to the contrary.
        literal_flags |= AggregateLiteral::kDisableAllocationSiteTracking as i32;
        let number_of_elements =
            ArrayBoilerplateDescriptionRef::constants_elements_length(&raw const array_boilerplate_description);
        let op = JSOperatorBuilder::CreateLiteralArray(
            Self::javascript(this),
            array_boilerplate_description,
            &raw const pair,
            literal_flags,
            number_of_elements as i32,
        );
        let literal = Self::NewNode_Operator_ptr_Node_ptr_131(this, op, Self::feedback_vector_node(this));
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            literal,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitCreateEmptyArrayLiteral(this: *mut Self) {
        let pair = Self::CreateFeedbackSourceForOperand(this, 0);
        let op = JSOperatorBuilder::CreateEmptyLiteralArray(Self::javascript(this), &raw const pair);
        let literal = Self::NewNode_Operator_ptr_Node_ptr_131(this, op, Self::feedback_vector_node(this));
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            literal,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitCreateArrayFromIterable(this: *mut Self) {
        let iterable = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            JSOperatorBuilder::CreateArrayFromIterable(Self::javascript(this)),
            BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this)),
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            iterable,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitArrayDestructure(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitCreateObjectLiteral(this: *mut Self) {
        let constant_properties = Self::MakeRefForConstantPoolOperand_ObjectBoilerplateDescription(this, 0);
        let pair = Self::CreateFeedbackSourceForOperand(this, 1);
        let bytecode_flags = BytecodeArrayIterator::GetFlag8Operand(Self::bytecode_iterator(this), 2) as i32;
        let literal_flags = BitField_i32_0_5_u8::base_decode_u8_e2b2f::<
            { BitField_i32_0_5_u8::base_kMask_37cc6 },
            { base_kShift_185f4 },
        >(bytecode_flags as u8);
        let number_of_properties =
            ObjectBoilerplateDescriptionRef::boilerplate_properties_count(&raw const constant_properties);
        let op = JSOperatorBuilder::CreateLiteralObject(
            Self::javascript(this),
            constant_properties,
            &raw const pair,
            literal_flags,
            number_of_properties,
        );
        let literal = Self::NewNode_Operator_ptr_Node_ptr_131(this, op, Self::feedback_vector_node(this));
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            literal,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitCreateEmptyObjectLiteral(this: *mut Self) {
        let literal = Self::NewNode(this, JSOperatorBuilder::CreateEmptyLiteralObject(Self::javascript(this)), false);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            literal,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitCloneObject(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let source = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let flags = BytecodeArrayIterator::GetFlag8Operand(Self::bytecode_iterator(this), 1) as i32;
        let slot = BytecodeArrayIterator::GetFeedbackSlotOperand(Self::bytecode_iterator(this), 2) as i32;
        let op = JSOperatorBuilder::CloneObject(Self::javascript(this), &Self::CreateFeedbackSource(this, slot), flags);
        let value = Self::NewNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_131(
            this,
            op,
            source,
            Self::feedback_vector_node(this),
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            value,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitGetTemplateObject(this: *mut Self) {
        let source = Self::CreateFeedbackSourceForOperand(this, 1);
        let description = Self::MakeRefForConstantPoolOperand_TemplateObjectDescription(this, 0);
        let op = JSOperatorBuilder::GetTemplateObject(
            Self::javascript(this),
            description,
            Self::shared_info(this),
            &raw const source,
        );
        let template_object = Self::NewNode_Operator_ptr_Node_ptr_131(this, op, Self::feedback_vector_node(this));
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            template_object,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn GetCallArgumentsFromRegisters(
        this: *mut Self,
        callee: *mut Node,
        receiver: *mut Node,
        first_arg: Register,
        arg_count: i32,
    ) -> *const *mut Node {
        let arity = JSCallOrConstructNode::ArityForArgc(arg_count);
        let all = Zone::internal_AllocateArray_usize_115_76b27::<*mut Node>(Self::local_zone(this), arity as usize);
        let mut cursor: i32 = 0;
        let v_1 = cursor;
        cursor = v_1.wrapping_add(1);
        *all.offset(v_1 as isize) = callee;
        let v_2 = cursor;
        cursor = v_2.wrapping_add(1);
        *all.offset(v_2 as isize) = receiver;
        // The function arguments are in consecutive registers.
        let arg_base = first_arg.index();
        for i in 0..arg_count {
            *all.offset({
                let v_3 = cursor;
                cursor = v_3.wrapping_add(1);
                v_3
            } as isize) = BytecodeGraphBuilder_Environment::LookupRegister(
                Self::environment(this),
                Register::new(arg_base.wrapping_add(i)),
            );
        }
        let v_4 = cursor;
        cursor = v_4.wrapping_add(1);
        *all.offset(v_4 as isize) = Self::feedback_vector_node(this);
        all
    }

    pub unsafe fn BuildCall_Node_ptr_ptr(
        this: *mut Self,
        receiver_mode: ConvertReceiverMode,
        args: *const *mut Node,
        arg_count: usize,
        feedback: FeedbackSource,
    ) {
        Self::PrepareEagerCheckpoint(this);
        let frequency = Self::ComputeCallFrequency(this, feedback);
        let speculation_mode = Self::GetSpeculationMode(this, feedback);
        let call_feedback_relation = Self::ComputeCallFeedbackRelation(this, feedback);
        let op = JSOperatorBuilder::Call(
            Self::javascript(this),
            arg_count,
            &raw const frequency,
            &raw const feedback,
            receiver_mode,
            speculation_mode,
            call_feedback_relation,
        );
        let node = Self::MakeNode(this, op, arg_count as i32, args, false);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn ProcessCallVarArgs(
        this: *mut Self,
        receiver_mode: ConvertReceiverMode,
        callee: *mut Node,
        first_reg: Register,
        arg_count: i32,
    ) -> *const *mut Node {
        let receiver_node: *mut Node;
        let first_arg: Register;
        if receiver_mode == convert_receiver_mode::kNullOrUndefined {
            // The receiver is implicit (and undefined), the arguments are in
            // consecutive registers.
            receiver_node = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
            first_arg = first_reg;
        } else {
            // The receiver is the first register, followed by the arguments in the
            // consecutive registers.
            receiver_node = BytecodeGraphBuilder_Environment::LookupRegister(Self::environment(this), first_reg);
            first_arg = Register::new(first_reg.index().wrapping_add(1));
        }
        let call_args = Self::GetCallArgumentsFromRegisters(this, callee, receiver_node, first_arg, arg_count);
        call_args
    }

    pub unsafe fn BuildCallVarArgs(this: *mut Self, receiver_mode: ConvertReceiverMode) {
        let callee = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let first_reg = BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1);
        let reg_count = BytecodeArrayIterator::GetRegisterCountOperand(Self::bytecode_iterator(this), 2) as usize;
        let feedback = Self::CreateFeedbackSourceForOperand(this, 3);
        let arg_count: i32 = if receiver_mode == convert_receiver_mode::kNullOrUndefined {
            reg_count as i32
        } else {
            (reg_count as i32).wrapping_sub(1)
        };
        let call_args = Self::ProcessCallVarArgs(this, receiver_mode, callee, first_reg, arg_count);
        Self::BuildCall_Node_ptr_ptr(
            this,
            receiver_mode,
            call_args,
            JSCallOrConstructNode::ArityForArgc(arg_count) as usize,
            feedback,
        );
    }

    pub unsafe fn VisitCallAnyReceiver(this: *mut Self) { Self::BuildCallVarArgs(this, convert_receiver_mode::kAny); }

    pub unsafe fn VisitCallProperty(this: *mut Self) {
        Self::BuildCallVarArgs(this, convert_receiver_mode::kNotNullOrUndefined);
    }

    pub unsafe fn VisitCallProperty0(this: *mut Self) {
        let callee = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let receiver = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1),
        );
        let feedback = Self::CreateFeedbackSourceForOperand(this, 2);
        Self::BuildCall(
            this,
            convert_receiver_mode::kNotNullOrUndefined,
            initializer_list::<*mut Node> {
                __begin_: &[callee, receiver, Self::feedback_vector_node(this)] as *const [*mut Node; 3]
                    as *const *mut Node,
                __size_: 3,
            },
            feedback,
        );
    }

    pub unsafe fn VisitCallProperty1(this: *mut Self) {
        let callee = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let receiver = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1),
        );
        let arg0 = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 2),
        );
        let feedback = Self::CreateFeedbackSourceForOperand(this, 3);
        Self::BuildCall(
            this,
            convert_receiver_mode::kNotNullOrUndefined,
            initializer_list::<*mut Node> {
                __begin_: &[callee, receiver, arg0, Self::feedback_vector_node(this)] as *const [*mut Node; 4]
                    as *const *mut Node,
                __size_: 4,
            },
            feedback,
        );
    }

    pub unsafe fn VisitCallProperty2(this: *mut Self) {
        let callee = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let receiver = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1),
        );
        let arg0 = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 2),
        );
        let arg1 = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 3),
        );
        let feedback = Self::CreateFeedbackSourceForOperand(this, 4);
        Self::BuildCall(
            this,
            convert_receiver_mode::kNotNullOrUndefined,
            initializer_list::<*mut Node> {
                __begin_: &[callee, receiver, arg0, arg1, Self::feedback_vector_node(this)] as *const [*mut Node; 5]
                    as *const *mut Node,
                __size_: 5,
            },
            feedback,
        );
    }

    pub unsafe fn VisitCallUndefinedReceiver(this: *mut Self) {
        Self::BuildCallVarArgs(this, convert_receiver_mode::kNullOrUndefined);
    }

    pub unsafe fn VisitCallUndefinedReceiver0(this: *mut Self) {
        let callee = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let receiver = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        let feedback = Self::CreateFeedbackSourceForOperand(this, 1);
        Self::BuildCall(
            this,
            convert_receiver_mode::kNullOrUndefined,
            initializer_list::<*mut Node> {
                __begin_: &[callee, receiver, Self::feedback_vector_node(this)] as *const [*mut Node; 3]
                    as *const *mut Node,
                __size_: 3,
            },
            feedback,
        );
    }

    pub unsafe fn VisitCallUndefinedReceiver1(this: *mut Self) {
        let callee = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let receiver = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        let arg0 = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1),
        );
        let feedback = Self::CreateFeedbackSourceForOperand(this, 2);
        Self::BuildCall(
            this,
            convert_receiver_mode::kNullOrUndefined,
            initializer_list::<*mut Node> {
                __begin_: &[callee, receiver, arg0, Self::feedback_vector_node(this)] as *const [*mut Node; 4]
                    as *const *mut Node,
                __size_: 4,
            },
            feedback,
        );
    }

    pub unsafe fn VisitCallUndefinedReceiver2(this: *mut Self) {
        let callee = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let receiver = JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr();
        let arg0 = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1),
        );
        let arg1 = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 2),
        );
        let feedback = Self::CreateFeedbackSourceForOperand(this, 3);
        Self::BuildCall(
            this,
            convert_receiver_mode::kNullOrUndefined,
            initializer_list::<*mut Node> {
                __begin_: &[callee, receiver, arg0, arg1, Self::feedback_vector_node(this)] as *const [*mut Node; 5]
                    as *const *mut Node,
                __size_: 5,
            },
            feedback,
        );
    }

    pub unsafe fn VisitCallWithSpread(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let callee = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let receiver = BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1);
        let receiver_node = BytecodeGraphBuilder_Environment::LookupRegister(Self::environment(this), receiver);
        let reg_count = BytecodeArrayIterator::GetRegisterCountOperand(Self::bytecode_iterator(this), 2) as usize;
        let first_arg = Register::new(receiver.index().wrapping_add(1));
        let arg_count = (reg_count as i32).wrapping_sub(1);
        let args = Self::GetCallArgumentsFromRegisters(this, callee, receiver_node, first_arg, arg_count);
        let feedback = Self::CreateFeedbackSourceForOperand(this, 3);
        let frequency = Self::ComputeCallFrequency(this, feedback);
        let speculation_mode = Self::GetSpeculationMode(this, feedback);
        let op = JSOperatorBuilder::CallWithSpread(
            Self::javascript(this),
            JSCallOrConstructNode::ArityForArgc(arg_count) as u32,
            &raw const frequency,
            &raw const feedback,
            speculation_mode,
            call_feedback_relation::kTarget,
        );
        let node = Self::MakeNode(this, op, JSCallOrConstructNode::ArityForArgc(arg_count), args, false);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitCallJSRuntime(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let callee = Self::BuildLoadNativeContextField(
            this,
            BytecodeArrayIterator::GetNativeContextIndexOperand(Self::bytecode_iterator(this), 0) as i32,
        );
        let first_reg = BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1);
        let reg_count = BytecodeArrayIterator::GetRegisterCountOperand(Self::bytecode_iterator(this), 2) as usize;
        let arg_count = reg_count as i32;
        let arity = JSCallOrConstructNode::ArityForArgc(arg_count);
        let call = JSOperatorBuilder::Call(
            Self::javascript(this),
            arity as usize,
            &CallFrequency::new(),
            &FeedbackSource::new(),
            convert_receiver_mode::kAny,
            speculation_mode::kDisallowSpeculation,
            call_feedback_relation::kUnrelated,
        );
        let call_args =
            Self::ProcessCallVarArgs(this, convert_receiver_mode::kNullOrUndefined, callee, first_reg, arg_count);
        let value = Self::MakeNode(this, call, arity, call_args, false);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            value,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn ProcessCallRuntimeArguments(
        this: *mut Self,
        call_runtime_op: *const Operator,
        receiver: Register,
        reg_count: usize,
    ) -> *mut Node {
        let arg_count = reg_count as i32;
        // arity is args.
        let arity = arg_count;
        let all = Zone::internal_AllocateArray_usize_115_76b27::<*mut Node>(Self::local_zone(this), arity as usize);
        let first_arg_index = receiver.index();
        for i in 0..reg_count as i32 {
            *all.offset(i as isize) = BytecodeGraphBuilder_Environment::LookupRegister(
                Self::environment(this),
                Register::new(first_arg_index.wrapping_add(i)),
            );
        }
        let value = Self::MakeNode(this, call_runtime_op, arity, all, false);
        value
    }

    pub unsafe fn VisitCallRuntime(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let function_id = BytecodeArrayIterator::GetRuntimeIdOperand(Self::bytecode_iterator(this), 0);
        let receiver = BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1);
        let reg_count = BytecodeArrayIterator::GetRegisterCountOperand(Self::bytecode_iterator(this), 2) as usize;
        // Handle %ObserveNode here (rather than in JSIntrinsicLowering) to observe
        // the node as early as possible.
        if function_id == Runtime::kObserveNode {
            let value = BytecodeGraphBuilder_Environment::LookupRegister(Self::environment(this), receiver);
            (*this).observe_node_info_.StartObserving(value);
            BytecodeGraphBuilder_Environment::BindAccumulator(
                Self::environment(this),
                value,
                BytecodeGraphBuilder_Environment::kDontAttachFrameState,
            );
        } else {
            // Create node to perform the runtime call.
            let call = JSOperatorBuilder::CallRuntime_usize(
                Self::javascript(this),
                function_id,
                reg_count,
                <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
            );
            let value = Self::ProcessCallRuntimeArguments(this, call, receiver, reg_count);
            BytecodeGraphBuilder_Environment::BindAccumulator(
                Self::environment(this),
                value,
                BytecodeGraphBuilder_Environment::kAttachFrameState,
            );
            // Connect to the end if {function_id} is non-returning.
            if Runtime::IsNonReturning(function_id) {
                // TODO(7099): Investigate if we need LoopExit node here.
                let control = Self::NewNode(this, CommonOperatorBuilder::Throw(Self::common(this)), false);
                Self::MergeControlToLeaveFunction(this, control);
            }
        }
    }

    pub unsafe fn VisitCallRuntimeForPair(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let functionId = BytecodeArrayIterator::GetRuntimeIdOperand(Self::bytecode_iterator(this), 0);
        let receiver = BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1);
        let reg_count = BytecodeArrayIterator::GetRegisterCountOperand(Self::bytecode_iterator(this), 2) as usize;
        let first_return = BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 3);
        // Create node to perform the runtime call.
        let call = JSOperatorBuilder::CallRuntime_usize(
            Self::javascript(this),
            functionId,
            reg_count,
            <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
        );
        let return_pair = Self::ProcessCallRuntimeArguments(this, call, receiver, reg_count);
        BytecodeGraphBuilder_Environment::BindRegistersToProjections(
            Self::environment(this),
            first_return,
            return_pair,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn GetConstructArgumentsFromRegister(
        this: *mut Self,
        target: *mut Node,
        new_target: *mut Node,
        first_arg: Register,
        arg_count: i32,
    ) -> *const *mut Node {
        let arity = JSCallOrConstructNode::ArityForArgc(arg_count);
        let all = Zone::internal_AllocateArray_usize_115_76b27::<*mut Node>(Self::local_zone(this), arity as usize);
        let mut cursor: i32 = 0;
        let v_1 = cursor;
        cursor = v_1.wrapping_add(1);
        *all.offset(v_1 as isize) = target;
        let v_2 = cursor;
        cursor = v_2.wrapping_add(1);
        *all.offset(v_2 as isize) = new_target;
        // The function arguments are in consecutive registers.
        let arg_base = first_arg.index();
        for i in 0..arg_count {
            *all.offset({
                let v_3 = cursor;
                cursor = v_3.wrapping_add(1);
                v_3
            } as isize) = BytecodeGraphBuilder_Environment::LookupRegister(
                Self::environment(this),
                Register::new(arg_base.wrapping_add(i)),
            );
        }
        let v_4 = cursor;
        cursor = v_4.wrapping_add(1);
        *all.offset(v_4 as isize) = Self::feedback_vector_node(this);
        all
    }

    pub unsafe fn VisitConstruct(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let callee_reg = BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0);
        let first_reg = BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1);
        let reg_count = BytecodeArrayIterator::GetRegisterCountOperand(Self::bytecode_iterator(this), 2) as usize;
        let feedback = Self::CreateFeedbackSourceForOperand(this, 3);
        let new_target = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let callee = BytecodeGraphBuilder_Environment::LookupRegister(Self::environment(this), callee_reg);
        let frequency = Self::ComputeCallFrequency(this, feedback);
        let arg_count = reg_count as u32;
        let arity = JSCallOrConstructNode::ArityForArgc(arg_count as i32) as u32;
        let op = JSOperatorBuilder::Construct(Self::javascript(this), arity, &raw const frequency, &raw const feedback);
        let args = Self::GetConstructArgumentsFromRegister(this, callee, new_target, first_reg, arg_count as i32);
        let lowering = Self::TryBuildSimplifiedConstruct(this, op, args, arg_count as i32, feedback.slot);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::MakeNode(this, op, arity as i32, args, false)
        };
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitConstructWithSpread(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let callee_reg = BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0);
        let first_reg = BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1);
        let reg_count = BytecodeArrayIterator::GetRegisterCountOperand(Self::bytecode_iterator(this), 2) as usize;
        let feedback = Self::CreateFeedbackSourceForOperand(this, 3);
        let new_target = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let callee = BytecodeGraphBuilder_Environment::LookupRegister(Self::environment(this), callee_reg);
        let frequency = Self::ComputeCallFrequency(this, feedback);
        let arg_count = reg_count as u32;
        let arity = JSCallOrConstructNode::ArityForArgc(arg_count as i32) as u32;
        let op = JSOperatorBuilder::ConstructWithSpread(
            Self::javascript(this),
            arity,
            &raw const frequency,
            &raw const feedback,
        );
        let args = Self::GetConstructArgumentsFromRegister(this, callee, new_target, first_reg, arg_count as i32);
        let lowering = Self::TryBuildSimplifiedConstruct(this, op, args, arg_count as i32, feedback.slot);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::MakeNode(this, op, arity as i32, args, false)
        };
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitConstructForwardAllArgs(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let callee_reg = BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0);
        let feedback = Self::CreateFeedbackSourceForOperand(this, 1);
        let new_target = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let callee = BytecodeGraphBuilder_Environment::LookupRegister(Self::environment(this), callee_reg);
        let frequency = Self::ComputeCallFrequency(this, feedback);
        // Use 0 as a fake argument count.
        //
        // This op will be later reduced to either a builtin call (in the case of not
        // being inlined) or a normal JSConstruct with the inlined arguments
        // forwarded.
        let arg_count: i32 = 0;
        let arity: i32 = 3;
        let construct_args =
            Zone::internal_AllocateArray_usize_115_76b27::<*mut Node>(Self::local_zone(this), arity as usize);
        let mut cursor: i32 = 0;
        let v_1 = cursor;
        cursor = v_1.wrapping_add(1);
        *construct_args.offset(v_1 as isize) = callee;
        let v_2 = cursor;
        cursor = v_2.wrapping_add(1);
        *construct_args.offset(v_2 as isize) = new_target;
        let v_3 = cursor;
        cursor = v_3.wrapping_add(1);
        *construct_args.offset(v_3 as isize) = Self::feedback_vector_node(this);
        let op = JSOperatorBuilder::ConstructForwardAllArgs(
            Self::javascript(this),
            &raw const frequency,
            &raw const feedback,
        );
        let lowering = Self::TryBuildSimplifiedConstruct(this, op, construct_args, arg_count, feedback.slot);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::MakeNode(this, op, arity, construct_args, false)
        };
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitInvokeIntrinsic(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let functionId = BytecodeArrayIterator::GetIntrinsicIdOperand(Self::bytecode_iterator(this), 0);
        let receiver = BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1);
        let reg_count = BytecodeArrayIterator::GetRegisterCountOperand(Self::bytecode_iterator(this), 2) as usize;
        // Create node to perform the runtime call. Turbofan will take care of the
        // lowering.
        let call = JSOperatorBuilder::CallRuntime_usize(
            Self::javascript(this),
            functionId,
            reg_count,
            <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
        );
        let value = Self::ProcessCallRuntimeArguments(this, call, receiver, reg_count);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            value,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitThrow(this: *mut Self) {
        Self::BuildLoopExitsForFunctionExit(
            this,
            BytecodeAnalysis::GetInLivenessFor(
                Self::bytecode_analysis(this),
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            ),
        );
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let call = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            JSOperatorBuilder::CallRuntime(Self::javascript(this), Runtime::kThrow),
            value,
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            call,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
        let control = Self::NewNode(this, CommonOperatorBuilder::Throw(Self::common(this)), false);
        Self::MergeControlToLeaveFunction(this, control);
    }

    pub unsafe fn VisitAbort(this: *mut Self) {
        Self::BuildLoopExitsForFunctionExit(
            this,
            BytecodeAnalysis::GetInLivenessFor(
                Self::bytecode_analysis(this),
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            ),
        );
        let reason = BytecodeArrayIterator::GetAbortReasonOperand(Self::bytecode_iterator(this), 0);
        Self::NewNode(this, SimplifiedOperatorBuilder::RuntimeAbort(Self::simplified(this), reason), false);
        let control = Self::NewNode(this, CommonOperatorBuilder::Throw(Self::common(this)), false);
        Self::MergeControlToLeaveFunction(this, control);
    }

    pub unsafe fn VisitReThrow(this: *mut Self) {
        Self::BuildLoopExitsForFunctionExit(
            this,
            BytecodeAnalysis::GetInLivenessFor(
                Self::bytecode_analysis(this),
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            ),
        );
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let rethrow = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            JSOperatorBuilder::CallRuntime(Self::javascript(this), Runtime::kReThrow),
            value,
        );
        BytecodeGraphBuilder_Environment::RecordAfterState(
            Self::environment(this),
            rethrow,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
        let control = Self::NewNode(this, CommonOperatorBuilder::Throw(Self::common(this)), false);
        Self::MergeControlToLeaveFunction(this, control);
    }

    pub unsafe fn BuildHoleCheckAndThrow(
        this: *mut Self,
        condition: *mut Node,
        runtime_id: Runtime_FunctionId,
        name: *mut Node,
    ) {
        let accumulator = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        Self::NewBranch(this, condition, branch_hint::kFalse);
        {
            let _sub_environment = rt::scoped(BytecodeGraphBuilder_SubEnvironment::new(this));
            Self::NewIfTrue(this);
            Self::BuildLoopExitsForFunctionExit(
                this,
                BytecodeAnalysis::GetInLivenessFor(
                    Self::bytecode_analysis(this),
                    BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
                ),
            );
            let op = JSOperatorBuilder::CallRuntime(Self::javascript(this), runtime_id);
            let node: *mut Node = if runtime_id == Runtime::kThrowAccessedUninitializedVariable {
                Self::NewNode_Operator_ptr_Node_ptr_131(this, op, name)
            } else {
                Self::NewNode(this, op, false)
            };
            BytecodeGraphBuilder_Environment::RecordAfterState(
                Self::environment(this),
                node,
                BytecodeGraphBuilder_Environment::kAttachFrameState,
            );
            let control = Self::NewNode(this, CommonOperatorBuilder::Throw(Self::common(this)), false);
            Self::MergeControlToLeaveFunction(this, control);
        }
        Self::NewIfFalse(this);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            accumulator,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitThrowReferenceErrorIfTdzHole(this: *mut Self) {
        let accumulator = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let check_for_hole = Self::NewNode_Operator_ptr_Node_ptr_T_131::<Hole>(
            this,
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            accumulator,
            JSGraph::TdzHoleConstant(Self::jsgraph(this)),
        );
        let name = JSGraph::ConstantNoHole_ObjectRef(
            Self::jsgraph(this),
            Self::MakeRefForConstantPoolOperand_Object(this, 0),
            Self::broker(this),
        );
        Self::BuildHoleCheckAndThrow(this, check_for_hole, Runtime::kThrowAccessedUninitializedVariable, name);
    }

    pub unsafe fn VisitThrowSuperNotCalledIfTdzHole(this: *mut Self) {
        let accumulator = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let check_for_hole = Self::NewNode_Operator_ptr_Node_ptr_T_131::<Hole>(
            this,
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            accumulator,
            JSGraph::TdzHoleConstant(Self::jsgraph(this)),
        );
        Self::BuildHoleCheckAndThrow(this, check_for_hole, Runtime::kThrowSuperNotCalled, std::ptr::null_mut::<Node>());
    }

    pub unsafe fn VisitThrowSuperAlreadyCalledIfNotTdzHole(this: *mut Self) {
        let accumulator = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let check_for_hole = Self::NewNode_Operator_ptr_Node_ptr_T_131::<Hole>(
            this,
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            accumulator,
            JSGraph::TdzHoleConstant(Self::jsgraph(this)),
        );
        let check_for_not_hole = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            SimplifiedOperatorBuilder::BooleanNot(Self::simplified(this)),
            check_for_hole,
        );
        Self::BuildHoleCheckAndThrow(
            this,
            check_for_not_hole,
            Runtime::kThrowSuperAlreadyCalledError,
            std::ptr::null_mut::<Node>(),
        );
    }

    pub unsafe fn VisitThrowIfNotSuperConstructor(this: *mut Self) {
        let mut constructor = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let check_is_constructor = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            SimplifiedOperatorBuilder::ObjectIsConstructor(Self::simplified(this)),
            constructor,
        );
        Self::NewBranch(this, check_is_constructor, branch_hint::kTrue);
        {
            let _sub_environment = rt::scoped(BytecodeGraphBuilder_SubEnvironment::new(this));
            Self::NewIfFalse(this);
            Self::BuildLoopExitsForFunctionExit(
                this,
                BytecodeAnalysis::GetInLivenessFor(
                    Self::bytecode_analysis(this),
                    BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
                ),
            );
            let node = Self::NewNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_131(
                this,
                JSOperatorBuilder::CallRuntime(Self::javascript(this), Runtime::kThrowNotSuperConstructor),
                constructor,
                Self::GetFunctionClosure(this),
            );
            BytecodeGraphBuilder_Environment::RecordAfterState(
                Self::environment(this),
                node,
                BytecodeGraphBuilder_Environment::kAttachFrameState,
            );
            let control = Self::NewNode(this, CommonOperatorBuilder::Throw(Self::common(this)), false);
            Self::MergeControlToLeaveFunction(this, control);
        }
        Self::NewIfTrue(this);
        constructor = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            CommonOperatorBuilder::TypeGuard(Self::common(this), Type::Callable()),
            constructor,
        );
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
            constructor,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn BuildUnaryOpWithEmbeddedFeedback(this: *mut Self, op: *const Operator) {
        Self::PrepareEagerCheckpoint(this);
        let operand = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let lowering = Self::TryBuildSimplifiedUnaryOp(this, op, operand);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::NewNode_Operator_ptr_Node_ptr_131(this, op, operand)
        };
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn BuildBinaryOpWithEmbeddedFeedback(this: *mut Self, op: *const Operator) {
        Self::PrepareEagerCheckpoint(this);
        let left = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let right = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let lowering = Self::TryBuildSimplifiedBinaryOp(this, op, left, right);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::NewNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_131(this, op, left, right)
        };
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    /// Helper function to create for-in mode from the recorded type feedback.
    pub unsafe fn GetForInMode(this: *mut Self, slot: FeedbackSlot) -> ForInMode {
        rt::local!(source, FeedbackSource);
        FeedbackSource::ctor(source, Self::feedback_vector(this), slot);
        match JSHeapBroker::GetFeedbackForForIn(Self::broker(this), source) {
            for_in_hint::kNone | for_in_hint::kEnumCacheKeysAndIndices => {
                return for_in_mode::kUseEnumCacheKeysAndIndices;
            }
            for_in_hint::kEnumCacheKeys => return for_in_mode::kUseEnumCacheKeys,
            for_in_hint::kAny => return for_in_mode::kGeneric,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Helper function to compute call frequency from the recorded type
    /// feedback. Returns unknown if invocation count is unknown. Returns 0 if
    /// feedback is insufficient.
    pub unsafe fn ComputeCallFrequency(this: *const Self, source: FeedbackSource) -> CallFrequency {
        if (*this).invocation_frequency_.IsUnknown() {
            return CallFrequency::new();
        }
        let feedback = JSHeapBroker::GetFeedbackForCall(Self::broker(this), &raw const source);
        let feedback_frequency: f32 = if (*feedback).IsInsufficient() {
            0.0
        } else {
            CallFeedback::frequency(ProcessedFeedback::AsCall(feedback))
        };
        if feedback_frequency == 0.0 {
            // Prevent multiplying zero and infinity.
            CallFrequency::new_f32(0.0)
        } else {
            CallFrequency::new_f32(feedback_frequency * (*this).invocation_frequency_.value())
        }
    }

    /// Helper function to extract the speculation mode from the recorded type
    /// feedback. Returns kDisallowSpeculation if feedback is insufficient.
    pub unsafe fn GetSpeculationMode(this: *const Self, source: FeedbackSource) -> SpeculationMode {
        let feedback = JSHeapBroker::GetFeedbackForCall(Self::broker(this), &raw const source);
        if (*feedback).IsInsufficient() {
            speculation_mode::kDisallowSpeculation
        } else {
            CallFeedback::speculation_mode(ProcessedFeedback::AsCall(feedback))
        }
    }

    /// Helper function to determine the call feedback relation from the recorded
    /// type feedback. Returns kUnrelated if feedback is insufficient.
    pub unsafe fn ComputeCallFeedbackRelation(this: *const Self, source: FeedbackSource) -> CallFeedbackRelation {
        let feedback = JSHeapBroker::GetFeedbackForCall(Self::broker(this), &raw const source);
        if (*feedback).IsInsufficient() {
            return call_feedback_relation::kUnrelated;
        }
        let call_feedback_content = CallFeedback::call_feedback_content(ProcessedFeedback::AsCall(feedback));
        if call_feedback_content == call_feedback_content::kTarget {
            call_feedback_relation::kTarget
        } else {
            call_feedback_relation::kReceiver
        }
    }

    pub unsafe fn VisitBitwiseNot(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildUnaryOpWithEmbeddedFeedback(this, JSOperatorBuilder::BitwiseNot(Self::javascript(this), hint));
    }

    pub unsafe fn VisitDec(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildUnaryOpWithEmbeddedFeedback(this, JSOperatorBuilder::Decrement(Self::javascript(this), hint));
    }

    pub unsafe fn VisitInc(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildUnaryOpWithEmbeddedFeedback(this, JSOperatorBuilder::Increment(Self::javascript(this), hint));
    }

    pub unsafe fn VisitNegate(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildUnaryOpWithEmbeddedFeedback(this, JSOperatorBuilder::Negate(Self::javascript(this), hint));
    }

    pub unsafe fn VisitAdd(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinaryOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::Add_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitAdd_StringConstant_Internalize(this: *mut Self) {
        let left = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let right = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let slot = JSGraph::SmiConstant(
            Self::jsgraph(this),
            BytecodeArrayIterator::GetSlotOperand(Self::bytecode_iterator(this), Self::kBinaryOperationHintIndex)
                .ToInt(),
        );
        let flags = BytecodeArrayIterator::GetFlag8Operand(Self::bytecode_iterator(this), 2) as u8;
        rt::check!(flags == add_string_constant_and_internalize_variant::kLhsIsStringConstant || flags == add_string_constant_and_internalize_variant::kRhsIsStringConstant, V8_Fatal, c"flags == static_cast<uint8_t>(ASVariant::kLhsIsStringConstant) || flags == static_cast<uint8_t>(ASVariant::kRhsIsStringConstant)");
        let as_variant = flags;
        // Lowered by js-intrinsic-lowering to call a builtin.
        let target: Runtime_FunctionId =
            if as_variant == add_string_constant_and_internalize_variant::kLhsIsStringConstant {
                Runtime::kInlineAddLhsIsStringConstantInternalize
            } else {
                Runtime::kInlineAddRhsIsStringConstantInternalize
            };
        let op = JSOperatorBuilder::CallRuntime(Self::javascript(this), target);
        let node =
            Self::NewNode_Node_ptr_Node_ptr_Node_ptr(this, op, left, right, slot, Self::feedback_vector_node(this));
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitSub(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinaryOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::Subtract_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitMul(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinaryOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::Multiply_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitDiv(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinaryOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::Divide_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitMod(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinaryOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::Modulus_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitExp(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinaryOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::Exponentiate_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitBitwiseOr(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinaryOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::BitwiseOr_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitBitwiseXor(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinaryOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::BitwiseXor_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitBitwiseAnd(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinaryOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::BitwiseAnd_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitShiftLeft(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinaryOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::ShiftLeft_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitShiftRight(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinaryOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::ShiftRight_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitShiftRightLogical(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinaryOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::ShiftRightLogical_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn BuildBinarySmiOpWithEmbeddedFeedback(this: *mut Self, op: *const Operator) {
        Self::PrepareEagerCheckpoint(this);
        let left = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let right = JSGraph::ConstantNoHole(
            Self::jsgraph(this),
            BytecodeArrayIterator::GetImmediateOperand(Self::bytecode_iterator(this), 0) as f64,
        );
        let lowering = Self::TryBuildSimplifiedBinaryOp(this, op, left, right);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::NewNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_131(this, op, left, right)
        };
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitAddSmi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinarySmiOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::Add_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitSubSmi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinarySmiOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::Subtract_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitMulSmi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinarySmiOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::Multiply_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitDivSmi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinarySmiOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::Divide_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitModSmi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinarySmiOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::Modulus_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitExpSmi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinarySmiOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::Exponentiate_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitBitwiseOrSmi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinarySmiOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::BitwiseOr_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitBitwiseXorSmi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinarySmiOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::BitwiseXor_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitBitwiseAndSmi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinarySmiOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::BitwiseAnd_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitShiftLeftSmi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinarySmiOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::ShiftLeft_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitShiftRightSmi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinarySmiOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::ShiftRight_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitShiftRightLogicalSmi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_BinaryOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildBinarySmiOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::ShiftRightLogical_BinaryOperationHint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn VisitLogicalNot(this: *mut Self) {
        let value = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let node = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            SimplifiedOperatorBuilder::BooleanNot(Self::simplified(this)),
            value,
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitToBooleanLogicalNot(this: *mut Self) {
        let value = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            SimplifiedOperatorBuilder::ToBoolean(Self::simplified(this)),
            BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this)),
        );
        let node = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            SimplifiedOperatorBuilder::BooleanNot(Self::simplified(this)),
            value,
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitTypeOf(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let operand = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let slot = BytecodeArrayIterator::GetSlotOperand(Self::bytecode_iterator(this), 0);
        let lowering = Self::TryBuildSimplifiedTypeOf(
            this,
            SimplifiedOperatorBuilder::TypeOf(Self::simplified(this)),
            operand,
            slot,
        );
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::NewNode_Operator_ptr_Node_ptr_131(
                this,
                SimplifiedOperatorBuilder::TypeOf(Self::simplified(this)),
                BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this)),
            )
        };
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn BuildDelete(this: *mut Self, language_mode: LanguageMode) {
        Self::PrepareEagerCheckpoint(this);
        let key = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let object = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let mode = JSGraph::ConstantNoHole(Self::jsgraph(this), language_mode as i32 as f64);
        let node = Self::NewNode_Node_ptr_Node_ptr(
            this,
            JSOperatorBuilder::DeleteProperty(Self::javascript(this)),
            object,
            key,
            mode,
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitDeletePropertyStrict(this: *mut Self) { Self::BuildDelete(this, language_mode::kStrict); }

    pub unsafe fn VisitDeletePropertySloppy(this: *mut Self) { Self::BuildDelete(this, language_mode::kSloppy); }

    pub unsafe fn VisitGetSuperConstructor(this: *mut Self) {
        let node = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            JSOperatorBuilder::GetSuperConstructor(Self::javascript(this)),
            BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this)),
        );
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitFindNonDefaultConstructorOrConstruct(this: *mut Self) {
        let this_function = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let new_target = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1),
        );
        let node = Self::NewNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_131(
            this,
            JSOperatorBuilder::FindNonDefaultConstructorOrConstruct(Self::javascript(this)),
            this_function,
            new_target,
        );
        // The outputs of the JSFindNonDefaultConstructor node are [boolean_thing,
        // object_thing]. In some cases we reduce it to JSCreate, which has only one
        // output, [object_thing], and we also fix the poke location in that case.
        // Here we hard-wire the FrameState for [boolean_thing] to be `true`, which is
        // the correct value in the case where JSFindNonDefaultConstructor is reduced
        // to JSCreate.
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 2),
            JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr(),
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
        BytecodeGraphBuilder_Environment::BindRegistersToProjections(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 2),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn BuildCompareOp(this: *mut Self, op: *const Operator) {
        Self::PrepareEagerCheckpoint(this);
        let left = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let right = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let slot = BytecodeArrayIterator::GetSlotOperand(Self::bytecode_iterator(this), 1);
        let lowering = Self::TryBuildSimplifiedBinaryOp_FeedbackSlot(this, op, left, right, slot);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::NewNode_Node_ptr_Node_ptr(this, op, left, right, Self::feedback_vector_node(this))
        };
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn BuildCompareOpWithEmbeddedFeedback(this: *mut Self, op: *const Operator) {
        Self::PrepareEagerCheckpoint(this);
        let left = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let right = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let lowering = Self::TryBuildSimplifiedBinaryOp(this, op, left, right);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::NewNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_131(this, op, left, right)
        };
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitTestEqual(this: *mut Self) {
        let type_hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_CompareOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildCompareOpWithEmbeddedFeedback(this, JSOperatorBuilder::Equal(Self::javascript(this), type_hint));
    }

    pub unsafe fn VisitTestEqualStrict(this: *mut Self) {
        // read feedback from bytecode array directly
        let type_hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_CompareOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildCompareOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::StrictEqual(Self::javascript(this), type_hint),
        );
    }

    pub unsafe fn VisitTestLessThan(this: *mut Self) {
        let type_hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_CompareOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildCompareOpWithEmbeddedFeedback(this, JSOperatorBuilder::LessThan(Self::javascript(this), type_hint));
    }

    pub unsafe fn VisitTestGreaterThan(this: *mut Self) {
        let type_hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_CompareOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildCompareOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::GreaterThan(Self::javascript(this), type_hint),
        );
    }

    pub unsafe fn VisitTestLessThanOrEqual(this: *mut Self) {
        let type_hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_CompareOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildCompareOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::LessThanOrEqual(Self::javascript(this), type_hint),
        );
    }

    pub unsafe fn VisitTestGreaterThanOrEqual(this: *mut Self) {
        let type_hint =
            BytecodeArrayIterator::GetEmbeddedOperationHint_CompareOperationFeedback(Self::bytecode_iterator(this));
        Self::BuildCompareOpWithEmbeddedFeedback(
            this,
            JSOperatorBuilder::GreaterThanOrEqual(Self::javascript(this), type_hint),
        );
    }

    pub unsafe fn VisitTestReferenceEqual(this: *mut Self) {
        let left = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let right = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let result = Self::NewNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_131(
            this,
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            left,
            right,
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            result,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitTestIn(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let object = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let key = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let feedback = Self::CreateFeedbackSourceForOperand(this, 1);
        let op = JSOperatorBuilder::HasProperty(Self::javascript(this), &raw const feedback);
        let node = Self::NewNode_Node_ptr_Node_ptr(this, op, object, key, Self::feedback_vector_node(this));
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitTestInstanceOf(this: *mut Self) {
        let feedback = Self::CreateFeedbackSource_FeedbackSlot(
            this,
            BytecodeArrayIterator::GetSlotOperand(Self::bytecode_iterator(this), Self::kCompareOperationHintIndex),
        );
        Self::BuildCompareOp(this, JSOperatorBuilder::InstanceOf(Self::javascript(this), &raw const feedback));
    }

    pub unsafe fn VisitTestUndetectable(this: *mut Self) {
        let object = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let node = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            SimplifiedOperatorBuilder::ObjectIsUndetectable(JSGraph::simplified(Self::jsgraph(this))),
            object,
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitTestNull(this: *mut Self) {
        let object = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let result = Self::NewNode_Operator_ptr_Node_ptr_T_131::<Null>(
            this,
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            object,
            JSGraph::NullConstant(Self::jsgraph(this)),
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            result,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitTestUndefined(this: *mut Self) {
        let object = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let result = Self::NewNode_Operator_ptr_Node_ptr_T_131::<Undefined>(
            this,
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            object,
            JSGraph::UndefinedConstant(Self::jsgraph(this)),
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            result,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitTestTypeOf(this: *mut Self) {
        let object = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let literal_flag =
            TestTypeOfFlags::Decode(BytecodeArrayIterator::GetFlag8Operand(Self::bytecode_iterator(this), 0) as u8);
        let mut result = std::ptr::null_mut::<Node>();
        match literal_flag {
            test_type_of_flags_literal_flag::kNumber => {
                result = Self::NewNode_Operator_ptr_Node_ptr_131(
                    this,
                    SimplifiedOperatorBuilder::ObjectIsNumber(Self::simplified(this)),
                    object,
                );
            }
            test_type_of_flags_literal_flag::kString => {
                result = Self::NewNode_Operator_ptr_Node_ptr_131(
                    this,
                    SimplifiedOperatorBuilder::ObjectIsString(Self::simplified(this)),
                    object,
                );
            }
            test_type_of_flags_literal_flag::kSymbol => {
                result = Self::NewNode_Operator_ptr_Node_ptr_131(
                    this,
                    SimplifiedOperatorBuilder::ObjectIsSymbol(Self::simplified(this)),
                    object,
                );
            }
            test_type_of_flags_literal_flag::kBigInt => {
                result = Self::NewNode_Operator_ptr_Node_ptr_131(
                    this,
                    SimplifiedOperatorBuilder::ObjectIsBigInt(Self::simplified(this)),
                    object,
                );
            }
            test_type_of_flags_literal_flag::kBoolean => {
                result = Self::NewNode_TNode_True_Node_ptr(
                    this,
                    CommonOperatorBuilder::Select(
                        Self::common(this),
                        machine_representation::kTagged,
                        branch_hint::kNone,
                        branch_semantics::kUnspecified,
                    ),
                    Self::NewNode_Operator_ptr_Node_ptr_T_131::<True>(
                        this,
                        SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                        object,
                        JSGraph::TrueConstant(Self::jsgraph(this)),
                    ),
                    JSGraph::TrueConstant(Self::jsgraph(this)),
                    Self::NewNode_Operator_ptr_Node_ptr_T_131::<False>(
                        this,
                        SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                        object,
                        JSGraph::FalseConstant(Self::jsgraph(this)),
                    ),
                );
            }
            test_type_of_flags_literal_flag::kUndefined => {
                result = TFGraph::NewNode_Operator_ptr_Node_ptr_T_Node_ptr_70::<False>(
                    Self::graph(this),
                    CommonOperatorBuilder::Select(
                        Self::common(this),
                        machine_representation::kTagged,
                        branch_hint::kNone,
                        branch_semantics::kUnspecified,
                    ),
                    TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<Null>(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                        object,
                        JSGraph::NullConstant(Self::jsgraph(this)),
                    ),
                    JSGraph::FalseConstant(Self::jsgraph(this)),
                    TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::ObjectIsUndetectable(Self::simplified(this)),
                        object,
                    ),
                );
            }
            test_type_of_flags_literal_flag::kFunction => {
                result = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ObjectIsDetectableCallable(Self::simplified(this)),
                    object,
                );
            }
            test_type_of_flags_literal_flag::kObject => {
                result = TFGraph::NewNode_Operator_ptr_Node_ptr_T_Node_ptr_70::<True>(
                    Self::graph(this),
                    CommonOperatorBuilder::Select(
                        Self::common(this),
                        machine_representation::kTagged,
                        branch_hint::kNone,
                        branch_semantics::kUnspecified,
                    ),
                    TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::ObjectIsNonCallable(Self::simplified(this)),
                        object,
                    ),
                    JSGraph::TrueConstant(Self::jsgraph(this)),
                    TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<Null>(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                        object,
                        JSGraph::NullConstant(Self::jsgraph(this)),
                    ),
                );
            }
            test_type_of_flags_literal_flag::kOther => {
                // Should never be emitted.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            result,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn BuildCastOperator(this: *mut Self, js_op: *const Operator) {
        let value = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            js_op,
            BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this)),
        );
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
            value,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitToName(this: *mut Self) {
        let value = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            JSOperatorBuilder::ToName(Self::javascript(this)),
            BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this)),
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            value,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitToObject(this: *mut Self) {
        Self::BuildCastOperator(
            this,
            JSOperatorBuilder::ToObject_ToObjectMode(Self::javascript(this), to_object_mode::kForInOrWith),
        );
    }

    pub unsafe fn VisitToString(this: *mut Self) {
        let value = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            JSOperatorBuilder::ToString(Self::javascript(this)),
            BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this)),
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            value,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitToBoolean(this: *mut Self) {
        let value = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            SimplifiedOperatorBuilder::ToBoolean(Self::simplified(this)),
            BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this)),
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            value,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitToNumber(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let object = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let slot = BytecodeArrayIterator::GetSlotOperand(Self::bytecode_iterator(this), 0);
        let lowering = Self::TryBuildSimplifiedToNumber(this, object, slot);
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::NewNode_Operator_ptr_Node_ptr_131(this, JSOperatorBuilder::ToNumber(Self::javascript(this)), object)
        };
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitToNumeric(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let object = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        // If we have some kind of Number feedback, we do the same lowering as for
        // ToNumber.
        let slot = BytecodeArrayIterator::GetSlotOperand(Self::bytecode_iterator(this), 0);
        let lowering = Self::TryBuildSimplifiedToNumber(this, object, slot);
        let node: *mut Node = if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const lowering) {
            JSTypeHintLowering_LoweringResult::value(&raw const lowering)
        } else {
            Self::NewNode_Operator_ptr_Node_ptr_131(this, JSOperatorBuilder::ToNumeric(Self::javascript(this)), object)
        };
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitJump(this: *mut Self) { Self::BuildJump(this); }

    pub unsafe fn VisitJumpConstant(this: *mut Self) { Self::BuildJump(this); }

    pub unsafe fn VisitJumpIfTrue(this: *mut Self) { Self::BuildJumpIfTrue(this); }

    pub unsafe fn VisitJumpIfTrueConstant(this: *mut Self) { Self::BuildJumpIfTrue(this); }

    pub unsafe fn VisitJumpIfFalse(this: *mut Self) { Self::BuildJumpIfFalse(this); }

    pub unsafe fn VisitJumpIfFalseConstant(this: *mut Self) { Self::BuildJumpIfFalse(this); }

    pub unsafe fn VisitJumpIfToBooleanTrue(this: *mut Self) { Self::BuildJumpIfToBooleanTrue(this); }

    pub unsafe fn VisitJumpIfToBooleanTrueConstant(this: *mut Self) { Self::BuildJumpIfToBooleanTrue(this); }

    pub unsafe fn VisitJumpIfToBooleanFalse(this: *mut Self) { Self::BuildJumpIfToBooleanFalse(this); }

    pub unsafe fn VisitJumpIfToBooleanFalseConstant(this: *mut Self) { Self::BuildJumpIfToBooleanFalse(this); }

    pub unsafe fn VisitJumpIfJSReceiver(this: *mut Self) { Self::BuildJumpIfJSReceiver(this); }

    pub unsafe fn VisitJumpIfJSReceiverConstant(this: *mut Self) { Self::BuildJumpIfJSReceiver(this); }

    pub unsafe fn VisitJumpIfForInDone(this: *mut Self) { Self::BuildJumpIfForInDone(this); }

    pub unsafe fn VisitJumpIfForInDoneConstant(this: *mut Self) { Self::BuildJumpIfForInDone(this); }

    pub unsafe fn VisitJumpIfNull(this: *mut Self) {
        Self::BuildJumpIfEqual(this, JSGraph::NullConstant(Self::jsgraph(this)).to_Node_ptr());
    }

    pub unsafe fn VisitJumpIfNullConstant(this: *mut Self) {
        Self::BuildJumpIfEqual(this, JSGraph::NullConstant(Self::jsgraph(this)).to_Node_ptr());
    }

    pub unsafe fn VisitJumpIfNotNull(this: *mut Self) {
        Self::BuildJumpIfNotEqual(this, JSGraph::NullConstant(Self::jsgraph(this)).to_Node_ptr());
    }

    pub unsafe fn VisitJumpIfNotNullConstant(this: *mut Self) {
        Self::BuildJumpIfNotEqual(this, JSGraph::NullConstant(Self::jsgraph(this)).to_Node_ptr());
    }

    pub unsafe fn VisitJumpIfUndefined(this: *mut Self) {
        Self::BuildJumpIfEqual(this, JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr());
    }

    pub unsafe fn VisitJumpIfUndefinedConstant(this: *mut Self) {
        Self::BuildJumpIfEqual(this, JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr());
    }

    pub unsafe fn VisitJumpIfNotUndefined(this: *mut Self) {
        Self::BuildJumpIfNotEqual(this, JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr());
    }

    pub unsafe fn VisitJumpIfNotUndefinedConstant(this: *mut Self) {
        Self::BuildJumpIfNotEqual(this, JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr());
    }

    pub unsafe fn VisitJumpIfUndefinedOrNull(this: *mut Self) {
        Self::BuildJumpIfEqual(this, JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr());
        Self::BuildJumpIfEqual(this, JSGraph::NullConstant(Self::jsgraph(this)).to_Node_ptr());
    }

    pub unsafe fn VisitJumpIfUndefinedOrNullConstant(this: *mut Self) {
        Self::BuildJumpIfEqual(this, JSGraph::UndefinedConstant(Self::jsgraph(this)).to_Node_ptr());
        Self::BuildJumpIfEqual(this, JSGraph::NullConstant(Self::jsgraph(this)).to_Node_ptr());
    }

    pub unsafe fn VisitJumpLoop(this: *mut Self) {
        Self::BuildIterationBodyStackCheck(this);
        Self::BuildJump(this);
    }

    pub unsafe fn BuildSwitchOnSmi(this: *mut Self, condition: *mut Node) {
        let offsets = BytecodeArrayIterator::GetJumpTableTargetOffsets(Self::bytecode_iterator(this));
        Self::NewSwitch(this, condition, JumpTableTargetOffsets::size(&raw const offsets).wrapping_add(1));
        let mut begin_1 = JumpTableTargetOffsets::begin(&raw const offsets);
        let end_1 = JumpTableTargetOffsets::end(&raw const offsets);
        while JumpTableTargetOffsets_iterator::op_ne(&raw mut begin_1, &raw const end_1) {
            {
                let entry = JumpTableTargetOffsets_iterator::op_deref(&raw mut begin_1);
                let _sub_environment = rt::scoped(BytecodeGraphBuilder_SubEnvironment::new(this));
                Self::NewIfValue(this, entry.case_value);
                Self::MergeIntoSuccessorEnvironment(this, entry.target_offset);
            }
            JumpTableTargetOffsets_iterator::op_inc(&raw mut begin_1);
        }
        Self::NewIfDefault(this);
    }

    pub unsafe fn VisitSwitchOnSmiNoFeedback(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let acc = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let acc_smi = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            SimplifiedOperatorBuilder::CheckSmi(Self::simplified(this), &FeedbackSource::new()),
            acc,
        );
        Self::BuildSwitchOnSmi(this, acc_smi);
    }

    pub unsafe fn VisitSetPendingMessage(this: *mut Self) {
        let previous_message = Self::NewNode(this, JSOperatorBuilder::LoadMessage(Self::javascript(this)), false);
        Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            JSOperatorBuilder::StoreMessage(Self::javascript(this)),
            BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this)),
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            previous_message,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    /// Helper for building a return (from an actual return or a suspend).
    pub unsafe fn BuildReturn(this: *mut Self, liveness: *const BytecodeLivenessState) {
        Self::BuildLoopExitsForFunctionExit(this, liveness);
        let pop_node = JSGraph::ZeroConstant(Self::jsgraph(this)).to_Node_ptr();
        let control = Self::NewNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_131(
            this,
            CommonOperatorBuilder::Return(Self::common(this), 1),
            pop_node,
            BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this)),
        );
        Self::MergeControlToLeaveFunction(this, control);
    }

    pub unsafe fn VisitReturn(this: *mut Self) {
        Self::BuildReturn(
            this,
            BytecodeAnalysis::GetInLivenessFor(
                Self::bytecode_analysis(this),
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            ),
        );
    }

    pub unsafe fn VisitDebugger(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let call = Self::NewNode(this, JSOperatorBuilder::Debugger(Self::javascript(this)), false);
        BytecodeGraphBuilder_Environment::RecordAfterState(
            Self::environment(this),
            call,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitDebugBreak0(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitDebugBreak1(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitDebugBreak2(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitDebugBreak3(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitDebugBreak4(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitDebugBreak5(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitDebugBreak6(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitDebugBreakExtraWide(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitDebugBreakWide(this: *mut Self) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitIncBlockCounter(this: *mut Self) {
        let closure = Self::GetFunctionClosure(this);
        let coverage_array_slot = JSGraph::ConstantNoHole(
            Self::jsgraph(this),
            BytecodeArrayIterator::GetCoverageSlotOperand(Self::bytecode_iterator(this), 0) as f64,
        );
        // Lowered by js-intrinsic-lowering to call Builtin::kIncBlockCounter.
        let op = JSOperatorBuilder::CallRuntime(Self::javascript(this), Runtime::kInlineIncBlockCounter);
        Self::NewNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_131(this, op, closure, coverage_array_slot);
    }

    pub unsafe fn VisitForInEnumerate(this: *mut Self) {
        let receiver = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let enumerator = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            JSOperatorBuilder::ForInEnumerate(Self::javascript(this)),
            receiver,
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            enumerator,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitForInPrepare(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let enumerator = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let slot = BytecodeArrayIterator::GetSlotOperand(Self::bytecode_iterator(this), 1);
        let lowering = Self::TryBuildSimplifiedForInPrepare(this, enumerator, slot);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let feedback = Self::CreateFeedbackSource_FeedbackSlot(this, slot);
        let node = Self::NewNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_131(
            this,
            JSOperatorBuilder::ForInPrepare(
                Self::javascript(this),
                Self::GetForInMode(this, slot),
                &raw const feedback,
            ),
            enumerator,
            Self::feedback_vector_node(this),
        );
        BytecodeGraphBuilder_Environment::BindRegistersToProjections(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
            node,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitForInNext(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let receiver = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let mut index = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1),
        );
        let catch_reg_pair_index = BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 2).index();
        let cache_type = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            Register::new(catch_reg_pair_index),
        );
        let cache_array = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            Register::new(catch_reg_pair_index.wrapping_add(1)),
        );
        // We need to rename the {index} here, as in case of OSR we lose the
        // information that the {index} is always a valid unsigned Smi value.
        index = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            CommonOperatorBuilder::TypeGuard(Self::common(this), Type::UnsignedSmall()),
            index,
        );
        let slot = BytecodeArrayIterator::GetSlotOperand(Self::bytecode_iterator(this), 3);
        let lowering = Self::TryBuildSimplifiedForInNext(this, receiver, cache_array, cache_type, index, slot);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let feedback = Self::CreateFeedbackSource_FeedbackSlot(this, slot);
        let node = Self::NewNode_Node_ptr_d821(
            this,
            JSOperatorBuilder::ForInNext(Self::javascript(this), Self::GetForInMode(this, slot), &raw const feedback),
            receiver,
            cache_array,
            cache_type,
            index,
            Self::feedback_vector_node(this),
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            node,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitForInStep(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let index_reg = BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0);
        let mut index = BytecodeGraphBuilder_Environment::LookupRegister(Self::environment(this), index_reg);
        index = Self::NewNode_Operator_ptr_Node_ptr_T_131::<internal_Union_e13b5<Smi, HeapNumber>>(
            this,
            SimplifiedOperatorBuilder::SpeculativeSmallIntegerAdd(
                Self::simplified(this),
                number_operation_hint::kSignedSmall,
            ),
            index,
            JSGraph::OneConstant(Self::jsgraph(this)),
        );
        BytecodeGraphBuilder_Environment::BindRegister(
            Self::environment(this),
            index_reg,
            index,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitForOfNext(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let iterator = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let next_method = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1),
        );
        let call_feedback = Self::CreateFeedbackSource(
            this,
            BytecodeArrayIterator::GetFeedbackSlotOperand(Self::bytecode_iterator(this), 2) as i32,
        );
        let feedback_vector = Self::feedback_vector_node(this);
        let result = Self::NewNode_Node_ptr_Node_ptr(
            this,
            JSOperatorBuilder::ForOfNext(Self::javascript(this), &raw const call_feedback),
            iterator,
            next_method,
            feedback_vector,
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            result,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitGetIterator(this: *mut Self) {
        Self::PrepareEagerCheckpoint(this);
        let receiver = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let load_feedback = Self::CreateFeedbackSourceForOperand(this, 1);
        let call_feedback = Self::CreateFeedbackSourceForOperand(this, 2);
        let op =
            JSOperatorBuilder::GetIterator(Self::javascript(this), &raw const load_feedback, &raw const call_feedback);
        let lowering = Self::TryBuildSimplifiedGetIterator(this, op, receiver, load_feedback.slot, call_feedback.slot);
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const lowering) {
            return;
        }
        let iterator = Self::NewNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_131(
            this,
            op,
            receiver,
            Self::feedback_vector_node(this),
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            iterator,
            BytecodeGraphBuilder_Environment::kAttachFrameState,
        );
    }

    pub unsafe fn VisitSuspendGenerator(this: *mut Self) {
        let generator = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let first_reg = BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1);
        // We assume we are storing a range starting from index 0.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, first_reg.index());
        rt::check!(_cmp, V8_Fatal, c"0 == first_reg.index()");
        let register_count = BytecodeArrayIterator::GetRegisterCountOperand(Self::bytecode_iterator(this), 2) as i32;
        let parameter_count_without_receiver =
            BytecodeArrayRef::parameter_count(&Self::bytecode_array(this)) as i32 - 1;
        let suspend_id = JSGraph::SmiConstant(
            Self::jsgraph(this),
            BytecodeArrayIterator::GetUnsignedImmediateOperand(Self::bytecode_iterator(this), 3) as i32,
        );
        // The offsets used by the bytecode iterator are relative to a different base
        // than what is used in the interpreter, hence the addition.
        let offset = JSGraph::ConstantNoHole(
            Self::jsgraph(this),
            BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this))
                .wrapping_add(BytecodeArray::kHeaderSize - kHeapObjectTag) as f64,
        );
        let liveness = BytecodeAnalysis::GetInLivenessFor(
            Self::bytecode_analysis(this),
            BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
        );
        // Maybe overallocate the value list since we don't know how many registers
        // are live.
        // TODO(leszeks): We could get this count from liveness rather than the
        // register list.
        let value_input_count: i32 = (3 + parameter_count_without_receiver).wrapping_add(register_count);
        let value_inputs = Zone::internal_AllocateArray_usize_115_76b27::<*mut Node>(
            Self::local_zone(this),
            value_input_count as usize,
        );
        *value_inputs.add(0) = generator;
        *value_inputs.add(1) = suspend_id;
        *value_inputs.add(2) = offset;
        let mut count_written: i32 = 0;
        // Store the parameters.
        for i in 0..parameter_count_without_receiver {
            *value_inputs.offset(3i32.wrapping_add({
                let v_1 = count_written;
                count_written = v_1.wrapping_add(1);
                v_1
            }) as isize) = BytecodeGraphBuilder_Environment::LookupRegister(
                Self::environment(this),
                BytecodeArrayIterator::GetParameter(Self::bytecode_iterator(this), i),
            );
        }
        // Store the registers.
        for i in 0..register_count {
            if liveness.is_null() || BytecodeLivenessState::RegisterIsLive(liveness, i) {
                let index_in_parameters_and_registers = parameter_count_without_receiver.wrapping_add(i);
                while count_written < index_in_parameters_and_registers {
                    *value_inputs.offset(3i32.wrapping_add({
                        let v_2 = count_written;
                        count_written += 1;
                        v_2
                    }) as isize) = JSGraph::OptimizedOutConstant(Self::jsgraph(this)).to_Node_ptr();
                }
                *value_inputs.offset(3i32.wrapping_add({
                    let v_3 = count_written;
                    count_written = v_3.wrapping_add(1);
                    v_3
                }) as isize) =
                    BytecodeGraphBuilder_Environment::LookupRegister(Self::environment(this), Register::new(i));
            }
        }
        // Use the actual written count rather than the register count to create the
        // node.
        Self::MakeNode(
            this,
            JSOperatorBuilder::GeneratorStore(Self::javascript(this), count_written),
            3i32.wrapping_add(count_written),
            value_inputs,
            false,
        );
        // TODO(leszeks): This over-approximates the liveness at exit, only the
        // accumulator should be live by this point.
        Self::BuildReturn(
            this,
            BytecodeAnalysis::GetInLivenessFor(
                Self::bytecode_analysis(this),
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            ),
        );
    }

    pub unsafe fn BuildSwitchOnGeneratorState(
        this: *mut Self,
        resume_jump_targets: *const ZoneVector<ResumeJumpTarget>,
        allow_fallthrough_on_executing: bool,
    ) {
        let generator_state = BytecodeGraphBuilder_Environment::LookupGeneratorState(Self::environment(this));
        let extra_cases: i32 = if allow_fallthrough_on_executing { 2 } else { 1 };
        Self::NewSwitch(
            this,
            generator_state,
            (ZoneVector::<ResumeJumpTarget>::size(resume_jump_targets) as i32).wrapping_add(extra_cases),
        );
        for target in rt::each(
            ZoneVector::<ResumeJumpTarget>::begin_const(resume_jump_targets),
            ZoneVector::<ResumeJumpTarget>::end_const(resume_jump_targets),
        ) {
            let _sub_environment = rt::scoped(BytecodeGraphBuilder_SubEnvironment::new(this));
            Self::NewIfValue(this, (*target).suspend_id());
            if (*target).is_leaf() {
                // Mark that we are resuming executing.
                BytecodeGraphBuilder_Environment::BindGeneratorState(
                    Self::environment(this),
                    JSGraph::SmiConstant(Self::jsgraph(this), JSGeneratorObject::kGeneratorExecuting),
                );
            }
            // Jump to the target offset, whether it's a loop header or the resume.
            Self::MergeIntoSuccessorEnvironment(this, (*target).target_offset());
        }
        {
            let _sub_environment_2 = rt::scoped(BytecodeGraphBuilder_SubEnvironment::new(this));
            // We should never hit the default case (assuming generator state cannot be
            // corrupted), so abort if we do.
            // TODO(leszeks): Maybe only check this in debug mode, and otherwise use
            // the default to represent one of the cases above/fallthrough below?
            Self::NewIfDefault(this);
            Self::NewNode(
                this,
                SimplifiedOperatorBuilder::RuntimeAbort(Self::simplified(this), abort_reason::kInvalidJumpTableIndex),
                false,
            );
            // TODO(7099): Investigate if we need LoopExit here.
            let control = Self::NewNode(this, CommonOperatorBuilder::Throw(Self::common(this)), false);
            Self::MergeControlToLeaveFunction(this, control);
        }
        if allow_fallthrough_on_executing {
            // If we are executing (rather than resuming), and we allow it, just fall
            // through to the actual loop body.
            Self::NewIfValue(this, JSGeneratorObject::kGeneratorExecuting);
        } else {
            // Otherwise, this environment is dead.
            Self::set_environment(this, std::ptr::null_mut::<BytecodeGraphBuilder_Environment>());
        }
    }

    pub unsafe fn VisitSwitchOnGeneratorState(this: *mut Self) {
        let generator = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let generator_is_undefined = Self::NewNode_Operator_ptr_Node_ptr_T_131::<Undefined>(
            this,
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            generator,
            JSGraph::UndefinedConstant(Self::jsgraph(this)),
        );
        Self::NewBranch(this, generator_is_undefined, branch_hint::kNone);
        {
            let _resume_env = rt::scoped(BytecodeGraphBuilder_SubEnvironment::new(this));
            Self::NewIfFalse(this);
            let generator_state = Self::NewNode_Operator_ptr_Node_ptr_131(
                this,
                JSOperatorBuilder::GeneratorRestoreContinuation(Self::javascript(this)),
                generator,
            );
            BytecodeGraphBuilder_Environment::BindGeneratorState(Self::environment(this), generator_state);
            let generator_context = Self::NewNode_Operator_ptr_Node_ptr_131(
                this,
                JSOperatorBuilder::GeneratorRestoreContextNoCell(Self::javascript(this)),
                generator,
            );
            BytecodeGraphBuilder_Environment::SetContext(Self::environment(this), generator_context);
            Self::BuildSwitchOnGeneratorState(
                this,
                BytecodeAnalysis::resume_jump_targets(Self::bytecode_analysis(this)),
                false,
            );
        }
        // Fallthrough for the first-call case.
        Self::NewIfTrue(this);
    }

    pub unsafe fn VisitResumeGenerator(this: *mut Self) {
        let generator = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 0),
        );
        let first_reg = BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1);
        // We assume we are restoring registers starting from index 0.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, first_reg.index());
        rt::check!(_cmp, V8_Fatal, c"0 == first_reg.index()");
        let liveness = BytecodeAnalysis::GetOutLivenessFor(
            Self::bytecode_analysis(this),
            BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
        );
        let parameter_count_without_receiver =
            BytecodeArrayRef::parameter_count(&Self::bytecode_array(this)) as i32 - 1;
        // Mapping between registers and array indices must match that used in
        // InterpreterAssembler::ExportParametersAndRegisterFile.
        let mut i: i32 = 0;
        while i < BytecodeGraphBuilder_Environment::register_count(Self::environment(this)) {
            if liveness.is_null() || BytecodeLivenessState::RegisterIsLive(liveness, i) {
                let value = Self::NewNode_Operator_ptr_Node_ptr_131(
                    this,
                    JSOperatorBuilder::GeneratorRestoreRegister(
                        Self::javascript(this),
                        parameter_count_without_receiver.wrapping_add(i),
                    ),
                    generator,
                );
                BytecodeGraphBuilder_Environment::BindRegister(
                    Self::environment(this),
                    Register::new(i),
                    value,
                    BytecodeGraphBuilder_Environment::kDontAttachFrameState,
                );
            }
            i += 1;
        }
        // Update the accumulator with the generator's input_or_debug_pos.
        let input_or_debug_pos = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            JSOperatorBuilder::GeneratorRestoreInputOrDebugPos(Self::javascript(this)),
            generator,
        );
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            input_or_debug_pos,
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn VisitWide(this: *mut Self) {
        // Consumed by the BytecodeArrayIterator.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitExtraWide(this: *mut Self) {
        // Consumed by the BytecodeArrayIterator.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitIllegal(this: *mut Self) {
        // Not emitted in valid bytecode.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn SwitchToMergeEnvironment(this: *mut Self, current_offset: i32) {
        let it =
            map_i32_916d::__Cr_find_i32_ref_c8631(&raw mut (*this).merge_environments_.base, &raw const current_offset);
        if __Cr_op_ne_T_T_c0603::<i32, *mut BytecodeGraphBuilder_Environment, __tree_node_b798>(
            it,
            map_i32_916d::end(&raw mut (*this).merge_environments_.base),
        ) {
            Self::mark_as_needing_eager_checkpoint(this, true);
            if !Self::environment(this).is_null() {
                BytecodeGraphBuilder_Environment::Merge(
                    (*__map_iterator::<__tree_iterator_b9ff>::__Cr_op_arrow_const_f7497(&raw const it)).second,
                    Self::environment(this),
                    BytecodeAnalysis::GetInLivenessFor(Self::bytecode_analysis(this), current_offset),
                );
            }
            Self::set_environment(
                this,
                (*__map_iterator::<__tree_iterator_b9ff>::__Cr_op_arrow_const_f7497(&raw const it)).second,
            );
        }
    }

    pub unsafe fn BuildLoopHeaderEnvironment(this: *mut Self, current_offset: i32) {
        if BytecodeAnalysis::IsLoopHeader(Self::bytecode_analysis(this), current_offset) {
            Self::mark_as_needing_eager_checkpoint(this, true);
            let loop_info = BytecodeAnalysis::GetLoopInfoFor(Self::bytecode_analysis(this), current_offset);
            let liveness = BytecodeAnalysis::GetInLivenessFor(Self::bytecode_analysis(this), current_offset);
            let resume_jump_targets = LoopInfo::resume_jump_targets(loop_info);
            let generate_suspend_switch = !ZoneVector::<ResumeJumpTarget>::empty(resume_jump_targets);
            let mut feedback = FeedbackSource::new();
            if !generate_suspend_switch {
                Self::PrepareEagerCheckpoint(this);
                rt::local!(iterator, BytecodeArrayIterator);
                BytecodeArrayIterator::ctor(
                    iterator,
                    BytecodeArrayRef::object(&Self::bytecode_array(this)),
                    LoopInfo::jump_loop_offset(loop_info),
                );
                let _iterator = rt::guard(iterator);
                let slot = BytecodeArrayIterator::GetSlotOperand(iterator, 2);
                {
                    rt::local!(t_1, FeedbackSource);
                    FeedbackSource::ctor(t_1, Self::feedback_vector(this), slot);
                    feedback = *t_1;
                }
            }
            // Add loop header.
            BytecodeGraphBuilder_Environment::PrepareForLoop(
                Self::environment(this),
                LoopInfo::assignments_const(loop_info),
                liveness,
                &raw const feedback,
            );
            // Store a copy of the environment so we can connect merged back edge inputs
            // to the loop header.
            *map_i32_916d::__Cr_op_index_i32_ref_25859(
                &raw mut (*this).merge_environments_.base,
                &raw const current_offset,
            ) = BytecodeGraphBuilder_Environment::Copy_(Self::environment(this));
            // If this loop contains resumes, create a new switch just after the loop
            // for those resumes.
            if generate_suspend_switch {
                Self::BuildSwitchOnGeneratorState(this, LoopInfo::resume_jump_targets(loop_info), true);
                // TODO(leszeks): At this point we know we are executing rather than
                // resuming, so we should be able to prune off the phis in the environment
                // related to the resume path.

                // Set the generator state to a known constant.
                BytecodeGraphBuilder_Environment::BindGeneratorState(
                    Self::environment(this),
                    JSGraph::SmiConstant(Self::jsgraph(this), JSGeneratorObject::kGeneratorExecuting),
                );
            } else {
                Self::mark_as_needing_eager_checkpoint(this, true);
            }
        }
    }

    /// Simulates control flow by forward-propagating environments.
    pub unsafe fn MergeIntoSuccessorEnvironment(this: *mut Self, target_offset: i32) {
        if BytecodeAnalysis::IsLoopHeader(Self::bytecode_analysis(this), target_offset)
            && BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)) > target_offset
        {
            Self::mark_as_needing_eager_checkpoint(this, true);
            Self::PrepareEagerCheckpoint(this);
        }
        Self::BuildLoopExitsForBranch(this, target_offset);
        let merge_environment = map_i32_916d::__Cr_op_index_i32_ref_25859(
            &raw mut (*this).merge_environments_.base,
            &raw const target_offset,
        );
        if (*merge_environment).is_null() {
            // Append merge nodes to the environment. We may merge here with another
            // environment. So add a place holder for merge nodes. We may add redundant
            // but will be eliminated in a later pass.
            Self::NewMerge(this);
            *merge_environment = Self::environment(this);
        } else {
            // Merge any values which are live coming into the successor.
            BytecodeGraphBuilder_Environment::Merge(
                *merge_environment,
                Self::environment(this),
                BytecodeAnalysis::GetInLivenessFor(Self::bytecode_analysis(this), target_offset),
            );
        }
        Self::set_environment(this, std::ptr::null_mut::<BytecodeGraphBuilder_Environment>());
    }

    /// Simulates control flow that exits the function body.
    pub unsafe fn MergeControlToLeaveFunction(this: *mut Self, exit: *mut Node) {
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut (*this).exit_controls_, &raw const exit);
        Self::set_environment(this, std::ptr::null_mut::<BytecodeGraphBuilder_Environment>());
    }

    /// Builds loop exit nodes for every exited loop between the current bytecode
    /// offset and {target_offset}.
    pub unsafe fn BuildLoopExitsForBranch(this: *mut Self, target_offset: i32) {
        let origin_offset = BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this));
        // Only build loop exits for forward edges.
        if target_offset > origin_offset {
            Self::BuildLoopExitsUntilLoop(
                this,
                BytecodeAnalysis::GetLoopOffsetFor(Self::bytecode_analysis(this), target_offset),
                BytecodeAnalysis::GetInLivenessFor(Self::bytecode_analysis(this), target_offset),
            );
        }
    }

    pub unsafe fn BuildLoopExitsUntilLoop(
        this: *mut Self,
        mut loop_offset: i32,
        liveness: *const BytecodeLivenessState,
    ) {
        let origin_offset = BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this));
        let mut current_loop = BytecodeAnalysis::GetLoopOffsetFor(Self::bytecode_analysis(this), origin_offset);
        // The limit_offset is the stop offset for building loop exists, used for OSR.
        // It prevents the creations of loopexits for loops which do not exist.
        loop_offset = loop_offset.max((*this).currently_peeled_loop_offset_);
        while loop_offset < current_loop {
            let loop_node =
                BytecodeGraphBuilder_Environment::GetControlDependency(*map_i32_916d::__Cr_op_index_i32_ref_25859(
                    &raw mut (*this).merge_environments_.base,
                    &raw const current_loop,
                ));
            let loop_info = BytecodeAnalysis::GetLoopInfoFor(Self::bytecode_analysis(this), current_loop);
            BytecodeGraphBuilder_Environment::PrepareForLoopExit(
                Self::environment(this),
                loop_node,
                LoopInfo::assignments_const(loop_info),
                liveness,
            );
            current_loop = LoopInfo::parent_offset(loop_info);
        }
    }

    pub unsafe fn BuildLoopExitsForFunctionExit(this: *mut Self, liveness: *const BytecodeLivenessState) {
        Self::BuildLoopExitsUntilLoop(this, -1, liveness);
    }

    /// Control flow plumbing.
    pub unsafe fn BuildJump(this: *mut Self) {
        Self::MergeIntoSuccessorEnvironment(
            this,
            BytecodeArrayIterator::GetJumpTargetOffset(Self::bytecode_iterator(this)),
        );
    }

    pub unsafe fn BuildJumpIf(this: *mut Self, condition: *mut Node) {
        Self::NewBranch(this, condition, branch_hint::kNone);
        {
            let _sub_environment = rt::scoped(BytecodeGraphBuilder_SubEnvironment::new(this));
            Self::NewIfTrue(this);
            Self::MergeIntoSuccessorEnvironment(
                this,
                BytecodeArrayIterator::GetJumpTargetOffset(Self::bytecode_iterator(this)),
            );
        }
        Self::NewIfFalse(this);
    }

    pub unsafe fn BuildJumpIfNot(this: *mut Self, condition: *mut Node) {
        Self::NewBranch(this, condition, branch_hint::kNone);
        {
            let _sub_environment = rt::scoped(BytecodeGraphBuilder_SubEnvironment::new(this));
            Self::NewIfFalse(this);
            Self::MergeIntoSuccessorEnvironment(
                this,
                BytecodeArrayIterator::GetJumpTargetOffset(Self::bytecode_iterator(this)),
            );
        }
        Self::NewIfTrue(this);
    }

    pub unsafe fn BuildJumpIfEqual(this: *mut Self, comperand: *mut Node) {
        let accumulator = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let condition = Self::NewNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_131(
            this,
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            accumulator,
            comperand,
        );
        Self::BuildJumpIf(this, condition);
    }

    pub unsafe fn BuildJumpIfNotEqual(this: *mut Self, comperand: *mut Node) {
        let accumulator = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let condition = Self::NewNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_131(
            this,
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            accumulator,
            comperand,
        );
        Self::BuildJumpIfNot(this, condition);
    }

    pub unsafe fn BuildJumpIfFalse(this: *mut Self) {
        Self::NewBranch(
            this,
            BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this)),
            branch_hint::kNone,
        );
        {
            let _sub_environment = rt::scoped(BytecodeGraphBuilder_SubEnvironment::new(this));
            Self::NewIfFalse(this);
            BytecodeGraphBuilder_Environment::BindAccumulator(
                Self::environment(this),
                JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr(),
                BytecodeGraphBuilder_Environment::kDontAttachFrameState,
            );
            Self::MergeIntoSuccessorEnvironment(
                this,
                BytecodeArrayIterator::GetJumpTargetOffset(Self::bytecode_iterator(this)),
            );
        }
        Self::NewIfTrue(this);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr(),
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn BuildJumpIfTrue(this: *mut Self) {
        Self::NewBranch(
            this,
            BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this)),
            branch_hint::kNone,
        );
        {
            let _sub_environment = rt::scoped(BytecodeGraphBuilder_SubEnvironment::new(this));
            Self::NewIfTrue(this);
            BytecodeGraphBuilder_Environment::BindAccumulator(
                Self::environment(this),
                JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr(),
                BytecodeGraphBuilder_Environment::kDontAttachFrameState,
            );
            Self::MergeIntoSuccessorEnvironment(
                this,
                BytecodeArrayIterator::GetJumpTargetOffset(Self::bytecode_iterator(this)),
            );
        }
        Self::NewIfFalse(this);
        BytecodeGraphBuilder_Environment::BindAccumulator(
            Self::environment(this),
            JSGraph::FalseConstant(Self::jsgraph(this)).to_Node_ptr(),
            BytecodeGraphBuilder_Environment::kDontAttachFrameState,
        );
    }

    pub unsafe fn BuildJumpIfToBooleanTrue(this: *mut Self) {
        let accumulator = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let condition = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            SimplifiedOperatorBuilder::ToBoolean(Self::simplified(this)),
            accumulator,
        );
        Self::BuildJumpIf(this, condition);
    }

    pub unsafe fn BuildJumpIfToBooleanFalse(this: *mut Self) {
        let accumulator = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let condition = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            SimplifiedOperatorBuilder::ToBoolean(Self::simplified(this)),
            accumulator,
        );
        Self::BuildJumpIfNot(this, condition);
    }

    pub unsafe fn BuildJumpIfNotHole(this: *mut Self) {
        let accumulator = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let condition = Self::NewNode_Operator_ptr_Node_ptr_T_131::<Hole>(
            this,
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            accumulator,
            JSGraph::TheHoleConstant(Self::jsgraph(this)),
        );
        Self::BuildJumpIfNot(this, condition);
    }

    pub unsafe fn BuildJumpIfJSReceiver(this: *mut Self) {
        let accumulator = BytecodeGraphBuilder_Environment::LookupAccumulator(Self::environment(this));
        let condition = Self::NewNode_Operator_ptr_Node_ptr_131(
            this,
            SimplifiedOperatorBuilder::ObjectIsReceiver(Self::simplified(this)),
            accumulator,
        );
        Self::BuildJumpIf(this, condition);
    }

    pub unsafe fn BuildJumpIfForInDone(this: *mut Self) {
        // There's an eager checkpoint here for the speculative comparison, but it can
        // never actually deopt because these are known to be Smi.
        Self::PrepareEagerCheckpoint(this);
        let index = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 1),
        );
        let cache_length = BytecodeGraphBuilder_Environment::LookupRegister(
            Self::environment(this),
            BytecodeArrayIterator::GetRegisterOperand(Self::bytecode_iterator(this), 2),
        );
        let condition = Self::NewNode_Node_ptr_Operator_ptr_Node_ptr_Node_ptr_131(
            this,
            SimplifiedOperatorBuilder::SpeculativeNumberEqual(
                Self::simplified(this),
                number_operation_hint::kSignedSmall,
            ),
            index,
            cache_length,
        );
        Self::BuildJumpIf(this, condition);
    }

    /// Optional early lowering to the simplified operator level.  Note that
    /// the result has already been wired into the environment just like
    /// any other invocation of {NewNode} would do.
    pub unsafe fn TryBuildSimplifiedTypeOf(
        this: *mut Self,
        op: *const Operator,
        operand: *mut Node,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let effect = BytecodeGraphBuilder_Environment::GetEffectDependency(Self::environment(this));
        let control = BytecodeGraphBuilder_Environment::GetControlDependency(Self::environment(this));
        let result = JSTypeHintLowering::ReduceTypeOfOperation(
            Self::type_hint_lowering(this),
            op,
            operand,
            effect,
            control,
            slot,
        );
        Self::ApplyEarlyReduction(this, result);
        result
    }

    pub unsafe fn TryBuildSimplifiedUnaryOp(
        this: *mut Self,
        op: *const Operator,
        operand: *mut Node,
    ) -> JSTypeHintLowering_LoweringResult {
        let effect = BytecodeGraphBuilder_Environment::GetEffectDependency(Self::environment(this));
        let control = BytecodeGraphBuilder_Environment::GetControlDependency(Self::environment(this));
        let result = JSTypeHintLowering::ReduceUnaryOperationWithEmbeddedHint(
            Self::type_hint_lowering(this),
            op,
            operand,
            effect,
            control,
        );
        Self::ApplyEarlyReduction(this, result);
        result
    }

    pub unsafe fn TryBuildSimplifiedBinaryOp_FeedbackSlot(
        this: *mut Self,
        op: *const Operator,
        left: *mut Node,
        right: *mut Node,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let effect = BytecodeGraphBuilder_Environment::GetEffectDependency(Self::environment(this));
        let control = BytecodeGraphBuilder_Environment::GetControlDependency(Self::environment(this));
        let result = JSTypeHintLowering::ReduceBinaryOperation(
            Self::type_hint_lowering(this),
            op,
            left,
            right,
            effect,
            control,
            slot,
        );
        Self::ApplyEarlyReduction(this, result);
        result
    }

    pub unsafe fn TryBuildSimplifiedBinaryOp(
        this: *mut Self,
        op: *const Operator,
        left: *mut Node,
        right: *mut Node,
    ) -> JSTypeHintLowering_LoweringResult {
        let effect = BytecodeGraphBuilder_Environment::GetEffectDependency(Self::environment(this));
        let control = BytecodeGraphBuilder_Environment::GetControlDependency(Self::environment(this));
        let result = JSTypeHintLowering::ReduceBinaryOperationWithEmbeddedHint(
            Self::type_hint_lowering(this),
            op,
            left,
            right,
            effect,
            control,
        );
        Self::ApplyEarlyReduction(this, result);
        result
    }

    pub unsafe fn TryBuildSimplifiedForInNext(
        this: *mut Self,
        receiver: *mut Node,
        cache_array: *mut Node,
        cache_type: *mut Node,
        index: *mut Node,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let effect = BytecodeGraphBuilder_Environment::GetEffectDependency(Self::environment(this));
        let control = BytecodeGraphBuilder_Environment::GetControlDependency(Self::environment(this));
        let result = JSTypeHintLowering::ReduceForInNextOperation(
            Self::type_hint_lowering(this),
            receiver,
            cache_array,
            cache_type,
            index,
            effect,
            control,
            slot,
        );
        Self::ApplyEarlyReduction(this, result);
        result
    }

    pub unsafe fn TryBuildSimplifiedForInPrepare(
        this: *mut Self,
        enumerator: *mut Node,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let effect = BytecodeGraphBuilder_Environment::GetEffectDependency(Self::environment(this));
        let control = BytecodeGraphBuilder_Environment::GetControlDependency(Self::environment(this));
        let result = JSTypeHintLowering::ReduceForInPrepareOperation(
            Self::type_hint_lowering(this),
            enumerator,
            effect,
            control,
            slot,
        );
        Self::ApplyEarlyReduction(this, result);
        result
    }

    pub unsafe fn TryBuildSimplifiedToNumber(
        this: *mut Self,
        value: *mut Node,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let effect = BytecodeGraphBuilder_Environment::GetEffectDependency(Self::environment(this));
        let control = BytecodeGraphBuilder_Environment::GetControlDependency(Self::environment(this));
        let result =
            JSTypeHintLowering::ReduceToNumberOperation(Self::type_hint_lowering(this), value, effect, control, slot);
        Self::ApplyEarlyReduction(this, result);
        result
    }

    pub unsafe fn TryBuildSimplifiedConstruct(
        this: *mut Self,
        op: *const Operator,
        args: *const *mut Node,
        arg_count: i32,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let effect = BytecodeGraphBuilder_Environment::GetEffectDependency(Self::environment(this));
        let control = BytecodeGraphBuilder_Environment::GetControlDependency(Self::environment(this));
        let result = JSTypeHintLowering::ReduceConstructOperation(
            Self::type_hint_lowering(this),
            op,
            args,
            arg_count,
            effect,
            control,
            slot,
        );
        Self::ApplyEarlyReduction(this, result);
        result
    }

    pub unsafe fn TryBuildSimplifiedGetIterator(
        this: *mut Self,
        op: *const Operator,
        receiver: *mut Node,
        load_slot: FeedbackSlot,
        call_slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let effect = BytecodeGraphBuilder_Environment::GetEffectDependency(Self::environment(this));
        let control = BytecodeGraphBuilder_Environment::GetControlDependency(Self::environment(this));
        let early_reduction = JSTypeHintLowering::ReduceGetIteratorOperation(
            Self::type_hint_lowering(this),
            op,
            receiver,
            effect,
            control,
            load_slot,
            call_slot,
        );
        Self::ApplyEarlyReduction(this, early_reduction);
        early_reduction
    }

    pub unsafe fn TryBuildSimplifiedLoadNamed(
        this: *mut Self,
        op: *const Operator,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let effect = BytecodeGraphBuilder_Environment::GetEffectDependency(Self::environment(this));
        let control = BytecodeGraphBuilder_Environment::GetControlDependency(Self::environment(this));
        let early_reduction =
            JSTypeHintLowering::ReduceLoadNamedOperation(Self::type_hint_lowering(this), op, effect, control, slot);
        Self::ApplyEarlyReduction(this, early_reduction);
        early_reduction
    }

    pub unsafe fn TryBuildSimplifiedLoadKeyed(
        this: *mut Self,
        op: *const Operator,
        receiver: *mut Node,
        key: *mut Node,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let effect = BytecodeGraphBuilder_Environment::GetEffectDependency(Self::environment(this));
        let control = BytecodeGraphBuilder_Environment::GetControlDependency(Self::environment(this));
        let result = JSTypeHintLowering::ReduceLoadKeyedOperation(
            Self::type_hint_lowering(this),
            op,
            receiver,
            key,
            effect,
            control,
            slot,
        );
        Self::ApplyEarlyReduction(this, result);
        result
    }

    pub unsafe fn TryBuildSimplifiedStoreNamed(
        this: *mut Self,
        op: *const Operator,
        receiver: *mut Node,
        value: *mut Node,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let effect = BytecodeGraphBuilder_Environment::GetEffectDependency(Self::environment(this));
        let control = BytecodeGraphBuilder_Environment::GetControlDependency(Self::environment(this));
        let result = JSTypeHintLowering::ReduceStoreNamedOperation(
            Self::type_hint_lowering(this),
            op,
            receiver,
            value,
            effect,
            control,
            slot,
        );
        Self::ApplyEarlyReduction(this, result);
        result
    }

    pub unsafe fn TryBuildSimplifiedStoreKeyed(
        this: *mut Self,
        op: *const Operator,
        receiver: *mut Node,
        key: *mut Node,
        value: *mut Node,
        slot: FeedbackSlot,
    ) -> JSTypeHintLowering_LoweringResult {
        let effect = BytecodeGraphBuilder_Environment::GetEffectDependency(Self::environment(this));
        let control = BytecodeGraphBuilder_Environment::GetControlDependency(Self::environment(this));
        let result = JSTypeHintLowering::ReduceStoreKeyedOperation(
            Self::type_hint_lowering(this),
            op,
            receiver,
            key,
            value,
            effect,
            control,
            slot,
        );
        Self::ApplyEarlyReduction(this, result);
        result
    }

    /// Applies the given early reduction onto the current environment.
    pub unsafe fn ApplyEarlyReduction(this: *mut Self, reduction: JSTypeHintLowering_LoweringResult) {
        if JSTypeHintLowering_LoweringResult::IsExit(&raw const reduction) {
            let deoptimize = JSTypeHintLowering_LoweringResult::control(&raw const reduction);
            // If we're inside a loop, insert LoopExit nodes for all enclosing loops
            // before exiting the function via soft deopt. Without this, the loop
            // peeler sees an unmarked exit and refuses to peel the loop
            // (crbug.com/488925413).
            let current_offset = BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this));
            let current_loop = BytecodeAnalysis::GetLoopOffsetFor(Self::bytecode_analysis(this), current_offset);
            if current_loop != -1 {
                let liveness = BytecodeAnalysis::GetInLivenessFor(Self::bytecode_analysis(this), current_offset);
                Self::BuildLoopExitsForFunctionExit(this, liveness);
                // The Deoptimize node was already created by JSTypeHintLowering with
                // the pre-LoopExit effect/control/frame-state. Re-wire it to go
                // through the LoopExit chain so that the loop peeler recognises the
                // exit properly.
                NodeProperties::ReplaceEffectInput(
                    deoptimize,
                    BytecodeGraphBuilder_Environment::GetEffectDependency(Self::environment(this)),
                    0,
                );
                NodeProperties::ReplaceControlInput(
                    deoptimize,
                    BytecodeGraphBuilder_Environment::GetControlDependency(Self::environment(this)),
                    0,
                );
                // Rebuild the FrameState from the updated environment so that values
                // referenced by the deopt's StateValues go through LoopExitValue.
                let frame_state = BytecodeGraphBuilder_Environment::Checkpoint(
                    Self::environment(this),
                    BytecodeOffset::new(current_offset),
                    OutputFrameStateCombine::Ignore(),
                    liveness,
                );
                Node::ReplaceInput(deoptimize, 0, frame_state);
            }
            Self::MergeControlToLeaveFunction(this, deoptimize);
        } else if JSTypeHintLowering_LoweringResult::IsSideEffectFree(&raw const reduction) {
            BytecodeGraphBuilder_Environment::UpdateEffectDependency(
                Self::environment(this),
                JSTypeHintLowering_LoweringResult::effect(&raw const reduction),
            );
            BytecodeGraphBuilder_Environment::UpdateControlDependency(
                Self::environment(this),
                JSTypeHintLowering_LoweringResult::control(&raw const reduction),
            );
        } else {
            // At the moment, we assume side-effect free reduction. To support
            // side-effects, we would have to invalidate the eager checkpoint,
            // so that deoptimization does not repeat the side effect.
        }
    }

    pub unsafe fn EnsureInputBufferSize(this: *mut Self, mut size: i32) -> *mut *mut Node {
        if size > (*this).input_buffer_size_ {
            size = size.wrapping_add(Self::kInputBufferSizeIncrement).wrapping_add((*this).input_buffer_size_);
            (*this).input_buffer_ =
                Zone::internal_AllocateArray_usize_115_76b27::<*mut Node>(Self::local_zone(this), size as usize);
            (*this).input_buffer_size_ = size;
        }
        (*this).input_buffer_
    }

    /// Simulates entry and exit of exception handlers.
    pub unsafe fn ExitThenEnterExceptionHandlers(this: *mut Self, current_offset: i32) {
        rt::local!(table, HandlerTable);
        HandlerTable::ctor_usize(
            table,
            BytecodeArrayRef::handler_table_address(&Self::bytecode_array(this)),
            BytecodeArrayRef::handler_table_size(&Self::bytecode_array(this)),
            HandlerTable::kRangeBasedEncoding,
        );
        // Potentially exit exception handlers.
        while !stack_ExceptionHandler_4c0c::__Cr_empty_const_c3bf3(&raw const (*this).exception_handlers_.base) {
            let current_end =
                (*stack_ExceptionHandler_4c0c::__Cr_top_ce181::<32>(&raw mut (*this).exception_handlers_.base))
                    .end_offset_;
            if current_offset < current_end {
                // Still covered by range.
                break;
            }
            stack_ExceptionHandler_4c0c::__Cr_pop_ab3a7::<32>(&raw mut (*this).exception_handlers_.base);
        }
        // Potentially enter exception handlers.
        let num_entries = HandlerTable::NumberOfRangeEntries(table);
        while (*this).current_exception_handler_ < num_entries {
            let next_start = HandlerTable::GetRangeStart(table, (*this).current_exception_handler_);
            if current_offset < next_start {
                // Not yet covered by range.
                break;
            }
            let next_end = HandlerTable::GetRangeEnd(table, (*this).current_exception_handler_);
            let next_handler = HandlerTable::GetRangeHandler(table, (*this).current_exception_handler_);
            let context_register = HandlerTable::GetRangeData(table, (*this).current_exception_handler_);
            stack_ExceptionHandler_4c0c::__Cr_push_T_fe67f::<32>(
                &raw mut (*this).exception_handlers_.base,
                &mut BytecodeGraphBuilder_ExceptionHandler {
                    start_offset_: next_start,
                    end_offset_: next_end,
                    handler_offset_: next_handler,
                    context_register_: context_register,
                },
            );
            (*this).current_exception_handler_ = (*this).current_exception_handler_.wrapping_add(1);
        }
    }

    /// The main node creation chokepoint. Adds context, frame state, effect,
    /// and control dependencies depending on the operator.
    pub unsafe fn MakeNode(
        this: *mut Self,
        op: *const Operator,
        value_input_count: i32,
        value_inputs: *const *mut Node,
        incomplete: bool,
    ) -> *mut Node {
        // Parameter nodes must be created through GetParameter.
        let has_context = OperatorProperties::HasContextInput(op);
        let has_frame_state = OperatorProperties::HasFrameStateInput(op);
        let has_control = Operator::ControlInputCount(op) == 1;
        let has_effect = Operator::EffectInputCount(op) == 1;
        let result: *mut Node;
        if !has_context && !has_frame_state && !has_control && !has_effect {
            result = TFGraph::NewNode_i32(Self::graph(this), op, value_input_count, value_inputs, incomplete);
        } else {
            let inside_handler =
                !stack_ExceptionHandler_4c0c::__Cr_empty_const_c3bf3(&raw const (*this).exception_handlers_.base);
            let mut input_count_with_deps = value_input_count;
            if has_context {
                input_count_with_deps = input_count_with_deps.wrapping_add(1);
            }
            if has_frame_state {
                input_count_with_deps = input_count_with_deps.wrapping_add(1);
            }
            if has_control {
                input_count_with_deps = input_count_with_deps.wrapping_add(1);
            }
            if has_effect {
                input_count_with_deps = input_count_with_deps.wrapping_add(1);
            }
            let buffer = Self::EnsureInputBufferSize(this, input_count_with_deps);
            if value_input_count > 0 {
                rt::memcpy(
                    buffer as *mut rt::c_void,
                    value_inputs as *const rt::c_void,
                    kSystemPointerSize.wrapping_mul(value_input_count) as usize,
                );
            }
            let mut current_input = buffer.offset(value_input_count as isize);
            if has_context {
                *{
                    let v_1 = current_input;
                    current_input = v_1.add(1);
                    v_1
                } = if OperatorProperties::NeedsExactContext(op) {
                    BytecodeGraphBuilder_Environment::Context(Self::environment(this))
                } else {
                    Self::native_context_node(this)
                };
            }
            if has_frame_state {
                // The frame state will be inserted later. Here we misuse the {Dead} node
                // as a sentinel to be later overwritten with the real frame state by the
                // calls to {PrepareFrameState} within individual visitor methods.
                *{
                    let v_2 = current_input;
                    current_input = v_2.add(1);
                    v_2
                } = MachineGraph::Dead(Self::jsgraph(this) as *mut MachineGraph);
            }
            if has_effect {
                let v_3 = current_input;
                current_input = v_3.add(1);
                *v_3 = BytecodeGraphBuilder_Environment::GetEffectDependency(Self::environment(this));
            }
            if has_control {
                let v_4 = current_input;
                current_input = v_4.add(1);
                *v_4 = BytecodeGraphBuilder_Environment::GetControlDependency(Self::environment(this));
            }
            result = TFGraph::NewNode_i32(Self::graph(this), op, input_count_with_deps, buffer, incomplete);
            // Update the current control dependency for control-producing nodes.
            if Operator::ControlOutputCount(Node::op(result)) > 0 {
                BytecodeGraphBuilder_Environment::UpdateControlDependency(Self::environment(this), result);
            }
            // Update the current effect dependency for effect-producing nodes.
            if Operator::EffectOutputCount(Node::op(result)) > 0 {
                BytecodeGraphBuilder_Environment::UpdateEffectDependency(Self::environment(this), result);
            }
            // Add implicit exception continuation for throwing nodes.
            if !Operator::HasProperty(Node::op(result), Operator::kNoThrow) && inside_handler {
                let handler_offset =
                    (*stack_ExceptionHandler_4c0c::__Cr_top_ce181::<32>(&raw mut (*this).exception_handlers_.base))
                        .handler_offset_;
                let context_index =
                    (*stack_ExceptionHandler_4c0c::__Cr_top_ce181::<32>(&raw mut (*this).exception_handlers_.base))
                        .context_register_;
                let context_register = Register::new(context_index);
                let success_env = BytecodeGraphBuilder_Environment::Copy_(Self::environment(this));
                let if_exception = CommonOperatorBuilder::IfException(Self::common(this));
                let effect = BytecodeGraphBuilder_Environment::GetEffectDependency(Self::environment(this));
                let on_exception = TFGraph::NewNode_Node_ptr_Node_ptr(Self::graph(this), if_exception, effect, result);
                let context =
                    BytecodeGraphBuilder_Environment::LookupRegister(Self::environment(this), context_register);
                BytecodeGraphBuilder_Environment::UpdateControlDependency(Self::environment(this), on_exception);
                BytecodeGraphBuilder_Environment::UpdateEffectDependency(Self::environment(this), on_exception);
                BytecodeGraphBuilder_Environment::BindAccumulator(
                    Self::environment(this),
                    on_exception,
                    BytecodeGraphBuilder_Environment::kDontAttachFrameState,
                );
                BytecodeGraphBuilder_Environment::SetContext(Self::environment(this), context);
                Self::MergeIntoSuccessorEnvironment(this, handler_offset);
                Self::set_environment(this, success_env);
            }
            // Add implicit success continuation for throwing nodes.
            if !Operator::HasProperty(Node::op(result), Operator::kNoThrow) && inside_handler {
                let if_success = CommonOperatorBuilder::IfSuccess(Self::common(this));
                let on_success =
                    TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(Self::graph(this), if_success, result);
                BytecodeGraphBuilder_Environment::UpdateControlDependency(Self::environment(this), on_success);
            }
            // Ensure checkpoints are created after operations with side-effects.
            if has_effect && !Operator::HasProperty(Node::op(result), Operator::kNoWrite) {
                Self::mark_as_needing_eager_checkpoint(this, true);
            }
        }
        result
    }

    /// Creates a new Phi node having {count} input values.
    pub unsafe fn NewPhi(this: *mut Self, count: i32, input: *mut Node, control: *mut Node) -> *mut Node {
        let phi_op = CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, count);
        let buffer = Self::EnsureInputBufferSize(this, count.wrapping_add(1));
        fill_n::<*mut Node>(buffer, count, &raw const input);
        *buffer.offset(count as isize) = control;
        TFGraph::NewNode_i32(Self::graph(this), phi_op, count.wrapping_add(1), buffer, true)
    }

    pub unsafe fn NewEffectPhi(this: *mut Self, count: i32, input: *mut Node, control: *mut Node) -> *mut Node {
        let phi_op = CommonOperatorBuilder::EffectPhi(Self::common(this), count);
        let buffer = Self::EnsureInputBufferSize(this, count.wrapping_add(1));
        fill_n::<*mut Node>(buffer, count, &raw const input);
        *buffer.offset(count as isize) = control;
        TFGraph::NewNode_i32(Self::graph(this), phi_op, count.wrapping_add(1), buffer, true)
    }

    /// Helpers for merging control, effect or value dependencies.
    pub unsafe fn MergeControl(this: *mut Self, mut control: *mut Node, other: *mut Node) -> *mut Node {
        let inputs = Operator::ControlInputCount(Node::op(control)).wrapping_add(1);
        if Node::opcode(control) == IrOpcode::kLoop {
            // Control node for loop exists, add input.
            let feedback = *OpParameter::<
                FeedbackSource,
                compiler_OpEqualTo_686cf<FeedbackSource>,
                compiler_OpHash_b52b5<FeedbackSource>,
            >(Node::op(control));
            let op = CommonOperatorBuilder::Loop(Self::common(this), inputs, &raw const feedback);
            Node::AppendInput(control, Self::graph_zone(this), other);
            NodeProperties::ChangeOp(control, op);
        } else if Node::opcode(control) == IrOpcode::kMerge {
            // Control node for merge exists, add input.
            let op = CommonOperatorBuilder::Merge(Self::common(this), inputs);
            Node::AppendInput(control, Self::graph_zone(this), other);
            NodeProperties::ChangeOp(control, op);
        } else {
            // Control node is a singleton, introduce a merge.
            let op = CommonOperatorBuilder::Merge(Self::common(this), inputs);
            let mut merge_inputs: [*mut Node; 2] = [control, other];
            control = TFGraph::NewNode_i32(
                Self::graph(this),
                op,
                rt::len(&raw const merge_inputs) as i32,
                &raw mut merge_inputs as *const *mut Node,
                true,
            );
        }
        control
    }

    pub unsafe fn MergeEffect(
        this: *mut Self,
        mut value: *mut Node,
        other: *mut Node,
        control: *mut Node,
    ) -> *mut Node {
        let inputs = Operator::ControlInputCount(Node::op(control));
        if Node::opcode(value) == IrOpcode::kEffectPhi && NodeProperties::GetControlInput(value, 0) == control {
            // Phi already exists, add input.
            Node::InsertInput(value, Self::graph_zone(this), inputs.wrapping_sub(1), other);
            NodeProperties::ChangeOp(value, CommonOperatorBuilder::EffectPhi(Self::common(this), inputs));
        } else if value != other {
            // Phi does not exist yet, introduce one.
            value = Self::NewEffectPhi(this, inputs, value, control);
            Node::ReplaceInput(value, inputs.wrapping_sub(1), other);
        }
        value
    }

    pub unsafe fn MergeValue(this: *mut Self, mut value: *mut Node, other: *mut Node, control: *mut Node) -> *mut Node {
        let inputs = Operator::ControlInputCount(Node::op(control));
        if Node::opcode(value) == IrOpcode::kPhi && NodeProperties::GetControlInput(value, 0) == control {
            // Phi already exists, add input.
            Node::InsertInput(value, Self::graph_zone(this), inputs.wrapping_sub(1), other);
            NodeProperties::ChangeOp(
                value,
                CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kTagged, inputs),
            );
        } else if value != other {
            // Phi does not exist yet, introduce one.
            value = Self::NewPhi(this, inputs, value, control);
            Node::ReplaceInput(value, inputs.wrapping_sub(1), other);
        }
        value
    }

    /// Update the current position of {SourcePositionTable} and
    /// {NodeOriginTable} to that bytecode at {offset}, if any.
    pub unsafe fn UpdateSourceAndBytecodePosition(this: *mut Self, offset: i32) {
        if !(*this).node_origins_.is_null() {
            NodeOriginTable::SetCurrentBytecodePosition((*this).node_origins_, offset);
        }
        if SourcePositionTableIterator::done(Self::source_position_iterator(this)) {
            return;
        }
        if SourcePositionTableIterator::code_offset(Self::source_position_iterator(this)) == offset {
            SourcePositionTable::SetCurrentPosition(
                (*this).source_positions_,
                SourcePosition::new(
                    SourcePositionTableIterator::source_position(Self::source_position_iterator(this)).ScriptOffset(),
                    (*this).start_position_.InliningId(),
                ),
            );
            SourcePositionTableIterator::Advance(Self::source_position_iterator(this));
        }
    }
}

/// Note: {invocation_frequency} is taken by reference to work around a GCC bug
/// on AIX (v8:8193).
pub unsafe fn BuildGraphFromBytecode(
    broker: *mut JSHeapBroker,
    local_zone: *mut Zone,
    shared_info: SharedFunctionInfoRef,
    bytecode: BytecodeArrayRef,
    feedback_cell: FeedbackCellRef,
    osr_offset: BytecodeOffset,
    jsgraph: *mut JSGraph,
    invocation_frequency: *const CallFrequency,
    source_positions: *mut SourcePositionTable,
    node_origins: *mut NodeOriginTable,
    inlining_id: i32,
    code_kind: CodeKind,
    flags: Flags<u8>,
    tick_counter: *mut TickCounter,
    observe_node_info: *const ObserveNodeInfo,
) {
    rt::local!(builder, BytecodeGraphBuilder);
    BytecodeGraphBuilder::ctor(
        builder,
        broker,
        local_zone,
        JSHeapBroker::target_native_context(broker),
        shared_info,
        bytecode,
        feedback_cell,
        osr_offset,
        jsgraph,
        invocation_frequency,
        source_positions,
        node_origins,
        inlining_id,
        code_kind,
        flags,
        tick_counter,
        observe_node_info,
    );
    let _builder = rt::guard(builder);
    BytecodeGraphBuilder::CreateGraph(builder);
}

pub type BytecodeGraphBuilderFlag = u8;
pub mod bytecode_graph_builder_flag {
    pub const kSkipFirstStackAndTierupCheck: u8 = 1 << 0;
    /// TODO(neis): Remove liveness flag here when concurrent inlining is always
    /// on, because then the serializer will be the only place where we perform
    /// bytecode analysis.
    pub const kAnalyzeEnvironmentLiveness: u8 = 1 << 1;
    pub const kBailoutOnUninitialized: u8 = 1 << 2;
}
