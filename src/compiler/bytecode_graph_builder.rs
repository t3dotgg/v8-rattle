// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/bytecode-graph-builder.cc, src/compiler/bytecode-graph-builder.h

use std::ptr;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::lib::algorithm::fill_n;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{ne_3, reverse_iterator};
use crate::lib::map::{MapBytecodeGraphBuilderEnvironment, MapIteratorBytecodeGraphBuilderEnvironment, ne};
use crate::lib::optional::NULLOPT;
use crate::lib::stack::stack;
use crate::src::ast::ast::AggregateLiteralFlags;
use crate::src::base::bit_field::BitField;
use crate::src::base::flags::{BytecodeGraphBuilderFlags, Flags, bitand_4};
use crate::src::base::logging::{check, check_eq, unreachable, v8_fatal};
use crate::src::base::macros::arraysize_2;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::handler_table::{EncodingMode, HandlerTable};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::source_position_table::{
    FunctionEntryFilter, IndexAndPositionState, IterationFilter, SourcePositionTableIterator,
};
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::codegen::tnode::TNode;
use crate::src::common::globals::{
    AddStringConstantAndInternalizeVariant, BranchHint, CallFeedbackContent, ContextMode, ConvertReceiverMode,
    CreateArgumentsType, FUNCTION_ENTRY_BYTECODE_OFFSET, LanguageMode, LookupHoistingMode, SYSTEM_POINTER_SIZE,
    ScopeType, SpeculationMode, TypeofMode, is_strict,
};
use crate::src::compiler::bytecode_analysis::{BytecodeAnalysis, BytecodeLoopAssignments, LoopInfo, ResumeJumpTarget};
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessState;
use crate::src::compiler::common_operator::{
    BranchSemantics, CommonOperatorBuilder, ParameterInfo, SparseInputMask, StartNode,
};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::compiler_source_position_table::{SourcePositionTable, SourcePositionTableScope};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{FrameStateFunctionInfo, FrameStateType, OutputFrameStateCombine};
use crate::src::compiler::globals::{CallFeedbackRelation, StackCheckKind};
use crate::src::compiler::heap_refs::{
    ArrayBoilerplateDescriptionRef, BytecodeArrayRef, Construct, FeedbackCellRef, FeedbackVectorRef, NameRef,
    NativeContextRef, ObjectBoilerplateDescriptionRef, ObjectRef, OptionalRef, OptionalScopeInfoRef, ScopeInfoRef,
    SharedFunctionInfoRef, StringRef, TemplateObjectDescriptionRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{
    JSHeapBroker, New, make_ref_assume_memory_fence_handle, make_ref_assume_memory_fence_handle_object,
};
use crate::src::compiler::js_operator::{
    CallFrequency, ForInMode, JSCallOrConstructNode, JSOperatorBuilder, ToObjectMode,
    create_function_context_parameters_of, scope_info_of,
};
use crate::src::compiler::js_type_hint_lowering::{JSTypeHintLowering, JSTypeHintLoweringFlag, LoweringResult};
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObserveNodeInfo;
use crate::src::compiler::node_origin_table::{NodeOriginTable, OriginKind};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpHash, Operator, OperatorProperty, op_parameter};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::processed_feedback::{CallFeedback, ProcessedFeedback};
use crate::src::compiler::simplified_operator::{NumberOperationHint, SimplifiedOperatorBuilder};
use crate::src::compiler::state_values_utils::StateValuesCache;
use crate::src::compiler::turbofan_graph::{GraphDecorator, TFGraph};
use crate::src::compiler::turbofan_types::Type;
use crate::src::execution::frame_constants::UnoptimizedFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle;
use crate::src::interpreter::bytecode_array_iterator::{
    BytecodeArrayIterator, JumpTableTargetOffsets, JumpTableTargetOffsetsIterator,
};
use crate::src::interpreter::bytecode_flags_and_tokens::{LiteralFlag, TestTypeOfFlags};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::ContextField;
use crate::src::objects::feedback_vector::{FeedbackVector, get_language_mode_from_slot_kind};
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::literal_objects::{ArrayBoilerplateDescription, ObjectBoilerplateDescription};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::True;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::type_hints::ForInHint;
use crate::src::runtime::runtime::{FunctionId, Runtime};
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot, SetOncePointer};
use crate::src::zone::zone::{ConstructWithOther, Zone, ZoneObject};
use crate::src::zone::zone_containers::{IntVector, NodeVector, ZoneDeque, ZoneMap, ZoneStack, ZoneVector};
#[cfg(feature = "dchecks")]
use crate::{
    src::common::globals::MAX_INT, src::common::globals::is_sloppy, src::compiler::js_operator::JSOperator,
    src::objects::feedback_vector::is_load_global_ic_kind,
};

pub type BytecodeGraphBuilderFlag = u8;
pub mod bytecode_graph_builder_flag {
    pub const SKIP_FIRST_STACK_AND_TIERUP_CHECK: u8 = 1 << 0;
    /// TODO(neis): Remove liveness flag here when concurrent inlining is always
    /// on, because then the serializer will be the only place where we perform
    /// bytecode analysis.
    pub const ANALYZE_ENVIRONMENT_LIVENESS: u8 = 1 << 1;
    pub const BAILOUT_ON_UNINITIALIZED: u8 = 1 << 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphBuilder {
    pub broker: *mut JSHeapBroker,
    pub local_isolate: *mut LocalIsolate,
    pub local_zone: *mut Zone,
    pub jsgraph: *mut JSGraph,
    /// The native context for which we optimize.
    pub native_context: NativeContextRef,
    pub shared_info: SharedFunctionInfoRef,
    pub bytecode_array: BytecodeArrayRef,
    pub feedback_cell: FeedbackCellRef,
    pub feedback_vector: FeedbackVectorRef,
    pub invocation_frequency: CallFrequency,
    pub type_hint_lowering: JSTypeHintLowering,
    pub frame_state_function_info: *const FrameStateFunctionInfo,
    pub source_position_iterator: SourcePositionTableIterator,
    pub bytecode_iterator: BytecodeArrayIterator,
    pub bytecode_analysis: BytecodeAnalysis,
    pub environment: *mut BytecodeGraphBuilderEnvironment,
    pub decorator: *mut BytecodePositionDecorator,
    pub osr: bool,
    pub currently_peeled_loop_offset: i32,
    pub skip_first_stack_and_tierup_check: bool,
    /// Merge environments are snapshots of the environment at points where the
    /// control flow merges. This models a forward data flow propagation of all
    /// values from all predecessors of the merge in question. They are indexed by
    /// the bytecode offset
    pub merge_environments: ZoneMap<i32, *mut BytecodeGraphBuilderEnvironment>,
    /// Generator merge environments are snapshots of the current resume
    /// environment, tracing back through loop headers to the resume switch of a
    /// generator. They allow us to model a single resume jump as several switch
    /// statements across loop headers, keeping those loop headers reducible,
    /// without having to merge the "executing" environments of the generator into
    /// the "resuming" ones. They are indexed by the suspend id of the resume.
    pub generator_merge_environments: ZoneMap<i32, *mut BytecodeGraphBuilderEnvironment>,
    pub cached_parameters: NodeVector,
    /// Exception handlers currently entered by the iteration.
    pub exception_handlers: ZoneStack<ExceptionHandler>,
    pub current_exception_handler: u32,
    /// Temporary storage for building node input lists.
    pub input_buffer_size: i32,
    pub input_buffer: *mut *mut Node,
    pub code_kind: CodeKind,
    pub feedback_vector_node: *mut Node,
    pub native_context_node: *mut Node,
    /// Optimization to only create checkpoints when the current position in the
    /// control-flow is not effect-dominated by another checkpoint already. All
    /// operations that do not have observable side-effects can be re-evaluated.
    pub needs_eager_checkpoint: bool,
    /// Nodes representing values in the activation record.
    pub function_closure: SetOncePointer<Node, *mut Node>,
    /// Control nodes that exit the function body.
    pub exit_controls: NodeVector,
    pub state_values_cache: StateValuesCache,
    /// The node origins table, to store bytecode origins.
    pub node_origins: *mut NodeOriginTable,
    /// The source position table, to be populated.
    pub source_positions: *mut SourcePositionTable,
    pub start_position: SourcePosition,
    pub tick_counter: *mut TickCounter,
    pub observe_node_info: ObserveNodeInfo,
}

impl BytecodeGraphBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneStack::destroy::<32, 32>(&raw mut (*this).exception_handlers);
        ZoneMap::destroy(&raw mut (*this).generator_merge_environments);
        ZoneMap::destroy(&raw mut (*this).merge_environments);
        BytecodeAnalysis::destroy(&raw mut (*this).bytecode_analysis);
        BytecodeArrayIterator::destroy(&raw mut (*this).bytecode_iterator);
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NamedStoreMode {
    /// Check the prototype chain before storing.
    Set,
    /// Define value to the receiver without checking the prototype chain.
    DefineOwn,
    /// Like DefineOwn, but inside an object literal
    DefineOwnInLiteral,
}

/// An abstract representation for an exception handler that is being
/// entered and exited while the graph builder is iterating over the
/// underlying bytecode. The exception handlers within the bytecode are
/// well scoped, hence will form a stack during iteration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionHandler {
    /// Start offset of the handled area in the bytecode.
    pub start_offset: i32,
    /// End offset of the handled area in the bytecode.
    pub end_offset: i32,
    /// Handler entry offset within the bytecode.
    pub handler_offset: i32,
    /// Index of register holding handler context.
    pub context_register: i32,
}

impl BytecodeGraphBuilder {
    #[inline]
    // DCHECK_NOT_NULL(feedback_vector_node);
    pub unsafe fn feedback_vector_node(this: *const Self) -> *mut Node { (*this).feedback_vector_node }

    #[inline]
    // DCHECK_NOT_NULL(native_context_node);
    pub unsafe fn native_context_node(this: *const Self) -> *mut Node { (*this).native_context_node }

    #[inline]
    pub unsafe fn set_environment(this: *mut Self, env: *mut BytecodeGraphBuilderEnvironment) {
        (*this).environment = env;
    }

    #[inline]
    pub unsafe fn environment(this: *mut Self) -> *mut BytecodeGraphBuilderEnvironment { (*this).environment }

    /// Node creation helpers
    #[inline]
    pub unsafe fn new_node(this: *mut Self, op: *const Operator, incomplete: bool) -> *mut Node {
        Self::make_node(this, op, 0, ptr::null(), incomplete)
    }

    #[inline]
    pub unsafe fn new_node_node_operator(this: *mut Self, op: *const Operator, n0: *mut Node) -> *mut Node {
        let mut buffer: [*mut Node; 1] = [n0];
        Self::make_node(this, op, arraysize_2!(buffer), &raw mut buffer as *const *mut Node, false)
    }

    #[inline]
    pub unsafe fn new_node_node<T: Copy>(
        this: *mut Self,
        op: *const Operator,
        n0: *mut Node,
        nodes: TNode<T>,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 2] = [n0, nodes.to_node_ptr()];
        Self::make_node(this, op, arraysize_2!(buffer), &raw mut buffer as *const *mut Node, false)
    }

    #[inline]
    pub unsafe fn make_ref_for_constant_pool_operand<T_2: Copy, T: Copy>(this: *mut Self, operand_index: i32) -> T
    where
        OptionalRef<T>: New<T>,
        T: Construct,
    {
        // The BytecodeArray itself was fetched by using a barrier so all reads
        // from the constant pool are safe.
        make_ref_assume_memory_fence_handle(
            Self::broker(this),
            JSHeapBroker::canonical_persistent_handle_handle::<_, Tagged<T_2>>(
                Self::broker(this),
                cast::<T_2, Object, _, Handle<T_2>>(BytecodeArrayIterator::get_constant_for_operand_local_isolate(
                    Self::bytecode_iterator(this),
                    operand_index,
                    (*this).local_isolate,
                )),
            ),
        )
    }

    #[inline]
    pub unsafe fn new_node_node_true(
        this: *mut Self,
        op: *const Operator,
        n0: *mut Node,
        nodes: TNode<True>,
        nodes_2: *mut Node,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 3] = [n0, nodes.to_node_ptr(), nodes_2];
        Self::make_node(this, op, arraysize_2!(buffer), &raw mut buffer as *const *mut Node, false)
    }

    #[inline]
    pub unsafe fn new_node_node_with_4_nodes(
        this: *mut Self,
        op: *const Operator,
        n0: *mut Node,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
        nodes_4: *mut Node,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 5] = [n0, nodes, nodes_2, nodes_3, nodes_4];
        Self::make_node(this, op, arraysize_2!(buffer), &raw mut buffer as *const *mut Node, false)
    }

    #[inline]
    pub unsafe fn new_node_node_with_3_nodes(
        this: *mut Self,
        op: *const Operator,
        n0: *mut Node,
        nodes: *mut Node,
        nodes_2: *mut Node,
        nodes_3: *mut Node,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 4] = [n0, nodes, nodes_2, nodes_3];
        Self::make_node(this, op, arraysize_2!(buffer), &raw mut buffer as *const *mut Node, false)
    }

    #[inline]
    pub unsafe fn new_node_node_with_2_nodes(
        this: *mut Self,
        op: *const Operator,
        n0: *mut Node,
        nodes: *mut Node,
        nodes_2: *mut Node,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 3] = [n0, nodes, nodes_2];
        Self::make_node(this, op, arraysize_2!(buffer), &raw mut buffer as *const *mut Node, false)
    }

    #[inline]
    pub unsafe fn new_node_node_with_node(
        this: *mut Self,
        op: *const Operator,
        n0: *mut Node,
        nodes: *mut Node,
    ) -> *mut Node {
        let mut buffer: [*mut Node; 2] = [n0, nodes];
        Self::make_node(this, op, arraysize_2!(buffer), &raw mut buffer as *const *mut Node, false)
    }

    /// Helpers to create new control nodes.
    #[inline]
    pub unsafe fn new_if_true(this: *mut Self) -> *mut Node {
        Self::new_node(this, CommonOperatorBuilder::if_true(Self::common(this)), false)
    }

    #[inline]
    pub unsafe fn new_if_false(this: *mut Self) -> *mut Node {
        Self::new_node(this, CommonOperatorBuilder::if_false(Self::common(this)), false)
    }

    #[inline]
    pub unsafe fn new_if_value(this: *mut Self, value: i32) -> *mut Node {
        Self::new_node(this, CommonOperatorBuilder::if_value(Self::common(this), value, 0, BranchHint::None), false)
    }

    #[inline]
    pub unsafe fn new_if_default(this: *mut Self) -> *mut Node {
        Self::new_node(this, CommonOperatorBuilder::if_default(Self::common(this), BranchHint::None), false)
    }

    #[inline]
    pub unsafe fn new_merge(this: *mut Self) -> *mut Node {
        Self::new_node(this, CommonOperatorBuilder::merge(Self::common(this), 1), true)
    }

    #[inline]
    pub unsafe fn new_loop(this: *mut Self, feedback: *const FeedbackSource) -> *mut Node {
        Self::new_node(this, CommonOperatorBuilder::loop_(Self::common(this), 1, feedback), true)
    }

    #[inline]
    pub unsafe fn new_branch(this: *mut Self, condition: *mut Node, hint: BranchHint) -> *mut Node {
        Self::new_node_node_operator(
            this,
            CommonOperatorBuilder::branch(Self::common(this), hint, BranchSemantics::Unspecified),
            condition,
        )
    }

    #[inline]
    pub unsafe fn new_switch(this: *mut Self, condition: *mut Node, control_output_count: i32) -> *mut Node {
        Self::new_node_node_operator(
            this,
            CommonOperatorBuilder::switch(Self::common(this), control_output_count as usize),
            condition,
        )
    }

    /// In the common case, frame states are conceptually "after" a given
    /// operation and at the current bytecode offset.
    #[inline]
    pub unsafe fn prepare_frame_state(this: *mut Self, node: *mut Node, combine: OutputFrameStateCombine) {
        if !OperatorProperties::has_frame_state_input(Node::op(node)) {
            return;
        }
        let offset = BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this));
        Self::prepare_frame_state_with_bailout_id(
            this,
            node,
            combine,
            BytecodeOffset::new(offset),
            BytecodeAnalysis::get_out_liveness_for(Self::bytecode_analysis(this), offset),
        );
    }

    /// For function-entry stack checks, they're conceptually "before" the first
    /// bytecode and at a special marker bytecode offset.
    /// In the case of FE stack checks, the current bytecode is also the first
    /// bytecode, so we use a special marker bytecode offset to signify a virtual
    /// bytecode before the first physical bytecode.
    #[inline]
    pub unsafe fn prepare_frame_state_for_function_entry_stack_check(this: *mut Self, node: *mut Node) {
        rt::dcheck!(BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)) == 0);
        rt::dcheck!(OperatorProperties::has_frame_state_input(Node::op(node)));
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSStackCheck));
        Self::prepare_frame_state_with_bailout_id(
            this,
            node,
            OutputFrameStateCombine::ignore(),
            BytecodeOffset::new(FUNCTION_ENTRY_BYTECODE_OFFSET),
            BytecodeAnalysis::get_in_liveness_for(Self::bytecode_analysis(this), 0),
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
    pub unsafe fn prepare_frame_state_for_osr_entry_stack_check(this: *mut Self, node: *mut Node) {
        rt::dcheck!(OperatorProperties::has_frame_state_input(Node::op(node)));
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSStackCheck));
        let offset = BytecodeAnalysis::osr_bailout_id(Self::bytecode_analysis(this)).to_int();
        Self::prepare_frame_state_with_bailout_id(
            this,
            node,
            OutputFrameStateCombine::ignore(),
            BytecodeOffset::new(offset),
            BytecodeAnalysis::get_out_liveness_for(Self::bytecode_analysis(this), offset),
        );
    }

    #[inline]
    pub unsafe fn build_call(
        this: *mut Self,
        receiver_mode: ConvertReceiverMode,
        args: initializer_list<*mut Node>,
        source: FeedbackSource,
    ) {
        Self::build_call_ptr(this, receiver_mode, args.begin(), args.size(), source);
    }

    /// Growth increment for the temporary buffer used to construct input lists to
    /// new nodes.
    pub const INPUT_BUFFER_SIZE_INCREMENT: i32 = 64;

    #[inline]
    pub unsafe fn make_ref_for_constant_pool_operand_object(this: *mut Self, operand_index: i32) -> ObjectRef {
        // The BytecodeArray itself was fetched by using a barrier so all reads
        // from the constant pool are safe.
        make_ref_assume_memory_fence_handle_object(
            Self::broker(this),
            JSHeapBroker::canonical_persistent_handle_handle::<_, TaggedObject>(
                Self::broker(this),
                cast::<Object, Object, _, Handle<Object>>(
                    BytecodeArrayIterator::get_constant_for_operand_local_isolate(
                        Self::bytecode_iterator(this),
                        operand_index,
                        (*this).local_isolate,
                    ),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph((*this).jsgraph as *const MachineGraph)
    }

    #[inline]
    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common((*this).jsgraph as *const MachineGraph)
    }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { TFGraph::zone(Self::graph(this)) }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    #[inline]
    pub unsafe fn javascript(this: *const Self) -> *mut JSOperatorBuilder { JSGraph::javascript((*this).jsgraph) }

    #[inline]
    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified((*this).jsgraph)
    }

    #[inline]
    pub unsafe fn local_zone(this: *const Self) -> *mut Zone { (*this).local_zone }

    #[inline]
    pub unsafe fn bytecode_array(this: *const Self) -> BytecodeArrayRef { (*this).bytecode_array }

    #[inline]
    pub unsafe fn feedback_vector(this: *const Self) -> FeedbackVectorRef { (*this).feedback_vector }

    #[inline]
    pub unsafe fn type_hint_lowering(this: *const Self) -> *const JSTypeHintLowering {
        &raw const (*this).type_hint_lowering
    }

    #[inline]
    pub unsafe fn frame_state_function_info(this: *const Self) -> *const FrameStateFunctionInfo {
        (*this).frame_state_function_info
    }

    #[inline]
    pub unsafe fn source_position_iterator(this: *mut Self) -> *mut SourcePositionTableIterator {
        &raw mut (*this).source_position_iterator
    }

    #[inline]
    pub unsafe fn bytecode_iterator(this: *mut Self) -> *mut BytecodeArrayIterator {
        &raw mut (*this).bytecode_iterator
    }

    #[inline]
    pub unsafe fn bytecode_analysis(this: *const Self) -> *const BytecodeAnalysis {
        &raw const (*this).bytecode_analysis
    }

    #[inline]
    pub unsafe fn set_currently_peeled_loop_offset(this: *mut Self, offset: i32) {
        (*this).currently_peeled_loop_offset = offset;
    }

    #[inline]
    pub unsafe fn skip_first_stack_check(this: *const Self) -> bool { (*this).skip_first_stack_and_tierup_check }

    #[inline]
    pub unsafe fn current_exception_handler(this: *const Self) -> u32 { (*this).current_exception_handler }

    #[inline]
    pub unsafe fn set_current_exception_handler(this: *mut Self, index: u32) {
        (*this).current_exception_handler = index;
    }

    #[inline]
    pub unsafe fn needs_eager_checkpoint(this: *const Self) -> bool { (*this).needs_eager_checkpoint }

    #[inline]
    pub unsafe fn mark_as_needing_eager_checkpoint(this: *mut Self, value: bool) {
        (*this).needs_eager_checkpoint = value;
    }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }

    #[inline]
    pub unsafe fn native_context(this: *const Self) -> NativeContextRef { (*this).native_context }

    #[inline]
    pub unsafe fn shared_info(this: *const Self) -> SharedFunctionInfoRef { (*this).shared_info }

    pub const BINARY_OPERATION_HINT_INDEX: i32 = 1;

    pub const COMPARE_OPERATION_HINT_INDEX: i32 = 1;
}

impl rt::Destroy for BytecodeGraphBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGraphBuilder) { BytecodeGraphBuilder::destroy(this) }
}

/// The abstract execution environment simulates the content of the interpreter
/// register file. The environment performs SSA-renaming of all tracked nodes at
/// split and merge points in the control flow.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphBuilderEnvironment {
    pub builder: *mut BytecodeGraphBuilder,
    pub register_count: i32,
    pub parameter_count: i32,
    pub context: *mut Node,
    pub control_dependency: *mut Node,
    pub effect_dependency: *mut Node,
    pub values: NodeVector,
    pub parameters_state_values: *mut Node,
    pub generator_state: *mut Node,
    pub register_base: i32,
    pub accumulator_base: i32,
}

/// Specifies whether environment binding methods should attach frame state
/// inputs to nodes representing the value being bound. This is done because
/// the {OutputFrameStateCombine} is closely related to the binding method.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FrameStateAttachmentMode {
    AttachFrameState,
    DontAttachFrameState,
}

impl BytecodeGraphBuilderEnvironment {
    #[inline]
    pub unsafe fn parameter_count(this: *const Self) -> i32 { (*this).parameter_count }

    #[inline]
    pub unsafe fn register_count(this: *const Self) -> i32 { (*this).register_count }

    /// Effect dependency tracked by this environment.
    #[inline]
    pub unsafe fn get_effect_dependency(this: *mut Self) -> *mut Node { (*this).effect_dependency }

    #[inline]
    pub unsafe fn update_effect_dependency(this: *mut Self, dependency: *mut Node) {
        (*this).effect_dependency = dependency;
    }

    /// Control dependency tracked by this environment.
    #[inline]
    pub unsafe fn get_control_dependency(this: *const Self) -> *mut Node { (*this).control_dependency }

    #[inline]
    pub unsafe fn update_control_dependency(this: *mut Self, dependency: *mut Node) {
        (*this).control_dependency = dependency;
    }

    #[inline]
    pub unsafe fn context(this: *const Self) -> *mut Node { (*this).context }

    #[inline]
    pub unsafe fn set_context(this: *mut Self, new_context: *mut Node) { (*this).context = new_context; }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { BytecodeGraphBuilder::local_zone((*this).builder) }

    #[inline]
    pub unsafe fn graph(this: *const Self) -> *mut TFGraph { BytecodeGraphBuilder::graph((*this).builder) }

    #[inline]
    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder {
        BytecodeGraphBuilder::common((*this).builder)
    }

    #[inline]
    pub unsafe fn builder(this: *const Self) -> *mut BytecodeGraphBuilder { (*this).builder }

    #[inline]
    pub unsafe fn values(this: *const Self) -> *const NodeVector { &raw const (*this).values }

    #[inline]
    pub unsafe fn values_mut(this: *mut Self) -> *mut NodeVector { &raw mut (*this).values }

    #[inline]
    pub unsafe fn register_base(this: *const Self) -> i32 { (*this).register_base }

    #[inline]
    pub unsafe fn accumulator_base(this: *const Self) -> i32 { (*this).accumulator_base }
}

/// A helper for creating a temporary sub-environment for simple branches.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubEnvironment {
    pub builder: *mut BytecodeGraphBuilder,
    pub parent: *mut BytecodeGraphBuilderEnvironment,
}

impl SubEnvironment {
    #[inline]
    pub unsafe fn new(builder: *mut BytecodeGraphBuilder) -> Self {
        Self { builder, parent: BytecodeGraphBuilderEnvironment::copy(BytecodeGraphBuilder::environment(builder)) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeGraphBuilder::set_environment((*this).builder, (*this).parent); }
}

impl rt::Destroy for SubEnvironment {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubEnvironment) { SubEnvironment::destroy(this) }
}

impl BytecodeGraphBuilderEnvironment {
    /// Issues:
    /// - Scopes - intimately tied to AST. Need to eval what is needed.
    /// - Need to resolve closure parameter treatment.
    pub unsafe fn construct_with_builder(
        this: *mut Self,
        builder: *mut BytecodeGraphBuilder,
        register_count: i32,
        parameter_count: i32,
        incoming_new_target_or_generator: Register,
        control_dependency: *mut Node,
    ) {
        (*this).builder = builder;
        (*this).register_count = register_count;
        (*this).parameter_count = parameter_count;
        (*this).control_dependency = control_dependency;
        (*this).effect_dependency = control_dependency;
        (*this).values = NodeVector::new(BytecodeGraphBuilder::local_zone(builder));
        (*this).parameters_state_values = ptr::null_mut();
        (*this).generator_state = ptr::null_mut();
        // The layout of values is:
        //
        // [receiver] [parameters] [registers] [accumulator]
        //
        // parameter[0] is the receiver (this), parameters 1..N are the
        // parameters supplied to the method (arg0..argN-1). The accumulator
        // is stored separately.

        // Parameters including the receiver
        for i in 0..parameter_count {
            let debug_name: *const i8 = if i == 0 { c"%this".as_ptr() } else { ptr::null() };
            let parameter = BytecodeGraphBuilder::get_parameter(builder, i, debug_name);
            NodeVector::push_back_copy(Self::values_mut(this), &raw const parameter);
        }
        // Registers
        (*this).register_base = NodeVector::size(Self::values_mut(this)) as i32;
        let undefined_constant = JSGraph::undefined_constant(BytecodeGraphBuilder::jsgraph(builder)).to_node_ptr();
        NodeVector::insert_ptr_ptr(
            Self::values_mut(this),
            NodeVector::end_mut(Self::values_mut(this)),
            register_count as usize,
            &raw const undefined_constant,
        );
        // Accumulator
        (*this).accumulator_base = NodeVector::size(Self::values_mut(this)) as i32;
        NodeVector::push_back_copy(Self::values_mut(this), &raw const undefined_constant);
        // Context
        let context_index = Linkage::get_js_call_context_param_index(parameter_count);
        (*this).context = BytecodeGraphBuilder::get_parameter(builder, context_index, c"%context".as_ptr());
        // Incoming new.target or generator register
        if incoming_new_target_or_generator.is_valid() {
            let new_target_index = Linkage::get_js_call_new_target_param_index(parameter_count);
            let new_target_node =
                BytecodeGraphBuilder::get_parameter(builder, new_target_index, c"%new.target".as_ptr());
            let values_index = Self::register_to_values_index(this, incoming_new_target_or_generator);
            *NodeVector::at_mut(Self::values_mut(this), values_index as usize) = new_target_node;
        }
    }

    pub unsafe fn construct(this: *mut Self, other: *const Self) {
        (*this).builder = (*other).builder;
        (*this).register_count = (*other).register_count;
        (*this).parameter_count = (*other).parameter_count;
        (*this).context = (*other).context;
        (*this).control_dependency = (*other).control_dependency;
        (*this).effect_dependency = (*other).effect_dependency;
        (*this).values = NodeVector::new(Self::zone(other));
        (*this).parameters_state_values = (*other).parameters_state_values;
        (*this).generator_state = (*other).generator_state;
        (*this).register_base = (*other).register_base;
        (*this).accumulator_base = (*other).accumulator_base;
        NodeVector::assign_other(&raw mut (*this).values, &raw const (*other).values);
    }
}

rt::forward!(BytecodeGraphBuilderEnvironment as ConstructWithOther<*const BytecodeGraphBuilderEnvironment>: construct(this: *mut Self, other: *const Self) = Self::construct);

impl BytecodeGraphBuilderEnvironment {
    pub unsafe fn register_to_values_index(this: *const Self, the_register: Register) -> i32 {
        if the_register.is_parameter() {
            the_register.to_parameter_index()
        } else {
            the_register.index().wrapping_add(Self::register_base(this))
        }
    }

    pub unsafe fn lookup_accumulator(this: *const Self) -> *mut Node {
        *NodeVector::at(Self::values(this), (*this).accumulator_base as usize)
    }

    // DCHECK_NOT_NULL(generator_state);
    pub unsafe fn lookup_generator_state(this: *const Self) -> *mut Node { (*this).generator_state }

    pub unsafe fn lookup_register(this: *const Self, the_register: Register) -> *mut Node {
        if the_register.is_current_context() {
            Self::context(this)
        } else if the_register.is_function_closure() {
            BytecodeGraphBuilder::get_function_closure(Self::builder(this))
        } else {
            let values_index = Self::register_to_values_index(this, the_register);
            *NodeVector::at(Self::values(this), values_index as usize)
        }
    }

    pub unsafe fn bind_accumulator(this: *mut Self, node: *mut Node, mode: FrameStateAttachmentMode) {
        if matches!(mode, FrameStateAttachmentMode::AttachFrameState) {
            BytecodeGraphBuilder::prepare_frame_state(Self::builder(this), node, OutputFrameStateCombine::poke_at(0));
        }
        *NodeVector::at_mut(Self::values_mut(this), (*this).accumulator_base as usize) = node;
    }

    pub unsafe fn bind_generator_state(this: *mut Self, node: *mut Node) { (*this).generator_state = node; }

    pub unsafe fn bind_register(
        this: *mut Self,
        the_register: Register,
        node: *mut Node,
        mode: FrameStateAttachmentMode,
    ) {
        let values_index = Self::register_to_values_index(this, the_register);
        if matches!(mode, FrameStateAttachmentMode::AttachFrameState) {
            BytecodeGraphBuilder::prepare_frame_state(
                Self::builder(this),
                node,
                OutputFrameStateCombine::poke_at((*this).accumulator_base.wrapping_sub(values_index) as usize),
            );
        }
        *NodeVector::at_mut(Self::values_mut(this), values_index as usize) = node;
    }

    pub unsafe fn bind_registers_to_projections(
        this: *mut Self,
        first_reg: Register,
        node: *mut Node,
        mode: FrameStateAttachmentMode,
    ) {
        let values_index = Self::register_to_values_index(this, first_reg);
        if matches!(mode, FrameStateAttachmentMode::AttachFrameState) {
            BytecodeGraphBuilder::prepare_frame_state(
                Self::builder(this),
                node,
                OutputFrameStateCombine::poke_at((*this).accumulator_base.wrapping_sub(values_index) as usize),
            );
        }
        let mut i: i32 = 0;
        while i < Operator::value_output_count(Node::op(node)) {
            *NodeVector::at_mut(Self::values_mut(this), values_index.wrapping_add(i) as usize) =
                BytecodeGraphBuilder::new_node_node_operator(
                    Self::builder(this),
                    CommonOperatorBuilder::projection(Self::common(this), i as usize),
                    node,
                );
            i += 1;
        }
    }

    pub unsafe fn record_after_state(this: *mut Self, node: *mut Node, mode: FrameStateAttachmentMode) {
        if matches!(mode, FrameStateAttachmentMode::AttachFrameState) {
            BytecodeGraphBuilder::prepare_frame_state(Self::builder(this), node, OutputFrameStateCombine::ignore());
        }
    }

    pub unsafe fn copy(this: *mut Self) -> *mut Self { Zone::make_ptr::<Self, *const Self>(Self::zone(this), this) }

    pub unsafe fn merge(this: *mut Self, other: *mut Self, liveness: *const BytecodeLivenessState) {
        // Create a merge of the control dependencies of both environments and update
        // the current environment's control dependency accordingly.
        let control = BytecodeGraphBuilder::merge_control(
            Self::builder(this),
            Self::get_control_dependency(this),
            Self::get_control_dependency(other),
        );
        Self::update_control_dependency(this, control);
        // Create a merge of the effect dependencies of both environments and update
        // the current environment's effect dependency accordingly.
        let effect = BytecodeGraphBuilder::merge_effect(
            Self::builder(this),
            Self::get_effect_dependency(this),
            Self::get_effect_dependency(other),
            control,
        );
        Self::update_effect_dependency(this, effect);
        // Introduce Phi nodes for values that are live and have differing inputs at
        // the merge point, potentially extending an existing Phi node if possible.
        (*this).context =
            BytecodeGraphBuilder::merge_value(Self::builder(this), (*this).context, (*other).context, control);
        let mut i: i32 = 0;
        while i < Self::parameter_count(this) {
            *NodeVector::index_mut(&raw mut (*this).values, i as usize) = BytecodeGraphBuilder::merge_value(
                Self::builder(this),
                *NodeVector::index_mut(&raw mut (*this).values, i as usize),
                *NodeVector::index_mut(&raw mut (*other).values, i as usize),
                control,
            );
            i += 1;
        }
        let mut i: i32 = 0;
        while i < Self::register_count(this) {
            let index = Self::register_base(this).wrapping_add(i);
            if liveness.is_null() || BytecodeLivenessState::register_is_live(liveness, i) {
                *NodeVector::index_mut(&raw mut (*this).values, index as usize) = BytecodeGraphBuilder::merge_value(
                    Self::builder(this),
                    *NodeVector::index_mut(&raw mut (*this).values, index as usize),
                    *NodeVector::index_mut(&raw mut (*other).values, index as usize),
                    control,
                );
            } else {
                *NodeVector::index_mut(&raw mut (*this).values, index as usize) =
                    JSGraph::optimized_out_constant(BytecodeGraphBuilder::jsgraph(Self::builder(this))).to_node_ptr();
            }
            i += 1;
        }
        if liveness.is_null() || BytecodeLivenessState::accumulator_is_live(liveness) {
            // DCHECK_NE(values[accumulator_base()], builder()->jsgraph()->optimized_out_constant());
            // DCHECK_NE(other->values[accumulator_base()], builder()->jsgraph()->optimized_out_constant());
            *NodeVector::index_mut(&raw mut (*this).values, Self::accumulator_base(this) as usize) =
                BytecodeGraphBuilder::merge_value(
                    Self::builder(this),
                    *NodeVector::index_mut(&raw mut (*this).values, Self::accumulator_base(this) as usize),
                    *NodeVector::index_mut(&raw mut (*other).values, Self::accumulator_base(this) as usize),
                    control,
                );
        } else {
            *NodeVector::index_mut(&raw mut (*this).values, Self::accumulator_base(this) as usize) =
                JSGraph::optimized_out_constant(BytecodeGraphBuilder::jsgraph(Self::builder(this))).to_node_ptr();
        }
        if !(*this).generator_state.is_null() {
            rt::dcheck!(!(*other).generator_state.is_null());
            (*this).generator_state = BytecodeGraphBuilder::merge_value(
                Self::builder(this),
                (*this).generator_state,
                (*other).generator_state,
                control,
            );
        }
    }

    pub unsafe fn prepare_for_loop(
        this: *mut Self,
        assignments: *const BytecodeLoopAssignments,
        liveness: *const BytecodeLivenessState,
        feedback: *const FeedbackSource,
    ) {
        // Create a control node for the loop header.
        let control = BytecodeGraphBuilder::new_loop(Self::builder(this), feedback);
        // Create a Phi for external effects.
        let effect =
            BytecodeGraphBuilder::new_effect_phi(Self::builder(this), 1, Self::get_effect_dependency(this), control);
        Self::update_effect_dependency(this, effect);
        // Create Phis for any values that are live on entry to the loop and may be
        // updated by the end of the loop.
        (*this).context = BytecodeGraphBuilder::new_phi(Self::builder(this), 1, (*this).context, control);
        let mut i: i32 = 0;
        while i < Self::parameter_count(this) {
            if BytecodeLoopAssignments::contains_parameter(assignments, i) {
                *NodeVector::index_mut(&raw mut (*this).values, i as usize) = BytecodeGraphBuilder::new_phi(
                    Self::builder(this),
                    1,
                    *NodeVector::index_mut(&raw mut (*this).values, i as usize),
                    control,
                );
            }
            i += 1;
        }
        let mut i: i32 = 0;
        while i < Self::register_count(this) {
            if BytecodeLoopAssignments::contains_local(assignments, i)
                && (liveness.is_null() || BytecodeLivenessState::register_is_live(liveness, i))
            {
                let index = Self::register_base(this).wrapping_add(i);
                *NodeVector::index_mut(&raw mut (*this).values, index as usize) = BytecodeGraphBuilder::new_phi(
                    Self::builder(this),
                    1,
                    *NodeVector::index_mut(&raw mut (*this).values, index as usize),
                    control,
                );
            }
            i += 1;
        }
        // The accumulator should not be live on entry.
        rt::dcheck!(!!liveness.is_null() || !BytecodeLivenessState::accumulator_is_live(liveness));
        if !(*this).generator_state.is_null() {
            (*this).generator_state =
                BytecodeGraphBuilder::new_phi(Self::builder(this), 1, (*this).generator_state, control);
        }
        // Connect to the loop end.
        let terminate = TFGraph::new_node_with_2_nodes(
            BytecodeGraphBuilder::graph(Self::builder(this)),
            CommonOperatorBuilder::terminate(BytecodeGraphBuilder::common(Self::builder(this))),
            effect,
            control,
        );
        NodeVector::push_back_copy(&raw mut (*Self::builder(this)).exit_controls, &raw const terminate);
    }

    pub unsafe fn fill_with_osr_values(this: *mut Self) {
        let start = TFGraph::start(Self::graph(this));
        // Create OSR values for each environment value.
        Self::set_context(
            this,
            TFGraph::new_node_with_node(
                Self::graph(this),
                CommonOperatorBuilder::osr_value(Self::common(this), Linkage::OSR_CONTEXT_SPILL_SLOT_INDEX),
                start,
            ),
        );
        let size = NodeVector::size(Self::values_mut(this)) as i32;
        for i in 0..size {
            let mut idx = i; // Indexing scheme follows {StandardFrame}, adapt accordingly.
            if i >= Self::register_base(this) {
                idx = idx.wrapping_add(UnoptimizedFrameConstants::EXTRA_SLOT_COUNT);
            }
            if i >= Self::accumulator_base(this) {
                idx = Linkage::OSR_ACCUMULATOR_REGISTER_INDEX;
            }
            *NodeVector::at_mut(Self::values_mut(this), i as usize) = TFGraph::new_node_with_node(
                Self::graph(this),
                CommonOperatorBuilder::osr_value(Self::common(this), idx),
                start,
            );
        }
    }

    pub unsafe fn state_values_require_update(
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
            if inputs.index(i) != *values.offset(i as isize) {
                return true;
            }
        }
        false
    }

    pub unsafe fn prepare_for_loop_exit(
        this: *mut Self,
        loop_: *mut Node,
        assignments: *const BytecodeLoopAssignments,
        liveness: *const BytecodeLivenessState,
    ) {
        rt::dcheck!(matches!(Node::opcode(loop_), IrOpcodeValue::Loop));
        let control = Self::get_control_dependency(this);
        // Create the loop exit node.
        let loop_exit = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::loop_exit(Self::common(this)),
            control,
            loop_,
        );
        Self::update_control_dependency(this, loop_exit);
        // Rename the effect.
        let effect_rename = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::loop_exit_effect(Self::common(this)),
            Self::get_effect_dependency(this),
            loop_exit,
        );
        Self::update_effect_dependency(this, effect_rename);
        // TODO(jarin) We should also rename context here. However, unconditional
        // renaming confuses global object and native context specialization.
        // We should only rename if the context is assigned in the loop.

        // Rename the environment values if they were assigned in the loop and are
        // live after exiting the loop.
        let mut i: i32 = 0;
        while i < Self::parameter_count(this) {
            if BytecodeLoopAssignments::contains_parameter(assignments, i) {
                let rename = TFGraph::new_node_with_2_nodes(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit_value(Self::common(this), MachineRepresentation::Tagged),
                    *NodeVector::index_mut(&raw mut (*this).values, i as usize),
                    loop_exit,
                );
                *NodeVector::index_mut(&raw mut (*this).values, i as usize) = rename;
            }
            i += 1;
        }
        let mut i: i32 = 0;
        while i < Self::register_count(this) {
            if BytecodeLoopAssignments::contains_local(assignments, i)
                && (liveness.is_null() || BytecodeLivenessState::register_is_live(liveness, i))
            {
                let rename = TFGraph::new_node_with_2_nodes(
                    Self::graph(this),
                    CommonOperatorBuilder::loop_exit_value(Self::common(this), MachineRepresentation::Tagged),
                    *NodeVector::index_mut(&raw mut (*this).values, Self::register_base(this).wrapping_add(i) as usize),
                    loop_exit,
                );
                *NodeVector::index_mut(&raw mut (*this).values, Self::register_base(this).wrapping_add(i) as usize) =
                    rename;
            }
            i += 1;
        }
        if liveness.is_null() || BytecodeLivenessState::accumulator_is_live(liveness) {
            let rename = TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                CommonOperatorBuilder::loop_exit_value(Self::common(this), MachineRepresentation::Tagged),
                *NodeVector::index_mut(&raw mut (*this).values, Self::accumulator_base(this) as usize),
                loop_exit,
            );
            *NodeVector::index_mut(&raw mut (*this).values, Self::accumulator_base(this) as usize) = rename;
        }
        if !(*this).generator_state.is_null() {
            (*this).generator_state = TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                CommonOperatorBuilder::loop_exit_value(Self::common(this), MachineRepresentation::Tagged),
                (*this).generator_state,
                loop_exit,
            );
        }
    }

    pub unsafe fn update_state_values(
        this: *mut Self,
        state_values: *mut *mut Node,
        values: *mut *mut Node,
        count: i32,
    ) {
        if Self::state_values_require_update(this, state_values, values, count) {
            let op = CommonOperatorBuilder::state_values(Self::common(this), count, SparseInputMask::dense());
            *state_values = TFGraph::new_node_with_input_count(Self::graph(this), op, count, values, false);
        }
    }

    pub unsafe fn get_state_values_from_cache(
        this: *mut Self,
        values: *mut *mut Node,
        count: i32,
        liveness: *const BytecodeLivenessState,
    ) -> *mut Node {
        StateValuesCache::get_node_for_values(
            &raw mut (*(*this).builder).state_values_cache,
            values,
            count as usize,
            liveness,
        )
    }

    /// Preserve a checkpoint of the environment for the IR graph. Any
    /// further mutation of the environment will not affect checkpoints.
    pub unsafe fn checkpoint(
        this: *mut Self,
        bailout_id: BytecodeOffset,
        combine: OutputFrameStateCombine,
        liveness: *const BytecodeLivenessState,
    ) -> *mut Node {
        if Self::parameter_count(this) == Self::register_count(this) {
            // Reuse the state-value cache if the number of local registers happens
            // to match the parameter count.
            (*this).parameters_state_values = Self::get_state_values_from_cache(
                this,
                NodeVector::at_mut(Self::values_mut(this), 0),
                Self::parameter_count(this),
                ptr::null(),
            );
        } else {
            Self::update_state_values(
                this,
                &raw mut (*this).parameters_state_values,
                NodeVector::at_mut(Self::values_mut(this), 0),
                Self::parameter_count(this),
            );
        }
        let registers_state_values = Self::get_state_values_from_cache(
            this,
            NodeVector::at_mut(Self::values_mut(this), Self::register_base(this) as usize),
            Self::register_count(this),
            liveness,
        );
        let accumulator_is_live = liveness.is_null() || BytecodeLivenessState::accumulator_is_live(liveness);
        let accumulator_state_value: *mut Node =
            if accumulator_is_live && combine.ne(OutputFrameStateCombine::poke_at(0)) {
                *NodeVector::at_mut(Self::values_mut(this), Self::accumulator_base(this) as usize)
            } else {
                JSGraph::optimized_out_constant(BytecodeGraphBuilder::jsgraph(Self::builder(this))).to_node_ptr()
            };
        let op = CommonOperatorBuilder::frame_state(
            Self::common(this),
            bailout_id,
            combine,
            BytecodeGraphBuilder::frame_state_function_info(Self::builder(this)),
        );
        let result = TFGraph::new_node_with_6_nodes(
            Self::graph(this),
            op,
            (*this).parameters_state_values,
            registers_state_values,
            accumulator_state_value,
            Self::context(this),
            BytecodeGraphBuilder::get_function_closure(Self::builder(this)),
            TFGraph::start(BytecodeGraphBuilder::graph(Self::builder(this))),
        );
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodePositionDecorator {
    pub base: GraphDecorator,
    pub node_origins: *mut NodeOriginTable,
}

impl BytecodePositionDecorator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphDecorator::destroy(this as *mut GraphDecorator); }

    #[inline]
    pub unsafe fn new(node_origins: *mut NodeOriginTable) -> Self {
        let mut this = Self { base: GraphDecorator::new(), node_origins };
        this.base.vptr = rt::table!(BYTECODE_POSITION_DECORATOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn decorate(this: *mut Self, node: *mut Node) {
        NodeOriginTable::set_node_origin_u32_origin_kind(
            (*this).node_origins,
            Node::id(node),
            OriginKind::JSBytecode,
            NodeOriginTable::get_current_bytecode_position((*this).node_origins) as u32,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodePositionDecoratorVtable {
    pub destroy: unsafe fn(*mut BytecodePositionDecorator),
    pub delete: unsafe fn(*mut BytecodePositionDecorator),
    pub decorate: unsafe fn(*mut BytecodePositionDecorator, *mut Node),
}

pub static BYTECODE_POSITION_DECORATOR_VTABLE: rt::Const<(rt::VTable<BytecodePositionDecoratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytecodePositionDecoratorVtable {
            destroy: BytecodePositionDecorator::destroy,
            delete: |p0| unsafe {
                BytecodePositionDecorator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<BytecodePositionDecorator>());
            },
            decorate: BytecodePositionDecorator::decorate,
        },
    },));

impl BytecodeGraphBuilder {
    pub unsafe fn construct(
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
        flags: BytecodeGraphBuilderFlags,
        tick_counter: *mut TickCounter,
        observe_node_info: *const ObserveNodeInfo,
    ) {
        (*this).broker = broker;
        (*this).local_isolate = if !JSHeapBroker::local_isolate((*this).broker).is_null() {
            JSHeapBroker::local_isolate((*this).broker)
        } else {
            Isolate::as_local_isolate(JSHeapBroker::isolate((*this).broker))
        };
        (*this).local_zone = local_zone;
        (*this).jsgraph = jsgraph;
        (*this).native_context = native_context;
        (*this).shared_info = shared_info;
        (*this).bytecode_array = bytecode;
        (*this).feedback_cell = feedback_cell;
        (*this).feedback_vector = FeedbackCellRef::feedback_vector(&raw const feedback_cell, broker).value();
        (*this).invocation_frequency = *invocation_frequency;
        JSTypeHintLowering::construct(
            &raw mut (*this).type_hint_lowering,
            broker,
            jsgraph,
            (*this).feedback_vector,
            <Flags<JSTypeHintLoweringFlag, u32>>::from_flag_js_type_hint_lowering_flag(
                if bitand_4(flags, bytecode_graph_builder_flag::BAILOUT_ON_UNINITIALIZED).to_mask_type() != 0 {
                    JSTypeHintLoweringFlag::BailoutOnUninitialized
                } else {
                    JSTypeHintLoweringFlag::NoFlags
                },
            ),
        );
        (*this).frame_state_function_info = CommonOperatorBuilder::create_frame_state_function_info(
            Self::common(this),
            FrameStateType::UnoptimizedFunction,
            BytecodeArrayRef::parameter_count(&Self::bytecode_array(this)),
            BytecodeArrayRef::max_arguments(&Self::bytecode_array(this)),
            BytecodeArrayRef::register_count(&Self::bytecode_array(this)),
            SharedFunctionInfoRef::object(&raw const shared_info),
            BytecodeArrayRef::object(&Self::bytecode_array(this)),
        );
        SourcePositionTableIterator::construct_handle(
            &raw mut (*this).source_position_iterator,
            BytecodeArrayRef::source_position_table(&Self::bytecode_array(this), broker),
            IterationFilter::JavaScriptOnly,
            FunctionEntryFilter::SkipFunctionEntry,
        );
        BytecodeArrayIterator::construct(
            &raw mut (*this).bytecode_iterator,
            BytecodeArrayRef::object(&Self::bytecode_array(this)),
            0,
        );
        BytecodeAnalysis::construct(
            &raw mut (*this).bytecode_analysis,
            BytecodeArrayRef::object(&Self::bytecode_array(this)),
            local_zone,
            osr_offset,
            bitand_4(flags, bytecode_graph_builder_flag::ANALYZE_ENVIRONMENT_LIVENESS).to_mask_type() != 0,
        );
        (*this).environment = ptr::null_mut();
        (*this).decorator = ptr::null_mut();
        (*this).osr = !osr_offset.is_none();
        (*this).currently_peeled_loop_offset = -1;
        (*this).skip_first_stack_and_tierup_check =
            bitand_4(flags, bytecode_graph_builder_flag::SKIP_FIRST_STACK_AND_TIERUP_CHECK).to_mask_type() != 0;
        ZoneMap::construct(&raw mut (*this).merge_environments, local_zone);
        ZoneMap::construct(&raw mut (*this).generator_merge_environments, local_zone);
        (*this).cached_parameters = NodeVector::new(local_zone);
        (*this).exception_handlers = ZoneStack::new(local_zone);
        (*this).current_exception_handler = 0;
        (*this).input_buffer_size = 0;
        (*this).input_buffer = ptr::null_mut();
        (*this).code_kind = code_kind;
        (*this).feedback_vector_node = ptr::null_mut();
        (*this).native_context_node = ptr::null_mut();
        (*this).needs_eager_checkpoint = true;
        (*this).function_closure = SetOncePointer::<Node, *mut Node>::new();
        (*this).exit_controls = NodeVector::new(local_zone);
        StateValuesCache::construct(&raw mut (*this).state_values_cache, jsgraph);
        (*this).node_origins = node_origins;
        (*this).source_positions = source_positions;
        (*this).start_position =
            SourcePosition::new(SharedFunctionInfoRef::start_position(&raw const shared_info), inlining_id);
        (*this).tick_counter = tick_counter;
        (*this).observe_node_info = *observe_node_info;
    }

    /// Get or create the node that represents the outer function closure.
    pub unsafe fn get_function_closure(this: *mut Self) -> *mut Node {
        if !(*this).function_closure.is_set() {
            let index = Linkage::JS_CALL_CLOSURE_PARAM_INDEX;
            let node = Self::get_parameter(this, index, c"%closure".as_ptr());
            SetOncePointer::set(&raw mut (*this).function_closure, node);
        }
        (*this).function_closure.get()
    }

    /// Get or create the node for this parameter index. If such a node is
    /// already cached, it is returned directly and the {debug_name_hint} is
    /// ignored.
    pub unsafe fn get_parameter(this: *mut Self, parameter_index: i32, debug_name_hint: *const i8) -> *mut Node {
        // We use negative indices for some parameters.
        rt::dcheck!(ParameterInfo::MIN_INDEX <= parameter_index);
        let index = parameter_index.wrapping_sub(ParameterInfo::MIN_INDEX) as usize;
        if NodeVector::size(&raw const (*this).cached_parameters) <= index {
            NodeVector::resize_with_value(
                &raw mut (*this).cached_parameters,
                index.wrapping_add(1),
                &ptr::null_mut::<Node>(),
            );
        }
        if (*NodeVector::index_mut(&raw mut (*this).cached_parameters, index)).is_null() {
            *NodeVector::index_mut(&raw mut (*this).cached_parameters, index) = Self::new_node_node_operator(
                this,
                CommonOperatorBuilder::parameter(Self::common(this), parameter_index, debug_name_hint),
                TFGraph::start(Self::graph(this)),
            );
        }
        *NodeVector::index_mut(&raw mut (*this).cached_parameters, index)
    }

    /// The node representing the current feedback vector is generated once prior
    /// to visiting bytecodes, and is later passed as input to other nodes that
    /// may need it.
    /// TODO(jgruber): Remove feedback_vector() and rename feedback_vector_node()
    /// to feedback_vector() once all uses of the direct heap object reference
    /// have been replaced with a Node* reference.
    pub unsafe fn create_feedback_vector_node(this: *mut Self) {
        rt::dcheck!((*this).feedback_vector_node.is_null());
        (*this).feedback_vector_node = JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            Self::feedback_vector(this).base.base,
            Self::broker(this),
        );
    }

    pub unsafe fn build_load_feedback_cell(this: *mut Self, index: i32) -> *mut Node {
        JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            FeedbackVectorRef::get_closure_feedback_cell(&Self::feedback_vector(this), Self::broker(this), index)
                .base
                .base,
            Self::broker(this),
        )
    }

    /// Same as above for the feedback vector node.
    pub unsafe fn create_native_context_node(this: *mut Self) {
        rt::dcheck!((*this).native_context_node.is_null());
        (*this).native_context_node = JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            Self::native_context(this).base.base.base,
            Self::broker(this),
        );
    }

    /// Builder for loading a native context field.
    pub unsafe fn build_load_native_context_field(this: *mut Self, index: i32) -> *mut Node {
        let result = Self::new_node(
            this,
            JSOperatorBuilder::load_context_no_cell(Self::javascript(this), 0, index as usize, true),
            false,
        );
        NodeProperties::replace_context_input(result, Self::native_context_node(this));
        result
    }

    /// Helper function for creating a feedback source containing type feedback
    /// vector and a feedback slot.
    pub unsafe fn create_feedback_source(this: *mut Self, slot_id: i32) -> FeedbackSource {
        Self::create_feedback_source_feedback_slot(this, FeedbackVector::to_slot(slot_id as isize))
    }

    pub unsafe fn create_feedback_source_feedback_slot(this: *mut Self, slot: FeedbackSlot) -> FeedbackSource {
        rt::local!(v = FeedbackSource::construct_feedback_vector_ref(Self::feedback_vector(this), slot));
        *v
    }

    pub unsafe fn create_feedback_source_for_operand(this: *mut Self, operand_index: i32) -> FeedbackSource {
        Self::create_feedback_source(
            this,
            BytecodeArrayIterator::get_feedback_slot_operand(Self::bytecode_iterator(this), operand_index) as i32,
        )
    }

    /// Creates a graph by visiting bytecodes.
    pub unsafe fn create_graph(this: *mut Self) {
        let _pos_scope = rt::scoped(SourcePositionTableScope::new((*this).source_positions, (*this).start_position));
        if !(*this).node_origins.is_null() {
            Self::add_bytecode_position_decorator(this);
        }
        // Set up the basic structure of the graph. Outputs for {Start} are the formal
        // parameters (including the receiver) plus new target, number of arguments,
        // context and closure.
        let start_output_arity = StartNode::output_arity_for_formal_parameter_count(BytecodeArrayRef::parameter_count(
            &Self::bytecode_array(this),
        ) as i32);
        TFGraph::set_start(
            Self::graph(this),
            TFGraph::new_node_2(
                Self::graph(this),
                CommonOperatorBuilder::start(Self::common(this), start_output_arity),
            ),
        );
        rt::local!(
            env = BytecodeGraphBuilderEnvironment::construct_with_builder(
                this,
                BytecodeArrayRef::register_count(&Self::bytecode_array(this)),
                BytecodeArrayRef::parameter_count(&Self::bytecode_array(this)) as i32,
                BytecodeArrayRef::incoming_new_target_or_generator_register(&Self::bytecode_array(this)),
                TFGraph::start(Self::graph(this))
            )
        );
        Self::set_environment(this, env);
        Self::create_feedback_vector_node(this);
        Self::create_native_context_node(this);
        Self::visit_bytecodes(this);
        // Finish the basic structure of the graph.
        // DCHECK_NE(0u, exit_controls.size());
        let input_count = NodeVector::size(&raw const (*this).exit_controls) as i32;
        let inputs = NodeVector::front_mut(&raw mut (*this).exit_controls);
        let end = TFGraph::new_node_with_input_count(
            Self::graph(this),
            CommonOperatorBuilder::end(Self::common(this), input_count as usize),
            input_count,
            inputs,
            false,
        );
        TFGraph::set_end(Self::graph(this), end);
        if !(*this).node_origins.is_null() {
            Self::remove_bytecode_position_decorator(this);
        }
    }

    /// Prepare information for eager deoptimization. This information is carried
    /// by dedicated {Checkpoint} nodes that are wired into the effect chain.
    /// Conceptually this frame state is "before" a given operation.
    pub unsafe fn prepare_eager_checkpoint(this: *mut Self) {
        if Self::needs_eager_checkpoint(this) {
            // Create an explicit checkpoint node for before the operation. This only
            // needs to happen if we aren't effect-dominated by a {Checkpoint} already.
            Self::mark_as_needing_eager_checkpoint(this, false);
            let node = Self::new_node(this, CommonOperatorBuilder::checkpoint(Self::common(this)), false);
            rt::dcheck!(1 == OperatorProperties::get_frame_state_input_count(Node::op(node)));
            rt::dcheck!(matches!(Node::opcode(NodeProperties::get_frame_state_input(node)), IrOpcodeValue::Dead));
            let bailout_id = BytecodeOffset::new(BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)));
            let liveness_before = BytecodeAnalysis::get_in_liveness_for(
                Self::bytecode_analysis(this),
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            );
            let frame_state_before = BytecodeGraphBuilderEnvironment::checkpoint(
                Self::environment(this),
                bailout_id,
                OutputFrameStateCombine::ignore(),
                liveness_before,
            );
            NodeProperties::replace_frame_state_input(node, frame_state_before);
        }
    }

    /// Prepare information for lazy deoptimization. This information is attached
    /// to the given node and the output value produced by the node is combined.
    ///
    /// The low-level chokepoint - use the variants below instead.
    pub unsafe fn prepare_frame_state_with_bailout_id(
        this: *mut Self,
        node: *mut Node,
        combine: OutputFrameStateCombine,
        bailout_id: BytecodeOffset,
        liveness: *const BytecodeLivenessState,
    ) {
        if OperatorProperties::has_frame_state_input(Node::op(node)) {
            // Add the frame state for after the operation. The node in question has
            // already been created and had a {Dead} frame state input up until now.
            rt::dcheck!(1 == OperatorProperties::get_frame_state_input_count(Node::op(node)));
            rt::dcheck!(matches!(Node::opcode(NodeProperties::get_frame_state_input(node)), IrOpcodeValue::Dead));
            let frame_state_after =
                BytecodeGraphBuilderEnvironment::checkpoint(Self::environment(this), bailout_id, combine, liveness);
            NodeProperties::replace_frame_state_input(node, frame_state_after);
        }
    }

    /// Advance {bytecode_iterator} to the given offset. If possible, also advance
    /// {source_position_iterator} while updating the source position table.
    pub unsafe fn advance_iterators_to(this: *mut Self, bytecode_offset: i32) {
        while BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)) != bytecode_offset {
            let current_offset = BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this));
            Self::update_source_and_bytecode_position(this, current_offset);
            BytecodeArrayIterator::advance(Self::bytecode_iterator(this));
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
pub struct OsrIteratorState {
    pub graph_builder: *mut BytecodeGraphBuilder,
    pub saved_states: ZoneStack<IteratorsStates>,
}

impl OsrIteratorState {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneStack::destroy::<12, 12>(&raw mut (*this).saved_states); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorsStates {
    pub exception_handler_index: u32,
    pub source_iterator_state: IndexAndPositionState,
}

impl IteratorsStates {
    #[inline]
    pub unsafe fn new(exception_handler_index: u32, source_iterator_state: IndexAndPositionState) -> Self {
        Self { exception_handler_index, source_iterator_state }
    }
}

impl OsrIteratorState {
    #[inline]
    pub unsafe fn new(graph_builder: *mut BytecodeGraphBuilder) -> Self {
        Self { graph_builder, saved_states: ZoneStack::new(BytecodeGraphBuilder::local_zone(graph_builder)) }
    }

    #[inline]
    pub unsafe fn process_osr_prelude(this: *mut Self) {
        let mut outer_loop_offsets = IntVector::new(BytecodeGraphBuilder::local_zone((*this).graph_builder));
        let osr_entry =
            BytecodeAnalysis::osr_entry_point(BytecodeGraphBuilder::bytecode_analysis((*this).graph_builder));
        // We find here the outermost loop which contains the OSR loop.
        let mut outermost_loop_offset = osr_entry;
        while {
            outermost_loop_offset = LoopInfo::parent_offset(BytecodeAnalysis::get_loop_info_for(
                BytecodeGraphBuilder::bytecode_analysis((*this).graph_builder),
                outermost_loop_offset,
            ));
            outermost_loop_offset
        } != -1
        {
            IntVector::push_back_copy(&raw mut outer_loop_offsets, &raw const outermost_loop_offset);
        }
        outermost_loop_offset = if IntVector::empty(&raw const outer_loop_offsets) {
            osr_entry
        } else {
            *IntVector::back_mut(&raw mut outer_loop_offsets)
        };
        BytecodeGraphBuilder::advance_iterators_to((*this).graph_builder, outermost_loop_offset);
        // We save some iterators states at the offsets of the loop headers of the
        // outer loops (the ones containing the OSR loop). They will be used for
        // jumping back in the bytecode.
        let mut it = IntVector::crbegin(&raw const outer_loop_offsets);
        while ne_3(it, IntVector::crend(&raw const outer_loop_offsets)) {
            BytecodeGraphBuilder::advance_iterators_to((*this).graph_builder, *it.deref());
            BytecodeGraphBuilder::exit_then_enter_exception_handlers(
                (*this).graph_builder,
                BytecodeArrayIterator::current_offset(BytecodeGraphBuilder::bytecode_iterator((*this).graph_builder)),
            );
            stack::push_move_2::<12>(
                &raw mut (*this).saved_states.base,
                &mut IteratorsStates::new(
                    BytecodeGraphBuilder::current_exception_handler((*this).graph_builder),
                    SourcePositionTableIterator::get_state(BytecodeGraphBuilder::source_position_iterator(
                        (*this).graph_builder,
                    )),
                ),
            );
            reverse_iterator::<*const i32>::inc_2(&raw mut it);
        }
        // Finishing by advancing to the OSR entry
        BytecodeGraphBuilder::advance_iterators_to((*this).graph_builder, osr_entry);
        // Enters all remaining exception handler which end before the OSR loop
        // so that on next call of visit_single_bytecode they will get popped from
        // the exception handlers stack.
        BytecodeGraphBuilder::exit_then_enter_exception_handlers((*this).graph_builder, osr_entry);
        BytecodeGraphBuilder::set_currently_peeled_loop_offset(
            (*this).graph_builder,
            LoopInfo::parent_offset(BytecodeAnalysis::get_loop_info_for(
                BytecodeGraphBuilder::bytecode_analysis((*this).graph_builder),
                osr_entry,
            )),
        );
    }

    #[inline]
    pub unsafe fn restore_state(this: *mut Self, target_offset: i32, new_parent_offset: i32) {
        BytecodeArrayIterator::set_offset(
            BytecodeGraphBuilder::bytecode_iterator((*this).graph_builder),
            target_offset,
        );
        // In case of a return, we must not build loop exits for
        // not-yet-built outer loops.
        BytecodeGraphBuilder::set_currently_peeled_loop_offset((*this).graph_builder, new_parent_offset);
        let saved_state = *stack::top_mut_2::<12>(&raw mut (*this).saved_states.base);
        SourcePositionTableIterator::restore_state(
            BytecodeGraphBuilder::source_position_iterator((*this).graph_builder),
            &raw const saved_state.source_iterator_state,
        );
        BytecodeGraphBuilder::set_current_exception_handler((*this).graph_builder, saved_state.exception_handler_index);
        stack::<IteratorsStates, ZoneDeque<IteratorsStates>>::pop::<12>(&raw mut (*this).saved_states.base);
    }
}

impl rt::Destroy for OsrIteratorState {
    #[inline(always)]
    unsafe fn destroy(this: *mut OsrIteratorState) { OsrIteratorState::destroy(this) }
}

impl BytecodeGraphBuilder {
    pub unsafe fn remove_merge_environments_before_offset(this: *mut Self, limit_offset: i32) {
        if !MapBytecodeGraphBuilderEnvironment::empty(&raw const (*this).merge_environments.base) {
            let mut it = MapBytecodeGraphBuilderEnvironment::begin_mut(&raw mut (*this).merge_environments.base);
            let stop_it = MapBytecodeGraphBuilderEnvironment::end_mut(&raw mut (*this).merge_environments.base);
            while ne(it, stop_it)
                && (*MapIteratorBytecodeGraphBuilderEnvironment::arrow(&raw const it)).first <= limit_offset
            {
                it = MapBytecodeGraphBuilderEnvironment::erase(&raw mut (*this).merge_environments.base, it);
            }
        }
    }

    /// Helpers for building the implicit FunctionEntry and IterationBody
    /// StackChecks.
    pub unsafe fn build_function_entry_stack_check(this: *mut Self) {
        if !Self::skip_first_stack_check(this) {
            // DCHECK(exception_handlers.empty());
            let node = Self::new_node(
                this,
                JSOperatorBuilder::stack_check(Self::javascript(this), StackCheckKind::JSFunctionEntry),
                false,
            );
            Self::prepare_frame_state_for_function_entry_stack_check(this, node);
        }
    }

    pub unsafe fn build_iteration_body_stack_check(this: *mut Self) {
        if V8_FLAGS.disable_loop_stack_checks.to_value() {
            return;
        }
        let node = Self::new_node(
            this,
            JSOperatorBuilder::stack_check(Self::javascript(this), StackCheckKind::JSIterationBody),
            false,
        );
        BytecodeGraphBuilderEnvironment::record_after_state(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn build_osr_entry_stack_check(this: *mut Self) {
        // DCHECK(exception_handlers.empty());
        let node = Self::new_node(
            this,
            JSOperatorBuilder::stack_check(Self::javascript(this), StackCheckKind::JSFunctionEntry),
            false,
        );
        Self::prepare_frame_state_for_osr_entry_stack_check(this, node);
    }

    /// We will iterate through the OSR loop, then its parent, and so on
    /// until we have reached the outmost loop containing the OSR loop. We do
    /// not generate nodes for anything before the outermost loop.
    pub unsafe fn advance_to_osr_entry_and_peel_loops(this: *mut Self) {
        BytecodeGraphBuilderEnvironment::fill_with_osr_values(Self::environment(this));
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
        Self::build_osr_entry_stack_check(this);
        rt::scoped!(OsrIteratorState, iterator_states = OsrIteratorState::new(this));
        OsrIteratorState::process_osr_prelude(&raw mut iterator_states);
        let osr_entry = BytecodeAnalysis::osr_entry_point(Self::bytecode_analysis(this));
        check_eq!(
            BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            osr_entry,
            c"bytecode_iterator().current_offset() == osr_entry"
        );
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
            LoopInfo::parent_offset(BytecodeAnalysis::get_loop_info_for(Self::bytecode_analysis(this), osr_entry));
        while current_parent_offset != -1 {
            let current_parent_loop =
                BytecodeAnalysis::get_loop_info_for(Self::bytecode_analysis(this), current_parent_offset);
            // We iterate until the back edge of the parent loop, which we detect by
            // the offset that the JumpLoop targets.
            while !BytecodeArrayIterator::done(Self::bytecode_iterator(this)) {
                if matches!(BytecodeArrayIterator::current_bytecode(Self::bytecode_iterator(this)), Bytecode::JumpLoop)
                    && BytecodeArrayIterator::get_jump_target_offset(Self::bytecode_iterator(this))
                        == current_parent_offset
                {
                    // Reached the end of the current parent loop.
                    break;
                }
                Self::visit_single_bytecode(this);
                BytecodeArrayIterator::advance(Self::bytecode_iterator(this));
            }
            rt::dcheck!(!BytecodeArrayIterator::done(Self::bytecode_iterator(this))); // Should have found the loop's jump target.
            // We also need to take care of the merge environments and exceptions
            // handlers here because the omitted JumpLoop bytecode can still be the
            // target of jumps or the first bytecode after a try block.
            Self::exit_then_enter_exception_handlers(
                this,
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            );
            Self::switch_to_merge_environment(
                this,
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            );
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
            Self::remove_merge_environments_before_offset(
                this,
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            );
            OsrIteratorState::restore_state(
                &raw mut iterator_states,
                current_parent_offset,
                LoopInfo::parent_offset(current_parent_loop),
            );
            current_parent_offset = LoopInfo::parent_offset(current_parent_loop);
        }
    }

    pub unsafe fn visit_single_bytecode(this: *mut Self) {
        TickCounter::tick_and_maybe_enter_safepoint((*this).tick_counter);
        let current_offset = BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this));
        Self::update_source_and_bytecode_position(this, current_offset);
        Self::exit_then_enter_exception_handlers(this, current_offset);
        // DCHECK_GE(exception_handlers_.empty() ? current_offset : exception_handlers_.top().end_offset_,
        //     current_offset);
        Self::switch_to_merge_environment(this, current_offset);
        if !Self::environment(this).is_null() {
            Self::build_loop_header_environment(this, current_offset);
            match BytecodeArrayIterator::current_bytecode(Self::bytecode_iterator(this)) {
                Bytecode::Wide => {
                    Self::visit_wide(this);
                }
                Bytecode::ExtraWide => {
                    Self::visit_extra_wide(this);
                }
                Bytecode::DebugBreakWide => {
                    Self::visit_debug_break_wide(this);
                }
                Bytecode::DebugBreakExtraWide => {
                    Self::visit_debug_break_extra_wide(this);
                }
                Bytecode::DebugBreak0 => {
                    Self::visit_debug_break0(this);
                }
                Bytecode::DebugBreak1 => {
                    Self::visit_debug_break1(this);
                }
                Bytecode::DebugBreak2 => {
                    Self::visit_debug_break2(this);
                }
                Bytecode::DebugBreak3 => {
                    Self::visit_debug_break3(this);
                }
                Bytecode::DebugBreak4 => {
                    Self::visit_debug_break4(this);
                }
                Bytecode::DebugBreak5 => {
                    Self::visit_debug_break5(this);
                }
                Bytecode::DebugBreak6 => {
                    Self::visit_debug_break6(this);
                }
                Bytecode::Ldar => {
                    Self::visit_ldar(this);
                }
                Bytecode::LdaZero => {
                    Self::visit_lda_zero(this);
                }
                Bytecode::LdaSmi => {
                    Self::visit_lda_smi(this);
                }
                Bytecode::LdaUndefined => {
                    Self::visit_lda_undefined(this);
                }
                Bytecode::LdaNull => {
                    Self::visit_lda_null(this);
                }
                Bytecode::LdaTheHole => {
                    Self::visit_lda_the_hole(this);
                }
                Bytecode::LdaTdzHole => {
                    Self::visit_lda_tdz_hole(this);
                }
                Bytecode::LdaTrue => {
                    Self::visit_lda_true(this);
                }
                Bytecode::LdaFalse => {
                    Self::visit_lda_false(this);
                }
                Bytecode::LdaConstant => {
                    Self::visit_lda_constant(this);
                }
                Bytecode::LdaContextSlotNoCell => {
                    Self::visit_lda_context_slot_no_cell(this);
                }
                Bytecode::LdaContextSlot => {
                    Self::visit_lda_context_slot(this);
                }
                Bytecode::LdaImmutableContextSlot => {
                    Self::visit_lda_immutable_context_slot(this);
                }
                Bytecode::LdaCurrentContextSlotNoCell => {
                    Self::visit_lda_current_context_slot_no_cell(this);
                }
                Bytecode::LdaCurrentContextSlot => {
                    Self::visit_lda_current_context_slot(this);
                }
                Bytecode::LdaImmutableCurrentContextSlot => {
                    Self::visit_lda_immutable_current_context_slot(this);
                }
                Bytecode::Star => {
                    Self::visit_star(this);
                }
                Bytecode::Mov => {
                    Self::visit_mov(this);
                }
                Bytecode::PushContext => {
                    Self::visit_push_context(this);
                }
                Bytecode::PopContext => {
                    Self::visit_pop_context(this);
                }
                Bytecode::TestReferenceEqual => {
                    Self::visit_test_reference_equal(this);
                }
                Bytecode::TestUndetectable => {
                    Self::visit_test_undetectable(this);
                }
                Bytecode::TestNull => {
                    Self::visit_test_null(this);
                }
                Bytecode::TestUndefined => {
                    Self::visit_test_undefined(this);
                }
                Bytecode::TestTypeOf => {
                    Self::visit_test_type_of(this);
                }
                Bytecode::LdaGlobal => {
                    Self::visit_lda_global(this);
                }
                Bytecode::LdaGlobalInsideTypeof => {
                    Self::visit_lda_global_inside_typeof(this);
                }
                Bytecode::StaGlobal => {
                    Self::visit_sta_global(this);
                }
                Bytecode::StaContextSlotNoCell => {
                    Self::visit_sta_context_slot_no_cell(this);
                }
                Bytecode::StaCurrentContextSlotNoCell => {
                    Self::visit_sta_current_context_slot_no_cell(this);
                }
                Bytecode::StaContextSlot => {
                    Self::visit_sta_context_slot(this);
                }
                Bytecode::StaCurrentContextSlot => {
                    Self::visit_sta_current_context_slot(this);
                }
                Bytecode::LdaLookupSlot => {
                    Self::visit_lda_lookup_slot(this);
                }
                Bytecode::LdaLookupContextSlotNoCell => {
                    Self::visit_lda_lookup_context_slot_no_cell(this);
                }
                Bytecode::LdaLookupContextSlot => {
                    Self::visit_lda_lookup_context_slot(this);
                }
                Bytecode::LdaLookupGlobalSlot => {
                    Self::visit_lda_lookup_global_slot(this);
                }
                Bytecode::LdaLookupSlotInsideTypeof => {
                    Self::visit_lda_lookup_slot_inside_typeof(this);
                }
                Bytecode::LdaLookupContextSlotNoCellInsideTypeof => {
                    Self::visit_lda_lookup_context_slot_no_cell_inside_typeof(this);
                }
                Bytecode::LdaLookupContextSlotInsideTypeof => {
                    Self::visit_lda_lookup_context_slot_inside_typeof(this);
                }
                Bytecode::LdaLookupGlobalSlotInsideTypeof => {
                    Self::visit_lda_lookup_global_slot_inside_typeof(this);
                }
                Bytecode::StaLookupSlot => {
                    Self::visit_sta_lookup_slot(this);
                }
                Bytecode::GetNamedProperty => {
                    Self::visit_get_named_property(this);
                }
                Bytecode::GetNamedPropertyFromSuper => {
                    Self::visit_get_named_property_from_super(this);
                }
                Bytecode::GetKeyedProperty => {
                    Self::visit_get_keyed_property(this);
                }
                Bytecode::GetEnumeratedKeyedProperty => {
                    Self::visit_get_enumerated_keyed_property(this);
                }
                Bytecode::GetPrivateField => {
                    Self::visit_get_private_field(this);
                }
                Bytecode::LdaModuleVariable => {
                    Self::visit_lda_module_variable(this);
                }
                Bytecode::StaModuleVariable => {
                    Self::visit_sta_module_variable(this);
                }
                Bytecode::SetNamedProperty => {
                    Self::visit_set_named_property(this);
                }
                Bytecode::DefineNamedOwnProperty => {
                    Self::visit_define_named_own_property(this);
                }
                Bytecode::DefineNamedOwnPropertyInLiteral => {
                    Self::visit_define_named_own_property_in_literal(this);
                }
                Bytecode::SetKeyedProperty => {
                    Self::visit_set_keyed_property(this);
                }
                Bytecode::DefineKeyedOwnProperty => {
                    Self::visit_define_keyed_own_property(this);
                }
                Bytecode::StaInArrayLiteral => {
                    Self::visit_sta_in_array_literal(this);
                }
                Bytecode::DefineKeyedOwnPropertyInLiteral => {
                    Self::visit_define_keyed_own_property_in_literal(this);
                }
                Bytecode::SetPrototypeProperties => {
                    Self::visit_set_prototype_properties(this);
                }
                Bytecode::SetPrivateField => {
                    Self::visit_set_private_field(this);
                }
                Bytecode::Add => {
                    Self::visit_add(this);
                }
                Bytecode::Sub => {
                    Self::visit_sub(this);
                }
                Bytecode::Mul => {
                    Self::visit_mul(this);
                }
                Bytecode::Div => {
                    Self::visit_div(this);
                }
                Bytecode::Mod => {
                    Self::visit_mod(this);
                }
                Bytecode::Exp => {
                    Self::visit_exp(this);
                }
                Bytecode::BitwiseOr => {
                    Self::visit_bitwise_or(this);
                }
                Bytecode::BitwiseXor => {
                    Self::visit_bitwise_xor(this);
                }
                Bytecode::BitwiseAnd => {
                    Self::visit_bitwise_and(this);
                }
                Bytecode::ShiftLeft => {
                    Self::visit_shift_left(this);
                }
                Bytecode::ShiftRight => {
                    Self::visit_shift_right(this);
                }
                Bytecode::ShiftRightLogical => {
                    Self::visit_shift_right_logical(this);
                }
                Bytecode::Add_StringConstant_Internalize => {
                    Self::visit_add_string_constant_internalize(this);
                }
                Bytecode::AddSmi => {
                    Self::visit_add_smi(this);
                }
                Bytecode::SubSmi => {
                    Self::visit_sub_smi(this);
                }
                Bytecode::MulSmi => {
                    Self::visit_mul_smi(this);
                }
                Bytecode::DivSmi => {
                    Self::visit_div_smi(this);
                }
                Bytecode::ModSmi => {
                    Self::visit_mod_smi(this);
                }
                Bytecode::ExpSmi => {
                    Self::visit_exp_smi(this);
                }
                Bytecode::BitwiseOrSmi => {
                    Self::visit_bitwise_or_smi(this);
                }
                Bytecode::BitwiseXorSmi => {
                    Self::visit_bitwise_xor_smi(this);
                }
                Bytecode::BitwiseAndSmi => {
                    Self::visit_bitwise_and_smi(this);
                }
                Bytecode::ShiftLeftSmi => {
                    Self::visit_shift_left_smi(this);
                }
                Bytecode::ShiftRightSmi => {
                    Self::visit_shift_right_smi(this);
                }
                Bytecode::ShiftRightLogicalSmi => {
                    Self::visit_shift_right_logical_smi(this);
                }
                Bytecode::Inc => {
                    Self::visit_inc(this);
                }
                Bytecode::Dec => {
                    Self::visit_dec(this);
                }
                Bytecode::Negate => {
                    Self::visit_negate(this);
                }
                Bytecode::BitwiseNot => {
                    Self::visit_bitwise_not(this);
                }
                Bytecode::ToBooleanLogicalNot => {
                    Self::visit_to_boolean_logical_not(this);
                }
                Bytecode::LogicalNot => {
                    Self::visit_logical_not(this);
                }
                Bytecode::TypeOf => {
                    Self::visit_type_of(this);
                }
                Bytecode::DeletePropertyStrict => {
                    Self::visit_delete_property_strict(this);
                }
                Bytecode::DeletePropertySloppy => {
                    Self::visit_delete_property_sloppy(this);
                }
                Bytecode::GetSuperConstructor => {
                    Self::visit_get_super_constructor(this);
                }
                Bytecode::FindNonDefaultConstructorOrConstruct => {
                    Self::visit_find_non_default_constructor_or_construct(this);
                }
                Bytecode::CallAnyReceiver => {
                    Self::visit_call_any_receiver(this);
                }
                Bytecode::CallProperty => {
                    Self::visit_call_property(this);
                }
                Bytecode::CallProperty0 => {
                    Self::visit_call_property0(this);
                }
                Bytecode::CallProperty1 => {
                    Self::visit_call_property1(this);
                }
                Bytecode::CallProperty2 => {
                    Self::visit_call_property2(this);
                }
                Bytecode::CallUndefinedReceiver => {
                    Self::visit_call_undefined_receiver(this);
                }
                Bytecode::CallUndefinedReceiver0 => {
                    Self::visit_call_undefined_receiver0(this);
                }
                Bytecode::CallUndefinedReceiver1 => {
                    Self::visit_call_undefined_receiver1(this);
                }
                Bytecode::CallUndefinedReceiver2 => {
                    Self::visit_call_undefined_receiver2(this);
                }
                Bytecode::CallWithSpread => {
                    Self::visit_call_with_spread(this);
                }
                Bytecode::CallRuntime => {
                    Self::visit_call_runtime(this);
                }
                Bytecode::CallRuntimeForPair => {
                    Self::visit_call_runtime_for_pair(this);
                }
                Bytecode::CallJSRuntime => {
                    Self::visit_call_js_runtime(this);
                }
                Bytecode::InvokeIntrinsic => {
                    Self::visit_invoke_intrinsic(this);
                }
                Bytecode::Construct => {
                    Self::visit_construct(this);
                }
                Bytecode::ConstructWithSpread => {
                    Self::visit_construct_with_spread(this);
                }
                Bytecode::ConstructForwardAllArgs => {
                    Self::visit_construct_forward_all_args(this);
                }
                Bytecode::TestEqual => {
                    Self::visit_test_equal(this);
                }
                Bytecode::TestEqualStrict => {
                    Self::visit_test_equal_strict(this);
                }
                Bytecode::TestLessThan => {
                    Self::visit_test_less_than(this);
                }
                Bytecode::TestGreaterThan => {
                    Self::visit_test_greater_than(this);
                }
                Bytecode::TestLessThanOrEqual => {
                    Self::visit_test_less_than_or_equal(this);
                }
                Bytecode::TestGreaterThanOrEqual => {
                    Self::visit_test_greater_than_or_equal(this);
                }
                Bytecode::TestInstanceOf => {
                    Self::visit_test_instance_of(this);
                }
                Bytecode::TestIn => {
                    Self::visit_test_in(this);
                }
                Bytecode::ToName => {
                    Self::visit_to_name(this);
                }
                Bytecode::ToNumber => {
                    Self::visit_to_number(this);
                }
                Bytecode::ToNumeric => {
                    Self::visit_to_numeric(this);
                }
                Bytecode::ToObject => {
                    Self::visit_to_object(this);
                }
                Bytecode::ToString => {
                    Self::visit_to_string(this);
                }
                Bytecode::ToBoolean => {
                    Self::visit_to_boolean(this);
                }
                Bytecode::CreateRegExpLiteral => {
                    Self::visit_create_regexp_literal(this);
                }
                Bytecode::CreateArrayLiteral => {
                    Self::visit_create_array_literal(this);
                }
                Bytecode::CreateArrayFromIterable => {
                    Self::visit_create_array_from_iterable(this);
                }
                Bytecode::CreateEmptyArrayLiteral => {
                    Self::visit_create_empty_array_literal(this);
                }
                Bytecode::CreateObjectLiteral => {
                    Self::visit_create_object_literal(this);
                }
                Bytecode::CreateEmptyObjectLiteral => {
                    Self::visit_create_empty_object_literal(this);
                }
                Bytecode::CloneObject => {
                    Self::visit_clone_object(this);
                }
                Bytecode::GetTemplateObject => {
                    Self::visit_get_template_object(this);
                }
                Bytecode::CreateClosure => {
                    Self::visit_create_closure(this);
                }
                Bytecode::CreateBlockContext => {
                    Self::visit_create_block_context(this);
                }
                Bytecode::CreateCatchContext => {
                    Self::visit_create_catch_context(this);
                }
                Bytecode::CreateFunctionContext => {
                    Self::visit_create_function_context(this);
                }
                Bytecode::CreateFunctionContextWithCells => {
                    Self::visit_create_function_context_with_cells(this);
                }
                Bytecode::CreateEvalContext => {
                    Self::visit_create_eval_context(this);
                }
                Bytecode::CreateWithContext => {
                    Self::visit_create_with_context(this);
                }
                Bytecode::CreateMappedArguments => {
                    Self::visit_create_mapped_arguments(this);
                }
                Bytecode::CreateUnmappedArguments => {
                    Self::visit_create_unmapped_arguments(this);
                }
                Bytecode::CreateRestParameter => {
                    Self::visit_create_rest_parameter(this);
                }
                Bytecode::JumpLoop => {
                    Self::visit_jump_loop(this);
                }
                Bytecode::Jump => {
                    Self::visit_jump(this);
                }
                Bytecode::JumpConstant => {
                    Self::visit_jump_constant(this);
                }
                Bytecode::JumpIfNullConstant => {
                    Self::visit_jump_if_null_constant(this);
                }
                Bytecode::JumpIfNotNullConstant => {
                    Self::visit_jump_if_not_null_constant(this);
                }
                Bytecode::JumpIfUndefinedConstant => {
                    Self::visit_jump_if_undefined_constant(this);
                }
                Bytecode::JumpIfNotUndefinedConstant => {
                    Self::visit_jump_if_not_undefined_constant(this);
                }
                Bytecode::JumpIfUndefinedOrNullConstant => {
                    Self::visit_jump_if_undefined_or_null_constant(this);
                }
                Bytecode::JumpIfTrueConstant => {
                    Self::visit_jump_if_true_constant(this);
                }
                Bytecode::JumpIfFalseConstant => {
                    Self::visit_jump_if_false_constant(this);
                }
                Bytecode::JumpIfJSReceiverConstant => {
                    Self::visit_jump_if_js_receiver_constant(this);
                }
                Bytecode::JumpIfForInDoneConstant => {
                    Self::visit_jump_if_for_in_done_constant(this);
                }
                Bytecode::JumpIfToBooleanTrueConstant => {
                    Self::visit_jump_if_to_boolean_true_constant(this);
                }
                Bytecode::JumpIfToBooleanFalseConstant => {
                    Self::visit_jump_if_to_boolean_false_constant(this);
                }
                Bytecode::JumpIfToBooleanTrue => {
                    Self::visit_jump_if_to_boolean_true(this);
                }
                Bytecode::JumpIfToBooleanFalse => {
                    Self::visit_jump_if_to_boolean_false(this);
                }
                Bytecode::JumpIfTrue => {
                    Self::visit_jump_if_true(this);
                }
                Bytecode::JumpIfFalse => {
                    Self::visit_jump_if_false(this);
                }
                Bytecode::JumpIfNull => {
                    Self::visit_jump_if_null(this);
                }
                Bytecode::JumpIfNotNull => {
                    Self::visit_jump_if_not_null(this);
                }
                Bytecode::JumpIfUndefined => {
                    Self::visit_jump_if_undefined(this);
                }
                Bytecode::JumpIfNotUndefined => {
                    Self::visit_jump_if_not_undefined(this);
                }
                Bytecode::JumpIfUndefinedOrNull => {
                    Self::visit_jump_if_undefined_or_null(this);
                }
                Bytecode::JumpIfJSReceiver => {
                    Self::visit_jump_if_js_receiver(this);
                }
                Bytecode::JumpIfForInDone => {
                    Self::visit_jump_if_for_in_done(this);
                }
                Bytecode::SwitchOnSmiNoFeedback => {
                    Self::visit_switch_on_smi_no_feedback(this);
                }
                Bytecode::ForInEnumerate => {
                    Self::visit_for_in_enumerate(this);
                }
                Bytecode::ForInPrepare => {
                    Self::visit_for_in_prepare(this);
                }
                Bytecode::ForInNext => {
                    Self::visit_for_in_next(this);
                }
                Bytecode::ForInStep => {
                    Self::visit_for_in_step(this);
                }
                Bytecode::ForOfNext => {
                    Self::visit_for_of_next(this);
                }
                Bytecode::SetPendingMessage => {
                    Self::visit_set_pending_message(this);
                }
                Bytecode::Throw => {
                    Self::visit_throw(this);
                }
                Bytecode::ReThrow => {
                    Self::visit_re_throw(this);
                }
                Bytecode::Return => {
                    Self::visit_return(this);
                }
                Bytecode::ThrowReferenceErrorIfTdzHole => {
                    Self::visit_throw_reference_error_if_tdz_hole(this);
                }
                Bytecode::ThrowSuperNotCalledIfTdzHole => {
                    Self::visit_throw_super_not_called_if_tdz_hole(this);
                }
                Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole => {
                    Self::visit_throw_super_already_called_if_not_tdz_hole(this);
                }
                Bytecode::ThrowIfNotSuperConstructor => {
                    Self::visit_throw_if_not_super_constructor(this);
                }
                Bytecode::SwitchOnGeneratorState => {
                    Self::visit_switch_on_generator_state(this);
                }
                Bytecode::SuspendGenerator => {
                    Self::visit_suspend_generator(this);
                }
                Bytecode::ResumeGenerator => {
                    Self::visit_resume_generator(this);
                }
                Bytecode::GetIterator => {
                    Self::visit_get_iterator(this);
                }
                Bytecode::ArrayDestructure => {
                    Self::visit_array_destructure(this);
                }
                Bytecode::Debugger => {
                    Self::visit_debugger(this);
                }
                Bytecode::IncBlockCounter => {
                    Self::visit_inc_block_counter(this);
                }
                Bytecode::Abort => {
                    Self::visit_abort(this);
                }
                Bytecode::Star15 => {
                    Self::visit_star15(this);
                }
                Bytecode::Star14 => {
                    Self::visit_star14(this);
                }
                Bytecode::Star13 => {
                    Self::visit_star13(this);
                }
                Bytecode::Star12 => {
                    Self::visit_star12(this);
                }
                Bytecode::Star11 => {
                    Self::visit_star11(this);
                }
                Bytecode::Star10 => {
                    Self::visit_star10(this);
                }
                Bytecode::Star9 => {
                    Self::visit_star9(this);
                }
                Bytecode::Star8 => {
                    Self::visit_star8(this);
                }
                Bytecode::Star7 => {
                    Self::visit_star7(this);
                }
                Bytecode::Star6 => {
                    Self::visit_star6(this);
                }
                Bytecode::Star5 => {
                    Self::visit_star5(this);
                }
                Bytecode::Star4 => {
                    Self::visit_star4(this);
                }
                Bytecode::Star3 => {
                    Self::visit_star3(this);
                }
                Bytecode::Star2 => {
                    Self::visit_star2(this);
                }
                Bytecode::Star1 => {
                    Self::visit_star1(this);
                }
                Bytecode::Star0 => {
                    Self::visit_star0(this);
                }
                Bytecode::Illegal => {
                    Self::visit_illegal(this);
                }
            }
        }
    }

    pub unsafe fn visit_bytecodes(this: *mut Self) {
        if !ZoneVector::empty(BytecodeAnalysis::resume_jump_targets(Self::bytecode_analysis(this))) {
            BytecodeGraphBuilderEnvironment::bind_generator_state(
                Self::environment(this),
                JSGraph::smi_constant(Self::jsgraph(this), JSGeneratorObject::GENERATOR_EXECUTING),
            );
        }
        if (*this).osr {
            // Make sure we're at a valid OSR entrypoint.
            // This is also a defense-in-depth check to make sure that we're not
            // compiling invalid bytecode if the OSR offset is wrong (e.g. because it
            // belongs to different bytecode).
            let osr_offset = BytecodeAnalysis::osr_bailout_id(Self::bytecode_analysis(this)).to_int();
            let osr_entry = BytecodeAnalysis::osr_entry_point(Self::bytecode_analysis(this));
            rt::object!(
                it = BytecodeArrayIterator::construct(BytecodeArrayRef::object(&Self::bytecode_array(this)), 0)
            );
            BytecodeArrayIterator::advance_to(it, osr_offset);
            check!(
                BytecodeArrayIterator::current_bytecode_is_valid_osr_entry(it),
                c"it.CurrentBytecodeIsValidOSREntry()"
            );
            check_eq!(
                osr_entry,
                BytecodeArrayIterator::get_jump_target_offset(it),
                c"osr_entry == it.GetJumpTargetOffset()"
            );
            // We peel the OSR loop and any outer loop containing it except that we
            // leave the nodes corresponding to the whole outermost loop (including
            // the last copies of the loops it contains) to be generated by the normal
            // bytecode iteration below.
            Self::advance_to_osr_entry_and_peel_loops(this);
        } else {
            Self::build_function_entry_stack_check(this);
        }
        while !BytecodeArrayIterator::done(Self::bytecode_iterator(this)) {
            Self::visit_single_bytecode(this);
            BytecodeArrayIterator::advance(Self::bytecode_iterator(this));
        }
        // DCHECK(exception_handlers.empty());
    }

    pub unsafe fn add_bytecode_position_decorator(this: *mut Self) {
        rt::dcheck!((*this).decorator.is_null());
        (*this).decorator = Zone::make(Self::graph_zone(this), BytecodePositionDecorator::new((*this).node_origins));
        TFGraph::add_decorator(Self::graph(this), (*this).decorator as *mut GraphDecorator);
    }

    pub unsafe fn remove_bytecode_position_decorator(this: *mut Self) {
        rt::dcheck!(!(*this).decorator.is_null());
        TFGraph::remove_decorator(Self::graph(this), (*this).decorator as *mut GraphDecorator);
        (*this).decorator = ptr::null_mut();
    }

    pub unsafe fn visit_lda_zero(this: *mut Self) {
        let node = JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr();
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_lda_smi(this: *mut Self) {
        let node = JSGraph::constant_no_hole(
            Self::jsgraph(this),
            BytecodeArrayIterator::get_immediate_operand(Self::bytecode_iterator(this), 0) as f64,
        );
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_lda_constant(this: *mut Self) {
        let object = Self::make_ref_for_constant_pool_operand_object(this, 0);
        let node = JSGraph::constant_no_hole_object_ref(Self::jsgraph(this), object, Self::broker(this));
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_lda_undefined(this: *mut Self) {
        let node = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_lda_null(this: *mut Self) {
        let node = JSGraph::null_constant(Self::jsgraph(this)).to_node_ptr();
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_lda_the_hole(this: *mut Self) {
        let node = JSGraph::the_hole_constant(Self::jsgraph(this)).to_node_ptr();
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_lda_tdz_hole(this: *mut Self) {
        let node = JSGraph::tdz_hole_constant(Self::jsgraph(this)).to_node_ptr();
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_lda_true(this: *mut Self) {
        let node = JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr();
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_lda_false(this: *mut Self) {
        let node = JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr();
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_ldar(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star0(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            Register::from_short_star(Bytecode::Star0),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star1(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            Register::from_short_star(Bytecode::Star1),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star10(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            Register::from_short_star(Bytecode::Star10),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star11(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            Register::from_short_star(Bytecode::Star11),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star12(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            Register::from_short_star(Bytecode::Star12),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star13(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            Register::from_short_star(Bytecode::Star13),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star14(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            Register::from_short_star(Bytecode::Star14),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star15(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            Register::from_short_star(Bytecode::Star15),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star2(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            Register::from_short_star(Bytecode::Star2),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star3(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            Register::from_short_star(Bytecode::Star3),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star4(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            Register::from_short_star(Bytecode::Star4),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star5(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            Register::from_short_star(Bytecode::Star5),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star6(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            Register::from_short_star(Bytecode::Star6),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star7(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            Register::from_short_star(Bytecode::Star7),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star8(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            Register::from_short_star(Bytecode::Star8),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star9(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            Register::from_short_star(Bytecode::Star9),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_mov(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn build_load_global(
        this: *mut Self,
        name: NameRef,
        feedback_slot_index: u32,
        typeof_mode: TypeofMode,
    ) -> *mut Node {
        let feedback = Self::create_feedback_source(this, feedback_slot_index as i32);
        rt::dcheck!(is_load_global_ic_kind(JSHeapBroker::get_feedback_slot_kind(
            Self::broker(this),
            &raw const feedback
        )));
        let op = JSOperatorBuilder::load_global(Self::javascript(this), name, &raw const feedback, typeof_mode);
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        Self::new_node_node_operator(this, op, Self::feedback_vector_node(this))
    }

    pub unsafe fn visit_lda_global(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let name = Self::make_ref_for_constant_pool_operand::<Name, NameRef>(this, 0);
        let feedback_slot_index = BytecodeArrayIterator::get_feedback_slot_operand(Self::bytecode_iterator(this), 1);
        let node = Self::build_load_global(this, name, feedback_slot_index, TypeofMode::NotInside);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_lda_global_inside_typeof(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let name = Self::make_ref_for_constant_pool_operand::<Name, NameRef>(this, 0);
        let feedback_slot_index = BytecodeArrayIterator::get_feedback_slot_operand(Self::bytecode_iterator(this), 1);
        let node = Self::build_load_global(this, name, feedback_slot_index, TypeofMode::Inside);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_sta_global(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let name = Self::make_ref_for_constant_pool_operand::<Name, NameRef>(this, 0);
        let feedback = Self::create_feedback_source_for_operand(this, 1);
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let language_mode = get_language_mode_from_slot_kind(JSHeapBroker::get_feedback_slot_kind(
            Self::broker(this),
            &raw const feedback,
        ));
        let op = JSOperatorBuilder::store_global(Self::javascript(this), language_mode, name, &raw const feedback);
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let node = Self::new_node_node_with_node(this, op, value, Self::feedback_vector_node(this));
        BytecodeGraphBuilderEnvironment::record_after_state(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_sta_in_array_literal(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let array = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let index = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1),
        );
        let feedback = Self::create_feedback_source_for_operand(this, 2);
        let op = JSOperatorBuilder::store_in_array_literal(Self::javascript(this), &raw const feedback);
        let lowering = Self::try_build_simplified_store_keyed(this, op, array, index, value, feedback.slot);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            // DCHECK(!lowering.changed());
            // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
            Self::new_node_node_with_3_nodes(this, op, array, index, value, Self::feedback_vector_node(this))
        };
        BytecodeGraphBuilderEnvironment::record_after_state(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_define_keyed_own_property_in_literal(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let object = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let name = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1),
        );
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let flags = BytecodeArrayIterator::get_flag8_operand(Self::bytecode_iterator(this), 2) as i32;
        let feedback = Self::create_feedback_source_for_operand(this, 3);
        let op = JSOperatorBuilder::define_keyed_own_property_in_literal(Self::javascript(this), &raw const feedback);
        let lowering = Self::try_build_simplified_store_keyed(this, op, object, name, value, feedback.slot);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            // DCHECK(!lowering.changed());
            // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
            Self::new_node_node_with_4_nodes(
                this,
                op,
                object,
                name,
                value,
                JSGraph::constant_no_hole(Self::jsgraph(this), flags as f64),
                Self::feedback_vector_node(this),
            )
        };
        BytecodeGraphBuilderEnvironment::record_after_state(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_lda_context_slot_no_cell(this: *mut Self) {
        let op = JSOperatorBuilder::load_context_no_cell(
            Self::javascript(this),
            BytecodeArrayIterator::get_unsigned_immediate_operand(Self::bytecode_iterator(this), 2) as usize,
            BytecodeArrayIterator::get_context_slot_operand(Self::bytecode_iterator(this), 1) as usize,
            false,
        );
        let node = Self::new_node(this, op, false);
        let context = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        NodeProperties::replace_context_input(node, context);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_lda_context_slot(this: *mut Self) {
        let op = JSOperatorBuilder::load_context(
            Self::javascript(this),
            BytecodeArrayIterator::get_unsigned_immediate_operand(Self::bytecode_iterator(this), 2) as usize,
            BytecodeArrayIterator::get_context_slot_operand(Self::bytecode_iterator(this), 1) as usize,
        );
        let node = Self::new_node(this, op, false);
        let context = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        NodeProperties::replace_context_input(node, context);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_lda_immutable_context_slot(this: *mut Self) {
        // LdaImmutableContextSlot is emitted for NotAssigned context slots, which
        // the debugger may still mutate at runtime.
        let immutable = !Isolate::is_context_slot_not_assigned_unreliable(JSHeapBroker::isolate(Self::broker(this)));
        let op = JSOperatorBuilder::load_context_no_cell(
            Self::javascript(this),
            BytecodeArrayIterator::get_unsigned_immediate_operand(Self::bytecode_iterator(this), 2) as usize,
            BytecodeArrayIterator::get_context_slot_operand(Self::bytecode_iterator(this), 1) as usize,
            immutable,
        );
        let node = Self::new_node(this, op, false);
        let context = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        NodeProperties::replace_context_input(node, context);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_lda_current_context_slot_no_cell(this: *mut Self) {
        let op = JSOperatorBuilder::load_context_no_cell(
            Self::javascript(this),
            0,
            BytecodeArrayIterator::get_context_slot_operand(Self::bytecode_iterator(this), 0) as usize,
            false,
        );
        let node = Self::new_node(this, op, false);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_lda_current_context_slot(this: *mut Self) {
        let op = JSOperatorBuilder::load_context(
            Self::javascript(this),
            0,
            BytecodeArrayIterator::get_context_slot_operand(Self::bytecode_iterator(this), 0) as usize,
        );
        let node = Self::new_node(this, op, false);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_lda_immutable_current_context_slot(this: *mut Self) {
        // LdaImmutableCurrentContextSlot is emitted for NotAssigned context slots,
        // which the debugger may still mutate at runtime.
        let immutable = !Isolate::is_context_slot_not_assigned_unreliable(JSHeapBroker::isolate(Self::broker(this)));
        let op = JSOperatorBuilder::load_context_no_cell(
            Self::javascript(this),
            0,
            BytecodeArrayIterator::get_context_slot_operand(Self::bytecode_iterator(this), 0) as usize,
            immutable,
        );
        let node = Self::new_node(this, op, false);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_sta_context_slot_no_cell(this: *mut Self) {
        let op = JSOperatorBuilder::store_context_no_cell(
            Self::javascript(this),
            BytecodeArrayIterator::get_unsigned_immediate_operand(Self::bytecode_iterator(this), 2) as usize,
            BytecodeArrayIterator::get_context_slot_operand(Self::bytecode_iterator(this), 1) as usize,
        );
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let node = Self::new_node_node_operator(this, op, value);
        let context = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        NodeProperties::replace_context_input(node, context);
    }

    pub unsafe fn visit_sta_current_context_slot_no_cell(this: *mut Self) {
        let op = JSOperatorBuilder::store_context_no_cell(
            Self::javascript(this),
            0,
            BytecodeArrayIterator::get_context_slot_operand(Self::bytecode_iterator(this), 0) as usize,
        );
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        Self::new_node_node_operator(this, op, value);
    }

    pub unsafe fn visit_sta_context_slot(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let op = JSOperatorBuilder::store_context(
            Self::javascript(this),
            BytecodeArrayIterator::get_unsigned_immediate_operand(Self::bytecode_iterator(this), 2) as usize,
            BytecodeArrayIterator::get_context_slot_operand(Self::bytecode_iterator(this), 1) as usize,
        );
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let node = Self::new_node_node_operator(this, op, value);
        let context = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        NodeProperties::replace_context_input(node, context);
        BytecodeGraphBuilderEnvironment::record_after_state(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_sta_current_context_slot(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let op = JSOperatorBuilder::store_context(
            Self::javascript(this),
            0,
            BytecodeArrayIterator::get_context_slot_operand(Self::bytecode_iterator(this), 0) as usize,
        );
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let store = Self::new_node_node_operator(this, op, value);
        BytecodeGraphBuilderEnvironment::record_after_state(
            Self::environment(this),
            store,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn build_lda_lookup_slot(this: *mut Self, typeof_mode: TypeofMode) {
        Self::prepare_eager_checkpoint(this);
        let name = JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            Self::make_ref_for_constant_pool_operand_object(this, 0),
            Self::broker(this),
        );
        let op = JSOperatorBuilder::call_runtime(
            Self::javascript(this),
            if matches!(typeof_mode, TypeofMode::NotInside) {
                FunctionId::LoadLookupSlot
            } else {
                FunctionId::LoadLookupSlotInsideTypeof
            },
        );
        let value = Self::new_node_node_operator(this, op, name);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            value,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_lda_lookup_slot(this: *mut Self) { Self::build_lda_lookup_slot(this, TypeofMode::NotInside); }

    pub unsafe fn visit_lda_lookup_slot_inside_typeof(this: *mut Self) {
        Self::build_lda_lookup_slot(this, TypeofMode::Inside);
    }

    /// Helper function to create a context extension check.
    pub unsafe fn check_context_extension_at_depth(
        this: *mut Self,
        mut slow_environment: *mut BytecodeGraphBuilderEnvironment,
        depth: u32,
        context_mode: ContextMode,
    ) -> *mut BytecodeGraphBuilderEnvironment {
        let extension_slot = Self::new_node(
            this,
            if matches!(context_mode, ContextMode::HasContextCells) {
                JSOperatorBuilder::load_context(
                    Self::javascript(this),
                    depth as usize,
                    ContextField::EXTENSION_INDEX as usize,
                )
            } else {
                JSOperatorBuilder::load_context_no_cell(
                    Self::javascript(this),
                    depth as usize,
                    ContextField::EXTENSION_INDEX as usize,
                    false,
                )
            },
            false,
        );
        let check_no_extension = Self::new_node_node(
            this,
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            extension_slot,
            JSGraph::undefined_constant(Self::jsgraph(this)),
        );
        Self::new_branch(this, check_no_extension, BranchHint::None);
        {
            let _sub_environment = rt::scoped(SubEnvironment::new(this));
            Self::new_if_false(this);
            // If there is an extension, merge into the slow path.
            if slow_environment.is_null() {
                slow_environment = Self::environment(this);
                Self::new_merge(this);
            } else {
                BytecodeGraphBuilderEnvironment::merge(
                    slow_environment,
                    Self::environment(this),
                    BytecodeAnalysis::get_in_liveness_for(
                        Self::bytecode_analysis(this),
                        BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
                    ),
                );
            }
        }
        Self::new_if_true(this);
        // Do nothing on if there is no extension, eventually falling through to
        // the fast path.
        rt::dcheck!(!slow_environment.is_null());
        slow_environment
    }

    /// Helper function that tries to get the current scope info.
    pub unsafe fn try_get_scope_info(this: *mut Self) -> OptionalScopeInfoRef {
        let context = BytecodeGraphBuilderEnvironment::context(Self::environment(this));
        match Node::opcode(context) {
            IrOpcodeValue::JSCreateFunctionContext => OptionalScopeInfoRef::from_ref_scope_info_ref(
                (*create_function_context_parameters_of(Node::op(context))).scope_info(),
            ),
            IrOpcodeValue::JSCreateBlockContext
            | IrOpcodeValue::JSCreateCatchContext
            | IrOpcodeValue::JSCreateWithContext => {
                OptionalScopeInfoRef::from_ref_scope_info_ref(scope_info_of(Node::op(context)))
            }
            IrOpcodeValue::Parameter => {
                let mut scope_info =
                    SharedFunctionInfoRef::scope_info(&raw const (*this).shared_info, Self::broker(this));
                if ScopeInfoRef::has_outer_scope_info(&raw const scope_info) {
                    scope_info = ScopeInfoRef::outer_scope_info(&raw const scope_info, Self::broker(this));
                }
                OptionalScopeInfoRef::from_ref_scope_info_ref(scope_info)
            }
            _ => OptionalScopeInfoRef::from_nullopt_t(NULLOPT),
        }
    }

    /// Check the context chain for extensions, for lookup fast paths.
    pub unsafe fn check_context_extensions(this: *mut Self, depth: u32) -> *mut BytecodeGraphBuilderEnvironment {
        let maybe_scope_info = Self::try_get_scope_info(this);
        if !maybe_scope_info.has_value() {
            return Self::check_context_extensions_slow_path(this, depth);
        }
        let mut scope_info = maybe_scope_info.value();
        // We only need to check up to the last-but-one depth, because an eval
        // in the same scope as the variable itself has no way of shadowing it.
        let mut slow_environment: *mut BytecodeGraphBuilderEnvironment = ptr::null_mut();
        for d in 0..depth {
            if ScopeInfoRef::has_context_extension_slot(&raw const scope_info)
                && !CompilationDependencies::depend_on_empty_context_extension(
                    JSHeapBroker::dependencies(Self::broker(this)),
                    scope_info,
                )
            {
                // Using EmptyContextExtension dependency is not possible for this
                // scope_info, so generate dynamic checks.
                // The extension slot is never a context cell.
                slow_environment =
                    Self::check_context_extension_at_depth(this, slow_environment, d, ContextMode::NoContextCells);
            }
            rt::dcheck!(!!ScopeInfoRef::has_outer_scope_info(&raw const scope_info) || d + 1 == depth);
            if ScopeInfoRef::has_outer_scope_info(&raw const scope_info) {
                scope_info = ScopeInfoRef::outer_scope_info(&raw const scope_info, Self::broker(this));
            }
        }
        // There should have been at least one slow path generated, otherwise we
        // could have already skipped the lookup in the bytecode. The only exception
        // is if we replaced all the dynamic checks with code dependencies.
        // DCHECK_IMPLIES(!v8_flags.empty_context_extension_dep, slow_environment != nullptr);
        slow_environment
    }

    /// Slow path taken when we cannot figure out the current scope info.
    pub unsafe fn check_context_extensions_slow_path(
        this: *mut Self,
        depth: u32,
    ) -> *mut BytecodeGraphBuilderEnvironment {
        // Output environment where the context has an extension
        let mut slow_environment: *mut BytecodeGraphBuilderEnvironment = ptr::null_mut();
        // We only need to check up to the last-but-one depth, because an eval
        // in the same scope as the variable itself has no way of shadowing it.
        for d in 0..depth {
            let has_extension = Self::new_node(
                this,
                JSOperatorBuilder::has_context_extension(Self::javascript(this), d as usize),
                false,
            );
            Self::new_branch(this, has_extension, BranchHint::None);
            let undefined_extension_env: *mut BytecodeGraphBuilderEnvironment = {
                let _sub_environment = rt::scoped(SubEnvironment::new(this));
                Self::new_if_true(this);
                // We don't know if the context has a context extension. If it doesn't,
                // the context extension offset might contain a context cell and even
                // though this code will not be executed it might still trigger a DCHECK
                // at later phases after context specialization which guards against using
                // load_context_no_cell for contexts having ContextCells.
                slow_environment =
                    Self::check_context_extension_at_depth(this, slow_environment, d, ContextMode::HasContextCells);
                Self::environment(this)
            };
            Self::new_if_false(this);
            BytecodeGraphBuilderEnvironment::merge(
                Self::environment(this),
                undefined_extension_env,
                BytecodeAnalysis::get_in_liveness_for(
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
        rt::dcheck!(!slow_environment.is_null());
        slow_environment
    }

    pub unsafe fn build_lda_lookup_context_slot(this: *mut Self, context_mode: ContextMode, typeof_mode: TypeofMode) {
        let depth = BytecodeArrayIterator::get_unsigned_immediate_operand(Self::bytecode_iterator(this), 2);
        // Check if any context in the depth has an extension.
        let slow_environment = Self::check_context_extensions(this, depth);
        // Fast path, do a context load.
        let slot_index = BytecodeArrayIterator::get_context_slot_operand(Self::bytecode_iterator(this), 1);
        let op: *const Operator = if matches!(context_mode, ContextMode::HasContextCells) {
            JSOperatorBuilder::load_context(Self::javascript(this), depth as usize, slot_index as usize)
        } else {
            JSOperatorBuilder::load_context_no_cell(Self::javascript(this), depth as usize, slot_index as usize, false)
        };
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            Self::new_node(this, op, false),
            FrameStateAttachmentMode::DontAttachFrameState,
        );
        if slow_environment.is_null() {
            // The slow path was fully replaced by a set of compilation dependencies.
            return;
        }
        // Add a merge to the fast environment.
        Self::new_merge(this);
        let fast_environment = Self::environment(this);
        // Slow path, do a runtime load lookup.
        Self::set_environment(this, slow_environment);
        let name = JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            Self::make_ref_for_constant_pool_operand_object(this, 0),
            Self::broker(this),
        );
        let op = JSOperatorBuilder::call_runtime(
            Self::javascript(this),
            if matches!(typeof_mode, TypeofMode::NotInside) {
                FunctionId::LoadLookupSlot
            } else {
                FunctionId::LoadLookupSlotInsideTypeof
            },
        );
        let value = Self::new_node_node_operator(this, op, name);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            value,
            FrameStateAttachmentMode::AttachFrameState,
        );
        BytecodeGraphBuilderEnvironment::merge(
            fast_environment,
            Self::environment(this),
            BytecodeAnalysis::get_out_liveness_for(
                Self::bytecode_analysis(this),
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            ),
        );
        Self::set_environment(this, fast_environment);
        Self::mark_as_needing_eager_checkpoint(this, true);
    }

    pub unsafe fn visit_lda_lookup_context_slot_no_cell(this: *mut Self) {
        Self::build_lda_lookup_context_slot(this, ContextMode::NoContextCells, TypeofMode::NotInside);
    }

    pub unsafe fn visit_lda_lookup_context_slot(this: *mut Self) {
        Self::build_lda_lookup_context_slot(this, ContextMode::HasContextCells, TypeofMode::NotInside);
    }

    pub unsafe fn visit_lda_lookup_context_slot_no_cell_inside_typeof(this: *mut Self) {
        Self::build_lda_lookup_context_slot(this, ContextMode::NoContextCells, TypeofMode::Inside);
    }

    pub unsafe fn visit_lda_lookup_context_slot_inside_typeof(this: *mut Self) {
        Self::build_lda_lookup_context_slot(this, ContextMode::HasContextCells, TypeofMode::Inside);
    }

    pub unsafe fn build_lda_lookup_global_slot(this: *mut Self, typeof_mode: TypeofMode) {
        let depth = BytecodeArrayIterator::get_unsigned_immediate_operand(Self::bytecode_iterator(this), 2);
        // Check if any context in the depth has an extension.
        let slow_environment = Self::check_context_extensions(this, depth);
        // Fast path, do a global load.
        Self::prepare_eager_checkpoint(this);
        let name = Self::make_ref_for_constant_pool_operand::<Name, NameRef>(this, 0);
        let feedback_slot_index = BytecodeArrayIterator::get_feedback_slot_operand(Self::bytecode_iterator(this), 1);
        let node = Self::build_load_global(this, name, feedback_slot_index, typeof_mode);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
        if slow_environment.is_null() {
            // The slow path was fully replaced by a set of compilation dependencies.
            return;
        }
        // Add a merge to the fast environment.
        Self::new_merge(this);
        let fast_environment = Self::environment(this);
        // Slow path, do a runtime load lookup.
        Self::set_environment(this, slow_environment);
        let name = JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            Self::make_ref_for_constant_pool_operand::<Name, NameRef>(this, 0).base.base,
            Self::broker(this),
        );
        let op = JSOperatorBuilder::call_runtime(
            Self::javascript(this),
            if matches!(typeof_mode, TypeofMode::NotInside) {
                FunctionId::LoadLookupSlot
            } else {
                FunctionId::LoadLookupSlotInsideTypeof
            },
        );
        let value = Self::new_node_node_operator(this, op, name);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            value,
            FrameStateAttachmentMode::AttachFrameState,
        );
        BytecodeGraphBuilderEnvironment::merge(
            fast_environment,
            Self::environment(this),
            BytecodeAnalysis::get_out_liveness_for(
                Self::bytecode_analysis(this),
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            ),
        );
        Self::set_environment(this, fast_environment);
        Self::mark_as_needing_eager_checkpoint(this, true);
    }

    pub unsafe fn visit_lda_lookup_global_slot(this: *mut Self) {
        Self::build_lda_lookup_global_slot(this, TypeofMode::NotInside);
    }

    pub unsafe fn visit_lda_lookup_global_slot_inside_typeof(this: *mut Self) {
        Self::build_lda_lookup_global_slot(this, TypeofMode::Inside);
    }

    pub unsafe fn visit_sta_lookup_slot(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let name = JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            Self::make_ref_for_constant_pool_operand_object(this, 0),
            Self::broker(this),
        );
        let bytecode_flags = BytecodeArrayIterator::get_flag8_operand(Self::bytecode_iterator(this), 1) as i32;
        let language_mode = BitField::<LanguageMode, 0, 1, u8>::decode(bytecode_flags as u8);
        let lookup_hoisting_mode = LookupHoistingMode::from_raw(BitField::<bool, 1, 1, u8>::decode::<
            { BitField::<bool, 1, 1, u8>::MASK_BOOL },
        >(bytecode_flags as u8) as i32);
        rt::dcheck!(!matches!(lookup_hoisting_mode, LookupHoistingMode::LegacySloppy) || is_sloppy(language_mode));
        let op = JSOperatorBuilder::call_runtime(
            Self::javascript(this),
            if is_strict(language_mode) {
                FunctionId::StoreLookupSlot_Strict
            } else if matches!(lookup_hoisting_mode, LookupHoistingMode::LegacySloppy) {
                FunctionId::StoreLookupSlot_SloppyHoisting
            } else {
                FunctionId::StoreLookupSlot_Sloppy
            },
        );
        let store = Self::new_node_node_with_node(this, op, name, value);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            store,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_get_named_property(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let object = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let name = Self::make_ref_for_constant_pool_operand::<Name, NameRef>(this, 1);
        let feedback = Self::create_feedback_source_for_operand(this, 2);
        let op = JSOperatorBuilder::load_named(Self::javascript(this), name, &raw const feedback);
        let lowering = Self::try_build_simplified_load_named(this, op, feedback.slot);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            Self::new_node_node_with_node(this, op, object, Self::feedback_vector_node(this))
        };
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_get_named_property_from_super(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let receiver = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let home_object = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let name = Self::make_ref_for_constant_pool_operand::<Name, NameRef>(this, 1);
        let feedback = Self::create_feedback_source_for_operand(this, 2);
        let op = JSOperatorBuilder::load_named_from_super(Self::javascript(this), name, &raw const feedback);
        let lowering = Self::try_build_simplified_load_named(this, op, feedback.slot);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            Self::new_node_node_with_2_nodes(this, op, receiver, home_object, Self::feedback_vector_node(this))
        };
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_get_keyed_property(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let key = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let object = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let feedback = Self::create_feedback_source_for_operand(this, 1);
        let op = JSOperatorBuilder::load_property(Self::javascript(this), &raw const feedback);
        let lowering = Self::try_build_simplified_load_keyed(this, op, object, key, feedback.slot);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            Self::new_node_node_with_2_nodes(this, op, object, key, Self::feedback_vector_node(this))
        };
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_get_enumerated_keyed_property(this: *mut Self) {
        // GetEnumeratedKeyedProperty <object> <enum_index> <cache_type> <slot>
        Self::prepare_eager_checkpoint(this);
        let key = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let object = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let feedback = Self::create_feedback_source_for_operand(this, 3);
        let op = JSOperatorBuilder::load_property(Self::javascript(this), &raw const feedback);
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let node = Self::new_node_node_with_2_nodes(this, op, object, key, Self::feedback_vector_node(this));
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn build_named_store(this: *mut Self, store_mode: NamedStoreMode) {
        Self::prepare_eager_checkpoint(this);
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let object = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let name = Self::make_ref_for_constant_pool_operand::<Name, NameRef>(this, 1);
        let feedback = Self::create_feedback_source_for_operand(this, 2);
        let op: *const Operator = if matches!(store_mode, NamedStoreMode::DefineOwn) {
            JSOperatorBuilder::define_named_own_property(Self::javascript(this), false, name, &raw const feedback)
        } else if matches!(store_mode, NamedStoreMode::DefineOwnInLiteral) {
            JSOperatorBuilder::define_named_own_property(Self::javascript(this), true, name, &raw const feedback)
        } else {
            rt::dcheck!(matches!(store_mode, NamedStoreMode::Set));
            let language_mode = get_language_mode_from_slot_kind(JSHeapBroker::get_feedback_slot_kind(
                Self::broker(this),
                &raw const feedback,
            ));
            JSOperatorBuilder::set_named_property(Self::javascript(this), language_mode, name, &raw const feedback)
        };
        let lowering = Self::try_build_simplified_store_named(this, op, object, value, feedback.slot);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            Self::new_node_node_with_2_nodes(this, op, object, value, Self::feedback_vector_node(this))
        };
        BytecodeGraphBuilderEnvironment::record_after_state(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_get_private_field(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let lda = JSOperatorBuilder::load_context_no_cell(
            Self::javascript(this),
            BytecodeArrayIterator::get_unsigned_immediate_operand(Self::bytecode_iterator(this), 2) as usize,
            BytecodeArrayIterator::get_context_slot_operand(Self::bytecode_iterator(this), 1) as usize,
            true,
        );
        let key = Self::new_node(this, lda, false);
        let context = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        NodeProperties::replace_context_input(key, context);
        let object = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 3),
        );
        let feedback = Self::create_feedback_source_for_operand(this, 4);
        let op = JSOperatorBuilder::load_property(Self::javascript(this), &raw const feedback);
        let lowering = Self::try_build_simplified_load_keyed(this, op, object, key, feedback.slot);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            Self::new_node_node_with_2_nodes(this, op, object, key, Self::feedback_vector_node(this))
        };
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_set_private_field(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let context = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let lda = JSOperatorBuilder::load_context_no_cell(
            Self::javascript(this),
            BytecodeArrayIterator::get_unsigned_immediate_operand(Self::bytecode_iterator(this), 2) as usize,
            BytecodeArrayIterator::get_context_slot_operand(Self::bytecode_iterator(this), 1) as usize,
            true,
        );
        let key = Self::new_node(this, lda, false);
        NodeProperties::replace_context_input(key, context);
        let object = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 3),
        );
        let source = Self::create_feedback_source_for_operand(this, 4);
        let language_mode = get_language_mode_from_slot_kind(JSHeapBroker::get_feedback_slot_kind(
            Self::broker(this),
            &raw const source,
        ));
        let op = JSOperatorBuilder::set_keyed_property(Self::javascript(this), language_mode, &raw const source);
        let lowering = Self::try_build_simplified_store_keyed(this, op, object, key, value, source.slot);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            // DCHECK(!lowering.changed());
            // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
            Self::new_node_node_with_3_nodes(this, op, object, key, value, Self::feedback_vector_node(this))
        };
        BytecodeGraphBuilderEnvironment::record_after_state(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_set_prototype_properties(this: *mut Self) {
        // visit_set_prototype_properties <name_index>
        let acc = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let constant_properties = Self::make_ref_for_constant_pool_operand::<
            ObjectBoilerplateDescription,
            ObjectBoilerplateDescriptionRef,
        >(this, 0);
        let source = Self::create_feedback_source_for_operand(this, 1);
        let op = JSOperatorBuilder::set_prototype_properties(Self::javascript(this), constant_properties, source);
        let node = Self::new_node_node_operator(this, op, acc);
        BytecodeGraphBuilderEnvironment::record_after_state(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_set_named_property(this: *mut Self) { Self::build_named_store(this, NamedStoreMode::Set); }

    pub unsafe fn visit_define_named_own_property(this: *mut Self) {
        Self::build_named_store(this, NamedStoreMode::DefineOwn);
    }

    pub unsafe fn visit_define_named_own_property_in_literal(this: *mut Self) {
        Self::build_named_store(this, NamedStoreMode::DefineOwnInLiteral);
    }

    pub unsafe fn visit_set_keyed_property(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let object = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let key = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1),
        );
        let source = Self::create_feedback_source_for_operand(this, 2);
        let language_mode = get_language_mode_from_slot_kind(JSHeapBroker::get_feedback_slot_kind(
            Self::broker(this),
            &raw const source,
        ));
        let op = JSOperatorBuilder::set_keyed_property(Self::javascript(this), language_mode, &raw const source);
        let lowering = Self::try_build_simplified_store_keyed(this, op, object, key, value, source.slot);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            // DCHECK(!lowering.changed());
            // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
            Self::new_node_node_with_3_nodes(this, op, object, key, value, Self::feedback_vector_node(this))
        };
        BytecodeGraphBuilderEnvironment::record_after_state(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_define_keyed_own_property(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let object = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let key = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1),
        );
        let flags = BytecodeArrayIterator::get_flag8_operand(Self::bytecode_iterator(this), 2) as i32;
        let source = Self::create_feedback_source_for_operand(this, 3);
        let language_mode = get_language_mode_from_slot_kind(JSHeapBroker::get_feedback_slot_kind(
            Self::broker(this),
            &raw const source,
        ));
        let op = JSOperatorBuilder::define_keyed_own_property(Self::javascript(this), language_mode, &raw const source);
        let lowering = Self::try_build_simplified_store_keyed(this, op, object, key, value, source.slot);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            // DCHECK(!lowering.changed());
            // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
            Self::new_node_node_with_4_nodes(
                this,
                op,
                object,
                key,
                value,
                JSGraph::constant_no_hole(Self::jsgraph(this), flags as f64),
                Self::feedback_vector_node(this),
            )
        };
        BytecodeGraphBuilderEnvironment::record_after_state(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_lda_module_variable(this: *mut Self) {
        let cell_index = BytecodeArrayIterator::get_immediate_operand(Self::bytecode_iterator(this), 0);
        let depth = BytecodeArrayIterator::get_unsigned_immediate_operand(Self::bytecode_iterator(this), 1);
        let module = Self::new_node(
            this,
            JSOperatorBuilder::load_context_no_cell(
                Self::javascript(this),
                depth as usize,
                ContextField::EXTENSION_INDEX as usize,
                true,
            ),
            false,
        );
        let value = Self::new_node_node_operator(
            this,
            JSOperatorBuilder::load_module(Self::javascript(this), cell_index),
            module,
        );
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_sta_module_variable(this: *mut Self) {
        let cell_index = BytecodeArrayIterator::get_immediate_operand(Self::bytecode_iterator(this), 0);
        let depth = BytecodeArrayIterator::get_unsigned_immediate_operand(Self::bytecode_iterator(this), 1);
        let module = Self::new_node(
            this,
            JSOperatorBuilder::load_context_no_cell(
                Self::javascript(this),
                depth as usize,
                ContextField::EXTENSION_INDEX as usize,
                true,
            ),
            false,
        );
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        Self::new_node_node_with_node(
            this,
            JSOperatorBuilder::store_module(Self::javascript(this), cell_index),
            module,
            value,
        );
    }

    pub unsafe fn visit_push_context(this: *mut Self) {
        let new_context = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
            BytecodeGraphBuilderEnvironment::context(Self::environment(this)),
            FrameStateAttachmentMode::DontAttachFrameState,
        );
        BytecodeGraphBuilderEnvironment::set_context(Self::environment(this), new_context);
    }

    pub unsafe fn visit_pop_context(this: *mut Self) {
        let context = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        BytecodeGraphBuilderEnvironment::set_context(Self::environment(this), context);
    }

    pub unsafe fn visit_create_closure(this: *mut Self) {
        let shared_info =
            Self::make_ref_for_constant_pool_operand::<SharedFunctionInfo, SharedFunctionInfoRef>(this, 0);
        let op = JSOperatorBuilder::create_closure(Self::javascript(this), shared_info);
        let closure = Self::new_node_node_operator(
            this,
            op,
            Self::build_load_feedback_cell(
                this,
                BytecodeArrayIterator::get_feedback_slot_operand(Self::bytecode_iterator(this), 1) as i32,
            ),
        );
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            closure,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_create_block_context(this: *mut Self) {
        let scope_info = Self::make_ref_for_constant_pool_operand::<ScopeInfo, ScopeInfoRef>(this, 0);
        let op = JSOperatorBuilder::create_block_context(Self::javascript(this), scope_info);
        let context = Self::new_node(this, op, false);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            context,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_create_function_context(this: *mut Self) {
        let scope_info = Self::make_ref_for_constant_pool_operand::<ScopeInfo, ScopeInfoRef>(this, 0);
        let slots = BytecodeArrayIterator::get_unsigned_immediate_operand(Self::bytecode_iterator(this), 1);
        let op = JSOperatorBuilder::create_function_context(
            Self::javascript(this),
            scope_info,
            slots as i32,
            ScopeType::FUNCTION_SCOPE,
        );
        let context = Self::new_node(this, op, false);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            context,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_create_function_context_with_cells(this: *mut Self) {
        Self::visit_create_function_context(this);
    }

    pub unsafe fn visit_create_eval_context(this: *mut Self) {
        let scope_info = Self::make_ref_for_constant_pool_operand::<ScopeInfo, ScopeInfoRef>(this, 0);
        let slots = BytecodeArrayIterator::get_unsigned_immediate_operand(Self::bytecode_iterator(this), 1);
        let op = JSOperatorBuilder::create_function_context(
            Self::javascript(this),
            scope_info,
            slots as i32,
            ScopeType::EVAL_SCOPE,
        );
        let context = Self::new_node(this, op, false);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            context,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_create_catch_context(this: *mut Self) {
        let reg = BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0);
        let exception = BytecodeGraphBuilderEnvironment::lookup_register(Self::environment(this), reg);
        let scope_info = Self::make_ref_for_constant_pool_operand::<ScopeInfo, ScopeInfoRef>(this, 1);
        let op = JSOperatorBuilder::create_catch_context(Self::javascript(this), scope_info);
        let context = Self::new_node_node_operator(this, op, exception);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            context,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_create_with_context(this: *mut Self) {
        let object = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let scope_info = Self::make_ref_for_constant_pool_operand::<ScopeInfo, ScopeInfoRef>(this, 1);
        let op = JSOperatorBuilder::create_with_context(Self::javascript(this), scope_info);
        let context = Self::new_node_node_operator(this, op, object);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            context,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn build_create_arguments(this: *mut Self, type_: CreateArgumentsType) {
        let op = JSOperatorBuilder::create_arguments(Self::javascript(this), type_);
        let object = Self::new_node_node_operator(this, op, Self::get_function_closure(this));
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            object,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_create_mapped_arguments(this: *mut Self) {
        Self::build_create_arguments(this, CreateArgumentsType::MappedArguments);
    }

    pub unsafe fn visit_create_unmapped_arguments(this: *mut Self) {
        Self::build_create_arguments(this, CreateArgumentsType::UnmappedArguments);
    }

    pub unsafe fn visit_create_rest_parameter(this: *mut Self) {
        Self::build_create_arguments(this, CreateArgumentsType::RestParameter);
    }

    pub unsafe fn visit_create_regexp_literal(this: *mut Self) {
        let constant_pattern = Self::make_ref_for_constant_pool_operand::<String, StringRef>(this, 0);
        let pair = Self::create_feedback_source_for_operand(this, 1);
        let literal_flags = BytecodeArrayIterator::get_flag16_operand(Self::bytecode_iterator(this), 2) as i32;
        let op = JSOperatorBuilder::create_literal_regexp(
            Self::javascript(this),
            constant_pattern,
            &raw const pair,
            literal_flags,
        );
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let literal = Self::new_node_node_operator(this, op, Self::feedback_vector_node(this));
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            literal,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_create_array_literal(this: *mut Self) {
        let array_boilerplate_description = Self::make_ref_for_constant_pool_operand::<
            ArrayBoilerplateDescription,
            ArrayBoilerplateDescriptionRef,
        >(this, 0);
        let pair = Self::create_feedback_source_for_operand(this, 1);
        let bytecode_flags = BytecodeArrayIterator::get_flag8_operand(Self::bytecode_iterator(this), 2) as i32;
        let mut literal_flags = BitField::<i32, 0, 5, u8>::decode(bytecode_flags as u8);
        // Disable allocation site tracking. Only unoptimized code will collect
        // feedback about allocation site. Once the code is optimized we expect the
        // data to converge. So, we disable allocation site tracking in optimized
        // code. We can revisit this when we have data to the contrary.
        literal_flags |= AggregateLiteralFlags::DisableAllocationSiteTracking as i32;
        let number_of_elements =
            ArrayBoilerplateDescriptionRef::constants_elements_length(&raw const array_boilerplate_description);
        rt::dcheck!(number_of_elements <= MAX_INT as u32);
        let op = JSOperatorBuilder::create_literal_array(
            Self::javascript(this),
            array_boilerplate_description,
            &raw const pair,
            literal_flags,
            number_of_elements as i32,
        );
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let literal = Self::new_node_node_operator(this, op, Self::feedback_vector_node(this));
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            literal,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_create_empty_array_literal(this: *mut Self) {
        let pair = Self::create_feedback_source_for_operand(this, 0);
        let op = JSOperatorBuilder::create_empty_literal_array(Self::javascript(this), &raw const pair);
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let literal = Self::new_node_node_operator(this, op, Self::feedback_vector_node(this));
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            literal,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_create_array_from_iterable(this: *mut Self) {
        let iterable = Self::new_node_node_operator(
            this,
            JSOperatorBuilder::create_array_from_iterable(Self::javascript(this)),
            BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this)),
        );
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            iterable,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_array_destructure(this: *mut Self) { unreachable!() }

    pub unsafe fn visit_create_object_literal(this: *mut Self) {
        let constant_properties = Self::make_ref_for_constant_pool_operand::<
            ObjectBoilerplateDescription,
            ObjectBoilerplateDescriptionRef,
        >(this, 0);
        let pair = Self::create_feedback_source_for_operand(this, 1);
        let bytecode_flags = BytecodeArrayIterator::get_flag8_operand(Self::bytecode_iterator(this), 2) as i32;
        let literal_flags = BitField::<i32, 0, 5, u8>::decode(bytecode_flags as u8);
        let number_of_properties =
            ObjectBoilerplateDescriptionRef::boilerplate_properties_count(&raw const constant_properties);
        let op = JSOperatorBuilder::create_literal_object(
            Self::javascript(this),
            constant_properties,
            &raw const pair,
            literal_flags,
            number_of_properties,
        );
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let literal = Self::new_node_node_operator(this, op, Self::feedback_vector_node(this));
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            literal,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_create_empty_object_literal(this: *mut Self) {
        let literal =
            Self::new_node(this, JSOperatorBuilder::create_empty_literal_object(Self::javascript(this)), false);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            literal,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_clone_object(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let source = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let flags = BytecodeArrayIterator::get_flag8_operand(Self::bytecode_iterator(this), 1) as i32;
        let slot = BytecodeArrayIterator::get_feedback_slot_operand(Self::bytecode_iterator(this), 2) as i32;
        let op =
            JSOperatorBuilder::clone_object(Self::javascript(this), &Self::create_feedback_source(this, slot), flags);
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let value = Self::new_node_node_with_node(this, op, source, Self::feedback_vector_node(this));
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            value,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_get_template_object(this: *mut Self) {
        let source = Self::create_feedback_source_for_operand(this, 1);
        let description = Self::make_ref_for_constant_pool_operand::<
            TemplateObjectDescription,
            TemplateObjectDescriptionRef,
        >(this, 0);
        let op = JSOperatorBuilder::get_template_object(
            Self::javascript(this),
            description,
            Self::shared_info(this),
            &raw const source,
        );
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let template_object = Self::new_node_node_operator(this, op, Self::feedback_vector_node(this));
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            template_object,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn get_call_arguments_from_registers(
        this: *mut Self,
        callee: *mut Node,
        receiver: *mut Node,
        first_arg: Register,
        arg_count: i32,
    ) -> *const *mut Node {
        let arity = JSCallOrConstructNode::arity_for_argc(arg_count);
        let all = Zone::allocate_array::<*mut Node>(Self::local_zone(this), arity as usize);
        let mut cursor: i32 = 0;
        let v = cursor;
        cursor = v.wrapping_add(1);
        *all.offset(v as isize) = callee;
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
            } as isize) = BytecodeGraphBuilderEnvironment::lookup_register(
                Self::environment(this),
                Register::new(arg_base.wrapping_add(i)),
            );
        }
        let v_3 = cursor;
        cursor = v_3.wrapping_add(1);
        *all.offset(v_3 as isize) = Self::feedback_vector_node(this);
        rt::dcheck!(cursor == arity);
        all
    }

    pub unsafe fn build_call_ptr(
        this: *mut Self,
        receiver_mode: ConvertReceiverMode,
        args: *const *mut Node,
        arg_count: usize,
        feedback: FeedbackSource,
    ) {
        // DCHECK_EQ(interpreter::Bytecodes::GetReceiverMode(bytecode_iterator().current_bytecode()), receiver_mode);
        Self::prepare_eager_checkpoint(this);
        let frequency = Self::compute_call_frequency(this, feedback);
        let speculation_mode = Self::get_speculation_mode(this, feedback);
        let call_feedback_relation = Self::compute_call_feedback_relation(this, feedback);
        let op = JSOperatorBuilder::call(
            Self::javascript(this),
            arg_count,
            &raw const frequency,
            &raw const feedback,
            receiver_mode,
            speculation_mode,
            call_feedback_relation,
        );
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let node = Self::make_node(this, op, arg_count as i32, args, false);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn process_call_var_args(
        this: *mut Self,
        receiver_mode: ConvertReceiverMode,
        callee: *mut Node,
        first_reg: Register,
        arg_count: i32,
    ) -> *const *mut Node {
        rt::dcheck!(arg_count >= 0);
        let receiver_node: *mut Node;
        let first_arg: Register;
        if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            // The receiver is implicit (and undefined), the arguments are in
            // consecutive registers.
            receiver_node = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
            first_arg = first_reg;
        } else {
            // The receiver is the first register, followed by the arguments in the
            // consecutive registers.
            receiver_node = BytecodeGraphBuilderEnvironment::lookup_register(Self::environment(this), first_reg);
            first_arg = Register::new(first_reg.index().wrapping_add(1));
        }
        let call_args = Self::get_call_arguments_from_registers(this, callee, receiver_node, first_arg, arg_count);
        call_args
    }

    pub unsafe fn build_call_var_args(this: *mut Self, receiver_mode: ConvertReceiverMode) {
        // DCHECK_EQ(interpreter::Bytecodes::GetReceiverMode(bytecode_iterator().current_bytecode()), receiver_mode);
        let callee = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let first_reg = BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1);
        let reg_count = BytecodeArrayIterator::get_register_count_operand(Self::bytecode_iterator(this), 2) as usize;
        let feedback = Self::create_feedback_source_for_operand(this, 3);
        let arg_count: i32 = if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            reg_count as i32
        } else {
            (reg_count as i32).wrapping_sub(1)
        };
        let call_args = Self::process_call_var_args(this, receiver_mode, callee, first_reg, arg_count);
        Self::build_call_ptr(
            this,
            receiver_mode,
            call_args,
            JSCallOrConstructNode::arity_for_argc(arg_count) as usize,
            feedback,
        );
    }

    pub unsafe fn visit_call_any_receiver(this: *mut Self) {
        Self::build_call_var_args(this, ConvertReceiverMode::Any);
    }

    pub unsafe fn visit_call_property(this: *mut Self) {
        Self::build_call_var_args(this, ConvertReceiverMode::NotNullOrUndefined);
    }

    pub unsafe fn visit_call_property0(this: *mut Self) {
        let callee = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let receiver = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1),
        );
        let feedback = Self::create_feedback_source_for_operand(this, 2);
        Self::build_call(
            this,
            ConvertReceiverMode::NotNullOrUndefined,
            initializer_list::of(&[callee, receiver, Self::feedback_vector_node(this)]),
            feedback,
        );
    }

    pub unsafe fn visit_call_property1(this: *mut Self) {
        let callee = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let receiver = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1),
        );
        let arg0 = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 2),
        );
        let feedback = Self::create_feedback_source_for_operand(this, 3);
        Self::build_call(
            this,
            ConvertReceiverMode::NotNullOrUndefined,
            initializer_list::of(&[callee, receiver, arg0, Self::feedback_vector_node(this)]),
            feedback,
        );
    }

    pub unsafe fn visit_call_property2(this: *mut Self) {
        let callee = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let receiver = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1),
        );
        let arg0 = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 2),
        );
        let arg1 = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 3),
        );
        let feedback = Self::create_feedback_source_for_operand(this, 4);
        Self::build_call(
            this,
            ConvertReceiverMode::NotNullOrUndefined,
            initializer_list::of(&[callee, receiver, arg0, arg1, Self::feedback_vector_node(this)]),
            feedback,
        );
    }

    pub unsafe fn visit_call_undefined_receiver(this: *mut Self) {
        Self::build_call_var_args(this, ConvertReceiverMode::NullOrUndefined);
    }

    pub unsafe fn visit_call_undefined_receiver0(this: *mut Self) {
        let callee = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let receiver = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        let feedback = Self::create_feedback_source_for_operand(this, 1);
        Self::build_call(
            this,
            ConvertReceiverMode::NullOrUndefined,
            initializer_list::of(&[callee, receiver, Self::feedback_vector_node(this)]),
            feedback,
        );
    }

    pub unsafe fn visit_call_undefined_receiver1(this: *mut Self) {
        let callee = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let receiver = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        let arg0 = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1),
        );
        let feedback = Self::create_feedback_source_for_operand(this, 2);
        Self::build_call(
            this,
            ConvertReceiverMode::NullOrUndefined,
            initializer_list::of(&[callee, receiver, arg0, Self::feedback_vector_node(this)]),
            feedback,
        );
    }

    pub unsafe fn visit_call_undefined_receiver2(this: *mut Self) {
        let callee = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let receiver = JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr();
        let arg0 = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1),
        );
        let arg1 = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 2),
        );
        let feedback = Self::create_feedback_source_for_operand(this, 3);
        Self::build_call(
            this,
            ConvertReceiverMode::NullOrUndefined,
            initializer_list::of(&[callee, receiver, arg0, arg1, Self::feedback_vector_node(this)]),
            feedback,
        );
    }

    pub unsafe fn visit_call_with_spread(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let callee = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let receiver = BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1);
        let receiver_node = BytecodeGraphBuilderEnvironment::lookup_register(Self::environment(this), receiver);
        let reg_count = BytecodeArrayIterator::get_register_count_operand(Self::bytecode_iterator(this), 2) as usize;
        let first_arg = Register::new(receiver.index().wrapping_add(1));
        let arg_count = (reg_count as i32).wrapping_sub(1);
        let args = Self::get_call_arguments_from_registers(this, callee, receiver_node, first_arg, arg_count);
        let feedback = Self::create_feedback_source_for_operand(this, 3);
        let frequency = Self::compute_call_frequency(this, feedback);
        let speculation_mode = Self::get_speculation_mode(this, feedback);
        let op = JSOperatorBuilder::call_with_spread(
            Self::javascript(this),
            JSCallOrConstructNode::arity_for_argc(arg_count) as u32,
            &raw const frequency,
            &raw const feedback,
            speculation_mode,
            CallFeedbackRelation::Target,
        );
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let node = Self::make_node(this, op, JSCallOrConstructNode::arity_for_argc(arg_count), args, false);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_call_js_runtime(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let callee = Self::build_load_native_context_field(
            this,
            BytecodeArrayIterator::get_native_context_index_operand(Self::bytecode_iterator(this), 0) as i32,
        );
        let first_reg = BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1);
        let reg_count = BytecodeArrayIterator::get_register_count_operand(Self::bytecode_iterator(this), 2) as usize;
        let arg_count = reg_count as i32;
        let arity = JSCallOrConstructNode::arity_for_argc(arg_count);
        let call = JSOperatorBuilder::call(
            Self::javascript(this),
            arity as usize,
            &CallFrequency::new(),
            &FeedbackSource::new(),
            ConvertReceiverMode::Any,
            SpeculationMode::DisallowSpeculation,
            CallFeedbackRelation::Unrelated,
        );
        let call_args =
            Self::process_call_var_args(this, ConvertReceiverMode::NullOrUndefined, callee, first_reg, arg_count);
        let value = Self::make_node(this, call, arity, call_args, false);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            value,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn process_call_runtime_arguments(
        this: *mut Self,
        call_runtime_op: *const Operator,
        receiver: Register,
        reg_count: usize,
    ) -> *mut Node {
        let arg_count = reg_count as i32;
        // arity is args.
        let arity = arg_count;
        let all = Zone::allocate_array::<*mut Node>(Self::local_zone(this), arity as usize);
        let first_arg_index = receiver.index();
        for i in 0..reg_count as i32 {
            *all.offset(i as isize) = BytecodeGraphBuilderEnvironment::lookup_register(
                Self::environment(this),
                Register::new(first_arg_index.wrapping_add(i)),
            );
        }
        let value = Self::make_node(this, call_runtime_op, arity, all, false);
        value
    }

    pub unsafe fn visit_call_runtime(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let function_id = BytecodeArrayIterator::get_runtime_id_operand(Self::bytecode_iterator(this), 0);
        let receiver = BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1);
        let reg_count = BytecodeArrayIterator::get_register_count_operand(Self::bytecode_iterator(this), 2) as usize;
        // Handle %ObserveNode here (rather than in JSIntrinsicLowering) to observe
        // the node as early as possible.
        if matches!(function_id, FunctionId::ObserveNode) {
            rt::dcheck!(1 == reg_count);
            let value = BytecodeGraphBuilderEnvironment::lookup_register(Self::environment(this), receiver);
            (*this).observe_node_info.start_observing(value);
            BytecodeGraphBuilderEnvironment::bind_accumulator(
                Self::environment(this),
                value,
                FrameStateAttachmentMode::DontAttachFrameState,
            );
        } else {
            // Create node to perform the runtime call.
            let call = JSOperatorBuilder::call_runtime_with_arity(
                Self::javascript(this),
                function_id,
                reg_count,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            );
            let value = Self::process_call_runtime_arguments(this, call, receiver, reg_count);
            BytecodeGraphBuilderEnvironment::bind_accumulator(
                Self::environment(this),
                value,
                FrameStateAttachmentMode::AttachFrameState,
            );
            // Connect to the end if {function_id} is non-returning.
            if Runtime::is_non_returning(function_id) {
                // TODO(7099): Investigate if we need loop_exit node here.
                let control = Self::new_node(this, CommonOperatorBuilder::throw(Self::common(this)), false);
                Self::merge_control_to_leave_function(this, control);
            }
        }
    }

    pub unsafe fn visit_call_runtime_for_pair(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let function_id = BytecodeArrayIterator::get_runtime_id_operand(Self::bytecode_iterator(this), 0);
        let receiver = BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1);
        let reg_count = BytecodeArrayIterator::get_register_count_operand(Self::bytecode_iterator(this), 2) as usize;
        let first_return = BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 3);
        // Create node to perform the runtime call.
        let call = JSOperatorBuilder::call_runtime_with_arity(
            Self::javascript(this),
            function_id,
            reg_count,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        );
        let return_pair = Self::process_call_runtime_arguments(this, call, receiver, reg_count);
        BytecodeGraphBuilderEnvironment::bind_registers_to_projections(
            Self::environment(this),
            first_return,
            return_pair,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn get_construct_arguments_from_register(
        this: *mut Self,
        target: *mut Node,
        new_target: *mut Node,
        first_arg: Register,
        arg_count: i32,
    ) -> *const *mut Node {
        let arity = JSCallOrConstructNode::arity_for_argc(arg_count);
        let all = Zone::allocate_array::<*mut Node>(Self::local_zone(this), arity as usize);
        let mut cursor: i32 = 0;
        let v = cursor;
        cursor = v.wrapping_add(1);
        *all.offset(v as isize) = target;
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
            } as isize) = BytecodeGraphBuilderEnvironment::lookup_register(
                Self::environment(this),
                Register::new(arg_base.wrapping_add(i)),
            );
        }
        let v_3 = cursor;
        cursor = v_3.wrapping_add(1);
        *all.offset(v_3 as isize) = Self::feedback_vector_node(this);
        rt::dcheck!(cursor == arity);
        all
    }

    pub unsafe fn visit_construct(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let callee_reg = BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0);
        let first_reg = BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1);
        let reg_count = BytecodeArrayIterator::get_register_count_operand(Self::bytecode_iterator(this), 2) as usize;
        let feedback = Self::create_feedback_source_for_operand(this, 3);
        let new_target = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let callee = BytecodeGraphBuilderEnvironment::lookup_register(Self::environment(this), callee_reg);
        let frequency = Self::compute_call_frequency(this, feedback);
        let arg_count = reg_count as u32;
        let arity = JSCallOrConstructNode::arity_for_argc(arg_count as i32) as u32;
        let op =
            JSOperatorBuilder::construct_u32(Self::javascript(this), arity, &raw const frequency, &raw const feedback);
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let args = Self::get_construct_arguments_from_register(this, callee, new_target, first_reg, arg_count as i32);
        let lowering = Self::try_build_simplified_construct(this, op, args, arg_count as i32, feedback.slot);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            Self::make_node(this, op, arity as i32, args, false)
        };
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_construct_with_spread(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let callee_reg = BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0);
        let first_reg = BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1);
        let reg_count = BytecodeArrayIterator::get_register_count_operand(Self::bytecode_iterator(this), 2) as usize;
        let feedback = Self::create_feedback_source_for_operand(this, 3);
        let new_target = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let callee = BytecodeGraphBuilderEnvironment::lookup_register(Self::environment(this), callee_reg);
        let frequency = Self::compute_call_frequency(this, feedback);
        let arg_count = reg_count as u32;
        let arity = JSCallOrConstructNode::arity_for_argc(arg_count as i32) as u32;
        let op = JSOperatorBuilder::construct_with_spread(
            Self::javascript(this),
            arity,
            &raw const frequency,
            &raw const feedback,
        );
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let args = Self::get_construct_arguments_from_register(this, callee, new_target, first_reg, arg_count as i32);
        let lowering = Self::try_build_simplified_construct(this, op, args, arg_count as i32, feedback.slot);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            Self::make_node(this, op, arity as i32, args, false)
        };
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_construct_forward_all_args(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let callee_reg = BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0);
        let feedback = Self::create_feedback_source_for_operand(this, 1);
        let new_target = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let callee = BytecodeGraphBuilderEnvironment::lookup_register(Self::environment(this), callee_reg);
        let frequency = Self::compute_call_frequency(this, feedback);
        // Use 0 as a fake argument count.
        //
        // This op will be later reduced to either a builtin call (in the case of not
        // being inlined) or a normal JSConstruct with the inlined arguments
        // forwarded.
        let arg_count: i32 = 0;
        let arity: i32 = 3;
        let construct_args = Zone::allocate_array::<*mut Node>(Self::local_zone(this), arity as usize);
        // DCHECK_LT(JSConstructForwardAllArgsNode::new_target_index(), arity);
        let mut cursor: i32 = 0;
        let v = cursor;
        cursor = v.wrapping_add(1);
        *construct_args.offset(v as isize) = callee;
        let v_2 = cursor;
        cursor = v_2.wrapping_add(1);
        *construct_args.offset(v_2 as isize) = new_target;
        let v_3 = cursor;
        cursor = v_3.wrapping_add(1);
        *construct_args.offset(v_3 as isize) = Self::feedback_vector_node(this);
        let op = JSOperatorBuilder::construct_forward_all_args(
            Self::javascript(this),
            &raw const frequency,
            &raw const feedback,
        );
        let lowering = Self::try_build_simplified_construct(this, op, construct_args, arg_count, feedback.slot);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            Self::make_node(this, op, arity, construct_args, false)
        };
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_invoke_intrinsic(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let function_id = BytecodeArrayIterator::get_intrinsic_id_operand(Self::bytecode_iterator(this), 0);
        let receiver = BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1);
        let reg_count = BytecodeArrayIterator::get_register_count_operand(Self::bytecode_iterator(this), 2) as usize;
        // Create node to perform the runtime call. Turbofan will take care of the
        // lowering.
        let call = JSOperatorBuilder::call_runtime_with_arity(
            Self::javascript(this),
            function_id,
            reg_count,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        );
        let value = Self::process_call_runtime_arguments(this, call, receiver, reg_count);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            value,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_throw(this: *mut Self) {
        Self::build_loop_exits_for_function_exit(
            this,
            BytecodeAnalysis::get_in_liveness_for(
                Self::bytecode_analysis(this),
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            ),
        );
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let call = Self::new_node_node_operator(
            this,
            JSOperatorBuilder::call_runtime(Self::javascript(this), FunctionId::Throw),
            value,
        );
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            call,
            FrameStateAttachmentMode::AttachFrameState,
        );
        let control = Self::new_node(this, CommonOperatorBuilder::throw(Self::common(this)), false);
        Self::merge_control_to_leave_function(this, control);
    }

    pub unsafe fn visit_abort(this: *mut Self) {
        Self::build_loop_exits_for_function_exit(
            this,
            BytecodeAnalysis::get_in_liveness_for(
                Self::bytecode_analysis(this),
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            ),
        );
        let reason = BytecodeArrayIterator::get_abort_reason_operand(Self::bytecode_iterator(this), 0);
        Self::new_node(this, SimplifiedOperatorBuilder::runtime_abort(Self::simplified(this), reason), false);
        let control = Self::new_node(this, CommonOperatorBuilder::throw(Self::common(this)), false);
        Self::merge_control_to_leave_function(this, control);
    }

    pub unsafe fn visit_re_throw(this: *mut Self) {
        Self::build_loop_exits_for_function_exit(
            this,
            BytecodeAnalysis::get_in_liveness_for(
                Self::bytecode_analysis(this),
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            ),
        );
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let rethrow = Self::new_node_node_operator(
            this,
            JSOperatorBuilder::call_runtime(Self::javascript(this), FunctionId::ReThrow),
            value,
        );
        BytecodeGraphBuilderEnvironment::record_after_state(
            Self::environment(this),
            rethrow,
            FrameStateAttachmentMode::AttachFrameState,
        );
        let control = Self::new_node(this, CommonOperatorBuilder::throw(Self::common(this)), false);
        Self::merge_control_to_leave_function(this, control);
    }

    pub unsafe fn build_hole_check_and_throw(
        this: *mut Self,
        condition: *mut Node,
        runtime_id: FunctionId,
        name: *mut Node,
    ) {
        let accumulator = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        Self::new_branch(this, condition, BranchHint::False);
        {
            let _sub_environment = rt::scoped(SubEnvironment::new(this));
            Self::new_if_true(this);
            Self::build_loop_exits_for_function_exit(
                this,
                BytecodeAnalysis::get_in_liveness_for(
                    Self::bytecode_analysis(this),
                    BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
                ),
            );
            let op = JSOperatorBuilder::call_runtime(Self::javascript(this), runtime_id);
            let node: *mut Node = if matches!(runtime_id, FunctionId::ThrowAccessedUninitializedVariable) {
                Self::new_node_node_operator(this, op, name)
            } else {
                Self::new_node(this, op, false)
            };
            BytecodeGraphBuilderEnvironment::record_after_state(
                Self::environment(this),
                node,
                FrameStateAttachmentMode::AttachFrameState,
            );
            let control = Self::new_node(this, CommonOperatorBuilder::throw(Self::common(this)), false);
            Self::merge_control_to_leave_function(this, control);
        }
        Self::new_if_false(this);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            accumulator,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_throw_reference_error_if_tdz_hole(this: *mut Self) {
        let accumulator = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let check_for_hole = Self::new_node_node(
            this,
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            accumulator,
            JSGraph::tdz_hole_constant(Self::jsgraph(this)),
        );
        let name = JSGraph::constant_no_hole_object_ref(
            Self::jsgraph(this),
            Self::make_ref_for_constant_pool_operand_object(this, 0),
            Self::broker(this),
        );
        Self::build_hole_check_and_throw(this, check_for_hole, FunctionId::ThrowAccessedUninitializedVariable, name);
    }

    pub unsafe fn visit_throw_super_not_called_if_tdz_hole(this: *mut Self) {
        let accumulator = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let check_for_hole = Self::new_node_node(
            this,
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            accumulator,
            JSGraph::tdz_hole_constant(Self::jsgraph(this)),
        );
        Self::build_hole_check_and_throw(this, check_for_hole, FunctionId::ThrowSuperNotCalled, ptr::null_mut());
    }

    pub unsafe fn visit_throw_super_already_called_if_not_tdz_hole(this: *mut Self) {
        let accumulator = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let check_for_hole = Self::new_node_node(
            this,
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            accumulator,
            JSGraph::tdz_hole_constant(Self::jsgraph(this)),
        );
        let check_for_not_hole = Self::new_node_node_operator(
            this,
            SimplifiedOperatorBuilder::boolean_not(Self::simplified(this)),
            check_for_hole,
        );
        Self::build_hole_check_and_throw(
            this,
            check_for_not_hole,
            FunctionId::ThrowSuperAlreadyCalledError,
            ptr::null_mut(),
        );
    }

    pub unsafe fn visit_throw_if_not_super_constructor(this: *mut Self) {
        let mut constructor = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let check_is_constructor = Self::new_node_node_operator(
            this,
            SimplifiedOperatorBuilder::object_is_constructor(Self::simplified(this)),
            constructor,
        );
        Self::new_branch(this, check_is_constructor, BranchHint::True);
        {
            let _sub_environment = rt::scoped(SubEnvironment::new(this));
            Self::new_if_false(this);
            Self::build_loop_exits_for_function_exit(
                this,
                BytecodeAnalysis::get_in_liveness_for(
                    Self::bytecode_analysis(this),
                    BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
                ),
            );
            let node = Self::new_node_node_with_node(
                this,
                JSOperatorBuilder::call_runtime(Self::javascript(this), FunctionId::ThrowNotSuperConstructor),
                constructor,
                Self::get_function_closure(this),
            );
            BytecodeGraphBuilderEnvironment::record_after_state(
                Self::environment(this),
                node,
                FrameStateAttachmentMode::AttachFrameState,
            );
            let control = Self::new_node(this, CommonOperatorBuilder::throw(Self::common(this)), false);
            Self::merge_control_to_leave_function(this, control);
        }
        Self::new_if_true(this);
        constructor = Self::new_node_node_operator(
            this,
            CommonOperatorBuilder::type_guard(Self::common(this), Type::callable()),
            constructor,
        );
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
            constructor,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn build_unary_op_with_embedded_feedback(this: *mut Self, op: *const Operator) {
        // DCHECK(JSOperator::IsUnaryWithEmbeddedFeedback(op->opcode()));
        Self::prepare_eager_checkpoint(this);
        let operand = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let lowering = Self::try_build_simplified_unary_op(this, op, operand);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            Self::new_node_node_operator(this, op, operand)
        };
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn build_binary_op_with_embedded_feedback(this: *mut Self, op: *const Operator) {
        // DCHECK(JSOperator::IsBinaryWithEmbeddedFeedback(op->opcode()));
        Self::prepare_eager_checkpoint(this);
        let left = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let right = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let lowering = Self::try_build_simplified_binary_op(this, op, left, right);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            Self::new_node_node_with_node(this, op, left, right)
        };
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    /// Helper function to create for-in mode from the recorded type feedback.
    pub unsafe fn get_for_in_mode(this: *mut Self, slot: FeedbackSlot) -> ForInMode {
        rt::local!(source = FeedbackSource::construct_feedback_vector_ref(Self::feedback_vector(this), slot));
        match JSHeapBroker::get_feedback_for_for_in(Self::broker(this), source) {
            ForInHint::None | ForInHint::EnumCacheKeysAndIndices => ForInMode::UseEnumCacheKeysAndIndices,
            ForInHint::EnumCacheKeys => ForInMode::UseEnumCacheKeys,
            ForInHint::Any => ForInMode::Generic,
        }
    }

    /// Helper function to compute call frequency from the recorded type
    /// feedback. Returns unknown if invocation count is unknown. Returns 0 if
    /// feedback is insufficient.
    pub unsafe fn compute_call_frequency(this: *const Self, source: FeedbackSource) -> CallFrequency {
        if (*this).invocation_frequency.is_unknown() {
            return CallFrequency::new();
        }
        let feedback = JSHeapBroker::get_feedback_for_call(Self::broker(this), &raw const source);
        let feedback_frequency: f32 = if (*feedback).is_insufficient() {
            0.0
        } else {
            CallFeedback::frequency(ProcessedFeedback::as_call(feedback))
        };
        if feedback_frequency == 0.0 {
            // Prevent multiplying zero and infinity.
            CallFrequency::with_value(0.0)
        } else {
            CallFrequency::with_value(feedback_frequency * (*this).invocation_frequency.value())
        }
    }

    /// Helper function to extract the speculation mode from the recorded type
    /// feedback. Returns DisallowSpeculation if feedback is insufficient.
    pub unsafe fn get_speculation_mode(this: *const Self, source: FeedbackSource) -> SpeculationMode {
        let feedback = JSHeapBroker::get_feedback_for_call(Self::broker(this), &raw const source);
        if (*feedback).is_insufficient() {
            SpeculationMode::DisallowSpeculation
        } else {
            CallFeedback::speculation_mode(ProcessedFeedback::as_call(feedback))
        }
    }

    /// Helper function to determine the call feedback relation from the recorded
    /// type feedback. Returns Unrelated if feedback is insufficient.
    pub unsafe fn compute_call_feedback_relation(this: *const Self, source: FeedbackSource) -> CallFeedbackRelation {
        let feedback = JSHeapBroker::get_feedback_for_call(Self::broker(this), &raw const source);
        if (*feedback).is_insufficient() {
            return CallFeedbackRelation::Unrelated;
        }
        let call_feedback_content = CallFeedback::call_feedback_content(ProcessedFeedback::as_call(feedback));
        if matches!(call_feedback_content, CallFeedbackContent::Target) {
            CallFeedbackRelation::Target
        } else {
            CallFeedbackRelation::Receiver
        }
    }

    pub unsafe fn visit_bitwise_not(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_unary_op_with_embedded_feedback(this, JSOperatorBuilder::bitwise_not(Self::javascript(this), hint));
    }

    pub unsafe fn visit_dec(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_unary_op_with_embedded_feedback(this, JSOperatorBuilder::decrement(Self::javascript(this), hint));
    }

    pub unsafe fn visit_inc(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_unary_op_with_embedded_feedback(this, JSOperatorBuilder::increment(Self::javascript(this), hint));
    }

    pub unsafe fn visit_negate(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_unary_op_with_embedded_feedback(this, JSOperatorBuilder::negate(Self::javascript(this), hint));
    }

    pub unsafe fn visit_add(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::add_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_add_string_constant_internalize(this: *mut Self) {
        let left = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let right = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let slot = JSGraph::smi_constant(
            Self::jsgraph(this),
            BytecodeArrayIterator::get_slot_operand(Self::bytecode_iterator(this), Self::BINARY_OPERATION_HINT_INDEX)
                .to_int(),
        );
        let flags = BytecodeArrayIterator::get_flag8_operand(Self::bytecode_iterator(this), 2) as u8;
        check!(flags as i32 == AddStringConstantAndInternalizeVariant::LhsIsStringConstant as i32 || flags as i32 == AddStringConstantAndInternalizeVariant::RhsIsStringConstant as i32, c"flags == static_cast<uint8_t>(ASVariant::kLhsIsStringConstant) || flags == static_cast<uint8_t>(ASVariant::kRhsIsStringConstant)");
        let as_variant = AddStringConstantAndInternalizeVariant::from_raw(flags);
        // Lowered by js-intrinsic-lowering to call a builtin.
        let target: FunctionId = if matches!(as_variant, AddStringConstantAndInternalizeVariant::LhsIsStringConstant) {
            FunctionId::InlineAddLhsIsStringConstantInternalize
        } else {
            FunctionId::InlineAddRhsIsStringConstantInternalize
        };
        let op = JSOperatorBuilder::call_runtime(Self::javascript(this), target);
        let node = Self::new_node_node_with_3_nodes(this, op, left, right, slot, Self::feedback_vector_node(this));
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_sub(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::subtract_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_mul(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::multiply_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_div(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::divide_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_mod(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::modulus_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_exp(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::exponentiate_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_bitwise_or(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::bitwise_or_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_bitwise_xor(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::bitwise_xor_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_bitwise_and(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::bitwise_and_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_shift_left(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::shift_left_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_shift_right(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::shift_right_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_shift_right_logical(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::shift_right_logical_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn build_binary_smi_op_with_embedded_feedback(this: *mut Self, op: *const Operator) {
        // DCHECK(JSOperator::IsBinaryWithEmbeddedFeedback(op->opcode()));
        Self::prepare_eager_checkpoint(this);
        let left = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let right = JSGraph::constant_no_hole(
            Self::jsgraph(this),
            BytecodeArrayIterator::get_immediate_operand(Self::bytecode_iterator(this), 0) as f64,
        );
        let lowering = Self::try_build_simplified_binary_op(this, op, left, right);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            Self::new_node_node_with_node(this, op, left, right)
        };
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_add_smi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_smi_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::add_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_sub_smi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_smi_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::subtract_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_mul_smi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_smi_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::multiply_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_div_smi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_smi_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::divide_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_mod_smi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_smi_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::modulus_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_exp_smi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_smi_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::exponentiate_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_bitwise_or_smi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_smi_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::bitwise_or_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_bitwise_xor_smi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_smi_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::bitwise_xor_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_bitwise_and_smi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_smi_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::bitwise_and_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_shift_left_smi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_smi_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::shift_left_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_shift_right_smi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_smi_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::shift_right_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_shift_right_logical_smi(this: *mut Self) {
        let hint =
            BytecodeArrayIterator::get_embedded_operation_hint_binary_operation_feedback(Self::bytecode_iterator(this));
        Self::build_binary_smi_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::shift_right_logical_binary_operation_hint(Self::javascript(this), hint),
        );
    }

    pub unsafe fn visit_logical_not(this: *mut Self) {
        let value = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let node =
            Self::new_node_node_operator(this, SimplifiedOperatorBuilder::boolean_not(Self::simplified(this)), value);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_to_boolean_logical_not(this: *mut Self) {
        let value = Self::new_node_node_operator(
            this,
            SimplifiedOperatorBuilder::to_boolean(Self::simplified(this)),
            BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this)),
        );
        let node =
            Self::new_node_node_operator(this, SimplifiedOperatorBuilder::boolean_not(Self::simplified(this)), value);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_type_of(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let operand = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let slot = BytecodeArrayIterator::get_slot_operand(Self::bytecode_iterator(this), 0);
        let lowering = Self::try_build_simplified_type_of(
            this,
            SimplifiedOperatorBuilder::type_of(Self::simplified(this)),
            operand,
            slot,
        );
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            Self::new_node_node_operator(
                this,
                SimplifiedOperatorBuilder::type_of(Self::simplified(this)),
                BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this)),
            )
        };
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn build_delete(this: *mut Self, language_mode: LanguageMode) {
        Self::prepare_eager_checkpoint(this);
        let key = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let object = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let mode = JSGraph::constant_no_hole(Self::jsgraph(this), language_mode as i32 as f64);
        let node = Self::new_node_node_with_2_nodes(
            this,
            JSOperatorBuilder::delete_property(Self::javascript(this)),
            object,
            key,
            mode,
        );
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_delete_property_strict(this: *mut Self) { Self::build_delete(this, LanguageMode::Strict); }

    pub unsafe fn visit_delete_property_sloppy(this: *mut Self) { Self::build_delete(this, LanguageMode::Sloppy); }

    pub unsafe fn visit_get_super_constructor(this: *mut Self) {
        let node = Self::new_node_node_operator(
            this,
            JSOperatorBuilder::get_super_constructor(Self::javascript(this)),
            BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this)),
        );
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_find_non_default_constructor_or_construct(this: *mut Self) {
        let this_function = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let new_target = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1),
        );
        let node = Self::new_node_node_with_node(
            this,
            JSOperatorBuilder::find_non_default_constructor_or_construct(Self::javascript(this)),
            this_function,
            new_target,
        );
        // The outputs of the JSFindNonDefaultConstructor node are [boolean_thing,
        // object_thing]. In some cases we reduce it to JSCreate, which has only one
        // output, [object_thing], and we also fix the poke location in that case.
        // Here we hard-wire the FrameState for [boolean_thing] to be `true`, which is
        // the correct value in the case where JSFindNonDefaultConstructor is reduced
        // to JSCreate.
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 2),
            JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr(),
            FrameStateAttachmentMode::DontAttachFrameState,
        );
        BytecodeGraphBuilderEnvironment::bind_registers_to_projections(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 2),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn build_compare_op(this: *mut Self, op: *const Operator) {
        rt::dcheck!(JSOperator::is_binary_with_feedback(Operator::opcode(op)));
        Self::prepare_eager_checkpoint(this);
        let left = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let right = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let slot = BytecodeArrayIterator::get_slot_operand(Self::bytecode_iterator(this), 1);
        let lowering = Self::try_build_simplified_binary_op_with_slot(this, op, left, right, slot);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            Self::new_node_node_with_2_nodes(this, op, left, right, Self::feedback_vector_node(this))
        };
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn build_compare_op_with_embedded_feedback(this: *mut Self, op: *const Operator) {
        // DCHECK(JSOperator::IsBinaryWithEmbeddedFeedback(op->opcode()));
        Self::prepare_eager_checkpoint(this);
        let left = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let right = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let lowering = Self::try_build_simplified_binary_op(this, op, left, right);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            Self::new_node_node_with_node(this, op, left, right)
        };
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_test_equal(this: *mut Self) {
        let type_hint = BytecodeArrayIterator::get_embedded_operation_hint_compare_operation_feedback(
            Self::bytecode_iterator(this),
        );
        Self::build_compare_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::equal(Self::javascript(this), type_hint),
        );
    }

    pub unsafe fn visit_test_equal_strict(this: *mut Self) {
        // read feedback from bytecode array directly
        let type_hint = BytecodeArrayIterator::get_embedded_operation_hint_compare_operation_feedback(
            Self::bytecode_iterator(this),
        );
        Self::build_compare_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::strict_equal(Self::javascript(this), type_hint),
        );
    }

    pub unsafe fn visit_test_less_than(this: *mut Self) {
        let type_hint = BytecodeArrayIterator::get_embedded_operation_hint_compare_operation_feedback(
            Self::bytecode_iterator(this),
        );
        Self::build_compare_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::less_than(Self::javascript(this), type_hint),
        );
    }

    pub unsafe fn visit_test_greater_than(this: *mut Self) {
        let type_hint = BytecodeArrayIterator::get_embedded_operation_hint_compare_operation_feedback(
            Self::bytecode_iterator(this),
        );
        Self::build_compare_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::greater_than(Self::javascript(this), type_hint),
        );
    }

    pub unsafe fn visit_test_less_than_or_equal(this: *mut Self) {
        let type_hint = BytecodeArrayIterator::get_embedded_operation_hint_compare_operation_feedback(
            Self::bytecode_iterator(this),
        );
        Self::build_compare_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::less_than_or_equal(Self::javascript(this), type_hint),
        );
    }

    pub unsafe fn visit_test_greater_than_or_equal(this: *mut Self) {
        let type_hint = BytecodeArrayIterator::get_embedded_operation_hint_compare_operation_feedback(
            Self::bytecode_iterator(this),
        );
        Self::build_compare_op_with_embedded_feedback(
            this,
            JSOperatorBuilder::greater_than_or_equal(Self::javascript(this), type_hint),
        );
    }

    pub unsafe fn visit_test_reference_equal(this: *mut Self) {
        let left = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let right = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let result = Self::new_node_node_with_node(
            this,
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            left,
            right,
        );
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            result,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_test_in(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let object = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let key = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let feedback = Self::create_feedback_source_for_operand(this, 1);
        let op = JSOperatorBuilder::has_property(Self::javascript(this), &raw const feedback);
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let node = Self::new_node_node_with_2_nodes(this, op, object, key, Self::feedback_vector_node(this));
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_test_instance_of(this: *mut Self) {
        let feedback = Self::create_feedback_source_feedback_slot(
            this,
            BytecodeArrayIterator::get_slot_operand(Self::bytecode_iterator(this), Self::COMPARE_OPERATION_HINT_INDEX),
        );
        Self::build_compare_op(this, JSOperatorBuilder::instance_of(Self::javascript(this), &raw const feedback));
    }

    pub unsafe fn visit_test_undetectable(this: *mut Self) {
        let object = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let node = Self::new_node_node_operator(
            this,
            SimplifiedOperatorBuilder::object_is_undetectable(JSGraph::simplified(Self::jsgraph(this))),
            object,
        );
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_test_null(this: *mut Self) {
        let object = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let result = Self::new_node_node(
            this,
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            object,
            JSGraph::null_constant(Self::jsgraph(this)),
        );
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            result,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_test_undefined(this: *mut Self) {
        let object = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let result = Self::new_node_node(
            this,
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            object,
            JSGraph::undefined_constant(Self::jsgraph(this)),
        );
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            result,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_test_type_of(this: *mut Self) {
        let object = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let literal_flag =
            TestTypeOfFlags::decode(BytecodeArrayIterator::get_flag8_operand(Self::bytecode_iterator(this), 0) as u8);
        let result: *mut Node = match literal_flag {
            LiteralFlag::Number => Self::new_node_node_operator(
                this,
                SimplifiedOperatorBuilder::object_is_number(Self::simplified(this)),
                object,
            ),
            LiteralFlag::String => Self::new_node_node_operator(
                this,
                SimplifiedOperatorBuilder::object_is_string(Self::simplified(this)),
                object,
            ),
            LiteralFlag::Symbol => Self::new_node_node_operator(
                this,
                SimplifiedOperatorBuilder::object_is_symbol(Self::simplified(this)),
                object,
            ),
            LiteralFlag::BigInt => Self::new_node_node_operator(
                this,
                SimplifiedOperatorBuilder::object_is_bigint(Self::simplified(this)),
                object,
            ),
            LiteralFlag::Boolean => Self::new_node_node_true(
                this,
                CommonOperatorBuilder::select(
                    Self::common(this),
                    MachineRepresentation::Tagged,
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                Self::new_node_node(
                    this,
                    SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                    object,
                    JSGraph::true_constant(Self::jsgraph(this)),
                ),
                JSGraph::true_constant(Self::jsgraph(this)),
                Self::new_node_node(
                    this,
                    SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                    object,
                    JSGraph::false_constant(Self::jsgraph(this)),
                ),
            ),
            LiteralFlag::Undefined => TFGraph::new_node_t_node_node_operator(
                Self::graph(this),
                CommonOperatorBuilder::select(
                    Self::common(this),
                    MachineRepresentation::Tagged,
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                TFGraph::new_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                    object,
                    JSGraph::null_constant(Self::jsgraph(this)),
                ),
                JSGraph::false_constant(Self::jsgraph(this)),
                TFGraph::new_node_with_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::object_is_undetectable(Self::simplified(this)),
                    object,
                ),
            ),
            LiteralFlag::Function => TFGraph::new_node_with_node(
                Self::graph(this),
                SimplifiedOperatorBuilder::object_is_detectable_callable(Self::simplified(this)),
                object,
            ),
            LiteralFlag::Object => TFGraph::new_node_t_node_node_operator(
                Self::graph(this),
                CommonOperatorBuilder::select(
                    Self::common(this),
                    MachineRepresentation::Tagged,
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                TFGraph::new_node_with_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::object_is_non_callable(Self::simplified(this)),
                    object,
                ),
                JSGraph::true_constant(Self::jsgraph(this)),
                TFGraph::new_node(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                    object,
                    JSGraph::null_constant(Self::jsgraph(this)),
                ),
            ),
            LiteralFlag::Other => {
                // Should never be emitted.
                unreachable!()
            }
        };
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            result,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn build_cast_operator(this: *mut Self, js_op: *const Operator) {
        let value = Self::new_node_node_operator(
            this,
            js_op,
            BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this)),
        );
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
            value,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_to_name(this: *mut Self) {
        let value = Self::new_node_node_operator(
            this,
            JSOperatorBuilder::to_name(Self::javascript(this)),
            BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this)),
        );
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            value,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_to_object(this: *mut Self) {
        Self::build_cast_operator(
            this,
            JSOperatorBuilder::to_object_with_mode(Self::javascript(this), ToObjectMode::ForInOrWith),
        );
    }

    pub unsafe fn visit_to_string(this: *mut Self) {
        let value = Self::new_node_node_operator(
            this,
            JSOperatorBuilder::to_string(Self::javascript(this)),
            BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this)),
        );
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            value,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_to_boolean(this: *mut Self) {
        let value = Self::new_node_node_operator(
            this,
            SimplifiedOperatorBuilder::to_boolean(Self::simplified(this)),
            BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this)),
        );
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            value,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_to_number(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let object = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let slot = BytecodeArrayIterator::get_slot_operand(Self::bytecode_iterator(this), 0);
        let lowering = Self::try_build_simplified_to_number(this, object, slot);
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            Self::new_node_node_operator(this, JSOperatorBuilder::to_number(Self::javascript(this)), object)
        };
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_to_numeric(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let object = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        // If we have some kind of Number feedback, we do the same lowering as for
        // ToNumber.
        let slot = BytecodeArrayIterator::get_slot_operand(Self::bytecode_iterator(this), 0);
        let lowering = Self::try_build_simplified_to_number(this, object, slot);
        let node: *mut Node = if LoweringResult::is_side_effect_free(&raw const lowering) {
            LoweringResult::value(&raw const lowering)
        } else {
            Self::new_node_node_operator(this, JSOperatorBuilder::to_numeric(Self::javascript(this)), object)
        };
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_jump(this: *mut Self) { Self::build_jump(this); }

    pub unsafe fn visit_jump_constant(this: *mut Self) { Self::build_jump(this); }

    pub unsafe fn visit_jump_if_true(this: *mut Self) { Self::build_jump_if_true(this); }

    pub unsafe fn visit_jump_if_true_constant(this: *mut Self) { Self::build_jump_if_true(this); }

    pub unsafe fn visit_jump_if_false(this: *mut Self) { Self::build_jump_if_false(this); }

    pub unsafe fn visit_jump_if_false_constant(this: *mut Self) { Self::build_jump_if_false(this); }

    pub unsafe fn visit_jump_if_to_boolean_true(this: *mut Self) { Self::build_jump_if_to_boolean_true(this); }

    pub unsafe fn visit_jump_if_to_boolean_true_constant(this: *mut Self) { Self::build_jump_if_to_boolean_true(this); }

    pub unsafe fn visit_jump_if_to_boolean_false(this: *mut Self) { Self::build_jump_if_to_boolean_false(this); }

    pub unsafe fn visit_jump_if_to_boolean_false_constant(this: *mut Self) {
        Self::build_jump_if_to_boolean_false(this);
    }

    pub unsafe fn visit_jump_if_js_receiver(this: *mut Self) { Self::build_jump_if_js_receiver(this); }

    pub unsafe fn visit_jump_if_js_receiver_constant(this: *mut Self) { Self::build_jump_if_js_receiver(this); }

    pub unsafe fn visit_jump_if_for_in_done(this: *mut Self) { Self::build_jump_if_for_in_done(this); }

    pub unsafe fn visit_jump_if_for_in_done_constant(this: *mut Self) { Self::build_jump_if_for_in_done(this); }

    pub unsafe fn visit_jump_if_null(this: *mut Self) {
        Self::build_jump_if_equal(this, JSGraph::null_constant(Self::jsgraph(this)).to_node_ptr());
    }

    pub unsafe fn visit_jump_if_null_constant(this: *mut Self) {
        Self::build_jump_if_equal(this, JSGraph::null_constant(Self::jsgraph(this)).to_node_ptr());
    }

    pub unsafe fn visit_jump_if_not_null(this: *mut Self) {
        Self::build_jump_if_not_equal(this, JSGraph::null_constant(Self::jsgraph(this)).to_node_ptr());
    }

    pub unsafe fn visit_jump_if_not_null_constant(this: *mut Self) {
        Self::build_jump_if_not_equal(this, JSGraph::null_constant(Self::jsgraph(this)).to_node_ptr());
    }

    pub unsafe fn visit_jump_if_undefined(this: *mut Self) {
        Self::build_jump_if_equal(this, JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr());
    }

    pub unsafe fn visit_jump_if_undefined_constant(this: *mut Self) {
        Self::build_jump_if_equal(this, JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr());
    }

    pub unsafe fn visit_jump_if_not_undefined(this: *mut Self) {
        Self::build_jump_if_not_equal(this, JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr());
    }

    pub unsafe fn visit_jump_if_not_undefined_constant(this: *mut Self) {
        Self::build_jump_if_not_equal(this, JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr());
    }

    pub unsafe fn visit_jump_if_undefined_or_null(this: *mut Self) {
        Self::build_jump_if_equal(this, JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr());
        Self::build_jump_if_equal(this, JSGraph::null_constant(Self::jsgraph(this)).to_node_ptr());
    }

    pub unsafe fn visit_jump_if_undefined_or_null_constant(this: *mut Self) {
        Self::build_jump_if_equal(this, JSGraph::undefined_constant(Self::jsgraph(this)).to_node_ptr());
        Self::build_jump_if_equal(this, JSGraph::null_constant(Self::jsgraph(this)).to_node_ptr());
    }

    pub unsafe fn visit_jump_loop(this: *mut Self) {
        Self::build_iteration_body_stack_check(this);
        Self::build_jump(this);
    }

    pub unsafe fn build_switch_on_smi(this: *mut Self, condition: *mut Node) {
        let offsets = BytecodeArrayIterator::get_jump_table_target_offsets(Self::bytecode_iterator(this));
        Self::new_switch(this, condition, JumpTableTargetOffsets::size(&raw const offsets).wrapping_add(1));
        let mut begin = JumpTableTargetOffsets::begin(&raw const offsets);
        let end = JumpTableTargetOffsets::end(&raw const offsets);
        while JumpTableTargetOffsetsIterator::ne(&raw mut begin, &raw const end) {
            {
                let entry = JumpTableTargetOffsetsIterator::deref(&raw mut begin);
                let _sub_environment = rt::scoped(SubEnvironment::new(this));
                Self::new_if_value(this, entry.case_value);
                Self::merge_into_successor_environment(this, entry.target_offset);
            }
            JumpTableTargetOffsetsIterator::inc(&raw mut begin);
        }
        Self::new_if_default(this);
    }

    pub unsafe fn visit_switch_on_smi_no_feedback(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let acc = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let acc_smi = Self::new_node_node_operator(
            this,
            SimplifiedOperatorBuilder::check_smi(Self::simplified(this), &FeedbackSource::new()),
            acc,
        );
        Self::build_switch_on_smi(this, acc_smi);
    }

    pub unsafe fn visit_set_pending_message(this: *mut Self) {
        let previous_message = Self::new_node(this, JSOperatorBuilder::load_message(Self::javascript(this)), false);
        Self::new_node_node_operator(
            this,
            JSOperatorBuilder::store_message(Self::javascript(this)),
            BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this)),
        );
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            previous_message,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    /// Helper for building a return (from an actual return or a suspend).
    pub unsafe fn build_return(this: *mut Self, liveness: *const BytecodeLivenessState) {
        Self::build_loop_exits_for_function_exit(this, liveness);
        let pop_node = JSGraph::zero_constant(Self::jsgraph(this)).to_node_ptr();
        let control = Self::new_node_node_with_node(
            this,
            CommonOperatorBuilder::return_(Self::common(this), 1),
            pop_node,
            BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this)),
        );
        Self::merge_control_to_leave_function(this, control);
    }

    pub unsafe fn visit_return(this: *mut Self) {
        Self::build_return(
            this,
            BytecodeAnalysis::get_in_liveness_for(
                Self::bytecode_analysis(this),
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            ),
        );
    }

    pub unsafe fn visit_debugger(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let call = Self::new_node(this, JSOperatorBuilder::debugger(Self::javascript(this)), false);
        BytecodeGraphBuilderEnvironment::record_after_state(
            Self::environment(this),
            call,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_debug_break0(this: *mut Self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break1(this: *mut Self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break2(this: *mut Self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break3(this: *mut Self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break4(this: *mut Self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break5(this: *mut Self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break6(this: *mut Self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break_extra_wide(this: *mut Self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break_wide(this: *mut Self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_inc_block_counter(this: *mut Self) {
        let closure = Self::get_function_closure(this);
        let coverage_array_slot = JSGraph::constant_no_hole(
            Self::jsgraph(this),
            BytecodeArrayIterator::get_coverage_slot_operand(Self::bytecode_iterator(this), 0) as f64,
        );
        // Lowered by js-intrinsic-lowering to call Builtin::IncBlockCounter.
        let op = JSOperatorBuilder::call_runtime(Self::javascript(this), FunctionId::InlineIncBlockCounter);
        Self::new_node_node_with_node(this, op, closure, coverage_array_slot);
    }

    pub unsafe fn visit_for_in_enumerate(this: *mut Self) {
        let receiver = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let enumerator =
            Self::new_node_node_operator(this, JSOperatorBuilder::for_in_enumerate(Self::javascript(this)), receiver);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            enumerator,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_for_in_prepare(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let enumerator = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let slot = BytecodeArrayIterator::get_slot_operand(Self::bytecode_iterator(this), 1);
        let lowering = Self::try_build_simplified_for_in_prepare(this, enumerator, slot);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        // DCHECK(!lowering.changed());
        let feedback = Self::create_feedback_source_feedback_slot(this, slot);
        let node = Self::new_node_node_with_node(
            this,
            JSOperatorBuilder::for_in_prepare(
                Self::javascript(this),
                Self::get_for_in_mode(this, slot),
                &raw const feedback,
            ),
            enumerator,
            Self::feedback_vector_node(this),
        );
        BytecodeGraphBuilderEnvironment::bind_registers_to_projections(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_for_in_next(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let receiver = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let mut index = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1),
        );
        let catch_reg_pair_index =
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 2).index();
        let cache_type = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            Register::new(catch_reg_pair_index),
        );
        let cache_array = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            Register::new(catch_reg_pair_index.wrapping_add(1)),
        );
        // We need to rename the {index} here, as in case of OSR we lose the
        // information that the {index} is always a valid unsigned Smi value.
        index = Self::new_node_node_operator(
            this,
            CommonOperatorBuilder::type_guard(Self::common(this), Type::unsigned_small()),
            index,
        );
        let slot = BytecodeArrayIterator::get_slot_operand(Self::bytecode_iterator(this), 3);
        let lowering = Self::try_build_simplified_for_in_next(this, receiver, cache_array, cache_type, index, slot);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        // DCHECK(!lowering.changed());
        let feedback = Self::create_feedback_source_feedback_slot(this, slot);
        let node = Self::new_node_node_with_4_nodes(
            this,
            JSOperatorBuilder::for_in_next(
                Self::javascript(this),
                Self::get_for_in_mode(this, slot),
                &raw const feedback,
            ),
            receiver,
            cache_array,
            cache_type,
            index,
            Self::feedback_vector_node(this),
        );
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_for_in_step(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let index_reg = BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0);
        let mut index = BytecodeGraphBuilderEnvironment::lookup_register(Self::environment(this), index_reg);
        index = Self::new_node_node(
            this,
            SimplifiedOperatorBuilder::speculative_small_integer_add(
                Self::simplified(this),
                NumberOperationHint::SignedSmall,
            ),
            index,
            JSGraph::one_constant(Self::jsgraph(this)),
        );
        BytecodeGraphBuilderEnvironment::bind_register(
            Self::environment(this),
            index_reg,
            index,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_for_of_next(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let iterator = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let next_method = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1),
        );
        let call_feedback = Self::create_feedback_source(
            this,
            BytecodeArrayIterator::get_feedback_slot_operand(Self::bytecode_iterator(this), 2) as i32,
        );
        let feedback_vector = Self::feedback_vector_node(this);
        let result = Self::new_node_node_with_2_nodes(
            this,
            JSOperatorBuilder::for_of_next(Self::javascript(this), &raw const call_feedback),
            iterator,
            next_method,
            feedback_vector,
        );
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            result,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_get_iterator(this: *mut Self) {
        Self::prepare_eager_checkpoint(this);
        let receiver = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let load_feedback = Self::create_feedback_source_for_operand(this, 1);
        let call_feedback = Self::create_feedback_source_for_operand(this, 2);
        let op =
            JSOperatorBuilder::get_iterator(Self::javascript(this), &raw const load_feedback, &raw const call_feedback);
        let lowering =
            Self::try_build_simplified_get_iterator(this, op, receiver, load_feedback.slot, call_feedback.slot);
        if LoweringResult::is_exit(&raw const lowering) {
            return;
        }
        // DCHECK(!lowering.changed());
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let iterator = Self::new_node_node_with_node(this, op, receiver, Self::feedback_vector_node(this));
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            iterator,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_suspend_generator(this: *mut Self) {
        let generator = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let first_reg = BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1);
        // We assume we are storing a range starting from index 0.
        check_eq!(0, first_reg.index(), c"0 == first_reg.index()");
        let register_count = BytecodeArrayIterator::get_register_count_operand(Self::bytecode_iterator(this), 2) as i32;
        let parameter_count_without_receiver =
            BytecodeArrayRef::parameter_count(&Self::bytecode_array(this)) as i32 - 1;
        let suspend_id = JSGraph::smi_constant(
            Self::jsgraph(this),
            BytecodeArrayIterator::get_unsigned_immediate_operand(Self::bytecode_iterator(this), 3) as i32,
        );
        // The offsets used by the bytecode iterator are relative to a different base
        // than what is used in the interpreter, hence the addition.
        let offset = JSGraph::constant_no_hole(
            Self::jsgraph(this),
            BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this))
                .wrapping_add(BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG) as f64,
        );
        let liveness = BytecodeAnalysis::get_in_liveness_for(
            Self::bytecode_analysis(this),
            BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
        );
        // Maybe overallocate the value list since we don't know how many registers
        // are live.
        // TODO(leszeks): We could get this count from liveness rather than the
        // register list.
        let value_input_count: i32 = (3 + parameter_count_without_receiver).wrapping_add(register_count);
        let value_inputs = Zone::allocate_array::<*mut Node>(Self::local_zone(this), value_input_count as usize);
        *value_inputs.add(0) = generator;
        *value_inputs.add(1) = suspend_id;
        *value_inputs.add(2) = offset;
        let mut count_written: i32 = 0;
        // Store the parameters.
        for i in 0..parameter_count_without_receiver {
            *value_inputs.offset(3i32.wrapping_add({
                let v = count_written;
                count_written = v.wrapping_add(1);
                v
            }) as isize) = BytecodeGraphBuilderEnvironment::lookup_register(
                Self::environment(this),
                BytecodeArrayIterator::get_parameter(Self::bytecode_iterator(this), i),
            );
        }
        // Store the registers.
        for i in 0..register_count {
            if liveness.is_null() || BytecodeLivenessState::register_is_live(liveness, i) {
                let index_in_parameters_and_registers = parameter_count_without_receiver.wrapping_add(i);
                while count_written < index_in_parameters_and_registers {
                    *value_inputs.offset(3i32.wrapping_add({
                        let v = count_written;
                        count_written += 1;
                        v
                    }) as isize) = JSGraph::optimized_out_constant(Self::jsgraph(this)).to_node_ptr();
                }
                *value_inputs.offset(3i32.wrapping_add({
                    let v = count_written;
                    count_written = v.wrapping_add(1);
                    v
                }) as isize) =
                    BytecodeGraphBuilderEnvironment::lookup_register(Self::environment(this), Register::new(i));
                rt::dcheck!(count_written == index_in_parameters_and_registers.wrapping_add(1));
            }
        }
        // Use the actual written count rather than the register count to create the
        // node.
        Self::make_node(
            this,
            JSOperatorBuilder::generator_store(Self::javascript(this), count_written),
            3i32.wrapping_add(count_written),
            value_inputs,
            false,
        );
        // TODO(leszeks): This over-approximates the liveness at exit, only the
        // accumulator should be live by this point.
        Self::build_return(
            this,
            BytecodeAnalysis::get_in_liveness_for(
                Self::bytecode_analysis(this),
                BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
            ),
        );
    }

    pub unsafe fn build_switch_on_generator_state(
        this: *mut Self,
        resume_jump_targets: *const ZoneVector<ResumeJumpTarget>,
        allow_fallthrough_on_executing: bool,
    ) {
        let generator_state = BytecodeGraphBuilderEnvironment::lookup_generator_state(Self::environment(this));
        let extra_cases: i32 = if allow_fallthrough_on_executing { 2 } else { 1 };
        Self::new_switch(
            this,
            generator_state,
            (ZoneVector::size(resume_jump_targets) as i32).wrapping_add(extra_cases),
        );
        for target in rt::each(ZoneVector::begin(resume_jump_targets), ZoneVector::end(resume_jump_targets)) {
            let _sub_environment = rt::scoped(SubEnvironment::new(this));
            Self::new_if_value(this, (*target).suspend_id());
            if (*target).is_leaf() {
                // Mark that we are resuming executing.
                BytecodeGraphBuilderEnvironment::bind_generator_state(
                    Self::environment(this),
                    JSGraph::smi_constant(Self::jsgraph(this), JSGeneratorObject::GENERATOR_EXECUTING),
                );
            }
            // Jump to the target offset, whether it's a loop header or the resume.
            Self::merge_into_successor_environment(this, (*target).target_offset());
        }
        {
            let _sub_environment = rt::scoped(SubEnvironment::new(this));
            // We should never hit the default case (assuming generator state cannot be
            // corrupted), so abort if we do.
            // TODO(leszeks): Maybe only check this in debug mode, and otherwise use
            // the default to represent one of the cases above/fallthrough below?
            Self::new_if_default(this);
            Self::new_node(
                this,
                SimplifiedOperatorBuilder::runtime_abort(Self::simplified(this), AbortReason::InvalidJumpTableIndex),
                false,
            );
            // TODO(7099): Investigate if we need loop_exit here.
            let control = Self::new_node(this, CommonOperatorBuilder::throw(Self::common(this)), false);
            Self::merge_control_to_leave_function(this, control);
        }
        if allow_fallthrough_on_executing {
            // If we are executing (rather than resuming), and we allow it, just fall
            // through to the actual loop body.
            Self::new_if_value(this, JSGeneratorObject::GENERATOR_EXECUTING);
        } else {
            // Otherwise, this environment is dead.
            Self::set_environment(this, ptr::null_mut());
        }
    }

    pub unsafe fn visit_switch_on_generator_state(this: *mut Self) {
        let generator = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let generator_is_undefined = Self::new_node_node(
            this,
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            generator,
            JSGraph::undefined_constant(Self::jsgraph(this)),
        );
        Self::new_branch(this, generator_is_undefined, BranchHint::None);
        {
            let _resume_env = rt::scoped(SubEnvironment::new(this));
            Self::new_if_false(this);
            let generator_state = Self::new_node_node_operator(
                this,
                JSOperatorBuilder::generator_restore_continuation(Self::javascript(this)),
                generator,
            );
            BytecodeGraphBuilderEnvironment::bind_generator_state(Self::environment(this), generator_state);
            let generator_context = Self::new_node_node_operator(
                this,
                JSOperatorBuilder::generator_restore_context_no_cell(Self::javascript(this)),
                generator,
            );
            BytecodeGraphBuilderEnvironment::set_context(Self::environment(this), generator_context);
            Self::build_switch_on_generator_state(
                this,
                BytecodeAnalysis::resume_jump_targets(Self::bytecode_analysis(this)),
                false,
            );
        }
        // Fallthrough for the first-call case.
        Self::new_if_true(this);
    }

    pub unsafe fn visit_resume_generator(this: *mut Self) {
        let generator = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 0),
        );
        let first_reg = BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1);
        // We assume we are restoring registers starting from index 0.
        check_eq!(0, first_reg.index(), c"0 == first_reg.index()");
        let liveness = BytecodeAnalysis::get_out_liveness_for(
            Self::bytecode_analysis(this),
            BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)),
        );
        let parameter_count_without_receiver =
            BytecodeArrayRef::parameter_count(&Self::bytecode_array(this)) as i32 - 1;
        // Mapping between registers and array indices must match that used in
        // InterpreterAssembler::export_parameters_and_register_file.
        let mut i: i32 = 0;
        while i < BytecodeGraphBuilderEnvironment::register_count(Self::environment(this)) {
            if liveness.is_null() || BytecodeLivenessState::register_is_live(liveness, i) {
                let value = Self::new_node_node_operator(
                    this,
                    JSOperatorBuilder::generator_restore_register(
                        Self::javascript(this),
                        parameter_count_without_receiver.wrapping_add(i),
                    ),
                    generator,
                );
                BytecodeGraphBuilderEnvironment::bind_register(
                    Self::environment(this),
                    Register::new(i),
                    value,
                    FrameStateAttachmentMode::DontAttachFrameState,
                );
            }
            i += 1;
        }
        // Update the accumulator with the generator's input_or_debug_pos.
        let input_or_debug_pos = Self::new_node_node_operator(
            this,
            JSOperatorBuilder::generator_restore_input_or_debug_pos(Self::javascript(this)),
            generator,
        );
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            input_or_debug_pos,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_wide(this: *mut Self) {
        // Consumed by the BytecodeArrayIterator.
        unreachable!()
    }

    pub unsafe fn visit_extra_wide(this: *mut Self) {
        // Consumed by the BytecodeArrayIterator.
        unreachable!()
    }

    pub unsafe fn visit_illegal(this: *mut Self) {
        // Not emitted in valid bytecode.
        unreachable!()
    }

    pub unsafe fn switch_to_merge_environment(this: *mut Self, current_offset: i32) {
        let it = MapBytecodeGraphBuilderEnvironment::find_mut(
            &raw mut (*this).merge_environments.base,
            &raw const current_offset,
        );
        if ne(it, MapBytecodeGraphBuilderEnvironment::end_mut(&raw mut (*this).merge_environments.base)) {
            Self::mark_as_needing_eager_checkpoint(this, true);
            if !Self::environment(this).is_null() {
                BytecodeGraphBuilderEnvironment::merge(
                    (*MapIteratorBytecodeGraphBuilderEnvironment::arrow(&raw const it)).second,
                    Self::environment(this),
                    BytecodeAnalysis::get_in_liveness_for(Self::bytecode_analysis(this), current_offset),
                );
            }
            Self::set_environment(this, (*MapIteratorBytecodeGraphBuilderEnvironment::arrow(&raw const it)).second);
        }
    }

    pub unsafe fn build_loop_header_environment(this: *mut Self, current_offset: i32) {
        if BytecodeAnalysis::is_loop_header(Self::bytecode_analysis(this), current_offset) {
            Self::mark_as_needing_eager_checkpoint(this, true);
            let loop_info = BytecodeAnalysis::get_loop_info_for(Self::bytecode_analysis(this), current_offset);
            let liveness = BytecodeAnalysis::get_in_liveness_for(Self::bytecode_analysis(this), current_offset);
            let resume_jump_targets = LoopInfo::resume_jump_targets(loop_info);
            let generate_suspend_switch = !ZoneVector::empty(resume_jump_targets);
            let mut feedback = FeedbackSource::new();
            if !generate_suspend_switch {
                Self::prepare_eager_checkpoint(this);
                rt::object!(
                    iterator = BytecodeArrayIterator::construct(
                        BytecodeArrayRef::object(&Self::bytecode_array(this)),
                        LoopInfo::jump_loop_offset(loop_info)
                    )
                );
                rt::dcheck!(matches!(BytecodeArrayIterator::current_bytecode(iterator), Bytecode::JumpLoop));
                let slot = BytecodeArrayIterator::get_slot_operand(iterator, 2);
                {
                    rt::local!(t = FeedbackSource::construct_feedback_vector_ref(Self::feedback_vector(this), slot));
                    feedback = *t;
                }
            }
            // Add loop header.
            BytecodeGraphBuilderEnvironment::prepare_for_loop(
                Self::environment(this),
                LoopInfo::assignments(loop_info),
                liveness,
                &raw const feedback,
            );
            // Store a copy of the environment so we can connect merged back edge inputs
            // to the loop header.
            *MapBytecodeGraphBuilderEnvironment::index_copy(
                &raw mut (*this).merge_environments.base,
                &raw const current_offset,
            ) = BytecodeGraphBuilderEnvironment::copy(Self::environment(this));
            // If this loop contains resumes, create a new switch just after the loop
            // for those resumes.
            if generate_suspend_switch {
                Self::build_switch_on_generator_state(this, LoopInfo::resume_jump_targets(loop_info), true);
                // TODO(leszeks): At this point we know we are executing rather than
                // resuming, so we should be able to prune off the phis in the environment
                // related to the resume path.

                // Set the generator state to a known constant.
                BytecodeGraphBuilderEnvironment::bind_generator_state(
                    Self::environment(this),
                    JSGraph::smi_constant(Self::jsgraph(this), JSGeneratorObject::GENERATOR_EXECUTING),
                );
            } else {
                Self::mark_as_needing_eager_checkpoint(this, true);
            }
        }
    }

    /// Simulates control flow by forward-propagating environments.
    pub unsafe fn merge_into_successor_environment(this: *mut Self, target_offset: i32) {
        if BytecodeAnalysis::is_loop_header(Self::bytecode_analysis(this), target_offset)
            && BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this)) > target_offset
        {
            Self::mark_as_needing_eager_checkpoint(this, true);
            Self::prepare_eager_checkpoint(this);
        }
        Self::build_loop_exits_for_branch(this, target_offset);
        let merge_environment = MapBytecodeGraphBuilderEnvironment::index_copy(
            &raw mut (*this).merge_environments.base,
            &raw const target_offset,
        );
        if (*merge_environment).is_null() {
            // Append merge nodes to the environment. We may merge here with another
            // environment. So add a place holder for merge nodes. We may add redundant
            // but will be eliminated in a later pass.
            Self::new_merge(this);
            *merge_environment = Self::environment(this);
        } else {
            // Merge any values which are live coming into the successor.
            BytecodeGraphBuilderEnvironment::merge(
                *merge_environment,
                Self::environment(this),
                BytecodeAnalysis::get_in_liveness_for(Self::bytecode_analysis(this), target_offset),
            );
        }
        Self::set_environment(this, ptr::null_mut());
    }

    /// Simulates control flow that exits the function body.
    pub unsafe fn merge_control_to_leave_function(this: *mut Self, exit: *mut Node) {
        NodeVector::push_back_copy(&raw mut (*this).exit_controls, &raw const exit);
        Self::set_environment(this, ptr::null_mut());
    }

    /// Builds loop exit nodes for every exited loop between the current bytecode
    /// offset and {target_offset}.
    pub unsafe fn build_loop_exits_for_branch(this: *mut Self, target_offset: i32) {
        let origin_offset = BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this));
        // Only build loop exits for forward edges.
        if target_offset > origin_offset {
            Self::build_loop_exits_until_loop(
                this,
                BytecodeAnalysis::get_loop_offset_for(Self::bytecode_analysis(this), target_offset),
                BytecodeAnalysis::get_in_liveness_for(Self::bytecode_analysis(this), target_offset),
            );
        }
    }

    pub unsafe fn build_loop_exits_until_loop(
        this: *mut Self,
        mut loop_offset: i32,
        liveness: *const BytecodeLivenessState,
    ) {
        let origin_offset = BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this));
        let mut current_loop = BytecodeAnalysis::get_loop_offset_for(Self::bytecode_analysis(this), origin_offset);
        // The limit_offset is the stop offset for building loop exists, used for OSR.
        // It prevents the creations of loopexits for loops which do not exist.
        loop_offset = loop_offset.max((*this).currently_peeled_loop_offset);
        while loop_offset < current_loop {
            let loop_node = BytecodeGraphBuilderEnvironment::get_control_dependency(
                *MapBytecodeGraphBuilderEnvironment::index_copy(
                    &raw mut (*this).merge_environments.base,
                    &raw const current_loop,
                ),
            );
            let loop_info = BytecodeAnalysis::get_loop_info_for(Self::bytecode_analysis(this), current_loop);
            BytecodeGraphBuilderEnvironment::prepare_for_loop_exit(
                Self::environment(this),
                loop_node,
                LoopInfo::assignments(loop_info),
                liveness,
            );
            current_loop = LoopInfo::parent_offset(loop_info);
        }
    }

    pub unsafe fn build_loop_exits_for_function_exit(this: *mut Self, liveness: *const BytecodeLivenessState) {
        Self::build_loop_exits_until_loop(this, -1, liveness);
    }

    /// Control flow plumbing.
    pub unsafe fn build_jump(this: *mut Self) {
        Self::merge_into_successor_environment(
            this,
            BytecodeArrayIterator::get_jump_target_offset(Self::bytecode_iterator(this)),
        );
    }

    pub unsafe fn build_jump_if(this: *mut Self, condition: *mut Node) {
        Self::new_branch(this, condition, BranchHint::None);
        {
            let _sub_environment = rt::scoped(SubEnvironment::new(this));
            Self::new_if_true(this);
            Self::merge_into_successor_environment(
                this,
                BytecodeArrayIterator::get_jump_target_offset(Self::bytecode_iterator(this)),
            );
        }
        Self::new_if_false(this);
    }

    pub unsafe fn build_jump_if_not(this: *mut Self, condition: *mut Node) {
        Self::new_branch(this, condition, BranchHint::None);
        {
            let _sub_environment = rt::scoped(SubEnvironment::new(this));
            Self::new_if_false(this);
            Self::merge_into_successor_environment(
                this,
                BytecodeArrayIterator::get_jump_target_offset(Self::bytecode_iterator(this)),
            );
        }
        Self::new_if_true(this);
    }

    pub unsafe fn build_jump_if_equal(this: *mut Self, comperand: *mut Node) {
        let accumulator = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let condition = Self::new_node_node_with_node(
            this,
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            accumulator,
            comperand,
        );
        Self::build_jump_if(this, condition);
    }

    pub unsafe fn build_jump_if_not_equal(this: *mut Self, comperand: *mut Node) {
        let accumulator = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let condition = Self::new_node_node_with_node(
            this,
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            accumulator,
            comperand,
        );
        Self::build_jump_if_not(this, condition);
    }

    pub unsafe fn build_jump_if_false(this: *mut Self) {
        Self::new_branch(
            this,
            BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this)),
            BranchHint::None,
        );
        {
            let _sub_environment = rt::scoped(SubEnvironment::new(this));
            Self::new_if_false(this);
            BytecodeGraphBuilderEnvironment::bind_accumulator(
                Self::environment(this),
                JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr(),
                FrameStateAttachmentMode::DontAttachFrameState,
            );
            Self::merge_into_successor_environment(
                this,
                BytecodeArrayIterator::get_jump_target_offset(Self::bytecode_iterator(this)),
            );
        }
        Self::new_if_true(this);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr(),
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn build_jump_if_true(this: *mut Self) {
        Self::new_branch(
            this,
            BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this)),
            BranchHint::None,
        );
        {
            let _sub_environment = rt::scoped(SubEnvironment::new(this));
            Self::new_if_true(this);
            BytecodeGraphBuilderEnvironment::bind_accumulator(
                Self::environment(this),
                JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr(),
                FrameStateAttachmentMode::DontAttachFrameState,
            );
            Self::merge_into_successor_environment(
                this,
                BytecodeArrayIterator::get_jump_target_offset(Self::bytecode_iterator(this)),
            );
        }
        Self::new_if_false(this);
        BytecodeGraphBuilderEnvironment::bind_accumulator(
            Self::environment(this),
            JSGraph::false_constant(Self::jsgraph(this)).to_node_ptr(),
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn build_jump_if_to_boolean_true(this: *mut Self) {
        let accumulator = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let condition = Self::new_node_node_operator(
            this,
            SimplifiedOperatorBuilder::to_boolean(Self::simplified(this)),
            accumulator,
        );
        Self::build_jump_if(this, condition);
    }

    pub unsafe fn build_jump_if_to_boolean_false(this: *mut Self) {
        let accumulator = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let condition = Self::new_node_node_operator(
            this,
            SimplifiedOperatorBuilder::to_boolean(Self::simplified(this)),
            accumulator,
        );
        Self::build_jump_if_not(this, condition);
    }

    pub unsafe fn build_jump_if_not_hole(this: *mut Self) {
        let accumulator = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let condition = Self::new_node_node(
            this,
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            accumulator,
            JSGraph::the_hole_constant(Self::jsgraph(this)),
        );
        Self::build_jump_if_not(this, condition);
    }

    pub unsafe fn build_jump_if_js_receiver(this: *mut Self) {
        let accumulator = BytecodeGraphBuilderEnvironment::lookup_accumulator(Self::environment(this));
        let condition = Self::new_node_node_operator(
            this,
            SimplifiedOperatorBuilder::object_is_receiver(Self::simplified(this)),
            accumulator,
        );
        Self::build_jump_if(this, condition);
    }

    pub unsafe fn build_jump_if_for_in_done(this: *mut Self) {
        // There's an eager checkpoint here for the speculative comparison, but it can
        // never actually deopt because these are known to be Smi.
        Self::prepare_eager_checkpoint(this);
        let index = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 1),
        );
        let cache_length = BytecodeGraphBuilderEnvironment::lookup_register(
            Self::environment(this),
            BytecodeArrayIterator::get_register_operand(Self::bytecode_iterator(this), 2),
        );
        let condition = Self::new_node_node_with_node(
            this,
            SimplifiedOperatorBuilder::speculative_number_equal(
                Self::simplified(this),
                NumberOperationHint::SignedSmall,
            ),
            index,
            cache_length,
        );
        Self::build_jump_if(this, condition);
    }

    /// Optional early lowering to the simplified operator level.  Note that
    /// the result has already been wired into the environment just like
    /// any other invocation of {new_node} would do.
    pub unsafe fn try_build_simplified_type_of(
        this: *mut Self,
        op: *const Operator,
        operand: *mut Node,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = BytecodeGraphBuilderEnvironment::get_effect_dependency(Self::environment(this));
        let control = BytecodeGraphBuilderEnvironment::get_control_dependency(Self::environment(this));
        let result = JSTypeHintLowering::reduce_type_of_operation(
            Self::type_hint_lowering(this),
            op,
            operand,
            effect,
            control,
            slot,
        );
        Self::apply_early_reduction(this, result);
        result
    }

    pub unsafe fn try_build_simplified_unary_op(
        this: *mut Self,
        op: *const Operator,
        operand: *mut Node,
    ) -> LoweringResult {
        let effect = BytecodeGraphBuilderEnvironment::get_effect_dependency(Self::environment(this));
        let control = BytecodeGraphBuilderEnvironment::get_control_dependency(Self::environment(this));
        let result = JSTypeHintLowering::reduce_unary_operation_with_embedded_hint(
            Self::type_hint_lowering(this),
            op,
            operand,
            effect,
            control,
        );
        Self::apply_early_reduction(this, result);
        result
    }

    pub unsafe fn try_build_simplified_binary_op_with_slot(
        this: *mut Self,
        op: *const Operator,
        left: *mut Node,
        right: *mut Node,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = BytecodeGraphBuilderEnvironment::get_effect_dependency(Self::environment(this));
        let control = BytecodeGraphBuilderEnvironment::get_control_dependency(Self::environment(this));
        let result = JSTypeHintLowering::reduce_binary_operation(
            Self::type_hint_lowering(this),
            op,
            left,
            right,
            effect,
            control,
            slot,
        );
        Self::apply_early_reduction(this, result);
        result
    }

    pub unsafe fn try_build_simplified_binary_op(
        this: *mut Self,
        op: *const Operator,
        left: *mut Node,
        right: *mut Node,
    ) -> LoweringResult {
        let effect = BytecodeGraphBuilderEnvironment::get_effect_dependency(Self::environment(this));
        let control = BytecodeGraphBuilderEnvironment::get_control_dependency(Self::environment(this));
        let result = JSTypeHintLowering::reduce_binary_operation_with_embedded_hint(
            Self::type_hint_lowering(this),
            op,
            left,
            right,
            effect,
            control,
        );
        Self::apply_early_reduction(this, result);
        result
    }

    pub unsafe fn try_build_simplified_for_in_next(
        this: *mut Self,
        receiver: *mut Node,
        cache_array: *mut Node,
        cache_type: *mut Node,
        index: *mut Node,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = BytecodeGraphBuilderEnvironment::get_effect_dependency(Self::environment(this));
        let control = BytecodeGraphBuilderEnvironment::get_control_dependency(Self::environment(this));
        let result = JSTypeHintLowering::reduce_for_in_next_operation(
            Self::type_hint_lowering(this),
            receiver,
            cache_array,
            cache_type,
            index,
            effect,
            control,
            slot,
        );
        Self::apply_early_reduction(this, result);
        result
    }

    pub unsafe fn try_build_simplified_for_in_prepare(
        this: *mut Self,
        enumerator: *mut Node,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = BytecodeGraphBuilderEnvironment::get_effect_dependency(Self::environment(this));
        let control = BytecodeGraphBuilderEnvironment::get_control_dependency(Self::environment(this));
        let result = JSTypeHintLowering::reduce_for_in_prepare_operation(
            Self::type_hint_lowering(this),
            enumerator,
            effect,
            control,
            slot,
        );
        Self::apply_early_reduction(this, result);
        result
    }

    pub unsafe fn try_build_simplified_to_number(
        this: *mut Self,
        value: *mut Node,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = BytecodeGraphBuilderEnvironment::get_effect_dependency(Self::environment(this));
        let control = BytecodeGraphBuilderEnvironment::get_control_dependency(Self::environment(this));
        let result = JSTypeHintLowering::reduce_to_number_operation(
            Self::type_hint_lowering(this),
            value,
            effect,
            control,
            slot,
        );
        Self::apply_early_reduction(this, result);
        result
    }

    pub unsafe fn try_build_simplified_construct(
        this: *mut Self,
        op: *const Operator,
        args: *const *mut Node,
        arg_count: i32,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = BytecodeGraphBuilderEnvironment::get_effect_dependency(Self::environment(this));
        let control = BytecodeGraphBuilderEnvironment::get_control_dependency(Self::environment(this));
        let result = JSTypeHintLowering::reduce_construct_operation(
            Self::type_hint_lowering(this),
            op,
            args,
            arg_count,
            effect,
            control,
            slot,
        );
        Self::apply_early_reduction(this, result);
        result
    }

    pub unsafe fn try_build_simplified_get_iterator(
        this: *mut Self,
        op: *const Operator,
        receiver: *mut Node,
        load_slot: FeedbackSlot,
        call_slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = BytecodeGraphBuilderEnvironment::get_effect_dependency(Self::environment(this));
        let control = BytecodeGraphBuilderEnvironment::get_control_dependency(Self::environment(this));
        let early_reduction = JSTypeHintLowering::reduce_get_iterator_operation(
            Self::type_hint_lowering(this),
            op,
            receiver,
            effect,
            control,
            load_slot,
            call_slot,
        );
        Self::apply_early_reduction(this, early_reduction);
        early_reduction
    }

    pub unsafe fn try_build_simplified_load_named(
        this: *mut Self,
        op: *const Operator,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = BytecodeGraphBuilderEnvironment::get_effect_dependency(Self::environment(this));
        let control = BytecodeGraphBuilderEnvironment::get_control_dependency(Self::environment(this));
        let early_reduction =
            JSTypeHintLowering::reduce_load_named_operation(Self::type_hint_lowering(this), op, effect, control, slot);
        Self::apply_early_reduction(this, early_reduction);
        early_reduction
    }

    pub unsafe fn try_build_simplified_load_keyed(
        this: *mut Self,
        op: *const Operator,
        receiver: *mut Node,
        key: *mut Node,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = BytecodeGraphBuilderEnvironment::get_effect_dependency(Self::environment(this));
        let control = BytecodeGraphBuilderEnvironment::get_control_dependency(Self::environment(this));
        let result = JSTypeHintLowering::reduce_load_keyed_operation(
            Self::type_hint_lowering(this),
            op,
            receiver,
            key,
            effect,
            control,
            slot,
        );
        Self::apply_early_reduction(this, result);
        result
    }

    pub unsafe fn try_build_simplified_store_named(
        this: *mut Self,
        op: *const Operator,
        receiver: *mut Node,
        value: *mut Node,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = BytecodeGraphBuilderEnvironment::get_effect_dependency(Self::environment(this));
        let control = BytecodeGraphBuilderEnvironment::get_control_dependency(Self::environment(this));
        let result = JSTypeHintLowering::reduce_store_named_operation(
            Self::type_hint_lowering(this),
            op,
            receiver,
            value,
            effect,
            control,
            slot,
        );
        Self::apply_early_reduction(this, result);
        result
    }

    pub unsafe fn try_build_simplified_store_keyed(
        this: *mut Self,
        op: *const Operator,
        receiver: *mut Node,
        key: *mut Node,
        value: *mut Node,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = BytecodeGraphBuilderEnvironment::get_effect_dependency(Self::environment(this));
        let control = BytecodeGraphBuilderEnvironment::get_control_dependency(Self::environment(this));
        let result = JSTypeHintLowering::reduce_store_keyed_operation(
            Self::type_hint_lowering(this),
            op,
            receiver,
            key,
            value,
            effect,
            control,
            slot,
        );
        Self::apply_early_reduction(this, result);
        result
    }

    /// Applies the given early reduction onto the current environment.
    pub unsafe fn apply_early_reduction(this: *mut Self, reduction: LoweringResult) {
        if LoweringResult::is_exit(&raw const reduction) {
            let deoptimize = LoweringResult::control(&raw const reduction);
            // If we're inside a loop, insert loop_exit nodes for all enclosing loops
            // before exiting the function via soft deopt. Without this, the loop
            // peeler sees an unmarked exit and refuses to peel the loop
            // (crbug.com/488925413).
            let current_offset = BytecodeArrayIterator::current_offset(Self::bytecode_iterator(this));
            let current_loop = BytecodeAnalysis::get_loop_offset_for(Self::bytecode_analysis(this), current_offset);
            if current_loop != -1 {
                let liveness = BytecodeAnalysis::get_in_liveness_for(Self::bytecode_analysis(this), current_offset);
                Self::build_loop_exits_for_function_exit(this, liveness);
                // The Deoptimize node was already created by JSTypeHintLowering with
                // the pre-LoopExit effect/control/frame-state. Re-wire it to go
                // through the loop_exit chain so that the loop peeler recognises the
                // exit properly.
                NodeProperties::replace_effect_input(
                    deoptimize,
                    BytecodeGraphBuilderEnvironment::get_effect_dependency(Self::environment(this)),
                    0,
                );
                NodeProperties::replace_control_input(
                    deoptimize,
                    BytecodeGraphBuilderEnvironment::get_control_dependency(Self::environment(this)),
                    0,
                );
                // Rebuild the FrameState from the updated environment so that values
                // referenced by the deopt's state_values go through loop_exit_value.
                let frame_state = BytecodeGraphBuilderEnvironment::checkpoint(
                    Self::environment(this),
                    BytecodeOffset::new(current_offset),
                    OutputFrameStateCombine::ignore(),
                    liveness,
                );
                Node::replace_input(deoptimize, 0, frame_state);
            }
            Self::merge_control_to_leave_function(this, deoptimize);
        } else if LoweringResult::is_side_effect_free(&raw const reduction) {
            BytecodeGraphBuilderEnvironment::update_effect_dependency(
                Self::environment(this),
                LoweringResult::effect(&raw const reduction),
            );
            BytecodeGraphBuilderEnvironment::update_control_dependency(
                Self::environment(this),
                LoweringResult::control(&raw const reduction),
            );
        } else {
            // DCHECK(!reduction.changed());
            // At the moment, we assume side-effect free reduction. To support
            // side-effects, we would have to invalidate the eager checkpoint,
            // so that deoptimization does not repeat the side effect.
        }
    }

    pub unsafe fn ensure_input_buffer_size(this: *mut Self, mut size: i32) -> *mut *mut Node {
        if size > (*this).input_buffer_size {
            size = size.wrapping_add(Self::INPUT_BUFFER_SIZE_INCREMENT).wrapping_add((*this).input_buffer_size);
            (*this).input_buffer = Zone::allocate_array::<*mut Node>(Self::local_zone(this), size as usize);
            (*this).input_buffer_size = size;
        }
        (*this).input_buffer
    }

    /// Simulates entry and exit of exception handlers.
    pub unsafe fn exit_then_enter_exception_handlers(this: *mut Self, current_offset: i32) {
        rt::local!(
            table = HandlerTable::construct_with_handler_table(
                BytecodeArrayRef::handler_table_address(&Self::bytecode_array(this)),
                BytecodeArrayRef::handler_table_size(&Self::bytecode_array(this)),
                EncodingMode::RangeBasedEncoding
            )
        );
        // Potentially exit exception handlers.
        while !stack::<ExceptionHandler, ZoneDeque<ExceptionHandler>>::empty(&raw const (*this).exception_handlers.base)
        {
            let current_end = (*stack::top_mut_2::<32>(&raw mut (*this).exception_handlers.base)).end_offset;
            if current_offset < current_end {
                // Still covered by range.
                break;
            }
            stack::<ExceptionHandler, ZoneDeque<ExceptionHandler>>::pop::<32>(&raw mut (*this).exception_handlers.base);
        }
        // Potentially enter exception handlers.
        let num_entries = HandlerTable::number_of_range_entries(table);
        while (*this).current_exception_handler < num_entries {
            let next_start = HandlerTable::get_range_start(table, (*this).current_exception_handler);
            if current_offset < next_start {
                // Not yet covered by range.
                break;
            }
            let next_end = HandlerTable::get_range_end(table, (*this).current_exception_handler);
            let next_handler = HandlerTable::get_range_handler(table, (*this).current_exception_handler);
            let context_register = HandlerTable::get_range_data(table, (*this).current_exception_handler);
            stack::<ExceptionHandler, ZoneDeque<ExceptionHandler>>::push::<32>(
                &raw mut (*this).exception_handlers.base,
                &mut ExceptionHandler {
                    start_offset: next_start,
                    end_offset: next_end,
                    handler_offset: next_handler,
                    context_register,
                },
            );
            (*this).current_exception_handler = (*this).current_exception_handler.wrapping_add(1);
        }
    }

    /// The main node creation chokepoint. Adds context, frame state, effect,
    /// and control dependencies depending on the operator.
    pub unsafe fn make_node(
        this: *mut Self,
        op: *const Operator,
        value_input_count: i32,
        value_inputs: *const *mut Node,
        incomplete: bool,
    ) -> *mut Node {
        rt::dcheck!(Operator::value_input_count(op) == value_input_count);
        // Parameter nodes must be created through get_parameter.
        // DCHECK_IMPLIES(op->opcode() == IrOpcode::Parameter, (nullptr ==
        //     cached_parameters[static_cast<std::size_t>(parameter_index_of(op) - ParameterInfo::MIN_INDEX)]));
        let has_context = OperatorProperties::has_context_input(op);
        let has_frame_state = OperatorProperties::has_frame_state_input(op);
        let has_control = Operator::control_input_count(op) == 1;
        let has_effect = Operator::effect_input_count(op) == 1;
        rt::dcheck!(Operator::control_input_count(op) < 2);
        rt::dcheck!(Operator::effect_input_count(op) < 2);
        let result: *mut Node;
        if !has_context && !has_frame_state && !has_control && !has_effect {
            result =
                TFGraph::new_node_with_input_count(Self::graph(this), op, value_input_count, value_inputs, incomplete);
        } else {
            let inside_handler = !stack::<ExceptionHandler, ZoneDeque<ExceptionHandler>>::empty(
                &raw const (*this).exception_handlers.base,
            );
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
            let buffer = Self::ensure_input_buffer_size(this, input_count_with_deps);
            if value_input_count > 0 {
                rt::memcpy(
                    buffer as *mut rt::c_void,
                    value_inputs as *const rt::c_void,
                    SYSTEM_POINTER_SIZE.wrapping_mul(value_input_count) as usize,
                );
            }
            let mut current_input = buffer.offset(value_input_count as isize);
            if has_context {
                *{
                    let v = current_input;
                    current_input = v.add(1);
                    v
                } = if OperatorProperties::needs_exact_context(op) {
                    BytecodeGraphBuilderEnvironment::context(Self::environment(this))
                } else {
                    Self::native_context_node(this)
                };
            }
            if has_frame_state {
                // The frame state will be inserted later. Here we misuse the {Dead} node
                // as a sentinel to be later overwritten with the real frame state by the
                // calls to {prepare_frame_state} within individual visitor methods.
                *{
                    let v = current_input;
                    current_input = v.add(1);
                    v
                } = MachineGraph::dead(Self::jsgraph(this) as *mut MachineGraph);
            }
            if has_effect {
                let v = current_input;
                current_input = v.add(1);
                *v = BytecodeGraphBuilderEnvironment::get_effect_dependency(Self::environment(this));
            }
            if has_control {
                let v = current_input;
                current_input = v.add(1);
                *v = BytecodeGraphBuilderEnvironment::get_control_dependency(Self::environment(this));
            }
            result =
                TFGraph::new_node_with_input_count(Self::graph(this), op, input_count_with_deps, buffer, incomplete);
            // Update the current control dependency for control-producing nodes.
            if Operator::control_output_count(Node::op(result)) > 0 {
                BytecodeGraphBuilderEnvironment::update_control_dependency(Self::environment(this), result);
            }
            // Update the current effect dependency for effect-producing nodes.
            if Operator::effect_output_count(Node::op(result)) > 0 {
                BytecodeGraphBuilderEnvironment::update_effect_dependency(Self::environment(this), result);
            }
            // Add implicit exception continuation for throwing nodes.
            if !Operator::has_property(Node::op(result), OperatorProperty::NoThrow) && inside_handler {
                let handler_offset = (*stack::top_mut_2::<32>(&raw mut (*this).exception_handlers.base)).handler_offset;
                let context_index =
                    (*stack::top_mut_2::<32>(&raw mut (*this).exception_handlers.base)).context_register;
                let context_register = Register::new(context_index);
                let success_env = BytecodeGraphBuilderEnvironment::copy(Self::environment(this));
                let if_exception = CommonOperatorBuilder::if_exception(Self::common(this));
                let effect = BytecodeGraphBuilderEnvironment::get_effect_dependency(Self::environment(this));
                let on_exception = TFGraph::new_node_with_2_nodes(Self::graph(this), if_exception, effect, result);
                let context =
                    BytecodeGraphBuilderEnvironment::lookup_register(Self::environment(this), context_register);
                BytecodeGraphBuilderEnvironment::update_control_dependency(Self::environment(this), on_exception);
                BytecodeGraphBuilderEnvironment::update_effect_dependency(Self::environment(this), on_exception);
                BytecodeGraphBuilderEnvironment::bind_accumulator(
                    Self::environment(this),
                    on_exception,
                    FrameStateAttachmentMode::DontAttachFrameState,
                );
                BytecodeGraphBuilderEnvironment::set_context(Self::environment(this), context);
                Self::merge_into_successor_environment(this, handler_offset);
                Self::set_environment(this, success_env);
            }
            // Add implicit success continuation for throwing nodes.
            if !Operator::has_property(Node::op(result), OperatorProperty::NoThrow) && inside_handler {
                let if_success = CommonOperatorBuilder::if_success(Self::common(this));
                let on_success = TFGraph::new_node_with_node(Self::graph(this), if_success, result);
                BytecodeGraphBuilderEnvironment::update_control_dependency(Self::environment(this), on_success);
            }
            // Ensure checkpoints are created after operations with side-effects.
            if has_effect && !Operator::has_property(Node::op(result), OperatorProperty::NoWrite) {
                Self::mark_as_needing_eager_checkpoint(this, true);
            }
        }
        result
    }

    /// Creates a new Phi node having {count} input values.
    pub unsafe fn new_phi(this: *mut Self, count: i32, input: *mut Node, control: *mut Node) -> *mut Node {
        let phi_op = CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, count);
        let buffer = Self::ensure_input_buffer_size(this, count.wrapping_add(1));
        fill_n(buffer, count, &raw const input);
        *buffer.offset(count as isize) = control;
        TFGraph::new_node_with_input_count(Self::graph(this), phi_op, count.wrapping_add(1), buffer, true)
    }

    pub unsafe fn new_effect_phi(this: *mut Self, count: i32, input: *mut Node, control: *mut Node) -> *mut Node {
        let phi_op = CommonOperatorBuilder::effect_phi(Self::common(this), count);
        let buffer = Self::ensure_input_buffer_size(this, count.wrapping_add(1));
        fill_n(buffer, count, &raw const input);
        *buffer.offset(count as isize) = control;
        TFGraph::new_node_with_input_count(Self::graph(this), phi_op, count.wrapping_add(1), buffer, true)
    }

    /// Helpers for merging control, effect or value dependencies.
    pub unsafe fn merge_control(this: *mut Self, mut control: *mut Node, other: *mut Node) -> *mut Node {
        let inputs = Operator::control_input_count(Node::op(control)).wrapping_add(1);
        if matches!(Node::opcode(control), IrOpcodeValue::Loop) {
            // Control node for loop exists, add input.
            let feedback =
                *op_parameter::<FeedbackSource, OpEqualTo<FeedbackSource>, OpHash<FeedbackSource>>(Node::op(control));
            let op = CommonOperatorBuilder::loop_(Self::common(this), inputs, &raw const feedback);
            Node::append_input(control, Self::graph_zone(this), other);
            NodeProperties::change_op(control, op);
        } else if matches!(Node::opcode(control), IrOpcodeValue::Merge) {
            // Control node for merge exists, add input.
            let op = CommonOperatorBuilder::merge(Self::common(this), inputs);
            Node::append_input(control, Self::graph_zone(this), other);
            NodeProperties::change_op(control, op);
        } else {
            // Control node is a singleton, introduce a merge.
            let op = CommonOperatorBuilder::merge(Self::common(this), inputs);
            let mut merge_inputs: [*mut Node; 2] = [control, other];
            control = TFGraph::new_node_with_input_count(
                Self::graph(this),
                op,
                arraysize_2!(merge_inputs),
                &raw mut merge_inputs as *const *mut Node,
                true,
            );
        }
        control
    }

    pub unsafe fn merge_effect(
        this: *mut Self,
        mut value: *mut Node,
        other: *mut Node,
        control: *mut Node,
    ) -> *mut Node {
        let inputs = Operator::control_input_count(Node::op(control));
        if matches!(Node::opcode(value), IrOpcodeValue::EffectPhi)
            && NodeProperties::get_control_input(value, 0) == control
        {
            // Phi already exists, add input.
            Node::insert_input(value, Self::graph_zone(this), inputs.wrapping_sub(1), other);
            NodeProperties::change_op(value, CommonOperatorBuilder::effect_phi(Self::common(this), inputs));
        } else if value != other {
            // Phi does not exist yet, introduce one.
            value = Self::new_effect_phi(this, inputs, value, control);
            Node::replace_input(value, inputs.wrapping_sub(1), other);
        }
        value
    }

    pub unsafe fn merge_value(
        this: *mut Self,
        mut value: *mut Node,
        other: *mut Node,
        control: *mut Node,
    ) -> *mut Node {
        let inputs = Operator::control_input_count(Node::op(control));
        if matches!(Node::opcode(value), IrOpcodeValue::Phi) && NodeProperties::get_control_input(value, 0) == control {
            // Phi already exists, add input.
            Node::insert_input(value, Self::graph_zone(this), inputs.wrapping_sub(1), other);
            NodeProperties::change_op(
                value,
                CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Tagged, inputs),
            );
        } else if value != other {
            // Phi does not exist yet, introduce one.
            value = Self::new_phi(this, inputs, value, control);
            Node::replace_input(value, inputs.wrapping_sub(1), other);
        }
        value
    }

    /// Update the current position of {SourcePositionTable} and
    /// {NodeOriginTable} to that bytecode at {offset}, if any.
    pub unsafe fn update_source_and_bytecode_position(this: *mut Self, offset: i32) {
        if !(*this).node_origins.is_null() {
            NodeOriginTable::set_current_bytecode_position((*this).node_origins, offset);
        }
        if SourcePositionTableIterator::done(Self::source_position_iterator(this)) {
            return;
        }
        if SourcePositionTableIterator::code_offset(Self::source_position_iterator(this)) == offset {
            SourcePositionTable::set_current_position(
                (*this).source_positions,
                SourcePosition::new(
                    SourcePositionTableIterator::source_position(Self::source_position_iterator(this)).script_offset(),
                    (*this).start_position.inlining_id(),
                ),
            );
            SourcePositionTableIterator::advance(Self::source_position_iterator(this));
            // DCHECK_GT(source_position_iterator().code_offset(), offset);
        }
    }
}

/// Note: {invocation_frequency} is taken by reference to work around a GCC bug
/// on AIX (v8:8193).
pub unsafe fn build_graph_from_bytecode(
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
    flags: BytecodeGraphBuilderFlags,
    tick_counter: *mut TickCounter,
    observe_node_info: *const ObserveNodeInfo,
) {
    rt::object!(
        builder = BytecodeGraphBuilder::construct(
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
            observe_node_info
        )
    );
    BytecodeGraphBuilder::create_graph(builder);
}
