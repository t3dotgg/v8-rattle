// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/bytecode-graph-builder.cc, src/compiler/bytecode-graph-builder.h

use std::ptr;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::lib::map;
use crate::lib::algorithm::fill_n;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::ne;
use crate::lib::optional::NULLOPT;
use crate::src::ast::ast::AggregateLiteralFlags;
use crate::src::base::bit_field::BitField;
use crate::src::base::flags::{BytecodeGraphBuilderFlags, Flags, bitand_4};
use crate::src::base::logging::{check, check_eq, unreachable, v8_fatal};
use crate::src::base::macros::arraysize_2;
use crate::src::builtins::builtins_utils::New;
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
use crate::src::compiler::bytecode_analysis::{BytecodeAnalysis, BytecodeLoopAssignments, ResumeJumpTarget};
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessState;
use crate::src::compiler::common_operator::{
    BranchSemantics, CommonOperatorBuilder, ParameterInfo, SparseInputMask, StartNode,
};
use crate::src::compiler::compiler_source_position_table::{SourcePositionTable, SourcePositionTableScope};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{FrameStateFunctionInfo, FrameStateType, OutputFrameStateCombine};
use crate::src::compiler::globals::{CallFeedbackRelation, StackCheckKind};
use crate::src::compiler::heap_refs::{
    ArrayBoilerplateDescriptionRef, BytecodeArrayRef, FeedbackCellRef, FeedbackVectorRef, NameRef, NativeContextRef,
    ObjectBoilerplateDescriptionRef, ObjectRef, OptionalScopeInfoRef, ScopeInfoRef, SharedFunctionInfoRef, StringRef,
    TemplateObjectDescriptionRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::{
    CallFrequency, ForInMode, JSCallOrConstructNode, JSOperatorBuilder, ToObjectMode,
    create_function_context_parameters_of, scope_info_of,
};
use crate::src::compiler::js_type_hint_lowering::{JSTypeHintLowering, JSTypeHintLoweringFlag, LoweringResult};
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::ObserveNodeInfo;
use crate::src::compiler::node_origin_table::{NodeOriginTable, OriginKind};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpHash, Operator, OperatorProperty, op_parameter};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::simplified_operator::{NumberOperationHint, SimplifiedOperatorBuilder};
use crate::src::compiler::state_values_utils::StateValuesCache;
use crate::src::compiler::turbofan_graph::{GraphDecorator, TFGraph};
use crate::src::compiler::turbofan_types::Type;
use crate::src::execution::frame_constants::UnoptimizedFrameConstants;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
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
use crate::src::objects::tagged::Tagged;
use crate::src::objects::template_objects::TemplateObjectDescription;
use crate::src::objects::type_hints::ForInHint;
use crate::src::runtime::runtime::{FunctionId, Runtime};
use crate::src::utils::utils::{BytecodeOffset, FeedbackSlot, SetOncePointer};
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::{IntVector, NodeVector, ZoneMap, ZoneStack, ZoneVector};
use rt::{Place as _, Ptr, Text as _};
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
    pub broker: Ptr<JSHeapBroker>,
    pub local_isolate: Ptr<LocalIsolate>,
    pub local_zone: Ptr<Zone>,
    pub jsgraph: Ptr<JSGraph>,
    /// The native context for which we optimize.
    pub native_context: NativeContextRef,
    pub shared_info: SharedFunctionInfoRef,
    pub bytecode_array: BytecodeArrayRef,
    pub feedback_cell: FeedbackCellRef,
    pub feedback_vector: FeedbackVectorRef,
    pub invocation_frequency: CallFrequency,
    pub type_hint_lowering: JSTypeHintLowering,
    pub frame_state_function_info: Ptr<FrameStateFunctionInfo>,
    pub source_position_iterator: SourcePositionTableIterator,
    pub bytecode_iterator: BytecodeArrayIterator,
    pub bytecode_analysis: BytecodeAnalysis,
    pub environment: Ptr<BytecodeGraphBuilderEnvironment>,
    pub decorator: Ptr<BytecodePositionDecorator>,
    pub osr: bool,
    pub currently_peeled_loop_offset: i32,
    pub skip_first_stack_and_tierup_check: bool,
    /// Merge environments are snapshots of the environment at points where the
    /// control flow merges. This models a forward data flow propagation of all
    /// values from all predecessors of the merge in question. They are indexed by
    /// the bytecode offset
    pub merge_environments: ZoneMap<i32, Ptr<BytecodeGraphBuilderEnvironment>>,
    /// Generator merge environments are snapshots of the current resume
    /// environment, tracing back through loop headers to the resume switch of a
    /// generator. They allow us to model a single resume jump as several switch
    /// statements across loop headers, keeping those loop headers reducible,
    /// without having to merge the "executing" environments of the generator into
    /// the "resuming" ones. They are indexed by the suspend id of the resume.
    pub generator_merge_environments: ZoneMap<i32, Ptr<BytecodeGraphBuilderEnvironment>>,
    pub cached_parameters: NodeVector,
    /// Exception handlers currently entered by the iteration.
    pub exception_handlers: ZoneStack<ExceptionHandler>,
    pub current_exception_handler: u32,
    /// Temporary storage for building node input lists.
    pub input_buffer_size: i32,
    pub input_buffer: Ptr<Ptr<Node>>,
    pub code_kind: CodeKind,
    pub feedback_vector_node: Ptr<Node>,
    pub native_context_node: Ptr<Node>,
    /// Optimization to only create checkpoints when the current position in the
    /// control-flow is not effect-dominated by another checkpoint already. All
    /// operations that do not have observable side-effects can be re-evaluated.
    pub needs_eager_checkpoint: bool,
    /// Nodes representing values in the activation record.
    pub function_closure: SetOncePointer<Node>,
    /// Control nodes that exit the function body.
    pub exit_controls: NodeVector,
    pub state_values_cache: StateValuesCache,
    /// The node origins table, to store bytecode origins.
    pub node_origins: Ptr<NodeOriginTable>,
    /// The source position table, to be populated.
    pub source_positions: Ptr<SourcePositionTable>,
    pub start_position: SourcePosition,
    pub tick_counter: Ptr<TickCounter>,
    pub observe_node_info: ObserveNodeInfo,
}

impl BytecodeGraphBuilder {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.exception_handlers.destroy::<32, 32>();
        self.generator_merge_environments.destroy();
        self.merge_environments.destroy();
        self.bytecode_analysis.destroy();
        self.bytecode_iterator.destroy();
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
    pub unsafe fn feedback_vector_node(&self) -> Ptr<Node> { self.feedback_vector_node }

    #[inline]
    // DCHECK_NOT_NULL(native_context_node);
    pub unsafe fn native_context_node(&self) -> Ptr<Node> { self.native_context_node }

    #[inline]
    pub unsafe fn set_environment(&self, env: Ptr<BytecodeGraphBuilderEnvironment>) { self.m().environment = env; }

    #[inline]
    pub unsafe fn environment(&self) -> Ptr<BytecodeGraphBuilderEnvironment> { self.environment }

    /// Node creation helpers
    #[inline]
    pub unsafe fn new_node(&self, op: Ptr<Operator>, incomplete: bool) -> Ptr<Node> {
        self.make_node(op, 0, Ptr::null(), incomplete)
    }

    #[inline]
    pub unsafe fn new_node_node_operator(&self, op: Ptr<Operator>, n0: Ptr<Node>) -> Ptr<Node> {
        let mut buffer: [Ptr<Node>; 1] = [n0];
        self.make_node(op, arraysize_2!(buffer), buffer.p().cast(), false)
    }

    #[inline]
    pub unsafe fn new_node_node<T: Copy>(&self, op: Ptr<Operator>, n0: Ptr<Node>, nodes: TNode<T>) -> Ptr<Node> {
        let mut buffer: [Ptr<Node>; 2] = [n0, nodes.to_node_ptr()];
        self.make_node(op, arraysize_2!(buffer), buffer.p().cast(), false)
    }

    #[inline]
    pub unsafe fn make_ref_for_constant_pool_operand<T_2: Copy, T: Copy, U: Copy, V: Copy>(
        &self,
        operand_index: i32,
    ) -> T
    where
        Ptr<JSHeapBroker>: MakeRefAssumeMemoryFence<U, T, T_2>,
        JSHeapBroker: CanonicalPersistentHandle<U, T_2, V>,
        U: New,
    {
        // The BytecodeArray itself was fetched by using a barrier so all reads
        // from the constant pool are safe.
        <Ptr<JSHeapBroker> as MakeRefAssumeMemoryFence<U, T, T_2>>::make_ref_assume_memory_fence(
            self.broker(),
            <JSHeapBroker as CanonicalPersistentHandle<U, T_2, V>>::canonical_persistent_handle(
                &self.broker(),
                cast::<T_2, Object, _, U>(
                    self.bytecode_iterator_mut()
                        .get_constant_for_operand_local_isolate(operand_index, self.local_isolate),
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn new_node_node_true(
        &self,
        op: Ptr<Operator>,
        n0: Ptr<Node>,
        nodes: TNode<True>,
        nodes_2: Ptr<Node>,
    ) -> Ptr<Node> {
        let mut buffer: [Ptr<Node>; 3] = [n0, nodes.to_node_ptr(), nodes_2];
        self.make_node(op, arraysize_2!(buffer), buffer.p().cast(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_with_4_nodes(
        &self,
        op: Ptr<Operator>,
        n0: Ptr<Node>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
        nodes_4: Ptr<Node>,
    ) -> Ptr<Node> {
        let mut buffer: [Ptr<Node>; 5] = [n0, nodes, nodes_2, nodes_3, nodes_4];
        self.make_node(op, arraysize_2!(buffer), buffer.p().cast(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_with_3_nodes(
        &self,
        op: Ptr<Operator>,
        n0: Ptr<Node>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
        nodes_3: Ptr<Node>,
    ) -> Ptr<Node> {
        let mut buffer: [Ptr<Node>; 4] = [n0, nodes, nodes_2, nodes_3];
        self.make_node(op, arraysize_2!(buffer), buffer.p().cast(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_with_2_nodes(
        &self,
        op: Ptr<Operator>,
        n0: Ptr<Node>,
        nodes: Ptr<Node>,
        nodes_2: Ptr<Node>,
    ) -> Ptr<Node> {
        let mut buffer: [Ptr<Node>; 3] = [n0, nodes, nodes_2];
        self.make_node(op, arraysize_2!(buffer), buffer.p().cast(), false)
    }

    #[inline]
    pub unsafe fn new_node_node_with_node(&self, op: Ptr<Operator>, n0: Ptr<Node>, nodes: Ptr<Node>) -> Ptr<Node> {
        let mut buffer: [Ptr<Node>; 2] = [n0, nodes];
        self.make_node(op, arraysize_2!(buffer), buffer.p().cast(), false)
    }

    /// Helpers to create new control nodes.
    #[inline]
    pub unsafe fn new_if_true(&self) -> Ptr<Node> { self.new_node(self.common().if_true(), false) }

    #[inline]
    pub unsafe fn new_if_false(&self) -> Ptr<Node> { self.new_node(self.common().if_false(), false) }

    #[inline]
    pub unsafe fn new_if_value(&self, value: i32) -> Ptr<Node> {
        self.new_node(self.common().if_value(value, 0, BranchHint::None), false)
    }

    #[inline]
    pub unsafe fn new_if_default(&self) -> Ptr<Node> {
        self.new_node(self.common().if_default(BranchHint::None), false)
    }

    #[inline]
    pub unsafe fn new_merge(&self) -> Ptr<Node> { self.new_node(self.common().merge(1), true) }

    #[inline]
    pub unsafe fn new_loop(&self, feedback: Ptr<FeedbackSource>) -> Ptr<Node> {
        self.new_node(self.common().loop_(1, feedback), true)
    }

    #[inline]
    pub unsafe fn new_branch(&self, condition: Ptr<Node>, hint: BranchHint) -> Ptr<Node> {
        self.new_node_node_operator(self.common().branch(hint, BranchSemantics::Unspecified), condition)
    }

    #[inline]
    pub unsafe fn new_switch(&self, condition: Ptr<Node>, control_output_count: i32) -> Ptr<Node> {
        self.new_node_node_operator(self.common().switch(control_output_count as usize), condition)
    }

    /// In the common case, frame states are conceptually "after" a given
    /// operation and at the current bytecode offset.
    #[inline]
    pub unsafe fn prepare_frame_state(&self, node: Ptr<Node>, combine: OutputFrameStateCombine) {
        if !OperatorProperties::has_frame_state_input(node.op()) {
            return;
        }
        let offset = self.bytecode_iterator_mut().current_offset();
        self.prepare_frame_state_with_bailout_id(
            node,
            combine,
            BytecodeOffset::new(offset),
            self.bytecode_analysis().get_out_liveness_for(offset),
        );
    }

    /// For function-entry stack checks, they're conceptually "before" the first
    /// bytecode and at a special marker bytecode offset.
    /// In the case of FE stack checks, the current bytecode is also the first
    /// bytecode, so we use a special marker bytecode offset to signify a virtual
    /// bytecode before the first physical bytecode.
    #[inline]
    pub unsafe fn prepare_frame_state_for_function_entry_stack_check(&self, node: Ptr<Node>) {
        rt::dcheck!(self.bytecode_iterator_mut().current_offset() == 0);
        rt::dcheck!(OperatorProperties::has_frame_state_input(node.op()));
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSStackCheck));
        self.prepare_frame_state_with_bailout_id(
            node,
            OutputFrameStateCombine::ignore(),
            BytecodeOffset::new(FUNCTION_ENTRY_BYTECODE_OFFSET),
            self.bytecode_analysis().get_in_liveness_for(0),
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
    pub unsafe fn prepare_frame_state_for_osr_entry_stack_check(&self, node: Ptr<Node>) {
        rt::dcheck!(OperatorProperties::has_frame_state_input(node.op()));
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSStackCheck));
        let offset = self.bytecode_analysis().osr_bailout_id().to_int();
        self.prepare_frame_state_with_bailout_id(
            node,
            OutputFrameStateCombine::ignore(),
            BytecodeOffset::new(offset),
            self.bytecode_analysis().get_out_liveness_for(offset),
        );
    }

    #[inline]
    pub unsafe fn build_call(
        &self,
        receiver_mode: ConvertReceiverMode,
        args: initializer_list<Ptr<Node>>,
        source: FeedbackSource,
    ) {
        self.build_call_ptr(receiver_mode, args.begin(), args.size(), source);
    }

    /// Growth increment for the temporary buffer used to construct input lists to
    /// new nodes.
    pub const INPUT_BUFFER_SIZE_INCREMENT: i32 = 64;

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph.graph() }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.jsgraph.common() }

    #[inline]
    pub unsafe fn graph_zone(&self) -> Ptr<Zone> { self.graph().zone() }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn javascript(&self) -> Ptr<JSOperatorBuilder> { self.jsgraph.javascript() }

    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.jsgraph.simplified() }

    #[inline]
    pub unsafe fn local_zone(&self) -> Ptr<Zone> { self.local_zone }

    #[inline]
    pub unsafe fn bytecode_array(&self) -> BytecodeArrayRef { self.bytecode_array }

    #[inline]
    pub unsafe fn feedback_vector(&self) -> FeedbackVectorRef { self.feedback_vector }

    #[inline]
    pub unsafe fn type_hint_lowering(&self) -> Ptr<JSTypeHintLowering> { self.type_hint_lowering.p() }

    #[inline]
    pub unsafe fn frame_state_function_info(&self) -> Ptr<FrameStateFunctionInfo> { self.frame_state_function_info }

    #[inline]
    pub unsafe fn source_position_iterator(&self) -> Ptr<SourcePositionTableIterator> {
        self.source_position_iterator.p()
    }

    #[inline]
    pub unsafe fn bytecode_iterator(&self) -> Ptr<BytecodeArrayIterator> { self.bytecode_iterator.p() }

    #[inline]
    pub unsafe fn bytecode_iterator_mut(&self) -> Ptr<BytecodeArrayIterator> { self.bytecode_iterator.p() }

    #[inline]
    pub unsafe fn bytecode_analysis(&self) -> Ptr<BytecodeAnalysis> { self.bytecode_analysis.p() }

    #[inline]
    pub unsafe fn set_currently_peeled_loop_offset(&self, offset: i32) {
        self.m().currently_peeled_loop_offset = offset;
    }

    #[inline]
    pub unsafe fn skip_first_stack_check(&self) -> bool { self.skip_first_stack_and_tierup_check }

    #[inline]
    pub unsafe fn current_exception_handler(&self) -> u32 { self.current_exception_handler }

    #[inline]
    pub unsafe fn set_current_exception_handler(&self, index: u32) { self.m().current_exception_handler = index; }

    #[inline]
    pub unsafe fn needs_eager_checkpoint(&self) -> bool { self.needs_eager_checkpoint }

    #[inline]
    pub unsafe fn mark_as_needing_eager_checkpoint(&self, value: bool) { self.m().needs_eager_checkpoint = value; }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }

    #[inline]
    pub unsafe fn native_context(&self) -> NativeContextRef { self.native_context }

    #[inline]
    pub unsafe fn shared_info(&self) -> SharedFunctionInfoRef { self.shared_info }

    pub const BINARY_OPERATION_HINT_INDEX: i32 = 1;

    pub const COMPARE_OPERATION_HINT_INDEX: i32 = 1;
}

impl rt::Destroy for BytecodeGraphBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeGraphBuilder) { BytecodeGraphBuilder::destroy(&*this) }
}

pub trait CanonicalPersistentHandle<T, T_2, U>: Sized {
    unsafe fn canonical_persistent_handle(&self, object: T) -> T;
}

pub trait MakeRefAssumeMemoryFence<T, U, T_2>: Sized {
    unsafe fn make_ref_assume_memory_fence(broker: Ptr<JSHeapBroker>, object: T) -> U;
}

/// The abstract execution environment simulates the content of the interpreter
/// register file. The environment performs SSA-renaming of all tracked nodes at
/// split and merge points in the control flow.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeGraphBuilderEnvironment {
    pub builder: Ptr<BytecodeGraphBuilder>,
    pub register_count: i32,
    pub parameter_count: i32,
    pub context: Ptr<Node>,
    pub control_dependency: Ptr<Node>,
    pub effect_dependency: Ptr<Node>,
    pub values: NodeVector,
    pub parameters_state_values: Ptr<Node>,
    pub generator_state: Ptr<Node>,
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
    pub unsafe fn parameter_count(&self) -> i32 { self.parameter_count }

    #[inline]
    pub unsafe fn register_count(&self) -> i32 { self.register_count }

    /// Effect dependency tracked by this environment.
    #[inline]
    pub unsafe fn get_effect_dependency(&self) -> Ptr<Node> { self.effect_dependency }

    #[inline]
    pub unsafe fn update_effect_dependency(&self, dependency: Ptr<Node>) { self.m().effect_dependency = dependency; }

    /// Control dependency tracked by this environment.
    #[inline]
    pub unsafe fn get_control_dependency(&self) -> Ptr<Node> { self.control_dependency }

    #[inline]
    pub unsafe fn update_control_dependency(&self, dependency: Ptr<Node>) { self.m().control_dependency = dependency; }

    #[inline]
    pub unsafe fn context(&self) -> Ptr<Node> { self.context }

    #[inline]
    pub unsafe fn set_context(&self, new_context: Ptr<Node>) { self.m().context = new_context; }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.builder.local_zone() }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.builder.graph() }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.builder.common() }

    #[inline]
    pub unsafe fn builder(&self) -> Ptr<BytecodeGraphBuilder> { self.builder }

    #[inline]
    pub unsafe fn values(&self) -> Ptr<NodeVector> { self.values.p() }

    #[inline]
    pub unsafe fn values_mut(&self) -> Ptr<NodeVector> { self.values.p() }

    #[inline]
    pub unsafe fn register_base(&self) -> i32 { self.register_base }

    #[inline]
    pub unsafe fn accumulator_base(&self) -> i32 { self.accumulator_base }
}

/// A helper for creating a temporary sub-environment for simple branches.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubEnvironment {
    pub builder: Ptr<BytecodeGraphBuilder>,
    pub parent: Ptr<BytecodeGraphBuilderEnvironment>,
}

impl SubEnvironment {
    #[inline]
    pub unsafe fn new(builder: Ptr<BytecodeGraphBuilder>) -> Self {
        Self { builder, parent: builder.environment().copy() }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.builder.set_environment(self.parent); }
}

impl rt::Destroy for SubEnvironment {
    #[inline(always)]
    unsafe fn destroy(this: *mut SubEnvironment) { SubEnvironment::destroy(&*this) }
}

impl BytecodeGraphBuilderEnvironment {
    /// Issues:
    /// - Scopes - intimately tied to AST. Need to eval what is needed.
    /// - Need to resolve closure parameter treatment.
    pub unsafe fn construct_with_builder(
        &self,
        builder: Ptr<BytecodeGraphBuilder>,
        register_count: i32,
        parameter_count: i32,
        incoming_new_target_or_generator: Register,
        control_dependency: Ptr<Node>,
    ) {
        self.m().builder = builder;
        self.m().register_count = register_count;
        self.m().parameter_count = parameter_count;
        self.m().control_dependency = control_dependency;
        self.m().effect_dependency = control_dependency;
        self.m().values = NodeVector::new(builder.local_zone());
        self.m().parameters_state_values = Ptr::null();
        self.m().generator_state = Ptr::null();
        // The layout of values is:
        //
        // [receiver] [parameters] [registers] [accumulator]
        //
        // parameter[0] is the receiver (this), parameters 1..N are the
        // parameters supplied to the method (arg0..argN-1). The accumulator
        // is stored separately.

        // Parameters including the receiver
        for i in 0..parameter_count {
            let debug_name: Ptr<i8> = if i == 0 { c"%this".p() } else { Ptr::null() };
            let parameter = builder.get_parameter(i, debug_name);
            self.values_mut().push_back_copy(parameter.p());
        }
        // Registers
        self.m().register_base = self.values_mut().size() as i32;
        let undefined_constant = builder.jsgraph().undefined_constant().to_node_ptr();
        self.values_mut().insert_ptr(self.values_mut().end_mut(), register_count as usize, undefined_constant.p());
        // Accumulator
        self.m().accumulator_base = self.values_mut().size() as i32;
        self.values_mut().push_back_copy(undefined_constant.p());
        // Context
        let context_index = Linkage::get_js_call_context_param_index(parameter_count);
        self.m().context = builder.get_parameter(context_index, c"%context".p());
        // Incoming new.target or generator register
        if incoming_new_target_or_generator.is_valid() {
            let new_target_index = Linkage::get_js_call_new_target_param_index(parameter_count);
            let new_target_node = builder.get_parameter(new_target_index, c"%new.target".p());
            let values_index = self.register_to_values_index(incoming_new_target_or_generator);
            *self.values_mut().at_mut(values_index as usize).m() = new_target_node;
        }
    }

    pub unsafe fn construct(&self, other: Ptr<Self>) {
        self.m().builder = other.builder;
        self.m().register_count = other.register_count;
        self.m().parameter_count = other.parameter_count;
        self.m().context = other.context;
        self.m().control_dependency = other.control_dependency;
        self.m().effect_dependency = other.effect_dependency;
        self.m().values = NodeVector::new(other.zone());
        self.m().parameters_state_values = other.parameters_state_values;
        self.m().generator_state = other.generator_state;
        self.m().register_base = other.register_base;
        self.m().accumulator_base = other.accumulator_base;
        self.values.assign_other(other.values.p());
    }

    pub unsafe fn register_to_values_index(&self, the_register: Register) -> i32 {
        if the_register.is_parameter() {
            the_register.to_parameter_index()
        } else {
            the_register.index().wrapping_add(self.register_base())
        }
    }

    pub unsafe fn lookup_accumulator(&self) -> Ptr<Node> { *self.values().at(self.accumulator_base as usize) }

    // DCHECK_NOT_NULL(generator_state);
    pub unsafe fn lookup_generator_state(&self) -> Ptr<Node> { self.generator_state }

    pub unsafe fn lookup_register(&self, the_register: Register) -> Ptr<Node> {
        if the_register.is_current_context() {
            self.context()
        } else if the_register.is_function_closure() {
            self.builder().get_function_closure()
        } else {
            let values_index = self.register_to_values_index(the_register);
            *self.values().at(values_index as usize)
        }
    }

    pub unsafe fn bind_accumulator(&self, node: Ptr<Node>, mode: FrameStateAttachmentMode) {
        if matches!(mode, FrameStateAttachmentMode::AttachFrameState) {
            self.builder().prepare_frame_state(node, OutputFrameStateCombine::poke_at(0));
        }
        *self.values_mut().at_mut(self.accumulator_base as usize).m() = node;
    }

    pub unsafe fn bind_generator_state(&self, node: Ptr<Node>) { self.m().generator_state = node; }

    pub unsafe fn bind_register(&self, the_register: Register, node: Ptr<Node>, mode: FrameStateAttachmentMode) {
        let values_index = self.register_to_values_index(the_register);
        if matches!(mode, FrameStateAttachmentMode::AttachFrameState) {
            self.builder().prepare_frame_state(
                node,
                OutputFrameStateCombine::poke_at(self.accumulator_base.wrapping_sub(values_index) as usize),
            );
        }
        *self.values_mut().at_mut(values_index as usize).m() = node;
    }

    pub unsafe fn bind_registers_to_projections(
        &self,
        first_reg: Register,
        node: Ptr<Node>,
        mode: FrameStateAttachmentMode,
    ) {
        let values_index = self.register_to_values_index(first_reg);
        if matches!(mode, FrameStateAttachmentMode::AttachFrameState) {
            self.builder().prepare_frame_state(
                node,
                OutputFrameStateCombine::poke_at(self.accumulator_base.wrapping_sub(values_index) as usize),
            );
        }
        let mut i: i32 = 0;
        while i < node.op().value_output_count() {
            *self.values_mut().at_mut(values_index.wrapping_add(i) as usize).m() =
                self.builder().new_node_node_operator(self.common().projection(i as usize), node);
            i += 1;
        }
    }

    pub unsafe fn record_after_state(&self, node: Ptr<Node>, mode: FrameStateAttachmentMode) {
        if matches!(mode, FrameStateAttachmentMode::AttachFrameState) {
            self.builder().prepare_frame_state(node, OutputFrameStateCombine::ignore());
        }
    }

    pub unsafe fn copy(&self) -> Ptr<Self> { self.zone().make_bytecode_graph_builder_environment(self.p()) }

    pub unsafe fn merge(&self, other: Ptr<Self>, liveness: Ptr<BytecodeLivenessState>) {
        // Create a merge of the control dependencies of both environments and update
        // the current environment's control dependency accordingly.
        let control = self.builder().merge_control(self.get_control_dependency(), other.get_control_dependency());
        self.update_control_dependency(control);
        // Create a merge of the effect dependencies of both environments and update
        // the current environment's effect dependency accordingly.
        let effect = self.builder().merge_effect(self.get_effect_dependency(), other.get_effect_dependency(), control);
        self.update_effect_dependency(effect);
        // Introduce Phi nodes for values that are live and have differing inputs at
        // the merge point, potentially extending an existing Phi node if possible.
        self.m().context = self.builder().merge_value(self.context, other.context, control);
        let mut i: i32 = 0;
        while i < self.parameter_count() {
            *self.values.index_mut(i as usize).m() = self.builder().merge_value(
                *self.values.index_mut(i as usize),
                *other.values.index_mut(i as usize),
                control,
            );
            i += 1;
        }
        let mut i: i32 = 0;
        while i < self.register_count() {
            let index = self.register_base().wrapping_add(i);
            if liveness.is_null() || liveness.register_is_live(i) {
                *self.values.index_mut(index as usize).m() = self.builder().merge_value(
                    *self.values.index_mut(index as usize),
                    *other.values.index_mut(index as usize),
                    control,
                );
            } else {
                *self.values.index_mut(index as usize).m() =
                    self.builder().jsgraph().optimized_out_constant().to_node_ptr();
            }
            i += 1;
        }
        if liveness.is_null() || liveness.accumulator_is_live() {
            // DCHECK_NE(values[accumulator_base()], builder()->jsgraph()->optimized_out_constant());
            // DCHECK_NE(other->values[accumulator_base()], builder()->jsgraph()->optimized_out_constant());
            *self.values.index_mut(self.accumulator_base() as usize).m() = self.builder().merge_value(
                *self.values.index_mut(self.accumulator_base() as usize),
                *other.values.index_mut(self.accumulator_base() as usize),
                control,
            );
        } else {
            *self.values.index_mut(self.accumulator_base() as usize).m() =
                self.builder().jsgraph().optimized_out_constant().to_node_ptr();
        }
        if !self.generator_state.is_null() {
            rt::dcheck!(!other.generator_state.is_null());
            self.m().generator_state = self.builder().merge_value(self.generator_state, other.generator_state, control);
        }
    }

    pub unsafe fn prepare_for_loop(
        &self,
        assignments: Ptr<BytecodeLoopAssignments>,
        liveness: Ptr<BytecodeLivenessState>,
        feedback: Ptr<FeedbackSource>,
    ) {
        // Create a control node for the loop header.
        let control = self.builder().new_loop(feedback);
        // Create a Phi for external effects.
        let effect = self.builder().new_effect_phi(1, self.get_effect_dependency(), control);
        self.update_effect_dependency(effect);
        // Create Phis for any values that are live on entry to the loop and may be
        // updated by the end of the loop.
        self.m().context = self.builder().new_phi(1, self.context, control);
        let mut i: i32 = 0;
        while i < self.parameter_count() {
            if assignments.contains_parameter(i) {
                *self.values.index_mut(i as usize).m() =
                    self.builder().new_phi(1, *self.values.index_mut(i as usize), control);
            }
            i += 1;
        }
        let mut i: i32 = 0;
        while i < self.register_count() {
            if assignments.contains_local(i) && (liveness.is_null() || liveness.register_is_live(i)) {
                let index = self.register_base().wrapping_add(i);
                *self.values.index_mut(index as usize).m() =
                    self.builder().new_phi(1, *self.values.index_mut(index as usize), control);
            }
            i += 1;
        }
        // The accumulator should not be live on entry.
        rt::dcheck!(!!liveness.is_null() || !liveness.accumulator_is_live());
        if !self.generator_state.is_null() {
            self.m().generator_state = self.builder().new_phi(1, self.generator_state, control);
        }
        // Connect to the loop end.
        let terminate =
            self.builder().graph().new_node_with_2_nodes(self.builder().common().terminate(), effect, control);
        self.builder().exit_controls.push_back_copy(terminate.p());
    }

    pub unsafe fn fill_with_osr_values(&self) {
        let start = self.graph().start();
        // Create OSR values for each environment value.
        self.set_context(
            self.graph().new_node_with_node(self.common().osr_value(Linkage::OSR_CONTEXT_SPILL_SLOT_INDEX), start),
        );
        let size = self.values_mut().size() as i32;
        for i in 0..size {
            let mut idx = i; // Indexing scheme follows {StandardFrame}, adapt accordingly.
            if i >= self.register_base() {
                idx = idx.wrapping_add(UnoptimizedFrameConstants::EXTRA_SLOT_COUNT);
            }
            if i >= self.accumulator_base() {
                idx = Linkage::OSR_ACCUMULATOR_REGISTER_INDEX;
            }
            *self.values_mut().at_mut(i as usize).m() =
                self.graph().new_node_with_node(self.common().osr_value(idx), start);
        }
    }

    pub unsafe fn state_values_require_update(
        &self,
        state_values: Ptr<Ptr<Node>>,
        values: Ptr<Ptr<Node>>,
        count: i32,
    ) -> bool {
        if (*state_values).is_null() {
            return true;
        }
        let inputs = (*state_values).inputs();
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
        &self,
        loop_: Ptr<Node>,
        assignments: Ptr<BytecodeLoopAssignments>,
        liveness: Ptr<BytecodeLivenessState>,
    ) {
        rt::dcheck!(matches!(loop_.opcode(), IrOpcodeValue::Loop));
        let control = self.get_control_dependency();
        // Create the loop exit node.
        let loop_exit = self.graph().new_node_with_2_nodes(self.common().loop_exit(), control, loop_);
        self.update_control_dependency(loop_exit);
        // Rename the effect.
        let effect_rename = self.graph().new_node_with_2_nodes(
            self.common().loop_exit_effect(),
            self.get_effect_dependency(),
            loop_exit,
        );
        self.update_effect_dependency(effect_rename);
        // TODO(jarin) We should also rename context here. However, unconditional
        // renaming confuses global object and native context specialization.
        // We should only rename if the context is assigned in the loop.

        // Rename the environment values if they were assigned in the loop and are
        // live after exiting the loop.
        let mut i: i32 = 0;
        while i < self.parameter_count() {
            if assignments.contains_parameter(i) {
                let rename = self.graph().new_node_with_2_nodes(
                    self.common().loop_exit_value(MachineRepresentation::Tagged),
                    *self.values.index_mut(i as usize),
                    loop_exit,
                );
                *self.values.index_mut(i as usize).m() = rename;
            }
            i += 1;
        }
        let mut i: i32 = 0;
        while i < self.register_count() {
            if assignments.contains_local(i) && (liveness.is_null() || liveness.register_is_live(i)) {
                let rename = self.graph().new_node_with_2_nodes(
                    self.common().loop_exit_value(MachineRepresentation::Tagged),
                    *self.values.index_mut(self.register_base().wrapping_add(i) as usize),
                    loop_exit,
                );
                *self.values.index_mut(self.register_base().wrapping_add(i) as usize).m() = rename;
            }
            i += 1;
        }
        if liveness.is_null() || liveness.accumulator_is_live() {
            let rename = self.graph().new_node_with_2_nodes(
                self.common().loop_exit_value(MachineRepresentation::Tagged),
                *self.values.index_mut(self.accumulator_base() as usize),
                loop_exit,
            );
            *self.values.index_mut(self.accumulator_base() as usize).m() = rename;
        }
        if !self.generator_state.is_null() {
            self.m().generator_state = self.graph().new_node_with_2_nodes(
                self.common().loop_exit_value(MachineRepresentation::Tagged),
                self.generator_state,
                loop_exit,
            );
        }
    }

    pub unsafe fn update_state_values(&self, state_values: Ptr<Ptr<Node>>, values: Ptr<Ptr<Node>>, count: i32) {
        if self.state_values_require_update(state_values, values, count) {
            let op = self.common().state_values(count, SparseInputMask::dense());
            *state_values.m() = self.graph().new_node_with_input_count(op, count, values, false);
        }
    }

    pub unsafe fn get_state_values_from_cache(
        &self,
        values: Ptr<Ptr<Node>>,
        count: i32,
        liveness: Ptr<BytecodeLivenessState>,
    ) -> Ptr<Node> {
        self.builder.state_values_cache.get_node_for_values(values, count as usize, liveness)
    }

    /// Preserve a checkpoint of the environment for the IR graph. Any
    /// further mutation of the environment will not affect checkpoints.
    pub unsafe fn checkpoint(
        &self,
        bailout_id: BytecodeOffset,
        combine: OutputFrameStateCombine,
        liveness: Ptr<BytecodeLivenessState>,
    ) -> Ptr<Node> {
        if self.parameter_count() == self.register_count() {
            // Reuse the state-value cache if the number of local registers happens
            // to match the parameter count.
            self.m().parameters_state_values =
                self.get_state_values_from_cache(self.values_mut().at_mut(0), self.parameter_count(), Ptr::null());
        } else {
            self.update_state_values(
                self.parameters_state_values.p(),
                self.values_mut().at_mut(0),
                self.parameter_count(),
            );
        }
        let registers_state_values = self.get_state_values_from_cache(
            self.values_mut().at_mut(self.register_base() as usize),
            self.register_count(),
            liveness,
        );
        let accumulator_is_live = liveness.is_null() || liveness.accumulator_is_live();
        let accumulator_state_value: Ptr<Node> =
            if accumulator_is_live && combine.ne(OutputFrameStateCombine::poke_at(0)) {
                *self.values_mut().at_mut(self.accumulator_base() as usize)
            } else {
                self.builder().jsgraph().optimized_out_constant().to_node_ptr()
            };
        let op = self.common().frame_state(bailout_id, combine, self.builder().frame_state_function_info());
        let result = self.graph().new_node_with_6_nodes(
            op,
            self.parameters_state_values,
            registers_state_values,
            accumulator_state_value,
            self.context(),
            self.builder().get_function_closure(),
            self.builder().graph().start(),
        );
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodePositionDecorator {
    pub base: GraphDecorator,
    pub node_origins: Ptr<NodeOriginTable>,
}

rt::derives!(BytecodePositionDecorator, base: GraphDecorator);

impl BytecodePositionDecorator {
    #[inline]
    pub unsafe fn destroy(&self) { GraphDecorator::destroy(self); }

    #[inline]
    pub unsafe fn new(node_origins: Ptr<NodeOriginTable>) -> Self {
        let mut this = Self { base: GraphDecorator::new(), node_origins };
        this.vptr = Ptr::new(rt::table!(BYTECODE_POSITION_DECORATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn decorate(&self, node: Ptr<Node>) {
        self.node_origins.set_node_origin_u32_origin_kind(
            node.id(),
            OriginKind::JSBytecode,
            self.node_origins.get_current_bytecode_position() as u32,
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
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<BytecodePositionDecorator>());
            },
            decorate: |p0, p1| unsafe { (*p0).decorate(Ptr::new(p1)) },
        },
    },));

impl BytecodeGraphBuilder {
    pub unsafe fn construct(
        &self,
        broker: Ptr<JSHeapBroker>,
        local_zone: Ptr<Zone>,
        native_context: NativeContextRef,
        shared_info: SharedFunctionInfoRef,
        bytecode: BytecodeArrayRef,
        feedback_cell: FeedbackCellRef,
        osr_offset: BytecodeOffset,
        jsgraph: Ptr<JSGraph>,
        invocation_frequency: Ptr<CallFrequency>,
        source_positions: Ptr<SourcePositionTable>,
        node_origins: Ptr<NodeOriginTable>,
        inlining_id: i32,
        code_kind: CodeKind,
        flags: BytecodeGraphBuilderFlags,
        tick_counter: Ptr<TickCounter>,
        observe_node_info: Ptr<ObserveNodeInfo>,
    ) {
        self.m().broker = broker;
        self.m().local_isolate = if !self.broker.local_isolate().is_null() {
            self.broker.local_isolate()
        } else {
            self.broker.isolate().as_local_isolate()
        };
        self.m().local_zone = local_zone;
        self.m().jsgraph = jsgraph;
        self.m().native_context = native_context;
        self.m().shared_info = shared_info;
        self.m().bytecode_array = bytecode;
        self.m().feedback_cell = feedback_cell;
        self.m().feedback_vector = feedback_cell.feedback_vector(broker).value();
        self.m().invocation_frequency = *invocation_frequency;
        self.type_hint_lowering.construct(
            broker,
            jsgraph,
            self.feedback_vector,
            <Flags<JSTypeHintLoweringFlag, u32>>::from_flag_js_type_hint_lowering_flag(
                if bitand_4(flags, bytecode_graph_builder_flag::BAILOUT_ON_UNINITIALIZED).to_mask_type() != 0 {
                    JSTypeHintLoweringFlag::BailoutOnUninitialized
                } else {
                    JSTypeHintLoweringFlag::NoFlags
                },
            ),
        );
        self.m().frame_state_function_info = self.common().create_frame_state_function_info(
            FrameStateType::UnoptimizedFunction,
            self.bytecode_array().parameter_count(),
            self.bytecode_array().max_arguments(),
            self.bytecode_array().register_count(),
            shared_info.object(),
            self.bytecode_array().object(),
        );
        self.source_position_iterator.construct_handle(
            self.bytecode_array().source_position_table(broker),
            IterationFilter::JavaScriptOnly,
            FunctionEntryFilter::SkipFunctionEntry,
        );
        self.bytecode_iterator.construct(self.bytecode_array().object(), 0);
        self.bytecode_analysis.construct(
            self.bytecode_array().object(),
            local_zone,
            osr_offset,
            bitand_4(flags, bytecode_graph_builder_flag::ANALYZE_ENVIRONMENT_LIVENESS).to_mask_type() != 0,
        );
        self.m().environment = Ptr::null();
        self.m().decorator = Ptr::null();
        self.m().osr = !osr_offset.is_none();
        self.m().currently_peeled_loop_offset = -1;
        self.m().skip_first_stack_and_tierup_check =
            bitand_4(flags, bytecode_graph_builder_flag::SKIP_FIRST_STACK_AND_TIERUP_CHECK).to_mask_type() != 0;
        self.merge_environments.construct(local_zone);
        self.generator_merge_environments.construct(local_zone);
        self.m().cached_parameters = NodeVector::new(local_zone);
        self.m().exception_handlers = ZoneStack::<ExceptionHandler>::new(local_zone);
        self.m().current_exception_handler = 0;
        self.m().input_buffer_size = 0;
        self.m().input_buffer = Ptr::null();
        self.m().code_kind = code_kind;
        self.m().feedback_vector_node = Ptr::null();
        self.m().native_context_node = Ptr::null();
        self.m().needs_eager_checkpoint = true;
        self.m().function_closure = SetOncePointer::<Node>::new();
        self.m().exit_controls = NodeVector::new(local_zone);
        self.state_values_cache.construct(jsgraph);
        self.m().node_origins = node_origins;
        self.m().source_positions = source_positions;
        self.m().start_position = SourcePosition::new(shared_info.start_position(), inlining_id);
        self.m().tick_counter = tick_counter;
        self.m().observe_node_info = *observe_node_info;
    }

    /// Get or create the node that represents the outer function closure.
    pub unsafe fn get_function_closure(&self) -> Ptr<Node> {
        if !self.function_closure.is_set() {
            let index = Linkage::JS_CALL_CLOSURE_PARAM_INDEX;
            let node = self.get_parameter(index, c"%closure".p());
            self.function_closure.set(node);
        }
        self.function_closure.get()
    }

    /// Get or create the node for this parameter index. If such a node is
    /// already cached, it is returned directly and the {debug_name_hint} is
    /// ignored.
    pub unsafe fn get_parameter(&self, parameter_index: i32, debug_name_hint: Ptr<i8>) -> Ptr<Node> {
        // We use negative indices for some parameters.
        rt::dcheck!(ParameterInfo::MIN_INDEX <= parameter_index);
        let index = parameter_index.wrapping_sub(ParameterInfo::MIN_INDEX) as usize;
        if self.cached_parameters.size() <= index {
            self.cached_parameters.resize_with_value(index.wrapping_add(1), Ptr::to(&mut Ptr::null()));
        }
        if (*self.cached_parameters.index_mut(index)).is_null() {
            *self.cached_parameters.index_mut(index).m() = self.new_node_node_operator(
                self.common().parameter(parameter_index, debug_name_hint),
                self.graph().start(),
            );
        }
        *self.cached_parameters.index_mut(index)
    }

    /// The node representing the current feedback vector is generated once prior
    /// to visiting bytecodes, and is later passed as input to other nodes that
    /// may need it.
    /// TODO(jgruber): Remove feedback_vector() and rename feedback_vector_node()
    /// to feedback_vector() once all uses of the direct heap object reference
    /// have been replaced with a Node* reference.
    pub unsafe fn create_feedback_vector_node(&self) {
        rt::dcheck!(self.feedback_vector_node.is_null());
        self.m().feedback_vector_node =
            self.jsgraph().constant_no_hole_object_ref(self.feedback_vector().base.base, self.broker());
    }

    pub unsafe fn build_load_feedback_cell(&self, index: i32) -> Ptr<Node> {
        self.jsgraph().constant_no_hole_object_ref(
            self.feedback_vector().get_closure_feedback_cell(self.broker(), index).base.base,
            self.broker(),
        )
    }

    /// Same as above for the feedback vector node.
    pub unsafe fn create_native_context_node(&self) {
        rt::dcheck!(self.native_context_node.is_null());
        self.m().native_context_node =
            self.jsgraph().constant_no_hole_object_ref(self.native_context().base.base.base, self.broker());
    }

    /// Builder for loading a native context field.
    pub unsafe fn build_load_native_context_field(&self, index: i32) -> Ptr<Node> {
        let result = self.new_node(self.javascript().load_context_no_cell(0, index as usize, true), false);
        NodeProperties::replace_context_input(result, self.native_context_node());
        result
    }

    /// Helper function for creating a feedback source containing type feedback
    /// vector and a feedback slot.
    pub unsafe fn create_feedback_source(&self, slot_id: i32) -> FeedbackSource {
        self.create_feedback_source_feedback_slot(FeedbackVector::to_slot(slot_id as isize))
    }

    pub unsafe fn create_feedback_source_feedback_slot(&self, slot: FeedbackSlot) -> FeedbackSource {
        rt::local!(v = FeedbackSource::construct_feedback_vector_ref(self.feedback_vector(), slot));
        *v
    }

    pub unsafe fn create_feedback_source_for_operand(&self, operand_index: i32) -> FeedbackSource {
        self.create_feedback_source(self.bytecode_iterator_mut().get_feedback_slot_operand(operand_index) as i32)
    }

    /// Creates a graph by visiting bytecodes.
    pub unsafe fn create_graph(&self) {
        let _pos_scope = rt::scoped(SourcePositionTableScope::new(self.source_positions, self.start_position));
        if !self.node_origins.is_null() {
            self.add_bytecode_position_decorator();
        }
        // Set up the basic structure of the graph. Outputs for {Start} are the formal
        // parameters (including the receiver) plus new target, number of arguments,
        // context and closure.
        let start_output_arity =
            StartNode::output_arity_for_formal_parameter_count(self.bytecode_array().parameter_count() as i32);
        self.graph().set_start(self.graph().new_node_2(self.common().start(start_output_arity)));
        rt::local!(
            env = BytecodeGraphBuilderEnvironment::construct_with_builder(
                self.p(),
                self.bytecode_array().register_count(),
                self.bytecode_array().parameter_count() as i32,
                self.bytecode_array().incoming_new_target_or_generator_register(),
                self.graph().start()
            )
        );
        self.set_environment(env);
        self.create_feedback_vector_node();
        self.create_native_context_node();
        self.visit_bytecodes();
        // Finish the basic structure of the graph.
        // DCHECK_NE(0u, exit_controls.size());
        let input_count = self.exit_controls.size() as i32;
        let inputs = self.exit_controls.front_mut();
        let end =
            self.graph().new_node_with_input_count(self.common().end(input_count as usize), input_count, inputs, false);
        self.graph().set_end(end);
        if !self.node_origins.is_null() {
            self.remove_bytecode_position_decorator();
        }
    }

    /// Prepare information for eager deoptimization. This information is carried
    /// by dedicated {Checkpoint} nodes that are wired into the effect chain.
    /// Conceptually this frame state is "before" a given operation.
    pub unsafe fn prepare_eager_checkpoint(&self) {
        if self.needs_eager_checkpoint() {
            // Create an explicit checkpoint node for before the operation. This only
            // needs to happen if we aren't effect-dominated by a {Checkpoint} already.
            self.mark_as_needing_eager_checkpoint(false);
            let node = self.new_node(self.common().checkpoint(), false);
            rt::dcheck!(1 == OperatorProperties::get_frame_state_input_count(node.op()));
            rt::dcheck!(matches!(NodeProperties::get_frame_state_input(node).opcode(), IrOpcodeValue::Dead));
            let bailout_id = BytecodeOffset::new(self.bytecode_iterator_mut().current_offset());
            let liveness_before =
                self.bytecode_analysis().get_in_liveness_for(self.bytecode_iterator_mut().current_offset());
            let frame_state_before =
                self.environment().checkpoint(bailout_id, OutputFrameStateCombine::ignore(), liveness_before);
            NodeProperties::replace_frame_state_input(node, frame_state_before);
        }
    }

    /// Prepare information for lazy deoptimization. This information is attached
    /// to the given node and the output value produced by the node is combined.
    ///
    /// The low-level chokepoint - use the variants below instead.
    pub unsafe fn prepare_frame_state_with_bailout_id(
        &self,
        node: Ptr<Node>,
        combine: OutputFrameStateCombine,
        bailout_id: BytecodeOffset,
        liveness: Ptr<BytecodeLivenessState>,
    ) {
        if OperatorProperties::has_frame_state_input(node.op()) {
            // Add the frame state for after the operation. The node in question has
            // already been created and had a {Dead} frame state input up until now.
            rt::dcheck!(1 == OperatorProperties::get_frame_state_input_count(node.op()));
            rt::dcheck!(matches!(NodeProperties::get_frame_state_input(node).opcode(), IrOpcodeValue::Dead));
            let frame_state_after = self.environment().checkpoint(bailout_id, combine, liveness);
            NodeProperties::replace_frame_state_input(node, frame_state_after);
        }
    }

    /// Advance {bytecode_iterator} to the given offset. If possible, also advance
    /// {source_position_iterator} while updating the source position table.
    pub unsafe fn advance_iterators_to(&self, bytecode_offset: i32) {
        while self.bytecode_iterator_mut().current_offset() != bytecode_offset {
            let current_offset = self.bytecode_iterator_mut().current_offset();
            self.update_source_and_bytecode_position(current_offset);
            self.bytecode_iterator_mut().advance();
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
    pub graph_builder: Ptr<BytecodeGraphBuilder>,
    pub saved_states: ZoneStack<IteratorsStates>,
}

impl OsrIteratorState {
    #[inline]
    pub unsafe fn destroy(&self) { self.saved_states.destroy::<12, 12>(); }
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
    pub unsafe fn new(graph_builder: Ptr<BytecodeGraphBuilder>) -> Self {
        Self { graph_builder, saved_states: ZoneStack::new(graph_builder.local_zone()) }
    }

    #[inline]
    pub unsafe fn process_osr_prelude(&self) {
        let outer_loop_offsets = IntVector::new(self.graph_builder.local_zone());
        let osr_entry = self.graph_builder.bytecode_analysis().osr_entry_point();
        // We find here the outermost loop which contains the OSR loop.
        let mut outermost_loop_offset = osr_entry;
        while {
            outermost_loop_offset =
                self.graph_builder.bytecode_analysis().get_loop_info_for(outermost_loop_offset).parent_offset();
            outermost_loop_offset
        } != -1
        {
            outer_loop_offsets.push_back_copy(outermost_loop_offset.p());
        }
        outermost_loop_offset = if outer_loop_offsets.empty() { osr_entry } else { *outer_loop_offsets.back_mut() };
        self.graph_builder.advance_iterators_to(outermost_loop_offset);
        // We save some iterators states at the offsets of the loop headers of the
        // outer loops (the ones containing the OSR loop). They will be used for
        // jumping back in the bytecode.
        let it = outer_loop_offsets.crbegin();
        while ne(it, outer_loop_offsets.crend()) {
            self.graph_builder.advance_iterators_to(*it.deref());
            self.graph_builder
                .exit_then_enter_exception_handlers(self.graph_builder.bytecode_iterator_mut().current_offset());
            self.saved_states.push_move_2::<12>(Ptr::to(&mut IteratorsStates::new(
                self.graph_builder.current_exception_handler(),
                self.graph_builder.source_position_iterator().get_state(),
            )));
            it.inc();
        }
        // Finishing by advancing to the OSR entry
        self.graph_builder.advance_iterators_to(osr_entry);
        // Enters all remaining exception handler which end before the OSR loop
        // so that on next call of visit_single_bytecode they will get popped from
        // the exception handlers stack.
        self.graph_builder.exit_then_enter_exception_handlers(osr_entry);
        self.graph_builder.set_currently_peeled_loop_offset(
            self.graph_builder.bytecode_analysis().get_loop_info_for(osr_entry).parent_offset(),
        );
    }

    #[inline]
    pub unsafe fn restore_state(&self, target_offset: i32, new_parent_offset: i32) {
        self.graph_builder.bytecode_iterator_mut().set_offset(target_offset);
        // In case of a return, we must not build loop exits for
        // not-yet-built outer loops.
        self.graph_builder.set_currently_peeled_loop_offset(new_parent_offset);
        let saved_state = *self.saved_states.top_mut_iterators_states();
        self.graph_builder.source_position_iterator().restore_state(saved_state.source_iterator_state.p());
        self.graph_builder.set_current_exception_handler(saved_state.exception_handler_index);
        self.saved_states.pop::<12>();
    }
}

impl rt::Destroy for OsrIteratorState {
    #[inline(always)]
    unsafe fn destroy(this: *mut OsrIteratorState) { OsrIteratorState::destroy(&*this) }
}

impl BytecodeGraphBuilder {
    pub unsafe fn remove_merge_environments_before_offset(&self, limit_offset: i32) {
        if !self.merge_environments.empty() {
            let mut it = self.merge_environments.begin_mut();
            let stop_it = self.merge_environments.end_mut();
            while map::ne(it, stop_it) && it.arrow().first <= limit_offset {
                it = self.merge_environments.erase(it);
            }
        }
    }

    /// Helpers for building the implicit FunctionEntry and IterationBody
    /// StackChecks.
    pub unsafe fn build_function_entry_stack_check(&self) {
        if !self.skip_first_stack_check() {
            // DCHECK(exception_handlers.empty());
            let node = self.new_node(self.javascript().stack_check(StackCheckKind::JSFunctionEntry), false);
            self.prepare_frame_state_for_function_entry_stack_check(node);
        }
    }

    pub unsafe fn build_iteration_body_stack_check(&self) {
        if V8_FLAGS.disable_loop_stack_checks.to_value() {
            return;
        }
        let node = self.new_node(self.javascript().stack_check(StackCheckKind::JSIterationBody), false);
        self.environment().record_after_state(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn build_osr_entry_stack_check(&self) {
        // DCHECK(exception_handlers.empty());
        let node = self.new_node(self.javascript().stack_check(StackCheckKind::JSFunctionEntry), false);
        self.prepare_frame_state_for_osr_entry_stack_check(node);
    }

    /// We will iterate through the OSR loop, then its parent, and so on
    /// until we have reached the outmost loop containing the OSR loop. We do
    /// not generate nodes for anything before the outermost loop.
    pub unsafe fn advance_to_osr_entry_and_peel_loops(&self) {
        self.environment().fill_with_osr_values();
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
        self.build_osr_entry_stack_check();
        rt::scoped!(OsrIteratorState, iterator_states = OsrIteratorState::new(self.p()));
        iterator_states.process_osr_prelude();
        let osr_entry = self.bytecode_analysis().osr_entry_point();
        check_eq!(
            self.bytecode_iterator_mut().current_offset(),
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

        let mut current_parent_offset = self.bytecode_analysis().get_loop_info_for(osr_entry).parent_offset();
        while current_parent_offset != -1 {
            let current_parent_loop = self.bytecode_analysis().get_loop_info_for(current_parent_offset);
            // We iterate until the back edge of the parent loop, which we detect by
            // the offset that the JumpLoop targets.
            while !self.bytecode_iterator_mut().done() {
                if matches!(self.bytecode_iterator_mut().current_bytecode(), Bytecode::JumpLoop)
                    && self.bytecode_iterator_mut().get_jump_target_offset() == current_parent_offset
                {
                    // Reached the end of the current parent loop.
                    break;
                }
                self.visit_single_bytecode();
                self.bytecode_iterator_mut().advance();
            }
            rt::dcheck!(!self.bytecode_iterator_mut().done()); // Should have found the loop's jump target.
            // We also need to take care of the merge environments and exceptions
            // handlers here because the omitted JumpLoop bytecode can still be the
            // target of jumps or the first bytecode after a try block.
            self.exit_then_enter_exception_handlers(self.bytecode_iterator_mut().current_offset());
            self.switch_to_merge_environment(self.bytecode_iterator_mut().current_offset());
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
            self.remove_merge_environments_before_offset(self.bytecode_iterator_mut().current_offset());
            iterator_states.restore_state(current_parent_offset, current_parent_loop.parent_offset());
            current_parent_offset = current_parent_loop.parent_offset();
        }
    }

    pub unsafe fn visit_single_bytecode(&self) {
        self.tick_counter.tick_and_maybe_enter_safepoint();
        let current_offset = self.bytecode_iterator_mut().current_offset();
        self.update_source_and_bytecode_position(current_offset);
        self.exit_then_enter_exception_handlers(current_offset);
        // DCHECK_GE(exception_handlers_.empty() ? current_offset : exception_handlers_.top().end_offset_,
        //     current_offset);
        self.switch_to_merge_environment(current_offset);
        if !self.environment().is_null() {
            self.build_loop_header_environment(current_offset);
            match self.bytecode_iterator_mut().current_bytecode() {
                Bytecode::Wide => {
                    self.visit_wide();
                }
                Bytecode::ExtraWide => {
                    self.visit_extra_wide();
                }
                Bytecode::DebugBreakWide => {
                    self.visit_debug_break_wide();
                }
                Bytecode::DebugBreakExtraWide => {
                    self.visit_debug_break_extra_wide();
                }
                Bytecode::DebugBreak0 => {
                    self.visit_debug_break0();
                }
                Bytecode::DebugBreak1 => {
                    self.visit_debug_break1();
                }
                Bytecode::DebugBreak2 => {
                    self.visit_debug_break2();
                }
                Bytecode::DebugBreak3 => {
                    self.visit_debug_break3();
                }
                Bytecode::DebugBreak4 => {
                    self.visit_debug_break4();
                }
                Bytecode::DebugBreak5 => {
                    self.visit_debug_break5();
                }
                Bytecode::DebugBreak6 => {
                    self.visit_debug_break6();
                }
                Bytecode::Ldar => {
                    self.visit_ldar();
                }
                Bytecode::LdaZero => {
                    self.visit_lda_zero();
                }
                Bytecode::LdaSmi => {
                    self.visit_lda_smi();
                }
                Bytecode::LdaUndefined => {
                    self.visit_lda_undefined();
                }
                Bytecode::LdaNull => {
                    self.visit_lda_null();
                }
                Bytecode::LdaTheHole => {
                    self.visit_lda_the_hole();
                }
                Bytecode::LdaTdzHole => {
                    self.visit_lda_tdz_hole();
                }
                Bytecode::LdaTrue => {
                    self.visit_lda_true();
                }
                Bytecode::LdaFalse => {
                    self.visit_lda_false();
                }
                Bytecode::LdaConstant => {
                    self.visit_lda_constant();
                }
                Bytecode::LdaContextSlotNoCell => {
                    self.visit_lda_context_slot_no_cell();
                }
                Bytecode::LdaContextSlot => {
                    self.visit_lda_context_slot();
                }
                Bytecode::LdaImmutableContextSlot => {
                    self.visit_lda_immutable_context_slot();
                }
                Bytecode::LdaCurrentContextSlotNoCell => {
                    self.visit_lda_current_context_slot_no_cell();
                }
                Bytecode::LdaCurrentContextSlot => {
                    self.visit_lda_current_context_slot();
                }
                Bytecode::LdaImmutableCurrentContextSlot => {
                    self.visit_lda_immutable_current_context_slot();
                }
                Bytecode::Star => {
                    self.visit_star();
                }
                Bytecode::Mov => {
                    self.visit_mov();
                }
                Bytecode::PushContext => {
                    self.visit_push_context();
                }
                Bytecode::PopContext => {
                    self.visit_pop_context();
                }
                Bytecode::TestReferenceEqual => {
                    self.visit_test_reference_equal();
                }
                Bytecode::TestUndetectable => {
                    self.visit_test_undetectable();
                }
                Bytecode::TestNull => {
                    self.visit_test_null();
                }
                Bytecode::TestUndefined => {
                    self.visit_test_undefined();
                }
                Bytecode::TestTypeOf => {
                    self.visit_test_type_of();
                }
                Bytecode::LdaGlobal => {
                    self.visit_lda_global();
                }
                Bytecode::LdaGlobalInsideTypeof => {
                    self.visit_lda_global_inside_typeof();
                }
                Bytecode::StaGlobal => {
                    self.visit_sta_global();
                }
                Bytecode::StaContextSlotNoCell => {
                    self.visit_sta_context_slot_no_cell();
                }
                Bytecode::StaCurrentContextSlotNoCell => {
                    self.visit_sta_current_context_slot_no_cell();
                }
                Bytecode::StaContextSlot => {
                    self.visit_sta_context_slot();
                }
                Bytecode::StaCurrentContextSlot => {
                    self.visit_sta_current_context_slot();
                }
                Bytecode::LdaLookupSlot => {
                    self.visit_lda_lookup_slot();
                }
                Bytecode::LdaLookupContextSlotNoCell => {
                    self.visit_lda_lookup_context_slot_no_cell();
                }
                Bytecode::LdaLookupContextSlot => {
                    self.visit_lda_lookup_context_slot();
                }
                Bytecode::LdaLookupGlobalSlot => {
                    self.visit_lda_lookup_global_slot();
                }
                Bytecode::LdaLookupSlotInsideTypeof => {
                    self.visit_lda_lookup_slot_inside_typeof();
                }
                Bytecode::LdaLookupContextSlotNoCellInsideTypeof => {
                    self.visit_lda_lookup_context_slot_no_cell_inside_typeof();
                }
                Bytecode::LdaLookupContextSlotInsideTypeof => {
                    self.visit_lda_lookup_context_slot_inside_typeof();
                }
                Bytecode::LdaLookupGlobalSlotInsideTypeof => {
                    self.visit_lda_lookup_global_slot_inside_typeof();
                }
                Bytecode::StaLookupSlot => {
                    self.visit_sta_lookup_slot();
                }
                Bytecode::GetNamedProperty => {
                    self.visit_get_named_property();
                }
                Bytecode::GetNamedPropertyFromSuper => {
                    self.visit_get_named_property_from_super();
                }
                Bytecode::GetKeyedProperty => {
                    self.visit_get_keyed_property();
                }
                Bytecode::GetEnumeratedKeyedProperty => {
                    self.visit_get_enumerated_keyed_property();
                }
                Bytecode::GetPrivateField => {
                    self.visit_get_private_field();
                }
                Bytecode::LdaModuleVariable => {
                    self.visit_lda_module_variable();
                }
                Bytecode::StaModuleVariable => {
                    self.visit_sta_module_variable();
                }
                Bytecode::SetNamedProperty => {
                    self.visit_set_named_property();
                }
                Bytecode::DefineNamedOwnProperty => {
                    self.visit_define_named_own_property();
                }
                Bytecode::DefineNamedOwnPropertyInLiteral => {
                    self.visit_define_named_own_property_in_literal();
                }
                Bytecode::SetKeyedProperty => {
                    self.visit_set_keyed_property();
                }
                Bytecode::DefineKeyedOwnProperty => {
                    self.visit_define_keyed_own_property();
                }
                Bytecode::StaInArrayLiteral => {
                    self.visit_sta_in_array_literal();
                }
                Bytecode::DefineKeyedOwnPropertyInLiteral => {
                    self.visit_define_keyed_own_property_in_literal();
                }
                Bytecode::SetPrototypeProperties => {
                    self.visit_set_prototype_properties();
                }
                Bytecode::SetPrivateField => {
                    self.visit_set_private_field();
                }
                Bytecode::Add => {
                    self.visit_add();
                }
                Bytecode::Sub => {
                    self.visit_sub();
                }
                Bytecode::Mul => {
                    self.visit_mul();
                }
                Bytecode::Div => {
                    self.visit_div();
                }
                Bytecode::Mod => {
                    self.visit_mod();
                }
                Bytecode::Exp => {
                    self.visit_exp();
                }
                Bytecode::BitwiseOr => {
                    self.visit_bitwise_or();
                }
                Bytecode::BitwiseXor => {
                    self.visit_bitwise_xor();
                }
                Bytecode::BitwiseAnd => {
                    self.visit_bitwise_and();
                }
                Bytecode::ShiftLeft => {
                    self.visit_shift_left();
                }
                Bytecode::ShiftRight => {
                    self.visit_shift_right();
                }
                Bytecode::ShiftRightLogical => {
                    self.visit_shift_right_logical();
                }
                Bytecode::Add_StringConstant_Internalize => {
                    self.visit_add_string_constant_internalize();
                }
                Bytecode::AddSmi => {
                    self.visit_add_smi();
                }
                Bytecode::SubSmi => {
                    self.visit_sub_smi();
                }
                Bytecode::MulSmi => {
                    self.visit_mul_smi();
                }
                Bytecode::DivSmi => {
                    self.visit_div_smi();
                }
                Bytecode::ModSmi => {
                    self.visit_mod_smi();
                }
                Bytecode::ExpSmi => {
                    self.visit_exp_smi();
                }
                Bytecode::BitwiseOrSmi => {
                    self.visit_bitwise_or_smi();
                }
                Bytecode::BitwiseXorSmi => {
                    self.visit_bitwise_xor_smi();
                }
                Bytecode::BitwiseAndSmi => {
                    self.visit_bitwise_and_smi();
                }
                Bytecode::ShiftLeftSmi => {
                    self.visit_shift_left_smi();
                }
                Bytecode::ShiftRightSmi => {
                    self.visit_shift_right_smi();
                }
                Bytecode::ShiftRightLogicalSmi => {
                    self.visit_shift_right_logical_smi();
                }
                Bytecode::Inc => {
                    self.visit_inc();
                }
                Bytecode::Dec => {
                    self.visit_dec();
                }
                Bytecode::Negate => {
                    self.visit_negate();
                }
                Bytecode::BitwiseNot => {
                    self.visit_bitwise_not();
                }
                Bytecode::ToBooleanLogicalNot => {
                    self.visit_to_boolean_logical_not();
                }
                Bytecode::LogicalNot => {
                    self.visit_logical_not();
                }
                Bytecode::TypeOf => {
                    self.visit_type_of();
                }
                Bytecode::DeletePropertyStrict => {
                    self.visit_delete_property_strict();
                }
                Bytecode::DeletePropertySloppy => {
                    self.visit_delete_property_sloppy();
                }
                Bytecode::GetSuperConstructor => {
                    self.visit_get_super_constructor();
                }
                Bytecode::FindNonDefaultConstructorOrConstruct => {
                    self.visit_find_non_default_constructor_or_construct();
                }
                Bytecode::CallAnyReceiver => {
                    self.visit_call_any_receiver();
                }
                Bytecode::CallProperty => {
                    self.visit_call_property();
                }
                Bytecode::CallProperty0 => {
                    self.visit_call_property0();
                }
                Bytecode::CallProperty1 => {
                    self.visit_call_property1();
                }
                Bytecode::CallProperty2 => {
                    self.visit_call_property2();
                }
                Bytecode::CallUndefinedReceiver => {
                    self.visit_call_undefined_receiver();
                }
                Bytecode::CallUndefinedReceiver0 => {
                    self.visit_call_undefined_receiver0();
                }
                Bytecode::CallUndefinedReceiver1 => {
                    self.visit_call_undefined_receiver1();
                }
                Bytecode::CallUndefinedReceiver2 => {
                    self.visit_call_undefined_receiver2();
                }
                Bytecode::CallWithSpread => {
                    self.visit_call_with_spread();
                }
                Bytecode::CallRuntime => {
                    self.visit_call_runtime();
                }
                Bytecode::CallRuntimeForPair => {
                    self.visit_call_runtime_for_pair();
                }
                Bytecode::CallJSRuntime => {
                    self.visit_call_js_runtime();
                }
                Bytecode::InvokeIntrinsic => {
                    self.visit_invoke_intrinsic();
                }
                Bytecode::Construct => {
                    self.visit_construct();
                }
                Bytecode::ConstructWithSpread => {
                    self.visit_construct_with_spread();
                }
                Bytecode::ConstructForwardAllArgs => {
                    self.visit_construct_forward_all_args();
                }
                Bytecode::TestEqual => {
                    self.visit_test_equal();
                }
                Bytecode::TestEqualStrict => {
                    self.visit_test_equal_strict();
                }
                Bytecode::TestLessThan => {
                    self.visit_test_less_than();
                }
                Bytecode::TestGreaterThan => {
                    self.visit_test_greater_than();
                }
                Bytecode::TestLessThanOrEqual => {
                    self.visit_test_less_than_or_equal();
                }
                Bytecode::TestGreaterThanOrEqual => {
                    self.visit_test_greater_than_or_equal();
                }
                Bytecode::TestInstanceOf => {
                    self.visit_test_instance_of();
                }
                Bytecode::TestIn => {
                    self.visit_test_in();
                }
                Bytecode::ToName => {
                    self.visit_to_name();
                }
                Bytecode::ToNumber => {
                    self.visit_to_number();
                }
                Bytecode::ToNumeric => {
                    self.visit_to_numeric();
                }
                Bytecode::ToObject => {
                    self.visit_to_object();
                }
                Bytecode::ToString => {
                    self.visit_to_string();
                }
                Bytecode::ToBoolean => {
                    self.visit_to_boolean();
                }
                Bytecode::CreateRegExpLiteral => {
                    self.visit_create_regexp_literal();
                }
                Bytecode::CreateArrayLiteral => {
                    self.visit_create_array_literal();
                }
                Bytecode::CreateArrayFromIterable => {
                    self.visit_create_array_from_iterable();
                }
                Bytecode::CreateEmptyArrayLiteral => {
                    self.visit_create_empty_array_literal();
                }
                Bytecode::CreateObjectLiteral => {
                    self.visit_create_object_literal();
                }
                Bytecode::CreateEmptyObjectLiteral => {
                    self.visit_create_empty_object_literal();
                }
                Bytecode::CloneObject => {
                    self.visit_clone_object();
                }
                Bytecode::GetTemplateObject => {
                    self.visit_get_template_object();
                }
                Bytecode::CreateClosure => {
                    self.visit_create_closure();
                }
                Bytecode::CreateBlockContext => {
                    self.visit_create_block_context();
                }
                Bytecode::CreateCatchContext => {
                    self.visit_create_catch_context();
                }
                Bytecode::CreateFunctionContext => {
                    self.visit_create_function_context();
                }
                Bytecode::CreateFunctionContextWithCells => {
                    self.visit_create_function_context_with_cells();
                }
                Bytecode::CreateEvalContext => {
                    self.visit_create_eval_context();
                }
                Bytecode::CreateWithContext => {
                    self.visit_create_with_context();
                }
                Bytecode::CreateMappedArguments => {
                    self.visit_create_mapped_arguments();
                }
                Bytecode::CreateUnmappedArguments => {
                    self.visit_create_unmapped_arguments();
                }
                Bytecode::CreateRestParameter => {
                    self.visit_create_rest_parameter();
                }
                Bytecode::JumpLoop => {
                    self.visit_jump_loop();
                }
                Bytecode::Jump => {
                    self.visit_jump();
                }
                Bytecode::JumpConstant => {
                    self.visit_jump_constant();
                }
                Bytecode::JumpIfNullConstant => {
                    self.visit_jump_if_null_constant();
                }
                Bytecode::JumpIfNotNullConstant => {
                    self.visit_jump_if_not_null_constant();
                }
                Bytecode::JumpIfUndefinedConstant => {
                    self.visit_jump_if_undefined_constant();
                }
                Bytecode::JumpIfNotUndefinedConstant => {
                    self.visit_jump_if_not_undefined_constant();
                }
                Bytecode::JumpIfUndefinedOrNullConstant => {
                    self.visit_jump_if_undefined_or_null_constant();
                }
                Bytecode::JumpIfTrueConstant => {
                    self.visit_jump_if_true_constant();
                }
                Bytecode::JumpIfFalseConstant => {
                    self.visit_jump_if_false_constant();
                }
                Bytecode::JumpIfJSReceiverConstant => {
                    self.visit_jump_if_js_receiver_constant();
                }
                Bytecode::JumpIfForInDoneConstant => {
                    self.visit_jump_if_for_in_done_constant();
                }
                Bytecode::JumpIfToBooleanTrueConstant => {
                    self.visit_jump_if_to_boolean_true_constant();
                }
                Bytecode::JumpIfToBooleanFalseConstant => {
                    self.visit_jump_if_to_boolean_false_constant();
                }
                Bytecode::JumpIfToBooleanTrue => {
                    self.visit_jump_if_to_boolean_true();
                }
                Bytecode::JumpIfToBooleanFalse => {
                    self.visit_jump_if_to_boolean_false();
                }
                Bytecode::JumpIfTrue => {
                    self.visit_jump_if_true();
                }
                Bytecode::JumpIfFalse => {
                    self.visit_jump_if_false();
                }
                Bytecode::JumpIfNull => {
                    self.visit_jump_if_null();
                }
                Bytecode::JumpIfNotNull => {
                    self.visit_jump_if_not_null();
                }
                Bytecode::JumpIfUndefined => {
                    self.visit_jump_if_undefined();
                }
                Bytecode::JumpIfNotUndefined => {
                    self.visit_jump_if_not_undefined();
                }
                Bytecode::JumpIfUndefinedOrNull => {
                    self.visit_jump_if_undefined_or_null();
                }
                Bytecode::JumpIfJSReceiver => {
                    self.visit_jump_if_js_receiver();
                }
                Bytecode::JumpIfForInDone => {
                    self.visit_jump_if_for_in_done();
                }
                Bytecode::SwitchOnSmiNoFeedback => {
                    self.visit_switch_on_smi_no_feedback();
                }
                Bytecode::ForInEnumerate => {
                    self.visit_for_in_enumerate();
                }
                Bytecode::ForInPrepare => {
                    self.visit_for_in_prepare();
                }
                Bytecode::ForInNext => {
                    self.visit_for_in_next();
                }
                Bytecode::ForInStep => {
                    self.visit_for_in_step();
                }
                Bytecode::ForOfNext => {
                    self.visit_for_of_next();
                }
                Bytecode::SetPendingMessage => {
                    self.visit_set_pending_message();
                }
                Bytecode::Throw => {
                    self.visit_throw();
                }
                Bytecode::ReThrow => {
                    self.visit_re_throw();
                }
                Bytecode::Return => {
                    self.visit_return();
                }
                Bytecode::ThrowReferenceErrorIfTdzHole => {
                    self.visit_throw_reference_error_if_tdz_hole();
                }
                Bytecode::ThrowSuperNotCalledIfTdzHole => {
                    self.visit_throw_super_not_called_if_tdz_hole();
                }
                Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole => {
                    self.visit_throw_super_already_called_if_not_tdz_hole();
                }
                Bytecode::ThrowIfNotSuperConstructor => {
                    self.visit_throw_if_not_super_constructor();
                }
                Bytecode::SwitchOnGeneratorState => {
                    self.visit_switch_on_generator_state();
                }
                Bytecode::SuspendGenerator => {
                    self.visit_suspend_generator();
                }
                Bytecode::ResumeGenerator => {
                    self.visit_resume_generator();
                }
                Bytecode::GetIterator => {
                    self.visit_get_iterator();
                }
                Bytecode::ArrayDestructure => {
                    self.visit_array_destructure();
                }
                Bytecode::Debugger => {
                    self.visit_debugger();
                }
                Bytecode::IncBlockCounter => {
                    self.visit_inc_block_counter();
                }
                Bytecode::Abort => {
                    self.visit_abort();
                }
                Bytecode::Star15 => {
                    self.visit_star15();
                }
                Bytecode::Star14 => {
                    self.visit_star14();
                }
                Bytecode::Star13 => {
                    self.visit_star13();
                }
                Bytecode::Star12 => {
                    self.visit_star12();
                }
                Bytecode::Star11 => {
                    self.visit_star11();
                }
                Bytecode::Star10 => {
                    self.visit_star10();
                }
                Bytecode::Star9 => {
                    self.visit_star9();
                }
                Bytecode::Star8 => {
                    self.visit_star8();
                }
                Bytecode::Star7 => {
                    self.visit_star7();
                }
                Bytecode::Star6 => {
                    self.visit_star6();
                }
                Bytecode::Star5 => {
                    self.visit_star5();
                }
                Bytecode::Star4 => {
                    self.visit_star4();
                }
                Bytecode::Star3 => {
                    self.visit_star3();
                }
                Bytecode::Star2 => {
                    self.visit_star2();
                }
                Bytecode::Star1 => {
                    self.visit_star1();
                }
                Bytecode::Star0 => {
                    self.visit_star0();
                }
                Bytecode::Illegal => {
                    self.visit_illegal();
                }
            }
        }
    }

    pub unsafe fn visit_bytecodes(&self) {
        if !self.bytecode_analysis().resume_jump_targets().empty() {
            self.environment()
                .bind_generator_state(self.jsgraph().smi_constant(JSGeneratorObject::GENERATOR_EXECUTING));
        }
        if self.osr {
            // Make sure we're at a valid OSR entrypoint.
            // This is also a defense-in-depth check to make sure that we're not
            // compiling invalid bytecode if the OSR offset is wrong (e.g. because it
            // belongs to different bytecode).
            let osr_offset = self.bytecode_analysis().osr_bailout_id().to_int();
            let osr_entry = self.bytecode_analysis().osr_entry_point();
            rt::object!(it = BytecodeArrayIterator::construct(self.bytecode_array().object(), 0));
            it.advance_to(osr_offset);
            check!(it.current_bytecode_is_valid_osr_entry(), c"it.CurrentBytecodeIsValidOSREntry()");
            check_eq!(osr_entry, it.get_jump_target_offset(), c"osr_entry == it.GetJumpTargetOffset()");
            // We peel the OSR loop and any outer loop containing it except that we
            // leave the nodes corresponding to the whole outermost loop (including
            // the last copies of the loops it contains) to be generated by the normal
            // bytecode iteration below.
            self.advance_to_osr_entry_and_peel_loops();
        } else {
            self.build_function_entry_stack_check();
        }
        while !self.bytecode_iterator_mut().done() {
            self.visit_single_bytecode();
            self.bytecode_iterator_mut().advance();
        }
        // DCHECK(exception_handlers.empty());
    }

    pub unsafe fn add_bytecode_position_decorator(&self) {
        rt::dcheck!(self.decorator.is_null());
        self.m().decorator = self.graph_zone().make(BytecodePositionDecorator::new(self.node_origins));
        self.graph().add_decorator(self.decorator.cast());
    }

    pub unsafe fn remove_bytecode_position_decorator(&self) {
        rt::dcheck!(!self.decorator.is_null());
        self.graph().remove_decorator(self.decorator.cast());
        self.m().decorator = Ptr::null();
    }

    pub unsafe fn visit_lda_zero(&self) {
        let node = self.jsgraph().zero_constant().to_node_ptr();
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_lda_smi(&self) {
        let node = self.jsgraph().constant_no_hole(self.bytecode_iterator_mut().get_immediate_operand(0) as f64);
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_lda_constant(&self) {
        let object = self.make_ref_for_constant_pool_operand::<Object, ObjectRef, Handle<Object>, _>(0);
        let node = self.jsgraph().constant_no_hole_object_ref(object, self.broker());
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_lda_undefined(&self) {
        let node = self.jsgraph().undefined_constant().to_node_ptr();
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_lda_null(&self) {
        let node = self.jsgraph().null_constant().to_node_ptr();
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_lda_the_hole(&self) {
        let node = self.jsgraph().the_hole_constant().to_node_ptr();
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_lda_tdz_hole(&self) {
        let node = self.jsgraph().tdz_hole_constant().to_node_ptr();
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_lda_true(&self) {
        let node = self.jsgraph().true_constant().to_node_ptr();
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_lda_false(&self) {
        let node = self.jsgraph().false_constant().to_node_ptr();
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_ldar(&self) {
        let value = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        self.environment().bind_accumulator(value, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_star(&self) {
        let value = self.environment().lookup_accumulator();
        self.environment().bind_register(
            self.bytecode_iterator_mut().get_register_operand(0),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star0(&self) {
        let value = self.environment().lookup_accumulator();
        self.environment().bind_register(
            Register::from_short_star(Bytecode::Star0),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star1(&self) {
        let value = self.environment().lookup_accumulator();
        self.environment().bind_register(
            Register::from_short_star(Bytecode::Star1),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star10(&self) {
        let value = self.environment().lookup_accumulator();
        self.environment().bind_register(
            Register::from_short_star(Bytecode::Star10),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star11(&self) {
        let value = self.environment().lookup_accumulator();
        self.environment().bind_register(
            Register::from_short_star(Bytecode::Star11),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star12(&self) {
        let value = self.environment().lookup_accumulator();
        self.environment().bind_register(
            Register::from_short_star(Bytecode::Star12),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star13(&self) {
        let value = self.environment().lookup_accumulator();
        self.environment().bind_register(
            Register::from_short_star(Bytecode::Star13),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star14(&self) {
        let value = self.environment().lookup_accumulator();
        self.environment().bind_register(
            Register::from_short_star(Bytecode::Star14),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star15(&self) {
        let value = self.environment().lookup_accumulator();
        self.environment().bind_register(
            Register::from_short_star(Bytecode::Star15),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star2(&self) {
        let value = self.environment().lookup_accumulator();
        self.environment().bind_register(
            Register::from_short_star(Bytecode::Star2),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star3(&self) {
        let value = self.environment().lookup_accumulator();
        self.environment().bind_register(
            Register::from_short_star(Bytecode::Star3),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star4(&self) {
        let value = self.environment().lookup_accumulator();
        self.environment().bind_register(
            Register::from_short_star(Bytecode::Star4),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star5(&self) {
        let value = self.environment().lookup_accumulator();
        self.environment().bind_register(
            Register::from_short_star(Bytecode::Star5),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star6(&self) {
        let value = self.environment().lookup_accumulator();
        self.environment().bind_register(
            Register::from_short_star(Bytecode::Star6),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star7(&self) {
        let value = self.environment().lookup_accumulator();
        self.environment().bind_register(
            Register::from_short_star(Bytecode::Star7),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star8(&self) {
        let value = self.environment().lookup_accumulator();
        self.environment().bind_register(
            Register::from_short_star(Bytecode::Star8),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_star9(&self) {
        let value = self.environment().lookup_accumulator();
        self.environment().bind_register(
            Register::from_short_star(Bytecode::Star9),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_mov(&self) {
        let value = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        self.environment().bind_register(
            self.bytecode_iterator_mut().get_register_operand(1),
            value,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn build_load_global(
        &self,
        name: NameRef,
        feedback_slot_index: u32,
        typeof_mode: TypeofMode,
    ) -> Ptr<Node> {
        let feedback = self.create_feedback_source(feedback_slot_index as i32);
        rt::dcheck!(is_load_global_ic_kind(self.broker().get_feedback_slot_kind(feedback.p())));
        let op = self.javascript().load_global(name, feedback.p(), typeof_mode);
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        self.new_node_node_operator(op, self.feedback_vector_node())
    }

    pub unsafe fn visit_lda_global(&self) {
        self.prepare_eager_checkpoint();
        let name = self.make_ref_for_constant_pool_operand::<Name, NameRef, _, Tagged<Name>>(0);
        let feedback_slot_index = self.bytecode_iterator_mut().get_feedback_slot_operand(1);
        let node = self.build_load_global(name, feedback_slot_index, TypeofMode::NotInside);
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_lda_global_inside_typeof(&self) {
        self.prepare_eager_checkpoint();
        let name = self.make_ref_for_constant_pool_operand::<Name, NameRef, _, Tagged<Name>>(0);
        let feedback_slot_index = self.bytecode_iterator_mut().get_feedback_slot_operand(1);
        let node = self.build_load_global(name, feedback_slot_index, TypeofMode::Inside);
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_sta_global(&self) {
        self.prepare_eager_checkpoint();
        let name = self.make_ref_for_constant_pool_operand::<Name, NameRef, _, Tagged<Name>>(0);
        let feedback = self.create_feedback_source_for_operand(1);
        let value = self.environment().lookup_accumulator();
        let language_mode = get_language_mode_from_slot_kind(self.broker().get_feedback_slot_kind(feedback.p()));
        let op = self.javascript().store_global(language_mode, name, feedback.p());
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let node = self.new_node_node_with_node(op, value, self.feedback_vector_node());
        self.environment().record_after_state(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_sta_in_array_literal(&self) {
        self.prepare_eager_checkpoint();
        let value = self.environment().lookup_accumulator();
        let array = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let index = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(1));
        let feedback = self.create_feedback_source_for_operand(2);
        let op = self.javascript().store_in_array_literal(feedback.p());
        let lowering = self.try_build_simplified_store_keyed(op, array, index, value, feedback.slot);
        if lowering.is_exit() {
            return;
        }
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            self.new_node_node_with_3_nodes(op, array, index, value, self.feedback_vector_node())
        };
        self.environment().record_after_state(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_define_keyed_own_property_in_literal(&self) {
        self.prepare_eager_checkpoint();
        let object = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let name = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(1));
        let value = self.environment().lookup_accumulator();
        let flags = self.bytecode_iterator_mut().get_flag8_operand(2) as i32;
        let feedback = self.create_feedback_source_for_operand(3);
        let op = self.javascript().define_keyed_own_property_in_literal(feedback.p());
        let lowering = self.try_build_simplified_store_keyed(op, object, name, value, feedback.slot);
        if lowering.is_exit() {
            return;
        }
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            // DCHECK(!lowering.changed());
            // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
            self.new_node_node_with_4_nodes(
                op,
                object,
                name,
                value,
                self.jsgraph().constant_no_hole(flags as f64),
                self.feedback_vector_node(),
            )
        };
        self.environment().record_after_state(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_lda_context_slot_no_cell(&self) {
        let op = self.javascript().load_context_no_cell(
            self.bytecode_iterator_mut().get_unsigned_immediate_operand(2) as usize,
            self.bytecode_iterator_mut().get_context_slot_operand(1) as usize,
            false,
        );
        let node = self.new_node(op, false);
        let context = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        NodeProperties::replace_context_input(node, context);
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_lda_context_slot(&self) {
        let op = self.javascript().load_context(
            self.bytecode_iterator_mut().get_unsigned_immediate_operand(2) as usize,
            self.bytecode_iterator_mut().get_context_slot_operand(1) as usize,
        );
        let node = self.new_node(op, false);
        let context = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        NodeProperties::replace_context_input(node, context);
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_lda_immutable_context_slot(&self) {
        // LdaImmutableContextSlot is emitted for NotAssigned context slots, which
        // the debugger may still mutate at runtime.
        let immutable = !self.broker().isolate().is_context_slot_not_assigned_unreliable();
        let op = self.javascript().load_context_no_cell(
            self.bytecode_iterator_mut().get_unsigned_immediate_operand(2) as usize,
            self.bytecode_iterator_mut().get_context_slot_operand(1) as usize,
            immutable,
        );
        let node = self.new_node(op, false);
        let context = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        NodeProperties::replace_context_input(node, context);
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_lda_current_context_slot_no_cell(&self) {
        let op = self.javascript().load_context_no_cell(
            0,
            self.bytecode_iterator_mut().get_context_slot_operand(0) as usize,
            false,
        );
        let node = self.new_node(op, false);
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_lda_current_context_slot(&self) {
        let op = self.javascript().load_context(0, self.bytecode_iterator_mut().get_context_slot_operand(0) as usize);
        let node = self.new_node(op, false);
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_lda_immutable_current_context_slot(&self) {
        // LdaImmutableCurrentContextSlot is emitted for NotAssigned context slots,
        // which the debugger may still mutate at runtime.
        let immutable = !self.broker().isolate().is_context_slot_not_assigned_unreliable();
        let op = self.javascript().load_context_no_cell(
            0,
            self.bytecode_iterator_mut().get_context_slot_operand(0) as usize,
            immutable,
        );
        let node = self.new_node(op, false);
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_sta_context_slot_no_cell(&self) {
        let op = self.javascript().store_context_no_cell(
            self.bytecode_iterator_mut().get_unsigned_immediate_operand(2) as usize,
            self.bytecode_iterator_mut().get_context_slot_operand(1) as usize,
        );
        let value = self.environment().lookup_accumulator();
        let node = self.new_node_node_operator(op, value);
        let context = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        NodeProperties::replace_context_input(node, context);
    }

    pub unsafe fn visit_sta_current_context_slot_no_cell(&self) {
        let op = self
            .javascript()
            .store_context_no_cell(0, self.bytecode_iterator_mut().get_context_slot_operand(0) as usize);
        let value = self.environment().lookup_accumulator();
        self.new_node_node_operator(op, value);
    }

    pub unsafe fn visit_sta_context_slot(&self) {
        self.prepare_eager_checkpoint();
        let op = self.javascript().store_context(
            self.bytecode_iterator_mut().get_unsigned_immediate_operand(2) as usize,
            self.bytecode_iterator_mut().get_context_slot_operand(1) as usize,
        );
        let value = self.environment().lookup_accumulator();
        let node = self.new_node_node_operator(op, value);
        let context = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        NodeProperties::replace_context_input(node, context);
        self.environment().record_after_state(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_sta_current_context_slot(&self) {
        self.prepare_eager_checkpoint();
        let op = self.javascript().store_context(0, self.bytecode_iterator_mut().get_context_slot_operand(0) as usize);
        let value = self.environment().lookup_accumulator();
        let store = self.new_node_node_operator(op, value);
        self.environment().record_after_state(store, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn build_lda_lookup_slot(&self, typeof_mode: TypeofMode) {
        self.prepare_eager_checkpoint();
        let name = self.jsgraph().constant_no_hole_object_ref(
            self.make_ref_for_constant_pool_operand::<Object, ObjectRef, Handle<Object>, _>(0),
            self.broker(),
        );
        let op = self.javascript().call_runtime(if matches!(typeof_mode, TypeofMode::NotInside) {
            FunctionId::LoadLookupSlot
        } else {
            FunctionId::LoadLookupSlotInsideTypeof
        });
        let value = self.new_node_node_operator(op, name);
        self.environment().bind_accumulator(value, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_lda_lookup_slot(&self) { self.build_lda_lookup_slot(TypeofMode::NotInside); }

    pub unsafe fn visit_lda_lookup_slot_inside_typeof(&self) { self.build_lda_lookup_slot(TypeofMode::Inside); }

    /// Helper function to create a context extension check.
    pub unsafe fn check_context_extension_at_depth(
        &self,
        mut slow_environment: Ptr<BytecodeGraphBuilderEnvironment>,
        depth: u32,
        context_mode: ContextMode,
    ) -> Ptr<BytecodeGraphBuilderEnvironment> {
        let extension_slot = self.new_node(
            if matches!(context_mode, ContextMode::HasContextCells) {
                self.javascript().load_context(depth as usize, ContextField::EXTENSION_INDEX as usize)
            } else {
                self.javascript().load_context_no_cell(depth as usize, ContextField::EXTENSION_INDEX as usize, false)
            },
            false,
        );
        let check_no_extension = self.new_node_node(
            self.simplified().reference_equal(),
            extension_slot,
            self.jsgraph().undefined_constant(),
        );
        self.new_branch(check_no_extension, BranchHint::None);
        {
            let _sub_environment = rt::scoped(SubEnvironment::new(self.p()));
            self.new_if_false();
            // If there is an extension, merge into the slow path.
            if slow_environment.is_null() {
                slow_environment = self.environment();
                self.new_merge();
            } else {
                slow_environment.merge(
                    self.environment(),
                    self.bytecode_analysis().get_in_liveness_for(self.bytecode_iterator_mut().current_offset()),
                );
            }
        }
        self.new_if_true();
        // Do nothing on if there is no extension, eventually falling through to
        // the fast path.
        rt::dcheck!(!slow_environment.is_null());
        slow_environment
    }

    /// Helper function that tries to get the current scope info.
    pub unsafe fn try_get_scope_info(&self) -> OptionalScopeInfoRef {
        let context = self.environment().context();
        match context.opcode() {
            IrOpcodeValue::JSCreateFunctionContext => OptionalScopeInfoRef::from_ref_scope_info_ref(
                create_function_context_parameters_of(context.op()).scope_info(),
            ),
            IrOpcodeValue::JSCreateBlockContext
            | IrOpcodeValue::JSCreateCatchContext
            | IrOpcodeValue::JSCreateWithContext => {
                OptionalScopeInfoRef::from_ref_scope_info_ref(scope_info_of(context.op()))
            }
            IrOpcodeValue::Parameter => {
                let mut scope_info = self.shared_info.scope_info(self.broker());
                if scope_info.has_outer_scope_info() {
                    scope_info = scope_info.outer_scope_info(self.broker());
                }
                OptionalScopeInfoRef::from_ref_scope_info_ref(scope_info)
            }
            _ => OptionalScopeInfoRef::from_nullopt_t(NULLOPT),
        }
    }

    /// Check the context chain for extensions, for lookup fast paths.
    pub unsafe fn check_context_extensions(&self, depth: u32) -> Ptr<BytecodeGraphBuilderEnvironment> {
        let maybe_scope_info = self.try_get_scope_info();
        if !maybe_scope_info.has_value() {
            return self.check_context_extensions_slow_path(depth);
        }
        let mut scope_info = maybe_scope_info.value();
        // We only need to check up to the last-but-one depth, because an eval
        // in the same scope as the variable itself has no way of shadowing it.
        let mut slow_environment: Ptr<BytecodeGraphBuilderEnvironment> = Ptr::null();
        for d in 0..depth {
            if scope_info.has_context_extension_slot()
                && !self.broker().dependencies().depend_on_empty_context_extension(scope_info)
            {
                // Using EmptyContextExtension dependency is not possible for this
                // scope_info, so generate dynamic checks.
                // The extension slot is never a context cell.
                slow_environment =
                    self.check_context_extension_at_depth(slow_environment, d, ContextMode::NoContextCells);
            }
            rt::dcheck!(!!scope_info.has_outer_scope_info() || d + 1 == depth);
            if scope_info.has_outer_scope_info() {
                scope_info = scope_info.outer_scope_info(self.broker());
            }
        }
        // There should have been at least one slow path generated, otherwise we
        // could have already skipped the lookup in the bytecode. The only exception
        // is if we replaced all the dynamic checks with code dependencies.
        // DCHECK_IMPLIES(!v8_flags.empty_context_extension_dep, slow_environment != nullptr);
        slow_environment
    }

    /// Slow path taken when we cannot figure out the current scope info.
    pub unsafe fn check_context_extensions_slow_path(&self, depth: u32) -> Ptr<BytecodeGraphBuilderEnvironment> {
        // Output environment where the context has an extension
        let mut slow_environment: Ptr<BytecodeGraphBuilderEnvironment> = Ptr::null();
        // We only need to check up to the last-but-one depth, because an eval
        // in the same scope as the variable itself has no way of shadowing it.
        for d in 0..depth {
            let has_extension = self.new_node(self.javascript().has_context_extension(d as usize), false);
            self.new_branch(has_extension, BranchHint::None);
            let undefined_extension_env: Ptr<BytecodeGraphBuilderEnvironment> = {
                let _sub_environment = rt::scoped(SubEnvironment::new(self.p()));
                self.new_if_true();
                // We don't know if the context has a context extension. If it doesn't,
                // the context extension offset might contain a context cell and even
                // though this code will not be executed it might still trigger a DCHECK
                // at later phases after context specialization which guards against using
                // load_context_no_cell for contexts having ContextCells.
                slow_environment =
                    self.check_context_extension_at_depth(slow_environment, d, ContextMode::HasContextCells);
                self.environment()
            };
            self.new_if_false();
            self.environment().merge(
                undefined_extension_env,
                self.bytecode_analysis().get_in_liveness_for(self.bytecode_iterator_mut().current_offset()),
            );
            self.mark_as_needing_eager_checkpoint(true);
            // Do nothing on if there is no extension, eventually falling through to
            // the fast path.
        }
        // There should have been at least one slow path generated, otherwise we could
        // have already skipped the lookup in the bytecode.
        rt::dcheck!(!slow_environment.is_null());
        slow_environment
    }

    pub unsafe fn build_lda_lookup_context_slot(&self, context_mode: ContextMode, typeof_mode: TypeofMode) {
        let depth = self.bytecode_iterator_mut().get_unsigned_immediate_operand(2);
        // Check if any context in the depth has an extension.
        let slow_environment = self.check_context_extensions(depth);
        // Fast path, do a context load.
        let slot_index = self.bytecode_iterator_mut().get_context_slot_operand(1);
        let op: Ptr<Operator> = if matches!(context_mode, ContextMode::HasContextCells) {
            self.javascript().load_context(depth as usize, slot_index as usize)
        } else {
            self.javascript().load_context_no_cell(depth as usize, slot_index as usize, false)
        };
        self.environment().bind_accumulator(self.new_node(op, false), FrameStateAttachmentMode::DontAttachFrameState);
        if slow_environment.is_null() {
            // The slow path was fully replaced by a set of compilation dependencies.
            return;
        }
        // Add a merge to the fast environment.
        self.new_merge();
        let fast_environment = self.environment();
        // Slow path, do a runtime load lookup.
        self.set_environment(slow_environment);
        let name = self.jsgraph().constant_no_hole_object_ref(
            self.make_ref_for_constant_pool_operand::<Object, ObjectRef, Handle<Object>, _>(0),
            self.broker(),
        );
        let op = self.javascript().call_runtime(if matches!(typeof_mode, TypeofMode::NotInside) {
            FunctionId::LoadLookupSlot
        } else {
            FunctionId::LoadLookupSlotInsideTypeof
        });
        let value = self.new_node_node_operator(op, name);
        self.environment().bind_accumulator(value, FrameStateAttachmentMode::AttachFrameState);
        fast_environment.merge(
            self.environment(),
            self.bytecode_analysis().get_out_liveness_for(self.bytecode_iterator_mut().current_offset()),
        );
        self.set_environment(fast_environment);
        self.mark_as_needing_eager_checkpoint(true);
    }

    pub unsafe fn visit_lda_lookup_context_slot_no_cell(&self) {
        self.build_lda_lookup_context_slot(ContextMode::NoContextCells, TypeofMode::NotInside);
    }

    pub unsafe fn visit_lda_lookup_context_slot(&self) {
        self.build_lda_lookup_context_slot(ContextMode::HasContextCells, TypeofMode::NotInside);
    }

    pub unsafe fn visit_lda_lookup_context_slot_no_cell_inside_typeof(&self) {
        self.build_lda_lookup_context_slot(ContextMode::NoContextCells, TypeofMode::Inside);
    }

    pub unsafe fn visit_lda_lookup_context_slot_inside_typeof(&self) {
        self.build_lda_lookup_context_slot(ContextMode::HasContextCells, TypeofMode::Inside);
    }

    pub unsafe fn build_lda_lookup_global_slot(&self, typeof_mode: TypeofMode) {
        let depth = self.bytecode_iterator_mut().get_unsigned_immediate_operand(2);
        // Check if any context in the depth has an extension.
        let slow_environment = self.check_context_extensions(depth);
        // Fast path, do a global load.
        self.prepare_eager_checkpoint();
        let name = self.make_ref_for_constant_pool_operand::<Name, NameRef, _, Tagged<Name>>(0);
        let feedback_slot_index = self.bytecode_iterator_mut().get_feedback_slot_operand(1);
        let node = self.build_load_global(name, feedback_slot_index, typeof_mode);
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
        if slow_environment.is_null() {
            // The slow path was fully replaced by a set of compilation dependencies.
            return;
        }
        // Add a merge to the fast environment.
        self.new_merge();
        let fast_environment = self.environment();
        // Slow path, do a runtime load lookup.
        self.set_environment(slow_environment);
        let name = self.jsgraph().constant_no_hole_object_ref(
            self.make_ref_for_constant_pool_operand::<Name, NameRef, _, Tagged<Name>>(0).base.base,
            self.broker(),
        );
        let op = self.javascript().call_runtime(if matches!(typeof_mode, TypeofMode::NotInside) {
            FunctionId::LoadLookupSlot
        } else {
            FunctionId::LoadLookupSlotInsideTypeof
        });
        let value = self.new_node_node_operator(op, name);
        self.environment().bind_accumulator(value, FrameStateAttachmentMode::AttachFrameState);
        fast_environment.merge(
            self.environment(),
            self.bytecode_analysis().get_out_liveness_for(self.bytecode_iterator_mut().current_offset()),
        );
        self.set_environment(fast_environment);
        self.mark_as_needing_eager_checkpoint(true);
    }

    pub unsafe fn visit_lda_lookup_global_slot(&self) { self.build_lda_lookup_global_slot(TypeofMode::NotInside); }

    pub unsafe fn visit_lda_lookup_global_slot_inside_typeof(&self) {
        self.build_lda_lookup_global_slot(TypeofMode::Inside);
    }

    pub unsafe fn visit_sta_lookup_slot(&self) {
        self.prepare_eager_checkpoint();
        let value = self.environment().lookup_accumulator();
        let name = self.jsgraph().constant_no_hole_object_ref(
            self.make_ref_for_constant_pool_operand::<Object, ObjectRef, Handle<Object>, _>(0),
            self.broker(),
        );
        let bytecode_flags = self.bytecode_iterator_mut().get_flag8_operand(1) as i32;
        let language_mode = BitField::<LanguageMode, 0, 1, u8>::decode(bytecode_flags as u8);
        let lookup_hoisting_mode = LookupHoistingMode::from_raw(BitField::<bool, 1, 1, u8>::decode::<
            { BitField::<bool, 1, 1, u8>::MASK_BOOL },
        >(bytecode_flags as u8) as i32);
        rt::dcheck!(!matches!(lookup_hoisting_mode, LookupHoistingMode::LegacySloppy) || is_sloppy(language_mode));
        let op = self.javascript().call_runtime(if is_strict(language_mode) {
            FunctionId::StoreLookupSlot_Strict
        } else if matches!(lookup_hoisting_mode, LookupHoistingMode::LegacySloppy) {
            FunctionId::StoreLookupSlot_SloppyHoisting
        } else {
            FunctionId::StoreLookupSlot_Sloppy
        });
        let store = self.new_node_node_with_node(op, name, value);
        self.environment().bind_accumulator(store, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_get_named_property(&self) {
        self.prepare_eager_checkpoint();
        let object = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let name = self.make_ref_for_constant_pool_operand::<Name, NameRef, _, Tagged<Name>>(1);
        let feedback = self.create_feedback_source_for_operand(2);
        let op = self.javascript().load_named(name, feedback.p());
        let lowering = self.try_build_simplified_load_named(op, feedback.slot);
        if lowering.is_exit() {
            return;
        }
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            self.new_node_node_with_node(op, object, self.feedback_vector_node())
        };
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_get_named_property_from_super(&self) {
        self.prepare_eager_checkpoint();
        let receiver = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let home_object = self.environment().lookup_accumulator();
        let name = self.make_ref_for_constant_pool_operand::<Name, NameRef, _, Tagged<Name>>(1);
        let feedback = self.create_feedback_source_for_operand(2);
        let op = self.javascript().load_named_from_super(name, feedback.p());
        let lowering = self.try_build_simplified_load_named(op, feedback.slot);
        if lowering.is_exit() {
            return;
        }
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            self.new_node_node_with_2_nodes(op, receiver, home_object, self.feedback_vector_node())
        };
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_get_keyed_property(&self) {
        self.prepare_eager_checkpoint();
        let key = self.environment().lookup_accumulator();
        let object = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let feedback = self.create_feedback_source_for_operand(1);
        let op = self.javascript().load_property(feedback.p());
        let lowering = self.try_build_simplified_load_keyed(op, object, key, feedback.slot);
        if lowering.is_exit() {
            return;
        }
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            self.new_node_node_with_2_nodes(op, object, key, self.feedback_vector_node())
        };
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_get_enumerated_keyed_property(&self) {
        // GetEnumeratedKeyedProperty <object> <enum_index> <cache_type> <slot>
        self.prepare_eager_checkpoint();
        let key = self.environment().lookup_accumulator();
        let object = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let feedback = self.create_feedback_source_for_operand(3);
        let op = self.javascript().load_property(feedback.p());
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let node = self.new_node_node_with_2_nodes(op, object, key, self.feedback_vector_node());
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn build_named_store(&self, store_mode: NamedStoreMode) {
        self.prepare_eager_checkpoint();
        let value = self.environment().lookup_accumulator();
        let object = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let name = self.make_ref_for_constant_pool_operand::<Name, NameRef, _, Tagged<Name>>(1);
        let feedback = self.create_feedback_source_for_operand(2);
        let op: Ptr<Operator> = if matches!(store_mode, NamedStoreMode::DefineOwn) {
            self.javascript().define_named_own_property(false, name, feedback.p())
        } else if matches!(store_mode, NamedStoreMode::DefineOwnInLiteral) {
            self.javascript().define_named_own_property(true, name, feedback.p())
        } else {
            rt::dcheck!(matches!(store_mode, NamedStoreMode::Set));
            let language_mode = get_language_mode_from_slot_kind(self.broker().get_feedback_slot_kind(feedback.p()));
            self.javascript().set_named_property(language_mode, name, feedback.p())
        };
        let lowering = self.try_build_simplified_store_named(op, object, value, feedback.slot);
        if lowering.is_exit() {
            return;
        }
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            self.new_node_node_with_2_nodes(op, object, value, self.feedback_vector_node())
        };
        self.environment().record_after_state(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_get_private_field(&self) {
        self.prepare_eager_checkpoint();
        let lda = self.javascript().load_context_no_cell(
            self.bytecode_iterator_mut().get_unsigned_immediate_operand(2) as usize,
            self.bytecode_iterator_mut().get_context_slot_operand(1) as usize,
            true,
        );
        let key = self.new_node(lda, false);
        let context = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        NodeProperties::replace_context_input(key, context);
        let object = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(3));
        let feedback = self.create_feedback_source_for_operand(4);
        let op = self.javascript().load_property(feedback.p());
        let lowering = self.try_build_simplified_load_keyed(op, object, key, feedback.slot);
        if lowering.is_exit() {
            return;
        }
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            self.new_node_node_with_2_nodes(op, object, key, self.feedback_vector_node())
        };
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_set_private_field(&self) {
        self.prepare_eager_checkpoint();
        let value = self.environment().lookup_accumulator();
        let context = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let lda = self.javascript().load_context_no_cell(
            self.bytecode_iterator_mut().get_unsigned_immediate_operand(2) as usize,
            self.bytecode_iterator_mut().get_context_slot_operand(1) as usize,
            true,
        );
        let key = self.new_node(lda, false);
        NodeProperties::replace_context_input(key, context);
        let object = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(3));
        let source = self.create_feedback_source_for_operand(4);
        let language_mode = get_language_mode_from_slot_kind(self.broker().get_feedback_slot_kind(source.p()));
        let op = self.javascript().set_keyed_property(language_mode, source.p());
        let lowering = self.try_build_simplified_store_keyed(op, object, key, value, source.slot);
        if lowering.is_exit() {
            return;
        }
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            self.new_node_node_with_3_nodes(op, object, key, value, self.feedback_vector_node())
        };
        self.environment().record_after_state(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_set_prototype_properties(&self) {
        // visit_set_prototype_properties <name_index>
        let acc = self.environment().lookup_accumulator();
        let constant_properties = self.make_ref_for_constant_pool_operand::<ObjectBoilerplateDescription, ObjectBoilerplateDescriptionRef, _, Tagged<ObjectBoilerplateDescription>>(0);
        let source = self.create_feedback_source_for_operand(1);
        let op = self.javascript().set_prototype_properties(constant_properties, source);
        let node = self.new_node_node_operator(op, acc);
        self.environment().record_after_state(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_set_named_property(&self) { self.build_named_store(NamedStoreMode::Set); }

    pub unsafe fn visit_define_named_own_property(&self) { self.build_named_store(NamedStoreMode::DefineOwn); }

    pub unsafe fn visit_define_named_own_property_in_literal(&self) {
        self.build_named_store(NamedStoreMode::DefineOwnInLiteral);
    }

    pub unsafe fn visit_set_keyed_property(&self) {
        self.prepare_eager_checkpoint();
        let value = self.environment().lookup_accumulator();
        let object = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let key = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(1));
        let source = self.create_feedback_source_for_operand(2);
        let language_mode = get_language_mode_from_slot_kind(self.broker().get_feedback_slot_kind(source.p()));
        let op = self.javascript().set_keyed_property(language_mode, source.p());
        let lowering = self.try_build_simplified_store_keyed(op, object, key, value, source.slot);
        if lowering.is_exit() {
            return;
        }
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            self.new_node_node_with_3_nodes(op, object, key, value, self.feedback_vector_node())
        };
        self.environment().record_after_state(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_define_keyed_own_property(&self) {
        self.prepare_eager_checkpoint();
        let value = self.environment().lookup_accumulator();
        let object = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let key = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(1));
        let flags = self.bytecode_iterator_mut().get_flag8_operand(2) as i32;
        let source = self.create_feedback_source_for_operand(3);
        let language_mode = get_language_mode_from_slot_kind(self.broker().get_feedback_slot_kind(source.p()));
        let op = self.javascript().define_keyed_own_property(language_mode, source.p());
        let lowering = self.try_build_simplified_store_keyed(op, object, key, value, source.slot);
        if lowering.is_exit() {
            return;
        }
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            // DCHECK(!lowering.changed());
            // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
            self.new_node_node_with_4_nodes(
                op,
                object,
                key,
                value,
                self.jsgraph().constant_no_hole(flags as f64),
                self.feedback_vector_node(),
            )
        };
        self.environment().record_after_state(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_lda_module_variable(&self) {
        let cell_index = self.bytecode_iterator_mut().get_immediate_operand(0);
        let depth = self.bytecode_iterator_mut().get_unsigned_immediate_operand(1);
        let module = self.new_node(
            self.javascript().load_context_no_cell(depth as usize, ContextField::EXTENSION_INDEX as usize, true),
            false,
        );
        let value = self.new_node_node_operator(self.javascript().load_module(cell_index), module);
        self.environment().bind_accumulator(value, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_sta_module_variable(&self) {
        let cell_index = self.bytecode_iterator_mut().get_immediate_operand(0);
        let depth = self.bytecode_iterator_mut().get_unsigned_immediate_operand(1);
        let module = self.new_node(
            self.javascript().load_context_no_cell(depth as usize, ContextField::EXTENSION_INDEX as usize, true),
            false,
        );
        let value = self.environment().lookup_accumulator();
        self.new_node_node_with_node(self.javascript().store_module(cell_index), module, value);
    }

    pub unsafe fn visit_push_context(&self) {
        let new_context = self.environment().lookup_accumulator();
        self.environment().bind_register(
            self.bytecode_iterator_mut().get_register_operand(0),
            self.environment().context(),
            FrameStateAttachmentMode::DontAttachFrameState,
        );
        self.environment().set_context(new_context);
    }

    pub unsafe fn visit_pop_context(&self) {
        let context = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        self.environment().set_context(context);
    }

    pub unsafe fn visit_create_closure(&self) {
        let shared_info = self.make_ref_for_constant_pool_operand::<SharedFunctionInfo, SharedFunctionInfoRef, _, Tagged<SharedFunctionInfo>>(0);
        let op = self.javascript().create_closure(shared_info);
        let closure = self.new_node_node_operator(
            op,
            self.build_load_feedback_cell(self.bytecode_iterator_mut().get_feedback_slot_operand(1) as i32),
        );
        self.environment().bind_accumulator(closure, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_create_block_context(&self) {
        let scope_info = self.make_ref_for_constant_pool_operand::<ScopeInfo, ScopeInfoRef, _, Tagged<ScopeInfo>>(0);
        let op = self.javascript().create_block_context(scope_info);
        let context = self.new_node(op, false);
        self.environment().bind_accumulator(context, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_create_function_context(&self) {
        let scope_info = self.make_ref_for_constant_pool_operand::<ScopeInfo, ScopeInfoRef, _, Tagged<ScopeInfo>>(0);
        let slots = self.bytecode_iterator_mut().get_unsigned_immediate_operand(1);
        let op = self.javascript().create_function_context(scope_info, slots as i32, ScopeType::FUNCTION_SCOPE);
        let context = self.new_node(op, false);
        self.environment().bind_accumulator(context, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_create_function_context_with_cells(&self) { self.visit_create_function_context(); }

    pub unsafe fn visit_create_eval_context(&self) {
        let scope_info = self.make_ref_for_constant_pool_operand::<ScopeInfo, ScopeInfoRef, _, Tagged<ScopeInfo>>(0);
        let slots = self.bytecode_iterator_mut().get_unsigned_immediate_operand(1);
        let op = self.javascript().create_function_context(scope_info, slots as i32, ScopeType::EVAL_SCOPE);
        let context = self.new_node(op, false);
        self.environment().bind_accumulator(context, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_create_catch_context(&self) {
        let reg = self.bytecode_iterator_mut().get_register_operand(0);
        let exception = self.environment().lookup_register(reg);
        let scope_info = self.make_ref_for_constant_pool_operand::<ScopeInfo, ScopeInfoRef, _, Tagged<ScopeInfo>>(1);
        let op = self.javascript().create_catch_context(scope_info);
        let context = self.new_node_node_operator(op, exception);
        self.environment().bind_accumulator(context, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_create_with_context(&self) {
        let object = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let scope_info = self.make_ref_for_constant_pool_operand::<ScopeInfo, ScopeInfoRef, _, Tagged<ScopeInfo>>(1);
        let op = self.javascript().create_with_context(scope_info);
        let context = self.new_node_node_operator(op, object);
        self.environment().bind_accumulator(context, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn build_create_arguments(&self, type_: CreateArgumentsType) {
        let op = self.javascript().create_arguments(type_);
        let object = self.new_node_node_operator(op, self.get_function_closure());
        self.environment().bind_accumulator(object, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_create_mapped_arguments(&self) {
        self.build_create_arguments(CreateArgumentsType::MappedArguments);
    }

    pub unsafe fn visit_create_unmapped_arguments(&self) {
        self.build_create_arguments(CreateArgumentsType::UnmappedArguments);
    }

    pub unsafe fn visit_create_rest_parameter(&self) {
        self.build_create_arguments(CreateArgumentsType::RestParameter);
    }

    pub unsafe fn visit_create_regexp_literal(&self) {
        let constant_pattern = self.make_ref_for_constant_pool_operand::<String, StringRef, _, Tagged<String>>(0);
        let pair = self.create_feedback_source_for_operand(1);
        let literal_flags = self.bytecode_iterator_mut().get_flag16_operand(2) as i32;
        let op = self.javascript().create_literal_regexp(constant_pattern, pair.p(), literal_flags);
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let literal = self.new_node_node_operator(op, self.feedback_vector_node());
        self.environment().bind_accumulator(literal, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_create_array_literal(&self) {
        let array_boilerplate_description = self.make_ref_for_constant_pool_operand::<ArrayBoilerplateDescription, ArrayBoilerplateDescriptionRef, _, Tagged<ArrayBoilerplateDescription>>(0);
        let pair = self.create_feedback_source_for_operand(1);
        let bytecode_flags = self.bytecode_iterator_mut().get_flag8_operand(2) as i32;
        let mut literal_flags = BitField::<i32, 0, 5, u8>::decode(bytecode_flags as u8);
        // Disable allocation site tracking. Only unoptimized code will collect
        // feedback about allocation site. Once the code is optimized we expect the
        // data to converge. So, we disable allocation site tracking in optimized
        // code. We can revisit this when we have data to the contrary.
        literal_flags |= AggregateLiteralFlags::DisableAllocationSiteTracking as i32;
        let number_of_elements = array_boilerplate_description.constants_elements_length();
        rt::dcheck!(number_of_elements <= MAX_INT as u32);
        let op = self.javascript().create_literal_array(
            array_boilerplate_description,
            pair.p(),
            literal_flags,
            number_of_elements as i32,
        );
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let literal = self.new_node_node_operator(op, self.feedback_vector_node());
        self.environment().bind_accumulator(literal, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_create_empty_array_literal(&self) {
        let pair = self.create_feedback_source_for_operand(0);
        let op = self.javascript().create_empty_literal_array(pair.p());
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let literal = self.new_node_node_operator(op, self.feedback_vector_node());
        self.environment().bind_accumulator(literal, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_create_array_from_iterable(&self) {
        let iterable = self.new_node_node_operator(
            self.javascript().create_array_from_iterable(),
            self.environment().lookup_accumulator(),
        );
        self.environment().bind_accumulator(iterable, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_array_destructure(&self) { unreachable!() }

    pub unsafe fn visit_create_object_literal(&self) {
        let constant_properties = self.make_ref_for_constant_pool_operand::<ObjectBoilerplateDescription, ObjectBoilerplateDescriptionRef, _, Tagged<ObjectBoilerplateDescription>>(0);
        let pair = self.create_feedback_source_for_operand(1);
        let bytecode_flags = self.bytecode_iterator_mut().get_flag8_operand(2) as i32;
        let literal_flags = BitField::<i32, 0, 5, u8>::decode(bytecode_flags as u8);
        let number_of_properties = constant_properties.boilerplate_properties_count();
        let op =
            self.javascript().create_literal_object(constant_properties, pair.p(), literal_flags, number_of_properties);
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let literal = self.new_node_node_operator(op, self.feedback_vector_node());
        self.environment().bind_accumulator(literal, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_create_empty_object_literal(&self) {
        let literal = self.new_node(self.javascript().create_empty_literal_object(), false);
        self.environment().bind_accumulator(literal, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_clone_object(&self) {
        self.prepare_eager_checkpoint();
        let source = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let flags = self.bytecode_iterator_mut().get_flag8_operand(1) as i32;
        let slot = self.bytecode_iterator_mut().get_feedback_slot_operand(2) as i32;
        let op = self.javascript().clone_object(Ptr::to(&mut self.create_feedback_source(slot)), flags);
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let value = self.new_node_node_with_node(op, source, self.feedback_vector_node());
        self.environment().bind_accumulator(value, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_get_template_object(&self) {
        let source = self.create_feedback_source_for_operand(1);
        let description = self.make_ref_for_constant_pool_operand::<TemplateObjectDescription, TemplateObjectDescriptionRef, _, Tagged<TemplateObjectDescription>>(0);
        let op = self.javascript().get_template_object(description, self.shared_info(), source.p());
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let template_object = self.new_node_node_operator(op, self.feedback_vector_node());
        self.environment().bind_accumulator(template_object, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn get_call_arguments_from_registers(
        &self,
        callee: Ptr<Node>,
        receiver: Ptr<Node>,
        first_arg: Register,
        arg_count: i32,
    ) -> Ptr<Ptr<Node>> {
        let arity = JSCallOrConstructNode::arity_for_argc(arg_count);
        let all = self.local_zone().allocate_array::<Ptr<Node>>(arity as usize);
        let mut cursor: i32 = 0;
        let v = cursor;
        cursor = v.wrapping_add(1);
        *all.offset(v as isize).m() = callee;
        let v_2 = cursor;
        cursor = v_2.wrapping_add(1);
        *all.offset(v_2 as isize).m() = receiver;
        // The function arguments are in consecutive registers.
        let arg_base = first_arg.index();
        for i in 0..arg_count {
            *all.offset({
                let v_3 = cursor;
                cursor = v_3.wrapping_add(1);
                v_3
            } as isize)
                .m() = self.environment().lookup_register(Register::new(arg_base.wrapping_add(i)));
        }
        let v_3 = cursor;
        cursor = v_3.wrapping_add(1);
        *all.offset(v_3 as isize).m() = self.feedback_vector_node();
        rt::dcheck!(cursor == arity);
        all
    }

    pub unsafe fn build_call_ptr(
        &self,
        receiver_mode: ConvertReceiverMode,
        args: Ptr<Ptr<Node>>,
        arg_count: usize,
        feedback: FeedbackSource,
    ) {
        // DCHECK_EQ(interpreter::Bytecodes::GetReceiverMode(bytecode_iterator().current_bytecode()), receiver_mode);
        self.prepare_eager_checkpoint();
        let frequency = self.compute_call_frequency(feedback);
        let speculation_mode = self.get_speculation_mode(feedback);
        let call_feedback_relation = self.compute_call_feedback_relation(feedback);
        let op = self.javascript().call(
            arg_count,
            frequency.p(),
            feedback.p(),
            receiver_mode,
            speculation_mode,
            call_feedback_relation,
        );
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let node = self.make_node(op, arg_count as i32, args, false);
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn process_call_var_args(
        &self,
        receiver_mode: ConvertReceiverMode,
        callee: Ptr<Node>,
        first_reg: Register,
        arg_count: i32,
    ) -> Ptr<Ptr<Node>> {
        rt::dcheck!(arg_count >= 0);
        let receiver_node: Ptr<Node>;
        let first_arg: Register;
        if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            // The receiver is implicit (and undefined), the arguments are in
            // consecutive registers.
            receiver_node = self.jsgraph().undefined_constant().to_node_ptr();
            first_arg = first_reg;
        } else {
            // The receiver is the first register, followed by the arguments in the
            // consecutive registers.
            receiver_node = self.environment().lookup_register(first_reg);
            first_arg = Register::new(first_reg.index().wrapping_add(1));
        }
        let call_args = self.get_call_arguments_from_registers(callee, receiver_node, first_arg, arg_count);
        call_args
    }

    pub unsafe fn build_call_var_args(&self, receiver_mode: ConvertReceiverMode) {
        // DCHECK_EQ(interpreter::Bytecodes::GetReceiverMode(bytecode_iterator().current_bytecode()), receiver_mode);
        let callee = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let first_reg = self.bytecode_iterator_mut().get_register_operand(1);
        let reg_count = self.bytecode_iterator_mut().get_register_count_operand(2) as usize;
        let feedback = self.create_feedback_source_for_operand(3);
        let arg_count: i32 = if matches!(receiver_mode, ConvertReceiverMode::NullOrUndefined) {
            reg_count as i32
        } else {
            (reg_count as i32).wrapping_sub(1)
        };
        let call_args = self.process_call_var_args(receiver_mode, callee, first_reg, arg_count);
        self.build_call_ptr(
            receiver_mode,
            call_args,
            JSCallOrConstructNode::arity_for_argc(arg_count) as usize,
            feedback,
        );
    }

    pub unsafe fn visit_call_any_receiver(&self) { self.build_call_var_args(ConvertReceiverMode::Any); }

    pub unsafe fn visit_call_property(&self) { self.build_call_var_args(ConvertReceiverMode::NotNullOrUndefined); }

    pub unsafe fn visit_call_property0(&self) {
        let callee = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let receiver = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(1));
        let feedback = self.create_feedback_source_for_operand(2);
        self.build_call(
            ConvertReceiverMode::NotNullOrUndefined,
            initializer_list::of(&[callee, receiver, self.feedback_vector_node()]),
            feedback,
        );
    }

    pub unsafe fn visit_call_property1(&self) {
        let callee = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let receiver = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(1));
        let arg0 = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(2));
        let feedback = self.create_feedback_source_for_operand(3);
        self.build_call(
            ConvertReceiverMode::NotNullOrUndefined,
            initializer_list::of(&[callee, receiver, arg0, self.feedback_vector_node()]),
            feedback,
        );
    }

    pub unsafe fn visit_call_property2(&self) {
        let callee = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let receiver = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(1));
        let arg0 = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(2));
        let arg1 = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(3));
        let feedback = self.create_feedback_source_for_operand(4);
        self.build_call(
            ConvertReceiverMode::NotNullOrUndefined,
            initializer_list::of(&[callee, receiver, arg0, arg1, self.feedback_vector_node()]),
            feedback,
        );
    }

    pub unsafe fn visit_call_undefined_receiver(&self) {
        self.build_call_var_args(ConvertReceiverMode::NullOrUndefined);
    }

    pub unsafe fn visit_call_undefined_receiver0(&self) {
        let callee = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let receiver = self.jsgraph().undefined_constant().to_node_ptr();
        let feedback = self.create_feedback_source_for_operand(1);
        self.build_call(
            ConvertReceiverMode::NullOrUndefined,
            initializer_list::of(&[callee, receiver, self.feedback_vector_node()]),
            feedback,
        );
    }

    pub unsafe fn visit_call_undefined_receiver1(&self) {
        let callee = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let receiver = self.jsgraph().undefined_constant().to_node_ptr();
        let arg0 = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(1));
        let feedback = self.create_feedback_source_for_operand(2);
        self.build_call(
            ConvertReceiverMode::NullOrUndefined,
            initializer_list::of(&[callee, receiver, arg0, self.feedback_vector_node()]),
            feedback,
        );
    }

    pub unsafe fn visit_call_undefined_receiver2(&self) {
        let callee = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let receiver = self.jsgraph().undefined_constant().to_node_ptr();
        let arg0 = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(1));
        let arg1 = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(2));
        let feedback = self.create_feedback_source_for_operand(3);
        self.build_call(
            ConvertReceiverMode::NullOrUndefined,
            initializer_list::of(&[callee, receiver, arg0, arg1, self.feedback_vector_node()]),
            feedback,
        );
    }

    pub unsafe fn visit_call_with_spread(&self) {
        self.prepare_eager_checkpoint();
        let callee = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let receiver = self.bytecode_iterator_mut().get_register_operand(1);
        let receiver_node = self.environment().lookup_register(receiver);
        let reg_count = self.bytecode_iterator_mut().get_register_count_operand(2) as usize;
        let first_arg = Register::new(receiver.index().wrapping_add(1));
        let arg_count = (reg_count as i32).wrapping_sub(1);
        let args = self.get_call_arguments_from_registers(callee, receiver_node, first_arg, arg_count);
        let feedback = self.create_feedback_source_for_operand(3);
        let frequency = self.compute_call_frequency(feedback);
        let speculation_mode = self.get_speculation_mode(feedback);
        let op = self.javascript().call_with_spread(
            JSCallOrConstructNode::arity_for_argc(arg_count) as u32,
            frequency.p(),
            feedback.p(),
            speculation_mode,
            CallFeedbackRelation::Target,
        );
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let node = self.make_node(op, JSCallOrConstructNode::arity_for_argc(arg_count), args, false);
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_call_js_runtime(&self) {
        self.prepare_eager_checkpoint();
        let callee = self
            .build_load_native_context_field(self.bytecode_iterator_mut().get_native_context_index_operand(0) as i32);
        let first_reg = self.bytecode_iterator_mut().get_register_operand(1);
        let reg_count = self.bytecode_iterator_mut().get_register_count_operand(2) as usize;
        let arg_count = reg_count as i32;
        let arity = JSCallOrConstructNode::arity_for_argc(arg_count);
        let call = self.javascript().call(
            arity as usize,
            Ptr::to(&mut CallFrequency::new()),
            Ptr::to(&mut FeedbackSource::new()),
            ConvertReceiverMode::Any,
            SpeculationMode::DisallowSpeculation,
            CallFeedbackRelation::Unrelated,
        );
        let call_args = self.process_call_var_args(ConvertReceiverMode::NullOrUndefined, callee, first_reg, arg_count);
        let value = self.make_node(call, arity, call_args, false);
        self.environment().bind_accumulator(value, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn process_call_runtime_arguments(
        &self,
        call_runtime_op: Ptr<Operator>,
        receiver: Register,
        reg_count: usize,
    ) -> Ptr<Node> {
        let arg_count = reg_count as i32;
        // arity is args.
        let arity = arg_count;
        let all = self.local_zone().allocate_array::<Ptr<Node>>(arity as usize);
        let first_arg_index = receiver.index();
        for i in 0..reg_count as i32 {
            *all.offset(i as isize).m() =
                self.environment().lookup_register(Register::new(first_arg_index.wrapping_add(i)));
        }
        let value = self.make_node(call_runtime_op, arity, all, false);
        value
    }

    pub unsafe fn visit_call_runtime(&self) {
        self.prepare_eager_checkpoint();
        let function_id = self.bytecode_iterator_mut().get_runtime_id_operand(0);
        let receiver = self.bytecode_iterator_mut().get_register_operand(1);
        let reg_count = self.bytecode_iterator_mut().get_register_count_operand(2) as usize;
        // Handle %ObserveNode here (rather than in JSIntrinsicLowering) to observe
        // the node as early as possible.
        if matches!(function_id, FunctionId::ObserveNode) {
            rt::dcheck!(1 == reg_count);
            let value = self.environment().lookup_register(receiver);
            self.observe_node_info.start_observing(value);
            self.environment().bind_accumulator(value, FrameStateAttachmentMode::DontAttachFrameState);
        } else {
            // Create node to perform the runtime call.
            let call = self.javascript().call_runtime_with_arity(
                function_id,
                reg_count,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            );
            let value = self.process_call_runtime_arguments(call, receiver, reg_count);
            self.environment().bind_accumulator(value, FrameStateAttachmentMode::AttachFrameState);
            // Connect to the end if {function_id} is non-returning.
            if Runtime::is_non_returning(function_id) {
                // TODO(7099): Investigate if we need loop_exit node here.
                let control = self.new_node(self.common().throw(), false);
                self.merge_control_to_leave_function(control);
            }
        }
    }

    pub unsafe fn visit_call_runtime_for_pair(&self) {
        self.prepare_eager_checkpoint();
        let function_id = self.bytecode_iterator_mut().get_runtime_id_operand(0);
        let receiver = self.bytecode_iterator_mut().get_register_operand(1);
        let reg_count = self.bytecode_iterator_mut().get_register_count_operand(2) as usize;
        let first_return = self.bytecode_iterator_mut().get_register_operand(3);
        // Create node to perform the runtime call.
        let call = self.javascript().call_runtime_with_arity(
            function_id,
            reg_count,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        );
        let return_pair = self.process_call_runtime_arguments(call, receiver, reg_count);
        self.environment().bind_registers_to_projections(
            first_return,
            return_pair,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn get_construct_arguments_from_register(
        &self,
        target: Ptr<Node>,
        new_target: Ptr<Node>,
        first_arg: Register,
        arg_count: i32,
    ) -> Ptr<Ptr<Node>> {
        let arity = JSCallOrConstructNode::arity_for_argc(arg_count);
        let all = self.local_zone().allocate_array::<Ptr<Node>>(arity as usize);
        let mut cursor: i32 = 0;
        let v = cursor;
        cursor = v.wrapping_add(1);
        *all.offset(v as isize).m() = target;
        let v_2 = cursor;
        cursor = v_2.wrapping_add(1);
        *all.offset(v_2 as isize).m() = new_target;
        // The function arguments are in consecutive registers.
        let arg_base = first_arg.index();
        for i in 0..arg_count {
            *all.offset({
                let v_3 = cursor;
                cursor = v_3.wrapping_add(1);
                v_3
            } as isize)
                .m() = self.environment().lookup_register(Register::new(arg_base.wrapping_add(i)));
        }
        let v_3 = cursor;
        cursor = v_3.wrapping_add(1);
        *all.offset(v_3 as isize).m() = self.feedback_vector_node();
        rt::dcheck!(cursor == arity);
        all
    }

    pub unsafe fn visit_construct(&self) {
        self.prepare_eager_checkpoint();
        let callee_reg = self.bytecode_iterator_mut().get_register_operand(0);
        let first_reg = self.bytecode_iterator_mut().get_register_operand(1);
        let reg_count = self.bytecode_iterator_mut().get_register_count_operand(2) as usize;
        let feedback = self.create_feedback_source_for_operand(3);
        let new_target = self.environment().lookup_accumulator();
        let callee = self.environment().lookup_register(callee_reg);
        let frequency = self.compute_call_frequency(feedback);
        let arg_count = reg_count as u32;
        let arity = JSCallOrConstructNode::arity_for_argc(arg_count as i32) as u32;
        let op = self.javascript().construct_u32(arity, frequency.p(), feedback.p());
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let args = self.get_construct_arguments_from_register(callee, new_target, first_reg, arg_count as i32);
        let lowering = self.try_build_simplified_construct(op, args, arg_count as i32, feedback.slot);
        if lowering.is_exit() {
            return;
        }
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            self.make_node(op, arity as i32, args, false)
        };
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_construct_with_spread(&self) {
        self.prepare_eager_checkpoint();
        let callee_reg = self.bytecode_iterator_mut().get_register_operand(0);
        let first_reg = self.bytecode_iterator_mut().get_register_operand(1);
        let reg_count = self.bytecode_iterator_mut().get_register_count_operand(2) as usize;
        let feedback = self.create_feedback_source_for_operand(3);
        let new_target = self.environment().lookup_accumulator();
        let callee = self.environment().lookup_register(callee_reg);
        let frequency = self.compute_call_frequency(feedback);
        let arg_count = reg_count as u32;
        let arity = JSCallOrConstructNode::arity_for_argc(arg_count as i32) as u32;
        let op = self.javascript().construct_with_spread(arity, frequency.p(), feedback.p());
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let args = self.get_construct_arguments_from_register(callee, new_target, first_reg, arg_count as i32);
        let lowering = self.try_build_simplified_construct(op, args, arg_count as i32, feedback.slot);
        if lowering.is_exit() {
            return;
        }
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            self.make_node(op, arity as i32, args, false)
        };
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_construct_forward_all_args(&self) {
        self.prepare_eager_checkpoint();
        let callee_reg = self.bytecode_iterator_mut().get_register_operand(0);
        let feedback = self.create_feedback_source_for_operand(1);
        let new_target = self.environment().lookup_accumulator();
        let callee = self.environment().lookup_register(callee_reg);
        let frequency = self.compute_call_frequency(feedback);
        // Use 0 as a fake argument count.
        //
        // This op will be later reduced to either a builtin call (in the case of not
        // being inlined) or a normal JSConstruct with the inlined arguments
        // forwarded.
        let arg_count: i32 = 0;
        let arity: i32 = 3;
        let construct_args = self.local_zone().allocate_array::<Ptr<Node>>(arity as usize);
        // DCHECK_LT(JSConstructForwardAllArgsNode::new_target_index(), arity);
        let mut cursor: i32 = 0;
        let v = cursor;
        cursor = v.wrapping_add(1);
        *construct_args.offset(v as isize).m() = callee;
        let v_2 = cursor;
        cursor = v_2.wrapping_add(1);
        *construct_args.offset(v_2 as isize).m() = new_target;
        let v_3 = cursor;
        cursor = v_3.wrapping_add(1);
        *construct_args.offset(v_3 as isize).m() = self.feedback_vector_node();
        let op = self.javascript().construct_forward_all_args(frequency.p(), feedback.p());
        let lowering = self.try_build_simplified_construct(op, construct_args, arg_count, feedback.slot);
        if lowering.is_exit() {
            return;
        }
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            self.make_node(op, arity, construct_args, false)
        };
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_invoke_intrinsic(&self) {
        self.prepare_eager_checkpoint();
        let function_id = self.bytecode_iterator_mut().get_intrinsic_id_operand(0);
        let receiver = self.bytecode_iterator_mut().get_register_operand(1);
        let reg_count = self.bytecode_iterator_mut().get_register_count_operand(2) as usize;
        // Create node to perform the runtime call. Turbofan will take care of the
        // lowering.
        let call = self.javascript().call_runtime_with_arity(
            function_id,
            reg_count,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        );
        let value = self.process_call_runtime_arguments(call, receiver, reg_count);
        self.environment().bind_accumulator(value, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_throw(&self) {
        self.build_loop_exits_for_function_exit(
            self.bytecode_analysis().get_in_liveness_for(self.bytecode_iterator_mut().current_offset()),
        );
        let value = self.environment().lookup_accumulator();
        let call = self.new_node_node_operator(self.javascript().call_runtime(FunctionId::Throw), value);
        self.environment().bind_accumulator(call, FrameStateAttachmentMode::AttachFrameState);
        let control = self.new_node(self.common().throw(), false);
        self.merge_control_to_leave_function(control);
    }

    pub unsafe fn visit_abort(&self) {
        self.build_loop_exits_for_function_exit(
            self.bytecode_analysis().get_in_liveness_for(self.bytecode_iterator_mut().current_offset()),
        );
        let reason = self.bytecode_iterator_mut().get_abort_reason_operand(0);
        self.new_node(self.simplified().runtime_abort(reason), false);
        let control = self.new_node(self.common().throw(), false);
        self.merge_control_to_leave_function(control);
    }

    pub unsafe fn visit_re_throw(&self) {
        self.build_loop_exits_for_function_exit(
            self.bytecode_analysis().get_in_liveness_for(self.bytecode_iterator_mut().current_offset()),
        );
        let value = self.environment().lookup_accumulator();
        let rethrow = self.new_node_node_operator(self.javascript().call_runtime(FunctionId::ReThrow), value);
        self.environment().record_after_state(rethrow, FrameStateAttachmentMode::AttachFrameState);
        let control = self.new_node(self.common().throw(), false);
        self.merge_control_to_leave_function(control);
    }

    pub unsafe fn build_hole_check_and_throw(&self, condition: Ptr<Node>, runtime_id: FunctionId, name: Ptr<Node>) {
        let accumulator = self.environment().lookup_accumulator();
        self.new_branch(condition, BranchHint::False);
        {
            let _sub_environment = rt::scoped(SubEnvironment::new(self.p()));
            self.new_if_true();
            self.build_loop_exits_for_function_exit(
                self.bytecode_analysis().get_in_liveness_for(self.bytecode_iterator_mut().current_offset()),
            );
            let op = self.javascript().call_runtime(runtime_id);
            let node: Ptr<Node> = if matches!(runtime_id, FunctionId::ThrowAccessedUninitializedVariable) {
                self.new_node_node_operator(op, name)
            } else {
                self.new_node(op, false)
            };
            self.environment().record_after_state(node, FrameStateAttachmentMode::AttachFrameState);
            let control = self.new_node(self.common().throw(), false);
            self.merge_control_to_leave_function(control);
        }
        self.new_if_false();
        self.environment().bind_accumulator(accumulator, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_throw_reference_error_if_tdz_hole(&self) {
        let accumulator = self.environment().lookup_accumulator();
        let check_for_hole =
            self.new_node_node(self.simplified().reference_equal(), accumulator, self.jsgraph().tdz_hole_constant());
        let name = self.jsgraph().constant_no_hole_object_ref(
            self.make_ref_for_constant_pool_operand::<Object, ObjectRef, Handle<Object>, _>(0),
            self.broker(),
        );
        self.build_hole_check_and_throw(check_for_hole, FunctionId::ThrowAccessedUninitializedVariable, name);
    }

    pub unsafe fn visit_throw_super_not_called_if_tdz_hole(&self) {
        let accumulator = self.environment().lookup_accumulator();
        let check_for_hole =
            self.new_node_node(self.simplified().reference_equal(), accumulator, self.jsgraph().tdz_hole_constant());
        self.build_hole_check_and_throw(check_for_hole, FunctionId::ThrowSuperNotCalled, Ptr::null());
    }

    pub unsafe fn visit_throw_super_already_called_if_not_tdz_hole(&self) {
        let accumulator = self.environment().lookup_accumulator();
        let check_for_hole =
            self.new_node_node(self.simplified().reference_equal(), accumulator, self.jsgraph().tdz_hole_constant());
        let check_for_not_hole = self.new_node_node_operator(self.simplified().boolean_not(), check_for_hole);
        self.build_hole_check_and_throw(check_for_not_hole, FunctionId::ThrowSuperAlreadyCalledError, Ptr::null());
    }

    pub unsafe fn visit_throw_if_not_super_constructor(&self) {
        let mut constructor = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let check_is_constructor = self.new_node_node_operator(self.simplified().object_is_constructor(), constructor);
        self.new_branch(check_is_constructor, BranchHint::True);
        {
            let _sub_environment = rt::scoped(SubEnvironment::new(self.p()));
            self.new_if_false();
            self.build_loop_exits_for_function_exit(
                self.bytecode_analysis().get_in_liveness_for(self.bytecode_iterator_mut().current_offset()),
            );
            let node = self.new_node_node_with_node(
                self.javascript().call_runtime(FunctionId::ThrowNotSuperConstructor),
                constructor,
                self.get_function_closure(),
            );
            self.environment().record_after_state(node, FrameStateAttachmentMode::AttachFrameState);
            let control = self.new_node(self.common().throw(), false);
            self.merge_control_to_leave_function(control);
        }
        self.new_if_true();
        constructor = self.new_node_node_operator(self.common().type_guard(Type::callable()), constructor);
        self.environment().bind_register(
            self.bytecode_iterator_mut().get_register_operand(0),
            constructor,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn build_unary_op_with_embedded_feedback(&self, op: Ptr<Operator>) {
        // DCHECK(JSOperator::IsUnaryWithEmbeddedFeedback(op->opcode()));
        self.prepare_eager_checkpoint();
        let operand = self.environment().lookup_accumulator();
        let lowering = self.try_build_simplified_unary_op(op, operand);
        if lowering.is_exit() {
            return;
        }
        let node: Ptr<Node> =
            if lowering.is_side_effect_free() { lowering.value() } else { self.new_node_node_operator(op, operand) };
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn build_binary_op_with_embedded_feedback(&self, op: Ptr<Operator>) {
        // DCHECK(JSOperator::IsBinaryWithEmbeddedFeedback(op->opcode()));
        self.prepare_eager_checkpoint();
        let left = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let right = self.environment().lookup_accumulator();
        let lowering = self.try_build_simplified_binary_op(op, left, right);
        if lowering.is_exit() {
            return;
        }
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            self.new_node_node_with_node(op, left, right)
        };
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    /// Helper function to create for-in mode from the recorded type feedback.
    pub unsafe fn get_for_in_mode(&self, slot: FeedbackSlot) -> ForInMode {
        rt::local!(source = FeedbackSource::construct_feedback_vector_ref(self.feedback_vector(), slot));
        match self.broker().get_feedback_for_for_in(source) {
            ForInHint::None | ForInHint::EnumCacheKeysAndIndices => ForInMode::UseEnumCacheKeysAndIndices,
            ForInHint::EnumCacheKeys => ForInMode::UseEnumCacheKeys,
            ForInHint::Any => ForInMode::Generic,
        }
    }

    /// Helper function to compute call frequency from the recorded type
    /// feedback. Returns unknown if invocation count is unknown. Returns 0 if
    /// feedback is insufficient.
    pub unsafe fn compute_call_frequency(&self, source: FeedbackSource) -> CallFrequency {
        if self.invocation_frequency.is_unknown() {
            return CallFrequency::new();
        }
        let feedback = self.broker().get_feedback_for_call(source.p());
        let mut feedback_frequency: f32 = if feedback.is_insufficient() { 0.0 } else { feedback.as_call().frequency() };
        if self.bytecode_analysis().is_in_or_behind_loop(self.bytecode_iterator().current_offset()) {
            feedback_frequency *= self.feedback_vector().call_frequency_factor_for_osr();
        }
        if feedback_frequency == 0.0 {
            // Prevent multiplying zero and infinity.
            CallFrequency::with_value(0.0)
        } else {
            CallFrequency::with_value(feedback_frequency * self.invocation_frequency.value())
        }
    }

    /// Helper function to extract the speculation mode from the recorded type
    /// feedback. Returns DisallowSpeculation if feedback is insufficient.
    pub unsafe fn get_speculation_mode(&self, source: FeedbackSource) -> SpeculationMode {
        let feedback = self.broker().get_feedback_for_call(source.p());
        if feedback.is_insufficient() {
            SpeculationMode::DisallowSpeculation
        } else {
            feedback.as_call().speculation_mode()
        }
    }

    /// Helper function to determine the call feedback relation from the recorded
    /// type feedback. Returns Unrelated if feedback is insufficient.
    pub unsafe fn compute_call_feedback_relation(&self, source: FeedbackSource) -> CallFeedbackRelation {
        let feedback = self.broker().get_feedback_for_call(source.p());
        if feedback.is_insufficient() {
            return CallFeedbackRelation::Unrelated;
        }
        let call_feedback_content = feedback.as_call().call_feedback_content();
        if matches!(call_feedback_content, CallFeedbackContent::Target) {
            CallFeedbackRelation::Target
        } else {
            CallFeedbackRelation::Receiver
        }
    }

    pub unsafe fn visit_bitwise_not(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_unary_op_with_embedded_feedback(self.javascript().bitwise_not(hint));
    }

    pub unsafe fn visit_dec(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_unary_op_with_embedded_feedback(self.javascript().decrement(hint));
    }

    pub unsafe fn visit_inc(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_unary_op_with_embedded_feedback(self.javascript().increment(hint));
    }

    pub unsafe fn visit_negate(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_unary_op_with_embedded_feedback(self.javascript().negate(hint));
    }

    pub unsafe fn visit_add(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_op_with_embedded_feedback((*self.javascript()).add_binary_operation_hint(hint));
    }

    pub unsafe fn visit_add_string_constant_internalize(&self) {
        let left = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let right = self.environment().lookup_accumulator();
        let slot = self
            .jsgraph()
            .smi_constant(self.bytecode_iterator_mut().get_slot_operand(Self::BINARY_OPERATION_HINT_INDEX).to_int());
        let flags = self.bytecode_iterator_mut().get_flag8_operand(2) as u8;
        check!(flags as i32 == AddStringConstantAndInternalizeVariant::LhsIsStringConstant as i32 || flags as i32 == AddStringConstantAndInternalizeVariant::RhsIsStringConstant as i32, c"flags == static_cast<uint8_t>(ASVariant::kLhsIsStringConstant) || flags == static_cast<uint8_t>(ASVariant::kRhsIsStringConstant)");
        let as_variant = AddStringConstantAndInternalizeVariant::from_raw(flags);
        // Lowered by js-intrinsic-lowering to call a builtin.
        let target: FunctionId = if matches!(as_variant, AddStringConstantAndInternalizeVariant::LhsIsStringConstant) {
            FunctionId::InlineAddLhsIsStringConstantInternalize
        } else {
            FunctionId::InlineAddRhsIsStringConstantInternalize
        };
        let op = self.javascript().call_runtime(target);
        let node = self.new_node_node_with_3_nodes(op, left, right, slot, self.feedback_vector_node());
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_sub(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_op_with_embedded_feedback(self.javascript().subtract_binary_operation_hint(hint));
    }

    pub unsafe fn visit_mul(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_op_with_embedded_feedback(self.javascript().multiply_binary_operation_hint(hint));
    }

    pub unsafe fn visit_div(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_op_with_embedded_feedback(self.javascript().divide_binary_operation_hint(hint));
    }

    pub unsafe fn visit_mod(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_op_with_embedded_feedback(self.javascript().modulus_binary_operation_hint(hint));
    }

    pub unsafe fn visit_exp(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_op_with_embedded_feedback(self.javascript().exponentiate_binary_operation_hint(hint));
    }

    pub unsafe fn visit_bitwise_or(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_op_with_embedded_feedback(self.javascript().bitwise_or_binary_operation_hint(hint));
    }

    pub unsafe fn visit_bitwise_xor(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_op_with_embedded_feedback(self.javascript().bitwise_xor_binary_operation_hint(hint));
    }

    pub unsafe fn visit_bitwise_and(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_op_with_embedded_feedback(self.javascript().bitwise_and_binary_operation_hint(hint));
    }

    pub unsafe fn visit_shift_left(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_op_with_embedded_feedback(self.javascript().shift_left_binary_operation_hint(hint));
    }

    pub unsafe fn visit_shift_right(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_op_with_embedded_feedback(self.javascript().shift_right_binary_operation_hint(hint));
    }

    pub unsafe fn visit_shift_right_logical(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_op_with_embedded_feedback(self.javascript().shift_right_logical_binary_operation_hint(hint));
    }

    pub unsafe fn build_binary_smi_op_with_embedded_feedback(&self, op: Ptr<Operator>) {
        // DCHECK(JSOperator::IsBinaryWithEmbeddedFeedback(op->opcode()));
        self.prepare_eager_checkpoint();
        let left = self.environment().lookup_accumulator();
        let right = self.jsgraph().constant_no_hole(self.bytecode_iterator_mut().get_immediate_operand(0) as f64);
        let lowering = self.try_build_simplified_binary_op(op, left, right);
        if lowering.is_exit() {
            return;
        }
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            self.new_node_node_with_node(op, left, right)
        };
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_add_smi(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_smi_op_with_embedded_feedback((*self.javascript()).add_binary_operation_hint(hint));
    }

    pub unsafe fn visit_sub_smi(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_smi_op_with_embedded_feedback(self.javascript().subtract_binary_operation_hint(hint));
    }

    pub unsafe fn visit_mul_smi(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_smi_op_with_embedded_feedback(self.javascript().multiply_binary_operation_hint(hint));
    }

    pub unsafe fn visit_div_smi(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_smi_op_with_embedded_feedback(self.javascript().divide_binary_operation_hint(hint));
    }

    pub unsafe fn visit_mod_smi(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_smi_op_with_embedded_feedback(self.javascript().modulus_binary_operation_hint(hint));
    }

    pub unsafe fn visit_exp_smi(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_smi_op_with_embedded_feedback(self.javascript().exponentiate_binary_operation_hint(hint));
    }

    pub unsafe fn visit_bitwise_or_smi(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_smi_op_with_embedded_feedback(self.javascript().bitwise_or_binary_operation_hint(hint));
    }

    pub unsafe fn visit_bitwise_xor_smi(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_smi_op_with_embedded_feedback(self.javascript().bitwise_xor_binary_operation_hint(hint));
    }

    pub unsafe fn visit_bitwise_and_smi(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_smi_op_with_embedded_feedback(self.javascript().bitwise_and_binary_operation_hint(hint));
    }

    pub unsafe fn visit_shift_left_smi(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_smi_op_with_embedded_feedback(self.javascript().shift_left_binary_operation_hint(hint));
    }

    pub unsafe fn visit_shift_right_smi(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_smi_op_with_embedded_feedback(self.javascript().shift_right_binary_operation_hint(hint));
    }

    pub unsafe fn visit_shift_right_logical_smi(&self) {
        let hint = self.bytecode_iterator_mut().get_embedded_operation_hint_binary_operation_feedback();
        self.build_binary_smi_op_with_embedded_feedback(
            self.javascript().shift_right_logical_binary_operation_hint(hint),
        );
    }

    pub unsafe fn visit_logical_not(&self) {
        let value = self.environment().lookup_accumulator();
        let node = self.new_node_node_operator(self.simplified().boolean_not(), value);
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_to_boolean_logical_not(&self) {
        let value =
            self.new_node_node_operator(self.simplified().to_boolean(), self.environment().lookup_accumulator());
        let node = self.new_node_node_operator(self.simplified().boolean_not(), value);
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_type_of(&self) {
        self.prepare_eager_checkpoint();
        let operand = self.environment().lookup_accumulator();
        let slot = self.bytecode_iterator_mut().get_slot_operand(0);
        let lowering = self.try_build_simplified_type_of(self.simplified().type_of(), operand, slot);
        if lowering.is_exit() {
            return;
        }
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            self.new_node_node_operator(self.simplified().type_of(), self.environment().lookup_accumulator())
        };
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn build_delete(&self, language_mode: LanguageMode) {
        self.prepare_eager_checkpoint();
        let key = self.environment().lookup_accumulator();
        let object = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let mode = self.jsgraph().constant_no_hole(language_mode as i32 as f64);
        let node = self.new_node_node_with_2_nodes(self.javascript().delete_property(), object, key, mode);
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_delete_property_strict(&self) { self.build_delete(LanguageMode::Strict); }

    pub unsafe fn visit_delete_property_sloppy(&self) { self.build_delete(LanguageMode::Sloppy); }

    pub unsafe fn visit_get_super_constructor(&self) {
        let node = self
            .new_node_node_operator(self.javascript().get_super_constructor(), self.environment().lookup_accumulator());
        self.environment().bind_register(
            self.bytecode_iterator_mut().get_register_operand(0),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_find_non_default_constructor_or_construct(&self) {
        let this_function = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let new_target = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(1));
        let node = self.new_node_node_with_node(
            self.javascript().find_non_default_constructor_or_construct(),
            this_function,
            new_target,
        );
        // The outputs of the JSFindNonDefaultConstructor node are [boolean_thing,
        // object_thing]. In some cases we reduce it to JSCreate, which has only one
        // output, [object_thing], and we also fix the poke location in that case.
        // Here we hard-wire the FrameState for [boolean_thing] to be `true`, which is
        // the correct value in the case where JSFindNonDefaultConstructor is reduced
        // to JSCreate.
        self.environment().bind_register(
            self.bytecode_iterator_mut().get_register_operand(2),
            self.jsgraph().true_constant().to_node_ptr(),
            FrameStateAttachmentMode::DontAttachFrameState,
        );
        self.environment().bind_registers_to_projections(
            self.bytecode_iterator_mut().get_register_operand(2),
            node,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn build_compare_op(&self, op: Ptr<Operator>) {
        rt::dcheck!(JSOperator::is_binary_with_feedback(op.opcode()));
        self.prepare_eager_checkpoint();
        let left = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let right = self.environment().lookup_accumulator();
        let slot = self.bytecode_iterator_mut().get_slot_operand(1);
        let lowering = self.try_build_simplified_binary_op_with_slot(op, left, right, slot);
        if lowering.is_exit() {
            return;
        }
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            self.new_node_node_with_2_nodes(op, left, right, self.feedback_vector_node())
        };
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn build_compare_op_with_embedded_feedback(&self, op: Ptr<Operator>) {
        // DCHECK(JSOperator::IsBinaryWithEmbeddedFeedback(op->opcode()));
        self.prepare_eager_checkpoint();
        let left = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let right = self.environment().lookup_accumulator();
        let lowering = self.try_build_simplified_binary_op(op, left, right);
        if lowering.is_exit() {
            return;
        }
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            self.new_node_node_with_node(op, left, right)
        };
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_test_equal(&self) {
        let type_hint = self.bytecode_iterator_mut().get_embedded_operation_hint_compare_operation_feedback();
        self.build_compare_op_with_embedded_feedback(self.javascript().equal(type_hint));
    }

    pub unsafe fn visit_test_equal_strict(&self) {
        // read feedback from bytecode array directly
        let type_hint = self.bytecode_iterator_mut().get_embedded_operation_hint_compare_operation_feedback();
        self.build_compare_op_with_embedded_feedback(self.javascript().strict_equal(type_hint));
    }

    pub unsafe fn visit_test_less_than(&self) {
        let type_hint = self.bytecode_iterator_mut().get_embedded_operation_hint_compare_operation_feedback();
        self.build_compare_op_with_embedded_feedback(self.javascript().less_than(type_hint));
    }

    pub unsafe fn visit_test_greater_than(&self) {
        let type_hint = self.bytecode_iterator_mut().get_embedded_operation_hint_compare_operation_feedback();
        self.build_compare_op_with_embedded_feedback(self.javascript().greater_than(type_hint));
    }

    pub unsafe fn visit_test_less_than_or_equal(&self) {
        let type_hint = self.bytecode_iterator_mut().get_embedded_operation_hint_compare_operation_feedback();
        self.build_compare_op_with_embedded_feedback(self.javascript().less_than_or_equal(type_hint));
    }

    pub unsafe fn visit_test_greater_than_or_equal(&self) {
        let type_hint = self.bytecode_iterator_mut().get_embedded_operation_hint_compare_operation_feedback();
        self.build_compare_op_with_embedded_feedback(self.javascript().greater_than_or_equal(type_hint));
    }

    pub unsafe fn visit_test_reference_equal(&self) {
        let left = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let right = self.environment().lookup_accumulator();
        let result = self.new_node_node_with_node(self.simplified().reference_equal(), left, right);
        self.environment().bind_accumulator(result, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_test_in(&self) {
        self.prepare_eager_checkpoint();
        let object = self.environment().lookup_accumulator();
        let key = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let feedback = self.create_feedback_source_for_operand(1);
        let op = self.javascript().has_property(feedback.p());
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let node = self.new_node_node_with_2_nodes(op, object, key, self.feedback_vector_node());
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_test_instance_of(&self) {
        let feedback = self.create_feedback_source_feedback_slot(
            self.bytecode_iterator_mut().get_slot_operand(Self::COMPARE_OPERATION_HINT_INDEX),
        );
        self.build_compare_op(self.javascript().instance_of(feedback.p()));
    }

    pub unsafe fn visit_test_undetectable(&self) {
        let object = self.environment().lookup_accumulator();
        let node = self.new_node_node_operator(self.jsgraph().simplified().object_is_undetectable(), object);
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_test_null(&self) {
        let object = self.environment().lookup_accumulator();
        let result = self.new_node_node(self.simplified().reference_equal(), object, self.jsgraph().null_constant());
        self.environment().bind_accumulator(result, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_test_undefined(&self) {
        let object = self.environment().lookup_accumulator();
        let result =
            self.new_node_node(self.simplified().reference_equal(), object, self.jsgraph().undefined_constant());
        self.environment().bind_accumulator(result, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_test_type_of(&self) {
        let object = self.environment().lookup_accumulator();
        let literal_flag = TestTypeOfFlags::decode(self.bytecode_iterator_mut().get_flag8_operand(0) as u8);
        let result: Ptr<Node> = match literal_flag {
            LiteralFlag::Number => self.new_node_node_operator(self.simplified().object_is_number(), object),
            LiteralFlag::String => self.new_node_node_operator(self.simplified().object_is_string(), object),
            LiteralFlag::Symbol => self.new_node_node_operator(self.simplified().object_is_symbol(), object),
            LiteralFlag::BigInt => self.new_node_node_operator(self.simplified().object_is_bigint(), object),
            LiteralFlag::Boolean => self.new_node_node_true(
                self.common().select(MachineRepresentation::Tagged, BranchHint::None, BranchSemantics::Unspecified),
                self.new_node_node(self.simplified().reference_equal(), object, self.jsgraph().true_constant()),
                self.jsgraph().true_constant(),
                self.new_node_node(self.simplified().reference_equal(), object, self.jsgraph().false_constant()),
            ),
            LiteralFlag::Undefined => self.graph().new_node_t_node_node_operator(
                self.common().select(MachineRepresentation::Tagged, BranchHint::None, BranchSemantics::Unspecified),
                self.graph().new_node(self.simplified().reference_equal(), object, self.jsgraph().null_constant()),
                self.jsgraph().false_constant(),
                self.graph().new_node_with_node(self.simplified().object_is_undetectable(), object),
            ),
            LiteralFlag::Function => {
                self.graph().new_node_with_node(self.simplified().object_is_detectable_callable(), object)
            }
            LiteralFlag::Object => self.graph().new_node_t_node_node_operator(
                self.common().select(MachineRepresentation::Tagged, BranchHint::None, BranchSemantics::Unspecified),
                self.graph().new_node_with_node(self.simplified().object_is_non_callable(), object),
                self.jsgraph().true_constant(),
                self.graph().new_node(self.simplified().reference_equal(), object, self.jsgraph().null_constant()),
            ),
            LiteralFlag::Other => {
                // Should never be emitted.
                unreachable!()
            }
        };
        self.environment().bind_accumulator(result, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn build_cast_operator(&self, js_op: Ptr<Operator>) {
        let value = self.new_node_node_operator(js_op, self.environment().lookup_accumulator());
        self.environment().bind_register(
            self.bytecode_iterator_mut().get_register_operand(0),
            value,
            FrameStateAttachmentMode::AttachFrameState,
        );
    }

    pub unsafe fn visit_to_name(&self) {
        let value = self.new_node_node_operator(self.javascript().to_name(), self.environment().lookup_accumulator());
        self.environment().bind_accumulator(value, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_to_object(&self) {
        self.build_cast_operator(self.javascript().to_object_with_mode(ToObjectMode::ForInOrWith));
    }

    pub unsafe fn visit_to_string(&self) {
        let value = self.new_node_node_operator(self.javascript().to_string(), self.environment().lookup_accumulator());
        self.environment().bind_accumulator(value, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_to_boolean(&self) {
        let value =
            self.new_node_node_operator(self.simplified().to_boolean(), self.environment().lookup_accumulator());
        self.environment().bind_accumulator(value, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_to_number(&self) {
        self.prepare_eager_checkpoint();
        let object = self.environment().lookup_accumulator();
        let slot = self.bytecode_iterator_mut().get_slot_operand(0);
        let lowering = self.try_build_simplified_to_number(object, slot);
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            self.new_node_node_operator(self.javascript().to_number(), object)
        };
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_to_numeric(&self) {
        self.prepare_eager_checkpoint();
        let object = self.environment().lookup_accumulator();
        // If we have some kind of Number feedback, we do the same lowering as for
        // ToNumber.
        let slot = self.bytecode_iterator_mut().get_slot_operand(0);
        let lowering = self.try_build_simplified_to_number(object, slot);
        let node: Ptr<Node> = if lowering.is_side_effect_free() {
            lowering.value()
        } else {
            self.new_node_node_operator(self.javascript().to_numeric(), object)
        };
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_jump(&self) { self.build_jump(); }

    pub unsafe fn visit_jump_constant(&self) { self.build_jump(); }

    pub unsafe fn visit_jump_if_true(&self) { self.build_jump_if_true(); }

    pub unsafe fn visit_jump_if_true_constant(&self) { self.build_jump_if_true(); }

    pub unsafe fn visit_jump_if_false(&self) { self.build_jump_if_false(); }

    pub unsafe fn visit_jump_if_false_constant(&self) { self.build_jump_if_false(); }

    pub unsafe fn visit_jump_if_to_boolean_true(&self) { self.build_jump_if_to_boolean_true(); }

    pub unsafe fn visit_jump_if_to_boolean_true_constant(&self) { self.build_jump_if_to_boolean_true(); }

    pub unsafe fn visit_jump_if_to_boolean_false(&self) { self.build_jump_if_to_boolean_false(); }

    pub unsafe fn visit_jump_if_to_boolean_false_constant(&self) { self.build_jump_if_to_boolean_false(); }

    pub unsafe fn visit_jump_if_js_receiver(&self) { self.build_jump_if_js_receiver(); }

    pub unsafe fn visit_jump_if_js_receiver_constant(&self) { self.build_jump_if_js_receiver(); }

    pub unsafe fn visit_jump_if_for_in_done(&self) { self.build_jump_if_for_in_done(); }

    pub unsafe fn visit_jump_if_for_in_done_constant(&self) { self.build_jump_if_for_in_done(); }

    pub unsafe fn visit_jump_if_null(&self) { self.build_jump_if_equal(self.jsgraph().null_constant().to_node_ptr()); }

    pub unsafe fn visit_jump_if_null_constant(&self) {
        self.build_jump_if_equal(self.jsgraph().null_constant().to_node_ptr());
    }

    pub unsafe fn visit_jump_if_not_null(&self) {
        self.build_jump_if_not_equal(self.jsgraph().null_constant().to_node_ptr());
    }

    pub unsafe fn visit_jump_if_not_null_constant(&self) {
        self.build_jump_if_not_equal(self.jsgraph().null_constant().to_node_ptr());
    }

    pub unsafe fn visit_jump_if_undefined(&self) {
        self.build_jump_if_equal(self.jsgraph().undefined_constant().to_node_ptr());
    }

    pub unsafe fn visit_jump_if_undefined_constant(&self) {
        self.build_jump_if_equal(self.jsgraph().undefined_constant().to_node_ptr());
    }

    pub unsafe fn visit_jump_if_not_undefined(&self) {
        self.build_jump_if_not_equal(self.jsgraph().undefined_constant().to_node_ptr());
    }

    pub unsafe fn visit_jump_if_not_undefined_constant(&self) {
        self.build_jump_if_not_equal(self.jsgraph().undefined_constant().to_node_ptr());
    }

    pub unsafe fn visit_jump_if_undefined_or_null(&self) {
        self.build_jump_if_equal(self.jsgraph().undefined_constant().to_node_ptr());
        self.build_jump_if_equal(self.jsgraph().null_constant().to_node_ptr());
    }

    pub unsafe fn visit_jump_if_undefined_or_null_constant(&self) {
        self.build_jump_if_equal(self.jsgraph().undefined_constant().to_node_ptr());
        self.build_jump_if_equal(self.jsgraph().null_constant().to_node_ptr());
    }

    pub unsafe fn visit_jump_loop(&self) {
        self.build_iteration_body_stack_check();
        self.build_jump();
    }

    pub unsafe fn build_switch_on_smi(&self, condition: Ptr<Node>) {
        let offsets = self.bytecode_iterator_mut().get_jump_table_target_offsets();
        self.new_switch(condition, offsets.size().wrapping_add(1));
        let begin = offsets.begin();
        let end = offsets.end();
        while begin.ne(end.p()) {
            {
                let entry = begin.deref();
                let _sub_environment = rt::scoped(SubEnvironment::new(self.p()));
                self.new_if_value(entry.case_value);
                self.merge_into_successor_environment(entry.target_offset);
            }
            begin.inc();
        }
        self.new_if_default();
    }

    pub unsafe fn visit_switch_on_smi_no_feedback(&self) {
        self.prepare_eager_checkpoint();
        let acc = self.environment().lookup_accumulator();
        let acc_smi =
            self.new_node_node_operator(self.simplified().check_smi(Ptr::to(&mut FeedbackSource::new())), acc);
        self.build_switch_on_smi(acc_smi);
    }

    pub unsafe fn visit_set_pending_message(&self) {
        let previous_message = self.new_node(self.javascript().load_message(), false);
        self.new_node_node_operator(self.javascript().store_message(), self.environment().lookup_accumulator());
        self.environment().bind_accumulator(previous_message, FrameStateAttachmentMode::DontAttachFrameState);
    }

    /// Helper for building a return (from an actual return or a suspend).
    pub unsafe fn build_return(&self, liveness: Ptr<BytecodeLivenessState>) {
        self.build_loop_exits_for_function_exit(liveness);
        let pop_node = self.jsgraph().zero_constant().to_node_ptr();
        let control =
            self.new_node_node_with_node(self.common().return_(1), pop_node, self.environment().lookup_accumulator());
        self.merge_control_to_leave_function(control);
    }

    pub unsafe fn visit_return(&self) {
        self.build_return(self.bytecode_analysis().get_in_liveness_for(self.bytecode_iterator_mut().current_offset()));
    }

    pub unsafe fn visit_debugger(&self) {
        self.prepare_eager_checkpoint();
        let call = self.new_node(self.javascript().debugger(), false);
        self.environment().record_after_state(call, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_debug_break0(&self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break1(&self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break2(&self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break3(&self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break4(&self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break5(&self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break6(&self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break_extra_wide(&self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_debug_break_wide(&self) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_inc_block_counter(&self) {
        let closure = self.get_function_closure();
        let coverage_array_slot =
            self.jsgraph().constant_no_hole(self.bytecode_iterator_mut().get_coverage_slot_operand(0) as f64);
        // Lowered by js-intrinsic-lowering to call Builtin::IncBlockCounter.
        let op = self.javascript().call_runtime(FunctionId::InlineIncBlockCounter);
        self.new_node_node_with_node(op, closure, coverage_array_slot);
    }

    pub unsafe fn visit_for_in_enumerate(&self) {
        let receiver = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let enumerator = self.new_node_node_operator(self.javascript().for_in_enumerate(), receiver);
        self.environment().bind_accumulator(enumerator, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_for_in_prepare(&self) {
        self.prepare_eager_checkpoint();
        let enumerator = self.environment().lookup_accumulator();
        let slot = self.bytecode_iterator_mut().get_slot_operand(1);
        let lowering = self.try_build_simplified_for_in_prepare(enumerator, slot);
        if lowering.is_exit() {
            return;
        }
        // DCHECK(!lowering.changed());
        let feedback = self.create_feedback_source_feedback_slot(slot);
        let node = self.new_node_node_with_node(
            self.javascript().for_in_prepare(self.get_for_in_mode(slot), feedback.p()),
            enumerator,
            self.feedback_vector_node(),
        );
        self.environment().bind_registers_to_projections(
            self.bytecode_iterator_mut().get_register_operand(0),
            node,
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn visit_for_in_next(&self) {
        self.prepare_eager_checkpoint();
        let receiver = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let mut index = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(1));
        let catch_reg_pair_index = self.bytecode_iterator_mut().get_register_operand(2).index();
        let cache_type = self.environment().lookup_register(Register::new(catch_reg_pair_index));
        let cache_array = self.environment().lookup_register(Register::new(catch_reg_pair_index.wrapping_add(1)));
        // We need to rename the {index} here, as in case of OSR we lose the
        // information that the {index} is always a valid unsigned Smi value.
        index = self.new_node_node_operator(self.common().type_guard(Type::unsigned_small()), index);
        let slot = self.bytecode_iterator_mut().get_slot_operand(3);
        let lowering = self.try_build_simplified_for_in_next(receiver, cache_array, cache_type, index, slot);
        if lowering.is_exit() {
            return;
        }
        // DCHECK(!lowering.changed());
        let feedback = self.create_feedback_source_feedback_slot(slot);
        let node = self.new_node_node_with_4_nodes(
            self.javascript().for_in_next(self.get_for_in_mode(slot), feedback.p()),
            receiver,
            cache_array,
            cache_type,
            index,
            self.feedback_vector_node(),
        );
        self.environment().bind_accumulator(node, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_for_in_step(&self) {
        self.prepare_eager_checkpoint();
        let index_reg = self.bytecode_iterator_mut().get_register_operand(0);
        let mut index = self.environment().lookup_register(index_reg);
        index = self.new_node_node(
            self.simplified().speculative_small_integer_add(NumberOperationHint::SignedSmall),
            index,
            self.jsgraph().one_constant(),
        );
        self.environment().bind_register(index_reg, index, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_for_of_next(&self) {
        self.prepare_eager_checkpoint();
        let iterator = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let next_method = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(1));
        let call_feedback =
            self.create_feedback_source(self.bytecode_iterator_mut().get_feedback_slot_operand(2) as i32);
        let feedback_vector = self.feedback_vector_node();
        let result = self.new_node_node_with_2_nodes(
            self.javascript().for_of_next(call_feedback.p()),
            iterator,
            next_method,
            feedback_vector,
        );
        self.environment().bind_accumulator(result, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_get_iterator(&self) {
        self.prepare_eager_checkpoint();
        let receiver = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let load_feedback = self.create_feedback_source_for_operand(1);
        let call_feedback = self.create_feedback_source_for_operand(2);
        let op = self.javascript().get_iterator(load_feedback.p(), call_feedback.p());
        let lowering = self.try_build_simplified_get_iterator(op, receiver, load_feedback.slot, call_feedback.slot);
        if lowering.is_exit() {
            return;
        }
        // DCHECK(!lowering.changed());
        // DCHECK(IrOpcode::IsFeedbackCollectingOpcode(op->opcode()));
        let iterator = self.new_node_node_with_node(op, receiver, self.feedback_vector_node());
        self.environment().bind_accumulator(iterator, FrameStateAttachmentMode::AttachFrameState);
    }

    pub unsafe fn visit_suspend_generator(&self) {
        let generator = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let first_reg = self.bytecode_iterator_mut().get_register_operand(1);
        // We assume we are storing a range starting from index 0.
        check_eq!(0, first_reg.index(), c"0 == first_reg.index()");
        let register_count = self.bytecode_iterator_mut().get_register_count_operand(2) as i32;
        let parameter_count_without_receiver = self.bytecode_array().parameter_count() as i32 - 1;
        let suspend_id =
            self.jsgraph().smi_constant(self.bytecode_iterator_mut().get_unsigned_immediate_operand(3) as i32);
        // The offsets used by the bytecode iterator are relative to a different base
        // than what is used in the interpreter, hence the addition.
        let offset = self.jsgraph().constant_no_hole(
            self.bytecode_iterator_mut().current_offset().wrapping_add(BytecodeArray::HEADER_SIZE - HEAP_OBJECT_TAG)
                as f64,
        );
        let liveness = self.bytecode_analysis().get_in_liveness_for(self.bytecode_iterator_mut().current_offset());
        // Maybe overallocate the value list since we don't know how many registers
        // are live.
        // TODO(leszeks): We could get this count from liveness rather than the
        // register list.
        let value_input_count: i32 = (3 + parameter_count_without_receiver).wrapping_add(register_count);
        let value_inputs = self.local_zone().allocate_array::<Ptr<Node>>(value_input_count as usize);
        *value_inputs.add(0).m() = generator;
        *value_inputs.add(1).m() = suspend_id;
        *value_inputs.add(2).m() = offset;
        let mut count_written: i32 = 0;
        // Store the parameters.
        for i in 0..parameter_count_without_receiver {
            *value_inputs
                .offset(3i32.wrapping_add({
                    let v = count_written;
                    count_written = v.wrapping_add(1);
                    v
                }) as isize)
                .m() = self.environment().lookup_register(self.bytecode_iterator_mut().get_parameter(i));
        }
        // Store the registers.
        for i in 0..register_count {
            if liveness.is_null() || liveness.register_is_live(i) {
                let index_in_parameters_and_registers = parameter_count_without_receiver.wrapping_add(i);
                while count_written < index_in_parameters_and_registers {
                    *value_inputs
                        .offset(3i32.wrapping_add({
                            let v = count_written;
                            count_written += 1;
                            v
                        }) as isize)
                        .m() = self.jsgraph().optimized_out_constant().to_node_ptr();
                }
                *value_inputs
                    .offset(3i32.wrapping_add({
                        let v = count_written;
                        count_written = v.wrapping_add(1);
                        v
                    }) as isize)
                    .m() = self.environment().lookup_register(Register::new(i));
                rt::dcheck!(count_written == index_in_parameters_and_registers.wrapping_add(1));
            }
        }
        // Use the actual written count rather than the register count to create the
        // node.
        self.make_node(
            self.javascript().generator_store(count_written),
            3i32.wrapping_add(count_written),
            value_inputs,
            false,
        );
        // TODO(leszeks): This over-approximates the liveness at exit, only the
        // accumulator should be live by this point.
        self.build_return(self.bytecode_analysis().get_in_liveness_for(self.bytecode_iterator_mut().current_offset()));
    }

    pub unsafe fn build_switch_on_generator_state(
        &self,
        resume_jump_targets: Ptr<ZoneVector<ResumeJumpTarget>>,
        allow_fallthrough_on_executing: bool,
    ) {
        let generator_state = self.environment().lookup_generator_state();
        let extra_cases: i32 = if allow_fallthrough_on_executing { 2 } else { 1 };
        self.new_switch(generator_state, (resume_jump_targets.size() as i32).wrapping_add(extra_cases));
        for target in rt::each(resume_jump_targets.begin(), resume_jump_targets.end()) {
            let _sub_environment = rt::scoped(SubEnvironment::new(self.p()));
            self.new_if_value(target.suspend_id());
            if target.is_leaf() {
                // Mark that we are resuming executing.
                self.environment()
                    .bind_generator_state(self.jsgraph().smi_constant(JSGeneratorObject::GENERATOR_EXECUTING));
            }
            // Jump to the target offset, whether it's a loop header or the resume.
            self.merge_into_successor_environment(target.target_offset());
        }
        {
            let _sub_environment = rt::scoped(SubEnvironment::new(self.p()));
            // We should never hit the default case (assuming generator state cannot be
            // corrupted), so abort if we do.
            // TODO(leszeks): Maybe only check this in debug mode, and otherwise use
            // the default to represent one of the cases above/fallthrough below?
            self.new_if_default();
            self.new_node(self.simplified().runtime_abort(AbortReason::InvalidJumpTableIndex), false);
            // TODO(7099): Investigate if we need loop_exit here.
            let control = self.new_node(self.common().throw(), false);
            self.merge_control_to_leave_function(control);
        }
        if allow_fallthrough_on_executing {
            // If we are executing (rather than resuming), and we allow it, just fall
            // through to the actual loop body.
            self.new_if_value(JSGeneratorObject::GENERATOR_EXECUTING);
        } else {
            // Otherwise, this environment is dead.
            self.set_environment(Ptr::null());
        }
    }

    pub unsafe fn visit_switch_on_generator_state(&self) {
        let generator = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let generator_is_undefined =
            self.new_node_node(self.simplified().reference_equal(), generator, self.jsgraph().undefined_constant());
        self.new_branch(generator_is_undefined, BranchHint::None);
        {
            let _resume_env = rt::scoped(SubEnvironment::new(self.p()));
            self.new_if_false();
            let generator_state =
                self.new_node_node_operator(self.javascript().generator_restore_continuation(), generator);
            self.environment().bind_generator_state(generator_state);
            let generator_context =
                self.new_node_node_operator(self.javascript().generator_restore_context_no_cell(), generator);
            self.environment().set_context(generator_context);
            self.build_switch_on_generator_state(self.bytecode_analysis().resume_jump_targets(), false);
        }
        // Fallthrough for the first-call case.
        self.new_if_true();
    }

    pub unsafe fn visit_resume_generator(&self) {
        let generator = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(0));
        let first_reg = self.bytecode_iterator_mut().get_register_operand(1);
        // We assume we are restoring registers starting from index 0.
        check_eq!(0, first_reg.index(), c"0 == first_reg.index()");
        let liveness = self.bytecode_analysis().get_out_liveness_for(self.bytecode_iterator_mut().current_offset());
        let parameter_count_without_receiver = self.bytecode_array().parameter_count() as i32 - 1;
        // Mapping between registers and array indices must match that used in
        // InterpreterAssembler::export_parameters_and_register_file.
        let mut i: i32 = 0;
        while i < self.environment().register_count() {
            if liveness.is_null() || liveness.register_is_live(i) {
                let value = self.new_node_node_operator(
                    self.javascript().generator_restore_register(parameter_count_without_receiver.wrapping_add(i)),
                    generator,
                );
                self.environment().bind_register(
                    Register::new(i),
                    value,
                    FrameStateAttachmentMode::DontAttachFrameState,
                );
            }
            i += 1;
        }
        // Update the accumulator with the generator's input_or_debug_pos.
        let input_or_debug_pos =
            self.new_node_node_operator(self.javascript().generator_restore_input_or_debug_pos(), generator);
        self.environment().bind_accumulator(input_or_debug_pos, FrameStateAttachmentMode::DontAttachFrameState);
    }

    pub unsafe fn visit_wide(&self) {
        // Consumed by the BytecodeArrayIterator.
        unreachable!()
    }

    pub unsafe fn visit_extra_wide(&self) {
        // Consumed by the BytecodeArrayIterator.
        unreachable!()
    }

    pub unsafe fn visit_illegal(&self) {
        // Not emitted in valid bytecode.
        unreachable!()
    }

    pub unsafe fn switch_to_merge_environment(&self, current_offset: i32) {
        let it = self.merge_environments.find_mut(current_offset.p());
        if map::ne(it, self.merge_environments.end_mut()) {
            self.mark_as_needing_eager_checkpoint(true);
            if !self.environment().is_null() {
                it.arrow()
                    .second
                    .merge(self.environment(), self.bytecode_analysis().get_in_liveness_for(current_offset));
            }
            self.set_environment(it.arrow().second);
        }
    }

    pub unsafe fn build_loop_header_environment(&self, current_offset: i32) {
        if self.bytecode_analysis().is_loop_header(current_offset) {
            self.mark_as_needing_eager_checkpoint(true);
            let loop_info = self.bytecode_analysis().get_loop_info_for(current_offset);
            let liveness = self.bytecode_analysis().get_in_liveness_for(current_offset);
            let resume_jump_targets = loop_info.resume_jump_targets();
            let generate_suspend_switch = !resume_jump_targets.empty();
            let mut feedback = FeedbackSource::new();
            if !generate_suspend_switch {
                self.prepare_eager_checkpoint();
                rt::object!(
                    iterator =
                        BytecodeArrayIterator::construct(self.bytecode_array().object(), loop_info.jump_loop_offset())
                );
                rt::dcheck!(matches!(iterator.current_bytecode(), Bytecode::JumpLoop));
                let slot = iterator.get_slot_operand(2);
                rt::local!(t = FeedbackSource::construct_feedback_vector_ref(self.feedback_vector(), slot));
                feedback = *t;
            }
            // Add loop header.
            self.environment().prepare_for_loop(loop_info.assignments(), liveness, feedback.p());
            // Store a copy of the environment so we can connect merged back edge inputs
            // to the loop header.
            *self.merge_environments.index_copy(current_offset.p()).m() = self.environment().copy();
            // If this loop contains resumes, create a new switch just after the loop
            // for those resumes.
            if generate_suspend_switch {
                self.build_switch_on_generator_state(loop_info.resume_jump_targets(), true);
                // TODO(leszeks): At this point we know we are executing rather than
                // resuming, so we should be able to prune off the phis in the environment
                // related to the resume path.

                // Set the generator state to a known constant.
                self.environment()
                    .bind_generator_state(self.jsgraph().smi_constant(JSGeneratorObject::GENERATOR_EXECUTING));
            } else {
                self.mark_as_needing_eager_checkpoint(true);
            }
        }
    }

    /// Simulates control flow by forward-propagating environments.
    pub unsafe fn merge_into_successor_environment(&self, target_offset: i32) {
        if self.bytecode_analysis().is_loop_header(target_offset)
            && self.bytecode_iterator_mut().current_offset() > target_offset
        {
            self.mark_as_needing_eager_checkpoint(true);
            self.prepare_eager_checkpoint();
        }
        self.build_loop_exits_for_branch(target_offset);
        let merge_environment = self.merge_environments.index_copy(target_offset.p());
        if (*merge_environment).is_null() {
            // Append merge nodes to the environment. We may merge here with another
            // environment. So add a place holder for merge nodes. We may add redundant
            // but will be eliminated in a later pass.
            self.new_merge();
            *merge_environment.m() = self.environment();
        } else {
            // Merge any values which are live coming into the successor.
            (*merge_environment).merge(self.environment(), self.bytecode_analysis().get_in_liveness_for(target_offset));
        }
        self.set_environment(Ptr::null());
    }

    /// Simulates control flow that exits the function body.
    pub unsafe fn merge_control_to_leave_function(&self, exit: Ptr<Node>) {
        self.exit_controls.push_back_copy(exit.p());
        self.set_environment(Ptr::null());
    }

    /// Builds loop exit nodes for every exited loop between the current bytecode
    /// offset and {target_offset}.
    pub unsafe fn build_loop_exits_for_branch(&self, target_offset: i32) {
        let origin_offset = self.bytecode_iterator_mut().current_offset();
        // Only build loop exits for forward edges.
        if target_offset > origin_offset {
            self.build_loop_exits_until_loop(
                self.bytecode_analysis().get_loop_offset_for(target_offset),
                self.bytecode_analysis().get_in_liveness_for(target_offset),
            );
        }
    }

    pub unsafe fn build_loop_exits_until_loop(&self, mut loop_offset: i32, liveness: Ptr<BytecodeLivenessState>) {
        let origin_offset = self.bytecode_iterator_mut().current_offset();
        let mut current_loop = self.bytecode_analysis().get_loop_offset_for(origin_offset);
        // The limit_offset is the stop offset for building loop exists, used for OSR.
        // It prevents the creations of loopexits for loops which do not exist.
        loop_offset = loop_offset.max(self.currently_peeled_loop_offset);
        while loop_offset < current_loop {
            let loop_node = (*self.merge_environments.index_copy(current_loop.p())).get_control_dependency();
            let loop_info = self.bytecode_analysis().get_loop_info_for(current_loop);
            self.environment().prepare_for_loop_exit(loop_node, loop_info.assignments(), liveness);
            current_loop = loop_info.parent_offset();
        }
    }

    pub unsafe fn build_loop_exits_for_function_exit(&self, liveness: Ptr<BytecodeLivenessState>) {
        self.build_loop_exits_until_loop(-1, liveness);
    }

    /// Control flow plumbing.
    pub unsafe fn build_jump(&self) {
        self.merge_into_successor_environment(self.bytecode_iterator_mut().get_jump_target_offset());
    }

    pub unsafe fn build_jump_if(&self, condition: Ptr<Node>) {
        self.new_branch(condition, BranchHint::None);
        {
            let _sub_environment = rt::scoped(SubEnvironment::new(self.p()));
            self.new_if_true();
            self.merge_into_successor_environment(self.bytecode_iterator_mut().get_jump_target_offset());
        }
        self.new_if_false();
    }

    pub unsafe fn build_jump_if_not(&self, condition: Ptr<Node>) {
        self.new_branch(condition, BranchHint::None);
        {
            let _sub_environment = rt::scoped(SubEnvironment::new(self.p()));
            self.new_if_false();
            self.merge_into_successor_environment(self.bytecode_iterator_mut().get_jump_target_offset());
        }
        self.new_if_true();
    }

    pub unsafe fn build_jump_if_equal(&self, comperand: Ptr<Node>) {
        let accumulator = self.environment().lookup_accumulator();
        let condition = self.new_node_node_with_node(self.simplified().reference_equal(), accumulator, comperand);
        self.build_jump_if(condition);
    }

    pub unsafe fn build_jump_if_not_equal(&self, comperand: Ptr<Node>) {
        let accumulator = self.environment().lookup_accumulator();
        let condition = self.new_node_node_with_node(self.simplified().reference_equal(), accumulator, comperand);
        self.build_jump_if_not(condition);
    }

    pub unsafe fn build_jump_if_false(&self) {
        self.new_branch(self.environment().lookup_accumulator(), BranchHint::None);
        {
            let _sub_environment = rt::scoped(SubEnvironment::new(self.p()));
            self.new_if_false();
            self.environment().bind_accumulator(
                self.jsgraph().false_constant().to_node_ptr(),
                FrameStateAttachmentMode::DontAttachFrameState,
            );
            self.merge_into_successor_environment(self.bytecode_iterator_mut().get_jump_target_offset());
        }
        self.new_if_true();
        self.environment().bind_accumulator(
            self.jsgraph().true_constant().to_node_ptr(),
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn build_jump_if_true(&self) {
        self.new_branch(self.environment().lookup_accumulator(), BranchHint::None);
        {
            let _sub_environment = rt::scoped(SubEnvironment::new(self.p()));
            self.new_if_true();
            self.environment().bind_accumulator(
                self.jsgraph().true_constant().to_node_ptr(),
                FrameStateAttachmentMode::DontAttachFrameState,
            );
            self.merge_into_successor_environment(self.bytecode_iterator_mut().get_jump_target_offset());
        }
        self.new_if_false();
        self.environment().bind_accumulator(
            self.jsgraph().false_constant().to_node_ptr(),
            FrameStateAttachmentMode::DontAttachFrameState,
        );
    }

    pub unsafe fn build_jump_if_to_boolean_true(&self) {
        let accumulator = self.environment().lookup_accumulator();
        let condition = self.new_node_node_operator(self.simplified().to_boolean(), accumulator);
        self.build_jump_if(condition);
    }

    pub unsafe fn build_jump_if_to_boolean_false(&self) {
        let accumulator = self.environment().lookup_accumulator();
        let condition = self.new_node_node_operator(self.simplified().to_boolean(), accumulator);
        self.build_jump_if_not(condition);
    }

    pub unsafe fn build_jump_if_not_hole(&self) {
        let accumulator = self.environment().lookup_accumulator();
        let condition =
            self.new_node_node(self.simplified().reference_equal(), accumulator, self.jsgraph().the_hole_constant());
        self.build_jump_if_not(condition);
    }

    pub unsafe fn build_jump_if_js_receiver(&self) {
        let accumulator = self.environment().lookup_accumulator();
        let condition = self.new_node_node_operator(self.simplified().object_is_receiver(), accumulator);
        self.build_jump_if(condition);
    }

    pub unsafe fn build_jump_if_for_in_done(&self) {
        // There's an eager checkpoint here for the speculative comparison, but it can
        // never actually deopt because these are known to be Smi.
        self.prepare_eager_checkpoint();
        let index = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(1));
        let cache_length = self.environment().lookup_register(self.bytecode_iterator_mut().get_register_operand(2));
        let condition = self.new_node_node_with_node(
            self.simplified().speculative_number_equal(NumberOperationHint::SignedSmall),
            index,
            cache_length,
        );
        self.build_jump_if(condition);
    }

    /// Optional early lowering to the simplified operator level.  Note that
    /// the result has already been wired into the environment just like
    /// any other invocation of {new_node} would do.
    pub unsafe fn try_build_simplified_type_of(
        &self,
        op: Ptr<Operator>,
        operand: Ptr<Node>,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = self.environment().get_effect_dependency();
        let control = self.environment().get_control_dependency();
        let result = self.type_hint_lowering().reduce_type_of_operation(op, operand, effect, control, slot);
        self.apply_early_reduction(result);
        result
    }

    pub unsafe fn try_build_simplified_unary_op(&self, op: Ptr<Operator>, operand: Ptr<Node>) -> LoweringResult {
        let effect = self.environment().get_effect_dependency();
        let control = self.environment().get_control_dependency();
        let result = self.type_hint_lowering().reduce_unary_operation_with_embedded_hint(op, operand, effect, control);
        self.apply_early_reduction(result);
        result
    }

    pub unsafe fn try_build_simplified_binary_op_with_slot(
        &self,
        op: Ptr<Operator>,
        left: Ptr<Node>,
        right: Ptr<Node>,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = self.environment().get_effect_dependency();
        let control = self.environment().get_control_dependency();
        let result = self.type_hint_lowering().reduce_binary_operation(op, left, right, effect, control, slot);
        self.apply_early_reduction(result);
        result
    }

    pub unsafe fn try_build_simplified_binary_op(
        &self,
        op: Ptr<Operator>,
        left: Ptr<Node>,
        right: Ptr<Node>,
    ) -> LoweringResult {
        let effect = self.environment().get_effect_dependency();
        let control = self.environment().get_control_dependency();
        let result =
            self.type_hint_lowering().reduce_binary_operation_with_embedded_hint(op, left, right, effect, control);
        self.apply_early_reduction(result);
        result
    }

    pub unsafe fn try_build_simplified_for_in_next(
        &self,
        receiver: Ptr<Node>,
        cache_array: Ptr<Node>,
        cache_type: Ptr<Node>,
        index: Ptr<Node>,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = self.environment().get_effect_dependency();
        let control = self.environment().get_control_dependency();
        let result = self.type_hint_lowering().reduce_for_in_next_operation(
            receiver,
            cache_array,
            cache_type,
            index,
            effect,
            control,
            slot,
        );
        self.apply_early_reduction(result);
        result
    }

    pub unsafe fn try_build_simplified_for_in_prepare(
        &self,
        enumerator: Ptr<Node>,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = self.environment().get_effect_dependency();
        let control = self.environment().get_control_dependency();
        let result = self.type_hint_lowering().reduce_for_in_prepare_operation(enumerator, effect, control, slot);
        self.apply_early_reduction(result);
        result
    }

    pub unsafe fn try_build_simplified_to_number(&self, value: Ptr<Node>, slot: FeedbackSlot) -> LoweringResult {
        let effect = self.environment().get_effect_dependency();
        let control = self.environment().get_control_dependency();
        let result = self.type_hint_lowering().reduce_to_number_operation(value, effect, control, slot);
        self.apply_early_reduction(result);
        result
    }

    pub unsafe fn try_build_simplified_construct(
        &self,
        op: Ptr<Operator>,
        args: Ptr<Ptr<Node>>,
        arg_count: i32,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = self.environment().get_effect_dependency();
        let control = self.environment().get_control_dependency();
        let result = self.type_hint_lowering().reduce_construct_operation(op, args, arg_count, effect, control, slot);
        self.apply_early_reduction(result);
        result
    }

    pub unsafe fn try_build_simplified_get_iterator(
        &self,
        op: Ptr<Operator>,
        receiver: Ptr<Node>,
        load_slot: FeedbackSlot,
        call_slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = self.environment().get_effect_dependency();
        let control = self.environment().get_control_dependency();
        let early_reduction = self
            .type_hint_lowering()
            .reduce_get_iterator_operation(op, receiver, effect, control, load_slot, call_slot);
        self.apply_early_reduction(early_reduction);
        early_reduction
    }

    pub unsafe fn try_build_simplified_load_named(&self, op: Ptr<Operator>, slot: FeedbackSlot) -> LoweringResult {
        let effect = self.environment().get_effect_dependency();
        let control = self.environment().get_control_dependency();
        let early_reduction = self.type_hint_lowering().reduce_load_named_operation(op, effect, control, slot);
        self.apply_early_reduction(early_reduction);
        early_reduction
    }

    pub unsafe fn try_build_simplified_load_keyed(
        &self,
        op: Ptr<Operator>,
        receiver: Ptr<Node>,
        key: Ptr<Node>,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = self.environment().get_effect_dependency();
        let control = self.environment().get_control_dependency();
        let result = self.type_hint_lowering().reduce_load_keyed_operation(op, receiver, key, effect, control, slot);
        self.apply_early_reduction(result);
        result
    }

    pub unsafe fn try_build_simplified_store_named(
        &self,
        op: Ptr<Operator>,
        receiver: Ptr<Node>,
        value: Ptr<Node>,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = self.environment().get_effect_dependency();
        let control = self.environment().get_control_dependency();
        let result = self.type_hint_lowering().reduce_store_named_operation(op, receiver, value, effect, control, slot);
        self.apply_early_reduction(result);
        result
    }

    pub unsafe fn try_build_simplified_store_keyed(
        &self,
        op: Ptr<Operator>,
        receiver: Ptr<Node>,
        key: Ptr<Node>,
        value: Ptr<Node>,
        slot: FeedbackSlot,
    ) -> LoweringResult {
        let effect = self.environment().get_effect_dependency();
        let control = self.environment().get_control_dependency();
        let result =
            self.type_hint_lowering().reduce_store_keyed_operation(op, receiver, key, value, effect, control, slot);
        self.apply_early_reduction(result);
        result
    }

    /// Applies the given early reduction onto the current environment.
    pub unsafe fn apply_early_reduction(&self, reduction: LoweringResult) {
        if reduction.is_exit() {
            let deoptimize = reduction.control();
            // If we're inside a loop, insert loop_exit nodes for all enclosing loops
            // before exiting the function via soft deopt. Without this, the loop
            // peeler sees an unmarked exit and refuses to peel the loop
            // (crbug.com/488925413).
            let current_offset = self.bytecode_iterator_mut().current_offset();
            let current_loop = self.bytecode_analysis().get_loop_offset_for(current_offset);
            if current_loop != -1 {
                let liveness = self.bytecode_analysis().get_in_liveness_for(current_offset);
                self.build_loop_exits_for_function_exit(liveness);
                // The Deoptimize node was already created by JSTypeHintLowering with
                // the pre-LoopExit effect/control/frame-state. Re-wire it to go
                // through the loop_exit chain so that the loop peeler recognises the
                // exit properly.
                NodeProperties::replace_effect_input(deoptimize, self.environment().get_effect_dependency(), 0);
                NodeProperties::replace_control_input(deoptimize, self.environment().get_control_dependency(), 0);
                // Rebuild the FrameState from the updated environment so that values
                // referenced by the deopt's state_values go through loop_exit_value.
                let frame_state = self.environment().checkpoint(
                    BytecodeOffset::new(current_offset),
                    OutputFrameStateCombine::ignore(),
                    liveness,
                );
                deoptimize.replace_input(0, frame_state);
            }
            self.merge_control_to_leave_function(deoptimize);
        } else if reduction.is_side_effect_free() {
            self.environment().update_effect_dependency(reduction.effect());
            self.environment().update_control_dependency(reduction.control());
        } else {
            // DCHECK(!reduction.changed());
            // At the moment, we assume side-effect free reduction. To support
            // side-effects, we would have to invalidate the eager checkpoint,
            // so that deoptimization does not repeat the side effect.
        }
    }

    pub unsafe fn ensure_input_buffer_size(&self, mut size: i32) -> Ptr<Ptr<Node>> {
        if size > self.input_buffer_size {
            size = size.wrapping_add(Self::INPUT_BUFFER_SIZE_INCREMENT).wrapping_add(self.input_buffer_size);
            self.m().input_buffer = self.local_zone().allocate_array::<Ptr<Node>>(size as usize);
            self.m().input_buffer_size = size;
        }
        self.input_buffer
    }

    /// Simulates entry and exit of exception handlers.
    pub unsafe fn exit_then_enter_exception_handlers(&self, current_offset: i32) {
        rt::local!(
            table = HandlerTable::construct_with_handler_table(
                self.bytecode_array().handler_table_address(),
                self.bytecode_array().handler_table_size(),
                EncodingMode::RangeBasedEncoding
            )
        );
        // Potentially exit exception handlers.
        while !self.exception_handlers.empty() {
            let current_end = self.exception_handlers.top_mut_2().end_offset;
            if current_offset < current_end {
                // Still covered by range.
                break;
            }
            self.exception_handlers.pop::<32>();
        }
        // Potentially enter exception handlers.
        let num_entries = table.number_of_range_entries();
        while self.current_exception_handler < num_entries {
            let next_start = table.get_range_start(self.current_exception_handler);
            if current_offset < next_start {
                // Not yet covered by range.
                break;
            }
            let next_end = table.get_range_end(self.current_exception_handler);
            let next_handler = table.get_range_handler(self.current_exception_handler);
            let context_register = table.get_range_data(self.current_exception_handler);
            self.exception_handlers.push_move(Ptr::to(&mut ExceptionHandler {
                start_offset: next_start,
                end_offset: next_end,
                handler_offset: next_handler,
                context_register,
            }));
            self.m().current_exception_handler = self.current_exception_handler.wrapping_add(1);
        }
    }

    /// The main node creation chokepoint. Adds context, frame state, effect,
    /// and control dependencies depending on the operator.
    pub unsafe fn make_node(
        &self,
        op: Ptr<Operator>,
        value_input_count: i32,
        value_inputs: Ptr<Ptr<Node>>,
        incomplete: bool,
    ) -> Ptr<Node> {
        rt::dcheck!(op.value_input_count() == value_input_count);
        // Parameter nodes must be created through get_parameter.
        // DCHECK_IMPLIES(op->opcode() == IrOpcode::Parameter, (nullptr ==
        //     cached_parameters[static_cast<std::size_t>(parameter_index_of(op) - ParameterInfo::MIN_INDEX)]));
        let has_context = OperatorProperties::has_context_input(op);
        let has_frame_state = OperatorProperties::has_frame_state_input(op);
        let has_control = op.control_input_count() == 1;
        let has_effect = op.effect_input_count() == 1;
        rt::dcheck!(op.control_input_count() < 2);
        rt::dcheck!(op.effect_input_count() < 2);
        let result: Ptr<Node>;
        if !has_context && !has_frame_state && !has_control && !has_effect {
            result = self.graph().new_node_with_input_count(op, value_input_count, value_inputs, incomplete);
        } else {
            let inside_handler = !self.exception_handlers.empty();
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
            let buffer = self.ensure_input_buffer_size(input_count_with_deps);
            if value_input_count > 0 {
                rt::memcpy(
                    buffer.cast::<rt::c_void>(),
                    value_inputs.cast::<rt::c_void>(),
                    SYSTEM_POINTER_SIZE.wrapping_mul(value_input_count) as usize,
                );
            }
            let mut current_input = buffer.offset(value_input_count as isize);
            if has_context {
                *({
                    let v = current_input;
                    current_input = v.add(1);
                    v
                })
                .m() = if OperatorProperties::needs_exact_context(op) {
                    self.environment().context()
                } else {
                    self.native_context_node()
                };
            }
            if has_frame_state {
                // The frame state will be inserted later. Here we misuse the {Dead} node
                // as a sentinel to be later overwritten with the real frame state by the
                // calls to {prepare_frame_state} within individual visitor methods.
                *({
                    let v = current_input;
                    current_input = v.add(1);
                    v
                })
                .m() = self.jsgraph().dead();
            }
            if has_effect {
                let v = current_input;
                current_input = v.add(1);
                *v.m() = self.environment().get_effect_dependency();
            }
            if has_control {
                let v = current_input;
                current_input = v.add(1);
                *v.m() = self.environment().get_control_dependency();
            }
            result = self.graph().new_node_with_input_count(op, input_count_with_deps, buffer, incomplete);
            // Update the current control dependency for control-producing nodes.
            if result.op().control_output_count() > 0 {
                self.environment().update_control_dependency(result);
            }
            // Update the current effect dependency for effect-producing nodes.
            if result.op().effect_output_count() > 0 {
                self.environment().update_effect_dependency(result);
            }
            // Add implicit exception continuation for throwing nodes.
            if !result.op().has_property(OperatorProperty::NoThrow) && inside_handler {
                let handler_offset = self.exception_handlers.top_mut_2().handler_offset;
                let context_index = self.exception_handlers.top_mut_2().context_register;
                let context_register = Register::new(context_index);
                let success_env = self.environment().copy();
                let if_exception = self.common().if_exception();
                let effect = self.environment().get_effect_dependency();
                let on_exception = self.graph().new_node_with_2_nodes(if_exception, effect, result);
                let context = self.environment().lookup_register(context_register);
                self.environment().update_control_dependency(on_exception);
                self.environment().update_effect_dependency(on_exception);
                self.environment().bind_accumulator(on_exception, FrameStateAttachmentMode::DontAttachFrameState);
                self.environment().set_context(context);
                self.merge_into_successor_environment(handler_offset);
                self.set_environment(success_env);
            }
            // Add implicit success continuation for throwing nodes.
            if !result.op().has_property(OperatorProperty::NoThrow) && inside_handler {
                let if_success = self.common().if_success();
                let on_success = self.graph().new_node_with_node(if_success, result);
                self.environment().update_control_dependency(on_success);
            }
            // Ensure checkpoints are created after operations with side-effects.
            if has_effect && !result.op().has_property(OperatorProperty::NoWrite) {
                self.mark_as_needing_eager_checkpoint(true);
            }
        }
        result
    }

    /// Creates a new Phi node having {count} input values.
    pub unsafe fn new_phi(&self, count: i32, input: Ptr<Node>, control: Ptr<Node>) -> Ptr<Node> {
        let phi_op = self.common().phi(MachineRepresentation::Tagged, count);
        let buffer = self.ensure_input_buffer_size(count.wrapping_add(1));
        fill_n(buffer, count, input.p());
        *buffer.offset(count as isize).m() = control;
        self.graph().new_node_with_input_count(phi_op, count.wrapping_add(1), buffer, true)
    }

    pub unsafe fn new_effect_phi(&self, count: i32, input: Ptr<Node>, control: Ptr<Node>) -> Ptr<Node> {
        let phi_op = self.common().effect_phi(count);
        let buffer = self.ensure_input_buffer_size(count.wrapping_add(1));
        fill_n(buffer, count, input.p());
        *buffer.offset(count as isize).m() = control;
        self.graph().new_node_with_input_count(phi_op, count.wrapping_add(1), buffer, true)
    }

    /// Helpers for merging control, effect or value dependencies.
    pub unsafe fn merge_control(&self, mut control: Ptr<Node>, other: Ptr<Node>) -> Ptr<Node> {
        let inputs = control.op().control_input_count().wrapping_add(1);
        if matches!(control.opcode(), IrOpcodeValue::Loop) {
            // Control node for loop exists, add input.
            let feedback =
                *op_parameter::<FeedbackSource, OpEqualTo<FeedbackSource>, OpHash<FeedbackSource>>(control.op());
            let op = self.common().loop_(inputs, feedback.p());
            control.append_input(self.graph_zone(), other);
            NodeProperties::change_op(control, op);
        } else if matches!(control.opcode(), IrOpcodeValue::Merge) {
            // Control node for merge exists, add input.
            let op = self.common().merge(inputs);
            control.append_input(self.graph_zone(), other);
            NodeProperties::change_op(control, op);
        } else {
            // Control node is a singleton, introduce a merge.
            let op = self.common().merge(inputs);
            let mut merge_inputs: [Ptr<Node>; 2] = [control, other];
            control =
                self.graph().new_node_with_input_count(op, arraysize_2!(merge_inputs), merge_inputs.p().cast(), true);
        }
        control
    }

    pub unsafe fn merge_effect(&self, mut value: Ptr<Node>, other: Ptr<Node>, control: Ptr<Node>) -> Ptr<Node> {
        let inputs = control.op().control_input_count();
        if matches!(value.opcode(), IrOpcodeValue::EffectPhi) && NodeProperties::get_control_input(value, 0) == control
        {
            // Phi already exists, add input.
            value.insert_input(self.graph_zone(), inputs.wrapping_sub(1), other);
            NodeProperties::change_op(value, self.common().effect_phi(inputs));
        } else if value != other {
            // Phi does not exist yet, introduce one.
            value = self.new_effect_phi(inputs, value, control);
            value.replace_input(inputs.wrapping_sub(1), other);
        }
        value
    }

    pub unsafe fn merge_value(&self, mut value: Ptr<Node>, other: Ptr<Node>, control: Ptr<Node>) -> Ptr<Node> {
        let inputs = control.op().control_input_count();
        if matches!(value.opcode(), IrOpcodeValue::Phi) && NodeProperties::get_control_input(value, 0) == control {
            // Phi already exists, add input.
            value.insert_input(self.graph_zone(), inputs.wrapping_sub(1), other);
            NodeProperties::change_op(value, self.common().phi(MachineRepresentation::Tagged, inputs));
        } else if value != other {
            // Phi does not exist yet, introduce one.
            value = self.new_phi(inputs, value, control);
            value.replace_input(inputs.wrapping_sub(1), other);
        }
        value
    }

    /// Update the current position of {SourcePositionTable} and
    /// {NodeOriginTable} to that bytecode at {offset}, if any.
    pub unsafe fn update_source_and_bytecode_position(&self, offset: i32) {
        if !self.node_origins.is_null() {
            self.node_origins.set_current_bytecode_position(offset);
        }
        if self.source_position_iterator().done() {
            return;
        }
        if self.source_position_iterator().code_offset() == offset {
            self.source_positions.set_current_position(SourcePosition::new(
                self.source_position_iterator().source_position().script_offset(),
                self.start_position.inlining_id(),
            ));
            self.source_position_iterator().advance();
            // DCHECK_GT(source_position_iterator().code_offset(), offset);
        }
    }
}

/// Note: {invocation_frequency} is taken by reference to work around a GCC bug
/// on AIX (v8:8193).
pub unsafe fn build_graph_from_bytecode(
    broker: Ptr<JSHeapBroker>,
    local_zone: Ptr<Zone>,
    shared_info: SharedFunctionInfoRef,
    bytecode: BytecodeArrayRef,
    feedback_cell: FeedbackCellRef,
    osr_offset: BytecodeOffset,
    jsgraph: Ptr<JSGraph>,
    invocation_frequency: Ptr<CallFrequency>,
    source_positions: Ptr<SourcePositionTable>,
    node_origins: Ptr<NodeOriginTable>,
    inlining_id: i32,
    code_kind: CodeKind,
    flags: BytecodeGraphBuilderFlags,
    tick_counter: Ptr<TickCounter>,
    observe_node_info: Ptr<ObserveNodeInfo>,
) {
    rt::object!(
        builder = BytecodeGraphBuilder::construct(
            broker,
            local_zone,
            broker.target_native_context(),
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
    builder.create_graph();
}
