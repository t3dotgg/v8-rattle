// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/graph-builder.cc

use crate::imports::cerr;
use crate::include::v8_fast_api_calls::{CTypeInfoType, Int64Representation, c_type_info_type};
use crate::include::v8_internal::{BOUNDED_SIZE_SHIFT, HEAP_OBJECT_TAG, is64};
use crate::include::v8_maybe::New;
use crate::lib::algorithm::sort_with_comp_ptr_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator};
use crate::lib::numeric::iota;
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseAssemblerSimplifiedOptimizationReducer, OptionalUnparkedScope, eq_value_3, optional,
    optional_2,
};
use crate::lib::ostream::print_str;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{tuple, tuple_2};
use crate::src::base::container_utils::all_equal_node_uses;
use crate::src::base::flags::bitand_4;
use crate::src::base::logging::{check, check_eq, check_not_null, unimplemented, unreachable, v8_fatal};
use crate::src::base::numerics::safe_conversions::{
    IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED, IsValueInRangeFastOp_3, is_value_in_range_for_numeric_type,
};
use crate::src::base::numerics::safe_conversions_impl::DstRangeRelationToSrcRangeImpl;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow, SharedFlag};
use crate::src::base::vector::{vector_of, vector_of_initializer_list};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::{AbortReason, BailoutReason};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::{ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT, AllocationAlignment, AllocationType, BranchHint};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{
    FrameState, LoadTrustedPointerParameters, RelocatablePtrConstantInfo, TypedObjectStateInfo,
    arguments_state_type_of, assert_parameters_of, branch_hint_of, call_descriptor_of, deoptimize_parameters_of,
    heap_constant_of, if_value_parameters_of, object_id_of, osr_value_index_of, parameter_index_of, parameter_info_of,
    phi_representation_of, projection_index_of, select_parameters_of, static_assert_source_of, trap_id_of,
};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_operator::{
    ShiftKind, StoreRepresentation, TruncateKind, atomic_load_parameters_of, atomic_op_parameters_of,
    atomic_store_parameters_of, load_representation_of, shift_kind_of, stack_check_kind_of,
    stack_slot_representation_of, store_representation_of, unaligned_store_representation_of,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::NodeAuxData;
use crate::src::compiler::node_matchers::HeapObjectMatcher;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{
    OpEqualTo, OpEqualToF32, OpEqualToF64, OpHash, OpHashF32, OpHashF64, OperatorProperty, op_parameter, print_operator,
};
use crate::src::compiler::schedule::{BasicBlock, BasicBlockControl, Schedule};
use crate::src::compiler::simplified_operator::{
    CheckTaggedInputMode, FastApiCallNode, abort_reason_of, allocate_parameters_of, allocation_type_of,
    check_bounds_flag, check_bounds_parameters_of, check_float64_hole_parameters_of, check_homomorphic_parameters_of,
    check_if_parameters_of, check_maps_parameters_of, check_minus_zero_mode_of, check_minus_zero_parameters_of,
    check_parameters_of, check_tagged_input_parameters_of, compare_maps_parameters_of, convert_receiver_mode_of,
    double_map_parameter_of, element_access_of, elements_transition_of, elements_transition_with_multiple_sources_of,
    external_array_type_of, fast_map_parameter_of, feedback_cell_of, field_access_of, formal_parameter_count_of,
    grow_fast_elements_parameters_of, load_dictionary_field_parameters_of, new_arguments_elements_parameters_of,
    object_access_of, value_type_parameter_of,
};
use crate::src::compiler::state_values_utils::StateValuesAccess;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::{index, representations, types};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer, AssemblerSimplifiedOptimizationReducer,
    CatchScopeImpl, ConditionWithHint, ControlFlowHelperIfStateSimplifiedOptimizationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{CheckTurbofanTypeArguments, TypeofArguments};
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::deopt_data::FrameStateDataBuilder;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    Any, AnyOrNone, ConstOrV, EagerFrameState, Float32, LazyFrameState, OpIndex, OptionalOpIndex, OptionalV, Simd128,
    Tuple, V, Word32, Word64,
};
use crate::src::compiler::turboshaft::operations::{
    AtomicRMWOpBinOp, BigIntBinopOpKind, ChangeOrDeoptOpKind, ConstantOp, ConvertJSPrimitiveToUntaggedOp,
    ConvertJSPrimitiveToUntaggedOpInputAssumptions, ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
    ConvertOpKind, ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    ConvertWordToSmiOrDeoptOpInputInterpretation, DoubleArrayMinMaxOpKind, FastApiCallOp, FastApiCallParameters,
    JSStackCheckOpKind, LoadOp, LoadOpKind, NewArrayOpKind, NumericKind, OP_MASK_T_MASK_1095216660735,
    OP_MASK_T_VALUE_4294967379, ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, OpMaskT, OperationT,
    PendingLoopPhiOp, SameValueOpMode, SelectOpImplementation, ShiftOpKind, Simd128BinopOpKind,
    Simd128ExtractLaneOpKind, Simd128ReplaceLaneOpKind, Simd128ShiftOpKind, Simd128SplatOpKind, Simd128TernaryOpKind,
    Simd128TestOpKind, Simd128UnaryOpKind, StringComparisonOpKind, SwitchOpCase, TSCallDescriptor, TaggedBitcastOpKind,
    TransitionAndStoreArrayElementOpKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    TruncateJSPrimitiveToUntaggedOpUntaggedKind, TryChangeOp, Word32PairBinopOpKind,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, MemoryRepresentationEnum, RegisterRepresentation, WordRepresentation,
    eq_memory_representation, memory_representation_enum,
};
use crate::src::compiler::turboshaft::runtime_call_descriptors::DateCurrentTime;
use crate::src::compiler::turboshaft::snapshot_table::Variable;
use crate::src::compiler::turboshaft::utils::{any_of, eq};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::logging::cmp_eq_impl_lhs_register_representation;
use crate::src::copies::base::small_vector::INLINE_SIZE_16;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSPrimitiveWrapper;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{TaggedObject, TaggedSmi};
use crate::src::objects::turbofan_types::TurbofanType;
use crate::src::objects::union::{MaybeObject, Number, Union};
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    include::v8_internal::EXTERNAL_POINTER_NULL_TAG, src::common::globals::SilenceNanMode,
    src::compiler::simplified_operator::silence_nan_mode_of,
};

pub unsafe fn is_valid_smi(c: isize) -> bool {
    let as_obj = TaggedObject::with_usize(c as usize);
    if !is_smi_object(as_obj) {
        return false;
    }
    Smi::from_int(Smi::to_int(as_obj)).ptr() == c as usize
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuilder {
    pub phase_zone: Ptr<Zone>,
    pub schedule: Ptr<Schedule>,
    pub linkage: Ptr<Linkage>,
    pub isolate: Ptr<Isolate>,
    pub broker: Ptr<JSHeapBroker>,
    pub graph_zone: Ptr<Zone>,
    pub assembler: AssemblerSimplifiedOptimizationReducer,
    pub source_positions: Ptr<SourcePositionTable>,
    pub origins: Ptr<NodeOriginTable>,
    pub pipeline_kind: TurboshaftPipelineKind,
    pub op_mapping: NodeAuxData<OpIndex>,
    pub block_mapping: ZoneVector<GraphBuilderBlockData>,
    pub inside_region: bool,
}

impl GraphBuilder {
    #[inline]
    pub unsafe fn destroy(&self) { self.assembler.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuilderBlockData {
    pub block: Ptr<Block>,
    pub final_frame_state: V<EagerFrameState>,
    /// True once this scheduled block has emitted control-flow edges to its
    /// successors. False if the block was unreachable, terminated early (e.g.
    /// via `Unreachable` or `DeadValue`), or ended with a non-branching
    /// terminator (`Return`, `deoptimize`, `Throw`, `tail_call`).
    pub has_emitted_control: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuilderThrowingScope {
    pub builder: Ptr<GraphBuilder>,
    pub block: Ptr<BasicBlock>,
    pub is_final_control: bool,
    pub catch_scope: optional<
        CatchScopeImpl<AssemblerSimplifiedOptimizationReducer>,
        OptionalMoveBaseAssemblerSimplifiedOptimizationReducer,
    >,
}

impl GraphBuilderThrowingScope {
    #[inline]
    pub unsafe fn construct(&self, builder: Ptr<GraphBuilder>, block: Ptr<BasicBlock>, is_final_control: bool) {
        self.m().builder = builder;
        self.m().block = block;
        self.m().is_final_control = is_final_control;
        self.m().catch_scope = optional::<
            CatchScopeImpl<AssemblerSimplifiedOptimizationReducer>,
            OptionalMoveBaseAssemblerSimplifiedOptimizationReducer,
        >::new();
        if is_final_control {
            let mut catch_block = builder.map_basic_block(block.successor_at(1));
            self.catch_scope.emplace(builder.assembler.p(), catch_block.p());
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.is_final_control {
            AssemblerOpInterfaceSimplifiedOptimizationReducer::goto(
                &self.builder.assembler.base_reducer_stack,
                self.builder.map_basic_block(self.block.successor_at(0)),
            );
        }
        self.catch_scope.destroy();
    }
}

impl rt::Destroy for GraphBuilderThrowingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphBuilderThrowingScope) { GraphBuilderThrowingScope::destroy(&*this) }
}

impl GraphBuilder {
    #[inline]
    pub unsafe fn construct(
        &self,
        data: Ptr<PipelineData>,
        phase_zone: Ptr<Zone>,
        schedule: Ptr<Schedule>,
        linkage: Ptr<Linkage>,
    ) {
        self.m().phase_zone = phase_zone;
        self.m().schedule = schedule;
        self.m().linkage = linkage;
        self.m().isolate = data.isolate();
        self.m().broker = data.broker();
        self.m().graph_zone = data.graph_zone().to_zone_ptr();
        self.assembler.construct(data, data.graph(), data.graph(), phase_zone);
        self.m().source_positions = data.source_positions();
        self.m().origins = data.node_origins();
        self.m().pipeline_kind = data.pipeline_kind();
        self.m().op_mapping = NodeAuxData::<OpIndex>::new(self.phase_zone);
        self.m().block_mapping =
            ZoneVector::<GraphBuilderBlockData>::with_size(self.schedule.rpo_block_count(), self.phase_zone);
        self.m().inside_region = false;
    }
}

impl GraphBuilderBlockData {
    #[inline]
    pub unsafe fn new() -> Self { Self { block: Ptr::null(), final_frame_state: V::new(), has_emitted_control: false } }
}

impl GraphBuilder {
    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerSimplifiedOptimizationReducer> { self.assembler.p() }

    #[inline]
    pub unsafe fn map_as<T: Copy>(&self, old_node: Ptr<Node>) -> V<T> {
        let result = V::<T>::cast_op_index(self.op_mapping.get(old_node));
        // DCHECK(__ output_graph().is_valid(result));
        result
    }

    #[inline]
    pub unsafe fn map(&self, old_node: Ptr<Node>) -> OpIndex {
        let result = self.op_mapping.get(old_node);
        // DCHECK(__ output_graph().is_valid(result));
        result
    }

    #[inline]
    pub unsafe fn map_basic_block(&self, block: Ptr<BasicBlock>) -> Ptr<Block> {
        let result = self.block_mapping.index_mut(block.rpo_number() as usize).block;
        rt::dcheck!(!result.is_null());
        result
    }

    #[inline]
    pub unsafe fn fix_loop_phis(&self, loop_: Ptr<BasicBlock>) {
        rt::dcheck!(loop_.is_loop_header());
        let range = loop_.nodes();
        for node in rt::values(range.begin_mut(), range.end_mut()) {
            if !matches!(node.opcode(), IrOpcodeValue::Phi) {
                continue;
            }
            let phi_index = self.map(node);
            let pending_phi = (*self.asm().output_graph().get_mut(phi_index)).cast_mut::<PendingLoopPhiOp>();
            self.asm().output_graph().replace(
                phi_index,
                vector_of_initializer_list(initializer_list::of(&[pending_phi.first(), self.map(node.input_at(1))])),
                pending_phi.rep,
            );
        }
    }

    #[inline]
    pub unsafe fn process_deopt_input(
        &self,
        builder: Ptr<FrameStateDataBuilder>,
        input: Ptr<Node>,
        type_: MachineType,
    ) {
        rt::dcheck!(!matches!(input.opcode(), IrOpcodeValue::ObjectState));
        rt::dcheck!(!matches!(input.opcode(), IrOpcodeValue::StateValues));
        rt::dcheck!(!matches!(input.opcode(), IrOpcodeValue::TypedStateValues));
        if matches!(input.opcode(), IrOpcodeValue::ObjectId) {
            builder.add_dematerialized_object_reference(object_id_of(input.op()));
        } else if matches!(input.opcode(), IrOpcodeValue::TypedObjectState) {
            let info =
                op_parameter::<TypedObjectStateInfo, OpEqualTo<TypedObjectStateInfo>, OpHash<TypedObjectStateInfo>>(
                    input.op(),
                );
            let field_count = input.op().value_input_count();
            builder.add_dematerialized_object(info.object_id(), field_count as u32);
            for i in 0..field_count {
                self.process_deopt_input(builder, input.input_at(i), *info.machine_types().index(i as usize));
            }
        } else if matches!(input.opcode(), IrOpcodeValue::ArgumentsElementsState) {
            builder.add_arguments_elements(arguments_state_type_of(input.op()));
        } else if matches!(input.opcode(), IrOpcodeValue::ArgumentsLengthState) {
            builder.add_arguments_length();
        } else {
            builder.add_input(type_, self.map(input));
        }
    }

    #[inline]
    pub unsafe fn process_state_values(&self, builder: Ptr<FrameStateDataBuilder>, state_values: Ptr<Node>) {
        let it = StateValuesAccess::new(state_values).begin();
        while !it.done() {
            let node = it.node();
            if !node.is_null() {
                self.process_deopt_input(builder, node, it.deref().type_);
            } else {
                builder.add_unused_register();
            }
            it.inc();
        }
    }

    #[inline]
    pub unsafe fn build_frame_state_data(&self, builder: Ptr<FrameStateDataBuilder>, frame_state: FrameState) {
        if !matches!(frame_state.outer_frame_state().opcode(), IrOpcodeValue::Start) {
            builder.add_parent_frame_state(V::from_op_index(self.map(frame_state.outer_frame_state())));
        }
        self.process_deopt_input(builder, frame_state.function(), MachineType::AnyTagged());
        self.process_state_values(builder, frame_state.parameters());
        self.process_deopt_input(builder, frame_state.context(), MachineType::AnyTagged());
        self.process_state_values(builder, frame_state.locals());
        let stack = frame_state.stack();
        self.process_state_values(builder, stack);
    }

    #[inline]
    pub unsafe fn get_loop_feedback(&self, loop_header_block: Ptr<BasicBlock>) -> FeedbackSource {
        let loop_node = *loop_header_block.front_mut();
        rt::dcheck!(matches!(loop_node.opcode(), IrOpcodeValue::Loop));
        *op_parameter::<FeedbackSource, OpEqualTo<FeedbackSource>, OpHash<FeedbackSource>>(loop_node.op())
    }
}

impl rt::Destroy for GraphBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphBuilder) { GraphBuilder::destroy(&*this) }
}

rt::forward!(GraphBuilderBlockData as New: new() -> Self = Self::new);

impl GraphBuilder {
    pub unsafe fn run(&self) -> optional_2<BailoutReason> {
        let range = self.schedule.rpo_order_mut();
        for block in rt::values(range.begin_mut(), range.end_mut()) {
            self.block_mapping.index_mut(block.rpo_number() as usize).m().block =
                if block.is_loop_header() { self.asm().new_loop_header() } else { self.asm().new_block() };
        }
        let range_2 = self.schedule.rpo_order_mut();
        for block in rt::values(range_2.begin_mut(), range_2.end_mut()) {
            let target_block = self.map_basic_block(block);
            if !self.asm().bind(target_block) {
                // If this used to be a backedge, we need to turn the loop header into a
                // regular block.
                if matches!(block.control(), BasicBlockControl::Goto) {
                    let target = self.map_basic_block(block.successor_at(0));
                    if target.is_loop() && target.is_bound() {
                        rt::dcheck!(block.successor_at(0).is_loop_header());
                        rt::dcheck!(block.rpo_number() > block.successor_at(0).rpo_number());
                        self.asm().finalize_loop(target);
                    }
                }
                continue;
            }
            // Since we visit blocks in rpo-order, the new block predecessors are sorted
            // in rpo order too. However, the input schedule does not order
            // predecessors, so we have to apply a corresponding permutation to phi
            // inputs.
            let predecessors = block.predecessors_mut();
            rt::object!(SmallVector<i32, 16>, predecessor_permutation = <SmallVector<i32, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(predecessors.size(), rt::zeroed!(allocator<i32>)));
            iota(predecessor_permutation.begin_mut(), predecessor_permutation.end_mut(), 0);
            sort_with_comp_ptr_2(
                predecessor_permutation.begin_mut(),
                predecessor_permutation.end_mut(),
                move |i: usize, j: usize| (*predecessors.index(i)).rpo_number() < (*predecessors.index(j)).rpo_number(),
            );
            // Skip loop back-edge predecessors (their final_frame_state hasn't been
            // computed yet at header-visit time) and predecessors that did not emit
            // control edges (unreachable or terminated early).
            let mut dominating_frame_state = V::<EagerFrameState>::invalid();
            let mut first_fs = true;
            for pred in rt::values(predecessors.begin(), predecessors.end()) {
                if pred.rpo_number() >= block.rpo_number() {
                    // Skipping loop backedge.
                    rt::dcheck!(block.is_loop_header());
                    continue;
                }
                let pred_data = self.block_mapping.index_mut(pred.rpo_number() as usize);
                if !pred_data.has_emitted_control {
                    continue;
                }
                let pred_fs = pred_data.final_frame_state;
                if first_fs {
                    dominating_frame_state = pred_fs;
                    first_fs = false;
                } else if pred_fs.ne(dominating_frame_state.base) {
                    dominating_frame_state = V::<EagerFrameState>::invalid();
                    break;
                }
            }
            let mut bailout = optional_2::<BailoutReason>::from_nullopt_t(NULLOPT);
            let range_3 = block.nodes();
            for node in rt::values(range_3.begin_mut(), range_3.end_mut()) {
                if node.input_count() >= u16::MAX as i32 {
                    return optional_2::from_value(BailoutReason::TooManyArguments);
                }
                let i =
                    self.process(node, block, predecessor_permutation, dominating_frame_state.p(), bailout.p(), false);
                if bailout.to_bool() {
                    return bailout;
                }
                if self.asm().current_block().is_null() {
                    break;
                }
                self.op_mapping.set(node, i.p());
            }
            // We have terminated this block with `Unreachable`, so we stop generation
            // here and continue with the next block.
            if self.asm().current_block().is_null() {
                continue;
            }
            let node = block.control_input();
            if !node.is_null() {
                if node.input_count() >= u16::MAX as i32 {
                    return optional_2::from_value(BailoutReason::TooManyArguments);
                }
                let i =
                    self.process(node, block, predecessor_permutation, dominating_frame_state.p(), bailout.p(), true);
                if bailout.to_bool() {
                    return bailout;
                }
                self.op_mapping.set(node, i.p());
            }
            match block.control() {
                BasicBlockControl::Goto => {
                    rt::dcheck!(block.successor_count() == 1);
                    let successor_block = block.successor_at(0);
                    let destination = self.map_basic_block(successor_block);
                    if destination.is_loop()
                        && destination.index().gt(target_block.index())
                        && dominating_frame_state.valid()
                    {
                        let feedback = self.get_loop_feedback(successor_block);
                        if feedback.is_valid() {
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceSimplifiedOptimizationReducer
                            )
                            .prepare_for_loop(dominating_frame_state, feedback);
                        }
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .goto(destination);
                    if destination.is_bound() {
                        rt::dcheck!(destination.is_loop());
                        self.fix_loop_phis(block.successor_at(0));
                    }
                    self.block_mapping.index_mut(block.rpo_number() as usize).m().has_emitted_control = true;
                }
                BasicBlockControl::Branch | BasicBlockControl::Switch | BasicBlockControl::Call => {
                    self.block_mapping.index_mut(block.rpo_number() as usize).m().has_emitted_control = true;
                }
                BasicBlockControl::Return
                | BasicBlockControl::Deoptimize
                | BasicBlockControl::Throw
                | BasicBlockControl::TailCall => {}
                BasicBlockControl::None => {
                    unreachable!();
                }
            }
            rt::dcheck!(self.asm().current_block().is_null());
            self.block_mapping.index_mut(block.rpo_number() as usize).m().final_frame_state = dominating_frame_state;
        }
        if !self.source_positions.is_null() && self.source_positions.is_enabled() {
            let range_3 = self.asm().output_graph().all_operation_indices();
            let begin = range_3.begin();
            let end = range_3.end();
            while begin.ne(end) {
                let index = begin.deref();
                let origin = self.asm().output_graph().operation_origins().index_mut(index).decode_external_id();
                *self.asm().output_graph().source_positions_mut().index_mut(index).m() =
                    self.source_positions.get_source_position_u32(origin);
                begin.inc();
            }
        }
        if !self.origins.is_null() {
            let range_3 = self.asm().output_graph().all_operation_indices();
            let begin = range_3.begin();
            let end = range_3.end();
            while begin.ne(end) {
                let index = begin.deref();
                let origin = *self.asm().output_graph().operation_origins().index_mut(index);
                self.origins.set_node_origin_u32_with_phase_name(
                    index.id(),
                    origin.decode_external_id(),
                    self.origins.previous_phase_name(),
                );
                begin.inc();
            }
        }
        optional_2::from_nullopt_t(NULLOPT)
    }

    pub unsafe fn turn_tagged_signed_input_into_smi(
        &self,
        mut value: OpIndex,
        mut rep: MemoryRepresentation,
        mut write_barrier: WriteBarrierKind,
    ) -> tuple<OpIndex, MemoryRepresentation, WriteBarrierKind> {
        if eq(
            rep.value(),
            any_of::<tuple_2<Ptr<MemoryRepresentationEnum>, Ptr<MemoryRepresentationEnum>>>::new(
                Ptr::to(&mut memory_representation_enum::ANY_TAGGED),
                Ptr::to(&mut memory_representation_enum::TAGGED_SIGNED),
            ),
        ) {
            let value_cst = self
                .asm()
                .get(value)
                .try_cast_op_mask_t::<ConstantOp, { OP_MASK_T_MASK_1095216660735 }, { OP_MASK_T_VALUE_4294967379 }>();
            if !value_cst.is_null() {
                // This is storing a Smi as a raw Word64. Instead, we'll convert the
                // raw Word64 to a proper Smi.
                if is_valid_smi(value_cst.signed_integral()) {
                    value =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .smi_constant(TaggedSmi::with_ptr(value_cst.signed_integral() as usize))
                            .base;
                    rep = MemoryRepresentation::tagged_signed();
                    write_barrier = WriteBarrierKind::NoWriteBarrier;
                }
            }
        }
        tuple::with_3_values_0(value, rep, write_barrier)
    }

    pub unsafe fn process(
        &self,
        node: Ptr<Node>,
        block: Ptr<BasicBlock>,
        predecessor_permutation: Ptr<SmallVector<i32, 16>>,
        dominating_frame_state: Ptr<V<EagerFrameState>>,
        bailout: Ptr<optional_2<BailoutReason>>,
        is_final_control: bool,
    ) -> OpIndex {
        if self.asm().current_block().is_null() {
            return OpIndex::invalid();
        }
        self.asm().set_current_origin(OpIndex::encode_external_id(node.id()));
        let op = node.op();
        let opcode = op.opcode();
        let mut input_requirement = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::AdditiveSafeInteger;
        match IrOpcodeValue::try_from_raw(opcode as u32) {
            Some(
                IrOpcodeValue::Start
                | IrOpcodeValue::Merge
                | IrOpcodeValue::Loop
                | IrOpcodeValue::IfTrue
                | IrOpcodeValue::IfFalse
                | IrOpcodeValue::IfDefault
                | IrOpcodeValue::IfValue
                | IrOpcodeValue::StateValues
                | IrOpcodeValue::TypedStateValues
                | IrOpcodeValue::ObjectId
                | IrOpcodeValue::TypedObjectState
                | IrOpcodeValue::ArgumentsElementsState
                | IrOpcodeValue::ArgumentsLengthState
                | IrOpcodeValue::EffectPhi
                | IrOpcodeValue::Terminate,
            ) => OpIndex::invalid(),
            Some(IrOpcodeValue::Checkpoint) => {
                // Preserve the frame state from this checkpoint for following nodes.
                *dominating_frame_state.m() =
                    self.map_as::<EagerFrameState>(NodeProperties::get_frame_state_input(node));
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::IfException) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .catch_block_begin()
                    .base
            }
            Some(IrOpcodeValue::IfSuccess) => OpIndex::invalid(),
            Some(IrOpcodeValue::Parameter) => {
                let info = parameter_info_of(op);
                let mut rep = RegisterRepresentation::from_machine_representation(
                    self.linkage.get_parameter_type(parameter_index_of(node.op())).representation(),
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .parameter_register_representation(info.index(), rep, info.debug_name())
            }
            Some(IrOpcodeValue::OsrValue) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .osr_value(osr_value_index_of(op))
                    .base
            }
            Some(IrOpcodeValue::Phi) => {
                let input_count = op.value_input_count();
                let mut rep = RegisterRepresentation::from_machine_representation(phi_representation_of(op));
                if self.asm().current_block().is_loop() {
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .pending_loop_phi_op_index(self.map(node.input_at(0)), rep)
                } else {
                    rt::object!(SmallVector<OpIndex, 16>, inputs = <SmallVector<OpIndex, 16>>::construct());
                    for i in 0..input_count {
                        // If this predecessor was unreachable or terminated early (even
                        // after being split into multiple Turboshaft blocks), it never
                        // emitted an edge to this merge block, so skip its Phi input.
                        let pred = block.predecessor_at(*predecessor_permutation.index(i as usize) as usize);
                        if !self.block_mapping.index_mut(pred.rpo_number() as usize).has_emitted_control {
                            continue;
                        }
                        inputs.push_back(self.map(node.input_at(*predecessor_permutation.index(i as usize))));
                    }
                    // DCHECK_EQ(inputs.size(), __ current_block()->predecessor_count());
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .phi_op_index(vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(inputs).to_vector(), rep)
                }
            }
            Some(IrOpcodeValue::Int64Constant) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_constant(*op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(op) as usize)
                    .base
            }
            Some(IrOpcodeValue::Int32Constant) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_constant(*op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(op) as u32)
                    .base
            }
            Some(IrOpcodeValue::Float64Constant) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_constant(*op_parameter::<Float64, OpEqualTo<Float64>, OpHash<Float64>>(op))
                    .base
            }
            Some(IrOpcodeValue::Float32Constant) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float32_constant_f32(*op_parameter::<f32, OpEqualToF32, OpHashF32>(op))
                    .base
            }
            Some(IrOpcodeValue::NumberConstant) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .number_constant_f64(*op_parameter::<f64, OpEqualToF64, OpHashF64>(op))
                    .base
            }
            Some(IrOpcodeValue::TaggedIndexConstant) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .tagged_index_constant(*op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(op))
            }
            Some(IrOpcodeValue::HeapConstant) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .heap_constant_heap_object(heap_constant_of(op))
                    .base
            }
            Some(IrOpcodeValue::CompressedHeapConstant) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .compressed_heap_constant(heap_constant_of(op))
            }
            Some(IrOpcodeValue::TrustedHeapConstant) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .trusted_heap_constant(heap_constant_of(op))
            }
            Some(IrOpcodeValue::ExternalConstant) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .external_constant(*op_parameter::<
                        ExternalReference,
                        OpEqualTo<ExternalReference>,
                        OpHash<ExternalReference>,
                    >(op))
            }
            Some(IrOpcodeValue::RelocatableInt64Constant) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .relocatable_constant(
                        op_parameter::<
                            RelocatablePtrConstantInfo,
                            OpEqualTo<RelocatablePtrConstantInfo>,
                            OpHash<RelocatablePtrConstantInfo>,
                        >(op)
                        .value(),
                        op_parameter::<
                            RelocatablePtrConstantInfo,
                            OpEqualTo<RelocatablePtrConstantInfo>,
                            OpHash<RelocatablePtrConstantInfo>,
                        >(op)
                        .rmode(),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int32Add) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_add(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int64Add) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_add(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int32Mul) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_mul(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int64Mul) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_mul(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Word32And) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_bitwise_and(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Word64And) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_bitwise_and(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Word32Or) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_bitwise_or(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Word64Or) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_bitwise_or(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Word32Xor) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_bitwise_xor(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Word64Xor) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_bitwise_xor(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int32Sub) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_sub(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int64Sub) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_sub(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int32Div) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .int32_div(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Uint32Div) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .uint32_div(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int64Div) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .int64_div(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Uint64Div) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .uint64_div(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int32Mod) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .int32_mod(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Uint32Mod) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .uint32_mod(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int64Mod) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .int64_mod(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Uint64Mod) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .uint64_mod(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int32MulHigh) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .int32_mul_overflown_bits(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int64MulHigh) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .int64_mul_overflown_bits(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Uint32MulHigh) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .uint32_mul_overflown_bits(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Uint64MulHigh) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .uint64_mul_overflown_bits(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float32Add) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float32_add(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float64Add) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_add(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float32Sub) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float32_sub(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float64Sub) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_sub(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float64Mul) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_mul(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float32Mul) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float32_mul(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float32Div) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float32_div(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float64Div) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_div(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float32Min) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float32_min(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float64Min) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_min(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float32Max) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float32_max(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float64Max) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_max(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float64Mod) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_mod(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float64Pow) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_power(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float64Atan2) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_atan2(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Word32Shr) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_shift_right_logical(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Word64Shr) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_shift_right_logical(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Word32Shl) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_shift_left(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Word64Shl) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_shift_left(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Word32Rol) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_rotate_left(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Word64Rol) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_rotate_left(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Word32Ror) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_rotate_right(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Word64Ror) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_rotate_right(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float32Equal) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float32_equal(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float64Equal) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_equal(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int32LessThan) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .int32_less_than(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int64LessThan) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .int64_less_than(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Uint32LessThan) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .uint32_less_than(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Uint64LessThan) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .uint64_less_than(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float32LessThan) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float32_less_than(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float64LessThan) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_less_than(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int32LessThanOrEqual) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .int32_less_than_or_equal(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int64LessThanOrEqual) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .int64_less_than_or_equal(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Uint32LessThanOrEqual) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .uint32_less_than_or_equal(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Uint64LessThanOrEqual) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .uint64_less_than_or_equal(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float32LessThanOrEqual) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float32_less_than_or_equal(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Float64LessThanOrEqual) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_less_than_or_equal(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int32AddWithOverflow) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .int32_add_check_overflow(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int64AddWithOverflow) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .int64_add_check_overflow(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int32MulWithOverflow) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .int32_mul_check_overflow(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int64MulWithOverflow) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .int64_mul_check_overflow(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int32SubWithOverflow) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .int32_sub_check_overflow(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Int64SubWithOverflow) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .int64_sub_check_overflow(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::Word32Equal) => {
                let left = self.map(node.input_at(0));
                let right = self.map(node.input_at(1));
                // Unfortunately, CSA produces Word32Equal for tagged comparison.
                if matches!(self.pipeline_kind, TurboshaftPipelineKind::CSA) {
                    // We need to detect these cases and construct a consistent graph.
                    let left_is_tagged = representations::eq(
                        self.asm().output_graph().get_mut(left).outputs_rep().at(0).base,
                        RegisterRepresentation::tagged().base,
                    );
                    let right_is_tagged = representations::eq(
                        self.asm().output_graph().get_mut(right).outputs_rep().at(0).base,
                        RegisterRepresentation::tagged().base,
                    );
                    if left_is_tagged && right_is_tagged {
                        return rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                        )
                        .tagged_equal(
                            V::from_v_object(V::cast_op_index(left)),
                            V::from_v_object(V::cast_op_index(right)),
                        )
                        .base;
                    } else if left_is_tagged {
                        return rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                        )
                        .word32_equal(
                            ConstOrV::from_v(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .truncate_word_ptr_to_word32(ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .bitcast_tagged_to_word_ptr(V::cast_op_index(left)),
                                )),
                            ),
                            ConstOrV::from_v(V::<Word32>::cast_op_index(right)),
                        )
                        .base;
                    } else if right_is_tagged {
                        return rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                        )
                        .word32_equal(
                            ConstOrV::from_v(V::<Word32>::cast_op_index(left)),
                            ConstOrV::from_v(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .truncate_word_ptr_to_word32(ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .bitcast_tagged_to_word_ptr(V::cast_op_index(right)),
                                )),
                            ),
                        )
                        .base;
                    }
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_equal(
                        ConstOrV::from_v(V::<Word32>::cast_op_index(left)),
                        ConstOrV::from_v(V::<Word32>::cast_op_index(right)),
                    )
                    .base
            }
            Some(IrOpcodeValue::Word64Equal) => {
                let left = self.map(node.input_at(0));
                let right = self.map(node.input_at(1));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_equal(
                        ConstOrV::from_v(V::<Word64>::cast_op_index(left)),
                        ConstOrV::from_v(V::<Word64>::cast_op_index(right)),
                    )
                    .base
            }
            Some(IrOpcodeValue::Word64Sar | IrOpcodeValue::Word32Sar) => {
                let mut rep: WordRepresentation = if opcode as i32 == IrOpcodeValue::Word64Sar as i32 {
                    WordRepresentation::word64()
                } else {
                    WordRepresentation::word32()
                };
                let mut kind = ShiftOpKind::ShiftRightArithmeticShiftOutZeros;
                match shift_kind_of(op) {
                    ShiftKind::ShiftOutZeros => {
                        kind = ShiftOpKind::ShiftRightArithmeticShiftOutZeros;
                    }
                    ShiftKind::Normal => {
                        kind = ShiftOpKind::ShiftRightArithmetic;
                    }
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .shift(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                        kind,
                        rep,
                    )
                    .base
            }
            Some(IrOpcodeValue::Word32ReverseBytes) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_reverse_bytes(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Word64ReverseBytes) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_reverse_bytes(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Word32Clz) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_count_leading_zeros(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Word64Clz) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_count_leading_zeros(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Word32Ctz) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_count_trailing_zeros(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Word64Ctz) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_count_trailing_zeros(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Word32Popcnt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_pop_count(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Word64Popcnt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_pop_count(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::SignExtendWord8ToInt32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_sign_extend8(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::SignExtendWord16ToInt32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_sign_extend16(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::SignExtendWord8ToInt64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_sign_extend8(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::SignExtendWord16ToInt64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_sign_extend16(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Int32AbsWithOverflow) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .int32_abs_check_overflow(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Int64AbsWithOverflow) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .int64_abs_check_overflow(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float32Abs) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float32_abs(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Abs) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_abs(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float32Neg) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float32_negate(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Neg) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_negate(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64SilenceNaN) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_silence_nan(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float32RoundDown) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float32_round_down(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64RoundDown) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_round_down(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float32RoundUp) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float32_round_up(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64RoundUp) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_round_up(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float32RoundTruncate) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float32_round_to_zero(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64RoundTruncate) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_round_to_zero(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float32RoundTiesEven) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float32_round_ties_even(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64RoundTiesEven) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_round_ties_even(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Log) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_log(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float32Sqrt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float32_sqrt(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Sqrt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_sqrt(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Exp) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_exp(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Expm1) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_expm1(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Sin) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_sin(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Cos) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_cos(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Sinh) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_sinh(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Cosh) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_cosh(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Asin) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_asin(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Acos) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_acos(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Asinh) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_asinh(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Acosh) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_acosh(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Tan) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_tan(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Tanh) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_tanh(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Log2) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_log2(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Log10) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_log10(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Log1p) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_log1p(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Atan) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_atan(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Atanh) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_atanh(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64Cbrt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_cbrt(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::BitcastFloat32ToInt32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bitcast_float32_to_word32(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::BitcastInt32ToFloat32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bitcast_word32_to_float32(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::BitcastFloat64ToInt64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bitcast_float64_to_word64(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::BitcastInt64ToFloat64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bitcast_word64_to_float64(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::ChangeUint32ToUint64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_uint32_to_uint64(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::ChangeInt32ToInt64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_int32_to_int64(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::SignExtendWord32ToInt64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_int32_to_int64(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::ChangeFloat32ToFloat64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_float32_to_float64(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::ChangeFloat64ToInt32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .reversible_float64_to_int32(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::ChangeFloat64ToInt64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .reversible_float64_to_int64(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::ChangeFloat64ToUint32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .reversible_float64_to_uint32(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::ChangeFloat64ToUint64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .reversible_float64_to_uint64(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::ChangeInt32ToFloat64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_int32_to_float64(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::ChangeInt64ToFloat64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .reversible_int64_to_float64(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::ChangeUint32ToFloat64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_uint32_to_float64(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::RoundFloat64ToInt32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .truncate_float64_to_int32_overflow_undefined_2(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::RoundInt32ToFloat32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_int32_to_float32(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::RoundInt64ToFloat32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_int64_to_float32(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::RoundInt64ToFloat64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_int64_to_float64(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::RoundUint32ToFloat32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_uint32_to_float32(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::RoundUint64ToFloat32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_uint64_to_float32(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::RoundUint64ToFloat64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_uint64_to_float64(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::TruncateFloat64ToFloat32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .truncate_float64_to_float32(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::TruncateFloat64ToUint32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .truncate_float64_to_uint32_overflow_undefined(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::TruncateFloat64ToWord32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .js_truncate_float64_to_word32(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::TryTruncateFloat32ToInt64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .try_truncate_float32_to_int64(V::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::TryTruncateFloat32ToUint64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .try_truncate_float32_to_uint64(V::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::TryTruncateFloat64ToInt32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .try_truncate_float64_to_int32(V::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::TryTruncateFloat64ToInt64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .try_truncate_float64_to_int64(V::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::TryTruncateFloat64ToUint32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .try_truncate_float64_to_uint32(V::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::TryTruncateFloat64ToUint64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .try_truncate_float64_to_uint64(V::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64ExtractLowWord32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_extract_low_word32(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Float64ExtractHighWord32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_extract_high_word32(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::TruncateFloat64ToFloat16RawBits) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .truncate_float64_to_float16_raw_bits(V::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::ChangeFloat16RawBitsToFloat64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_float16_raw_bits_to_float64(V::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::NumberSilenceNaN) => {
                rt::dcheck!(matches!(silence_nan_mode_of(node.op()), SilenceNanMode::PreserveUndefined));
                let input = V::<index::Float64>::from_op_index(self.map(node.input_at(0)));
                let input_op = self.asm().output_graph().get_mut(input.base);
                // TODO(nicohartmann): Could do this earlier (e.g.
                // SimplifiedOperatorReducer).
                let constant = input_op
                    .try_cast_mut_op_mask_t::<ConstantOp, { OpMaskT::<ConstantOp, 0xff000000ff, 12884901971>::VALUE }>(
                    );
                if !constant.is_null() {
                    if constant.float64().is_nan() && !constant.float64().is_undefined_nan() {
                        return rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                        )
                        .float64_constant_f64(f64::NAN)
                        .base;
                    }
                    return rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                    )
                    .float64_constant(constant.float64())
                    .base;
                }
                let convert_op = input_op.try_cast_mut::<ConvertJSPrimitiveToUntaggedOp, { OperationT::<ConvertJSPrimitiveToUntaggedOp>::OPCODE as u8 }>();
                check_not_null!(convert_op, c"(convert_op) != nullptr");
                let _cmp = matches!(convert_op.kind, ConvertJSPrimitiveToUntaggedOpUntaggedKind::HoleyFloat64);
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"convert_op->kind == ConvertJSPrimitiveToUntaggedOp::UntaggedKind::kHoleyFloat64"
                );
                let _cmp = matches!(
                    convert_op.input_assumptions,
                    ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball
                );
                rt::check!(_cmp, v8_fatal, c"convert_op->input_assumptions == ConvertJSPrimitiveToUntaggedOp::InputAssumptions::kNumberOrOddball");
                input.base
            }
            Some(IrOpcodeValue::TruncateInt64ToInt32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .truncate_word64_to_word32(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::TruncateFloat32ToInt32) => {
                match *op_parameter::<TruncateKind, OpEqualTo<TruncateKind>, OpHash<TruncateKind>>(node.op()) {
                    TruncateKind::ArchitectureDefault => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .truncate_float32_to_int32_overflow_undefined(ConstOrV::from_op_index(
                                self.map(node.input_at(0)),
                            ))
                            .base
                    }
                    TruncateKind::SetOverflowToMin => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .truncate_float32_to_int32_overflow_to_min(ConstOrV::from_op_index(
                                self.map(node.input_at(0)),
                            ))
                            .base
                    }
                }
            }
            Some(IrOpcodeValue::TruncateFloat32ToUint32) => {
                match *op_parameter::<TruncateKind, OpEqualTo<TruncateKind>, OpHash<TruncateKind>>(node.op()) {
                    TruncateKind::ArchitectureDefault => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .truncate_float32_to_uint32_overflow_undefined(ConstOrV::from_op_index(
                                self.map(node.input_at(0)),
                            ))
                            .base
                    }
                    TruncateKind::SetOverflowToMin => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .truncate_float32_to_uint32_overflow_to_min(ConstOrV::from_op_index(
                                self.map(node.input_at(0)),
                            ))
                            .base
                    }
                }
            }
            Some(IrOpcodeValue::TruncateFloat64ToInt64) => {
                match *op_parameter::<TruncateKind, OpEqualTo<TruncateKind>, OpHash<TruncateKind>>(node.op()) {
                    TruncateKind::ArchitectureDefault => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .truncate_float64_to_int64_overflow_undefined(ConstOrV::from_op_index(
                                self.map(node.input_at(0)),
                            ))
                            .base
                    }
                    TruncateKind::SetOverflowToMin => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .truncate_float64_to_int64_overflow_to_min(ConstOrV::from_op_index(
                                self.map(node.input_at(0)),
                            ))
                            .base
                    }
                }
            }
            Some(IrOpcodeValue::Float64InsertLowWord32) => {
                let low = self.map_as::<Word32>(node.input_at(1));
                let high: V<Word32> = if matches!(node.input_at(0).opcode(), IrOpcodeValue::Float64InsertHighWord32) {
                    // We can turn this into a single operation.
                    self.map_as::<Word32>(node.input_at(0).input_at(1))
                } else {
                    // We need to extract the high word to combine it.
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .float64_extract_high_word32(ConstOrV::from_op_index(self.map(node.input_at(0))))
                };
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bitcast_word32_pair_to_float64(ConstOrV::from_v(high), ConstOrV::from_v(low))
                    .base
            }
            Some(IrOpcodeValue::Float64InsertHighWord32) => {
                let high = self.map_as::<Word32>(node.input_at(1));
                let low: V<Word32> = if matches!(node.input_at(0).opcode(), IrOpcodeValue::Float64InsertLowWord32) {
                    // We can turn this into a single operation.
                    self.map_as::<Word32>(node.input_at(0).input_at(1))
                } else {
                    // We need to extract the low word to combine it.
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .float64_extract_low_word32(ConstOrV::from_v(self.map_as::<index::Float64>(node.input_at(0))))
                };
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bitcast_word32_pair_to_float64(ConstOrV::from_v(high), ConstOrV::from_v(low))
                    .base
            }
            Some(IrOpcodeValue::BitcastTaggedToWord) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bitcast_tagged_to_word_ptr(V::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::BitcastWordToTagged) => {
                let input = V::<Word64>::from_op_index(self.map(node.input_at(0)));
                if matches!(self.pipeline_kind, TurboshaftPipelineKind::CSA) {
                    // TODO(nicohartmann@): This is currently required to properly compile
                    // builtins. We should fix them and remove this.
                    let load = self
                        .asm()
                        .output_graph()
                        .get_mut(input.base)
                        .try_cast_mut::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>();
                    if !load.is_null() {
                        check_eq!(2, node.input_at(0).use_count(), c"2 == node->InputAt(0)->UseCount()");
                        check!(
                            all_equal_node_uses(node.input_at(0).uses(), node.p()),
                            c"base::all_equal(node->InputAt(0)->uses(), node)"
                        );
                        // CSA produces the pattern
                        //   bitcast_word_to_tagged(Load<RawPtr>(...))
                        // which is not safe to translate to Turboshaft, because
                        // LateLoadElimination can potentially merge this with an identical
                        // untagged load that would be unsound in presence of a GC.
                        check!(eq_memory_representation(load.loaded_rep, MemoryRepresentation::uint_ptr()) || eq_memory_representation(load.loaded_rep, if is64() { MemoryRepresentation::int64() } else { MemoryRepresentation::int32() }), c"load->loaded_rep == MemoryRepresentation::UintPtr() || load->loaded_rep == (Is64() ? MemoryRepresentation::Int64() : MemoryRepresentation::Int32())");
                        let _cmp = cmp_eq_impl_lhs_register_representation(
                            load.result_rep,
                            RegisterRepresentation::word_ptr(),
                        );
                        rt::check!(_cmp, v8_fatal, c"load->result_rep == RegisterRepresentation::WordPtr()");
                        // In this case we turn the load into a tagged load directly...
                        load.m().loaded_rep = MemoryRepresentation::uncompressed_tagged_pointer();
                        load.m().result_rep = RegisterRepresentation::tagged();
                        // ... and skip the bitcast.
                        return input.base;
                    }
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bitcast_word_ptr_to_tagged::<Object>(ConstOrV::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::NumberIsFinite) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_is(V::from_op_index(self.map(node.input_at(0))), NumericKind::Finite)
                    .base
            }
            Some(IrOpcodeValue::NumberIsInteger) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_is(V::from_op_index(self.map(node.input_at(0))), NumericKind::Integer)
                    .base
            }
            Some(IrOpcodeValue::NumberIsSafeInteger) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_is(V::from_op_index(self.map(node.input_at(0))), NumericKind::SafeInteger)
                    .base
            }
            Some(IrOpcodeValue::NumberIsFloat64Hole) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_is(V::from_op_index(self.map(node.input_at(0))), NumericKind::Float64Hole)
                    .base
            }
            Some(IrOpcodeValue::NumberIsMinusZero) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_is(V::from_op_index(self.map(node.input_at(0))), NumericKind::MinusZero)
                    .base
            }
            Some(IrOpcodeValue::NumberIsNaN) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_is(V::from_op_index(self.map(node.input_at(0))), NumericKind::NaN)
                    .base
            }
            Some(IrOpcodeValue::ObjectIsMinusZero) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .object_is_numeric_value(
                        V::from_op_index(self.map(node.input_at(0))),
                        NumericKind::MinusZero,
                        FloatRepresentation::float64(),
                    )
                    .base
            }
            Some(IrOpcodeValue::ObjectIsNaN) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .object_is_numeric_value(
                        V::from_op_index(self.map(node.input_at(0))),
                        NumericKind::NaN,
                        FloatRepresentation::float64(),
                    )
                    .base
            }
            Some(IrOpcodeValue::ObjectIsFiniteNumber) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .object_is_numeric_value(
                        V::from_op_index(self.map(node.input_at(0))),
                        NumericKind::Finite,
                        FloatRepresentation::float64(),
                    )
                    .base
            }
            Some(IrOpcodeValue::ObjectIsInteger) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .object_is_numeric_value(
                        V::from_op_index(self.map(node.input_at(0))),
                        NumericKind::Integer,
                        FloatRepresentation::float64(),
                    )
                    .base
            }
            Some(IrOpcodeValue::ObjectIsSafeInteger) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .object_is_numeric_value(
                        V::from_op_index(self.map(node.input_at(0))),
                        NumericKind::SafeInteger,
                        FloatRepresentation::float64(),
                    )
                    .base
            }
            Some(IrOpcodeValue::ObjectIsArrayBufferView) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .object_is(
                        V::from_op_index(self.map(node.input_at(0))),
                        ObjectIsOpKind::ArrayBufferView,
                        ObjectIsOpInputAssumptions::None,
                    )
                    .base
            }
            Some(IrOpcodeValue::ObjectIsBigInt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .object_is(
                        V::from_op_index(self.map(node.input_at(0))),
                        ObjectIsOpKind::BigInt,
                        ObjectIsOpInputAssumptions::None,
                    )
                    .base
            }
            Some(IrOpcodeValue::ObjectIsCallable) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .object_is(
                        V::from_op_index(self.map(node.input_at(0))),
                        ObjectIsOpKind::Callable,
                        ObjectIsOpInputAssumptions::None,
                    )
                    .base
            }
            Some(IrOpcodeValue::ObjectIsConstructor) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .object_is(
                        V::from_op_index(self.map(node.input_at(0))),
                        ObjectIsOpKind::Constructor,
                        ObjectIsOpInputAssumptions::None,
                    )
                    .base
            }
            Some(IrOpcodeValue::ObjectIsDetectableCallable) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .object_is(
                        V::from_op_index(self.map(node.input_at(0))),
                        ObjectIsOpKind::DetectableCallable,
                        ObjectIsOpInputAssumptions::None,
                    )
                    .base
            }
            Some(IrOpcodeValue::ObjectIsNonCallable) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .object_is(
                        V::from_op_index(self.map(node.input_at(0))),
                        ObjectIsOpKind::NonCallable,
                        ObjectIsOpInputAssumptions::None,
                    )
                    .base
            }
            Some(IrOpcodeValue::ObjectIsNumber) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .object_is(
                        V::from_op_index(self.map(node.input_at(0))),
                        ObjectIsOpKind::Number,
                        ObjectIsOpInputAssumptions::None,
                    )
                    .base
            }
            Some(IrOpcodeValue::ObjectIsReceiver) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .object_is(
                        V::from_op_index(self.map(node.input_at(0))),
                        ObjectIsOpKind::Receiver,
                        ObjectIsOpInputAssumptions::None,
                    )
                    .base
            }
            Some(IrOpcodeValue::ObjectIsSmi) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .object_is(
                        V::from_op_index(self.map(node.input_at(0))),
                        ObjectIsOpKind::Smi,
                        ObjectIsOpInputAssumptions::None,
                    )
                    .base
            }
            Some(IrOpcodeValue::ObjectIsString) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .object_is(
                        V::from_op_index(self.map(node.input_at(0))),
                        ObjectIsOpKind::String,
                        ObjectIsOpInputAssumptions::None,
                    )
                    .base
            }
            Some(IrOpcodeValue::ObjectIsSymbol) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .object_is(
                        V::from_op_index(self.map(node.input_at(0))),
                        ObjectIsOpKind::Symbol,
                        ObjectIsOpInputAssumptions::None,
                    )
                    .base
            }
            Some(IrOpcodeValue::ObjectIsUndetectable) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .object_is(
                        V::from_op_index(self.map(node.input_at(0))),
                        ObjectIsOpKind::Undetectable,
                        ObjectIsOpInputAssumptions::None,
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckInternalizedString) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let input = V::<Object>::from_op_index(self.map(node.input_at(0)));
                let check =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .object_is(input, ObjectIsOpKind::InternalizedString, ObjectIsOpInputAssumptions::HeapObject);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        check,
                        *dominating_frame_state,
                        DeoptimizeReason::WrongInstanceType,
                        Ptr::to(&mut FeedbackSource::new()),
                    );
                input.base
            }
            Some(IrOpcodeValue::CheckNumber) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let input = V::<Object>::from_op_index(self.map(node.input_at(0)));
                let check =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .object_is(input, ObjectIsOpKind::Number, ObjectIsOpInputAssumptions::None);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        check,
                        *dominating_frame_state,
                        DeoptimizeReason::NotANumber,
                        check_parameters_of(op).feedback(),
                    );
                input.base
            }
            Some(IrOpcodeValue::CheckNumberOrUndefined) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let input = V::<Object>::from_op_index(self.map(node.input_at(0)));
                let check =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .object_is(input, ObjectIsOpKind::NumberOrUndefined, ObjectIsOpInputAssumptions::None);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        check,
                        *dominating_frame_state,
                        DeoptimizeReason::NotANumber,
                        check_parameters_of(op).feedback(),
                    );
                input.base
            }
            Some(IrOpcodeValue::CheckNumberFitsInt32) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let input = V::<Object>::from_op_index(self.map(node.input_at(0)));
                let check =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .object_is(input, ObjectIsOpKind::NumberFitsInt32, ObjectIsOpInputAssumptions::None);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        check,
                        *dominating_frame_state,
                        DeoptimizeReason::NotInt32,
                        check_parameters_of(op).feedback(),
                    );
                input.base
            }
            Some(IrOpcodeValue::CheckReceiver) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let input = V::<Object>::from_op_index(self.map(node.input_at(0)));
                let check =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .object_is(input, ObjectIsOpKind::Receiver, ObjectIsOpInputAssumptions::HeapObject);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        check,
                        *dominating_frame_state,
                        DeoptimizeReason::NotAJavaScriptObject,
                        Ptr::to(&mut FeedbackSource::new()),
                    );
                input.base
            }
            Some(IrOpcodeValue::CheckReceiverOrNullOrUndefined) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let input = V::<Object>::from_op_index(self.map(node.input_at(0)));
                let check =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .object_is(
                            input,
                            ObjectIsOpKind::ReceiverOrNullOrUndefined,
                            ObjectIsOpInputAssumptions::HeapObject,
                        );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        check,
                        *dominating_frame_state,
                        DeoptimizeReason::NotAJavaScriptObjectOrNullOrUndefined,
                        Ptr::to(&mut FeedbackSource::new()),
                    );
                input.base
            }
            Some(IrOpcodeValue::CheckString) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let input = V::<Object>::from_op_index(self.map(node.input_at(0)));
                let check =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .object_is(input, ObjectIsOpKind::String, ObjectIsOpInputAssumptions::HeapObject);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        check,
                        *dominating_frame_state,
                        DeoptimizeReason::NotAString,
                        check_parameters_of(op).feedback(),
                    );
                input.base
            }
            Some(IrOpcodeValue::CheckStringOrStringWrapper) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let input = V::<Object>::from_op_index(self.map(node.input_at(0)));
                let check =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .object_is(
                            input,
                            ObjectIsOpKind::StringOrStringWrapper,
                            ObjectIsOpInputAssumptions::HeapObject,
                        );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        check,
                        *dominating_frame_state,
                        DeoptimizeReason::NotAStringOrStringWrapper,
                        check_parameters_of(op).feedback(),
                    );
                input.base
            }
            Some(IrOpcodeValue::CheckStringOrOddball) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let input = V::<Object>::from_op_index(self.map(node.input_at(0)));
                let check =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .object_is(input, ObjectIsOpKind::StringOrOddball, ObjectIsOpInputAssumptions::HeapObject);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        check,
                        *dominating_frame_state,
                        DeoptimizeReason::NotAStringOrOddball,
                        check_parameters_of(op).feedback(),
                    );
                input.base
            }
            Some(IrOpcodeValue::CheckSymbol) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let input = V::<Object>::from_op_index(self.map(node.input_at(0)));
                let check =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .object_is(input, ObjectIsOpKind::Symbol, ObjectIsOpInputAssumptions::HeapObject);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        check,
                        *dominating_frame_state,
                        DeoptimizeReason::NotASymbol,
                        Ptr::to(&mut FeedbackSource::new()),
                    );
                input.base
            }
            Some(IrOpcodeValue::CheckBigInt) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let input = V::<Object>::from_op_index(self.map(node.input_at(0)));
                let check =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .object_is(input, ObjectIsOpKind::BigInt, ObjectIsOpInputAssumptions::None);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        check,
                        *dominating_frame_state,
                        DeoptimizeReason::NotABigInt,
                        check_parameters_of(op).feedback(),
                    );
                input.base
            }
            Some(IrOpcodeValue::CheckedBigIntToBigInt64) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let input = V::<Object>::from_op_index(self.map(node.input_at(0)));
                let check =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .object_is(input, ObjectIsOpKind::BigInt64, ObjectIsOpInputAssumptions::BigInt);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        check,
                        *dominating_frame_state,
                        DeoptimizeReason::NotABigInt64,
                        check_parameters_of(op).feedback(),
                    );
                input.base
            }
            Some(IrOpcodeValue::PlainPrimitiveToNumber) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_plain_primitive_to_number(V::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::PlainPrimitiveToWord32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int32,
                        ConvertJSPrimitiveToUntaggedOpInputAssumptions::PlainPrimitive,
                    )
                    .base
            }
            Some(IrOpcodeValue::PlainPrimitiveToFloat64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64,
                        ConvertJSPrimitiveToUntaggedOpInputAssumptions::PlainPrimitive,
                    )
                    .base
            }
            Some(IrOpcodeValue::ConvertTaggedHoleToUndefined) => {
                let input = V::<Object>::from_op_index(self.map(node.input_at(0)));
                let is_the_hole =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .tagged_equal(
                            V::from_v_object(input),
                            V::from_v_the_hole(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .heap_constant(self.isolate.factory().the_hole_value()),
                            ),
                        );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .conditional::<Undefined>(
                        ConstOrV::from_v(is_the_hole),
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .heap_constant(self.isolate.factory().undefined_value()),
                        input,
                        BranchHint::False,
                    )
                    .base
            }
            Some(IrOpcodeValue::ConvertReceiver) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_object(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        convert_receiver_mode_of(node.op()),
                    )
                    .base
            }
            Some(IrOpcodeValue::ToBoolean) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_to_boolean(V::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::NumberToString) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_number_to_string(V::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::StringToNumber) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_string_to_number(V::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::ChangeTaggedToTaggedSigned) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertOpKind::NumberOrOddball,
                        ConvertOpKind::Smi,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeTaggedToTaggedPointer) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_to_heap_object(V::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::CheckedTaggedToTaggedSigned) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let input = V::<Object>::from_op_index(self.map(node.input_at(0)));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .object_is_smi(input),
                        *dominating_frame_state,
                        DeoptimizeReason::NotASmi,
                        check_parameters_of(node.op()).feedback(),
                    );
                input.base
            }
            Some(IrOpcodeValue::CheckedTaggedToTaggedPointer) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let input = V::<Object>::from_op_index(self.map(node.input_at(0)));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize_if_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .object_is_smi(input),
                        *dominating_frame_state,
                        DeoptimizeReason::Smi,
                        check_parameters_of(node.op()).feedback(),
                    );
                input.base
            }
            Some(IrOpcodeValue::ChangeInt32ToTagged) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_untagged_to_js_primitive(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
                        V::<Word32>::REP.base,
                        ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeUint32ToTagged) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_untagged_to_js_primitive(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
                        V::<Word32>::REP.base,
                        ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeInt64ToTagged) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_untagged_to_js_primitive(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
                        V::<Word64>::REP.base,
                        ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeUint64ToTagged) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_untagged_to_js_primitive(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
                        V::<Word64>::REP.base,
                        ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeFloat64ToTaggedPointer) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_untagged_to_js_primitive(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber,
                        V::<index::Float64>::REP.base,
                        ConvertUntaggedToJSPrimitiveOpInputInterpretation::Double,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeInt64ToBigInt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_untagged_to_js_primitive(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::BigInt,
                        V::<Word64>::REP.base,
                        ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeUint64ToBigInt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_untagged_to_js_primitive(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::BigInt,
                        V::<Word64>::REP.base,
                        ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeInt31ToTaggedSigned) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_untagged_to_js_primitive(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi,
                        V::<Word32>::REP.base,
                        ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeBitToTagged) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_untagged_to_js_primitive(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Boolean,
                        V::<Word32>::REP.base,
                        ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
                    .base
            }
            Some(IrOpcodeValue::StringFromSingleCharCode) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_untagged_to_js_primitive(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String,
                        V::<Word32>::REP.base,
                        ConvertUntaggedToJSPrimitiveOpInputInterpretation::CharCode,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
                    .base
            }
            Some(IrOpcodeValue::StringFromSingleCodePoint) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_untagged_to_js_primitive(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String,
                        V::<Word32>::REP.base,
                        ConvertUntaggedToJSPrimitiveOpInputInterpretation::CodePoint,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeFloat64HoleToTagged) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_untagged_to_js_primitive(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined,
                        V::<index::Float64>::REP.base,
                        ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrHole,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeFloat64OrUndefinedOrHoleToTagged) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_untagged_to_js_primitive(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined,
                        V::<index::Float64>::REP.base,
                        ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrUndefinedOrHole,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeFloat64ToTagged) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_untagged_to_js_primitive(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
                        RegisterRepresentation::float64(),
                        ConvertUntaggedToJSPrimitiveOpInputInterpretation::Double,
                        check_minus_zero_mode_of(node.op()),
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeFloat64OrUndefinedToTagged) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_untagged_to_js_primitive(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined,
                        RegisterRepresentation::float64(),
                        ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrUndefined,
                        check_minus_zero_mode_of(node.op()),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedInt32ToTaggedSigned) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_word_to_smi_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        V::<Word32>::REP.base,
                        ConvertWordToSmiOrDeoptOpInputInterpretation::Signed,
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedUint32ToTaggedSigned) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_word_to_smi_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        V::<Word32>::REP.base,
                        ConvertWordToSmiOrDeoptOpInputInterpretation::Unsigned,
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedInt64ToTaggedSigned) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_word_to_smi_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        V::<Word64>::REP.base,
                        ConvertWordToSmiOrDeoptOpInputInterpretation::Signed,
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedUint64ToTaggedSigned) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_word_to_smi_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        V::<Word64>::REP.base,
                        ConvertWordToSmiOrDeoptOpInputInterpretation::Unsigned,
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeTaggedSignedToInt32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int32,
                        ConvertJSPrimitiveToUntaggedOpInputAssumptions::Smi,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeTaggedSignedToInt64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int64,
                        ConvertJSPrimitiveToUntaggedOpInputAssumptions::Smi,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeTaggedToBit) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertJSPrimitiveToUntaggedOpUntaggedKind::Bit,
                        ConvertJSPrimitiveToUntaggedOpInputAssumptions::Boolean,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeSmiOrHoleToFloat64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64,
                        ConvertJSPrimitiveToUntaggedOpInputAssumptions::SmiOrHole,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeNumberOrHoleToFloat64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64,
                        ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrHole,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeTaggedToInt32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int32,
                        ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeTaggedToUint32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertJSPrimitiveToUntaggedOpUntaggedKind::Uint32,
                        ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeTaggedToInt64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int64,
                        ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                    )
                    .base
            }
            Some(IrOpcodeValue::ChangeTaggedToFloat64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64,
                        ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                    )
                    .base
            }
            Some(IrOpcodeValue::TruncateTaggedToFloat64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64,
                        ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                    )
                    .base
            }
            Some(IrOpcodeValue::TruncateTaggedToFloat64PreserveUndefined) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged(
                        V::from_op_index(self.map(node.input_at(0))),
                        ConvertJSPrimitiveToUntaggedOpUntaggedKind::HoleyFloat64,
                        ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                    )
                    .base
            }
            Some(IrOpcodeValue::TruncateNumberOrOddballToWord32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .truncate_js_primitive_to_untagged(
                        V::from_op_index(self.map(node.input_at(0))),
                        TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32,
                        TruncateJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                    )
                    .base
            }
            Some(IrOpcodeValue::TruncateBigIntToWord64) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .truncate_js_primitive_to_untagged(
                        V::from_op_index(self.map(node.input_at(0))),
                        TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int64,
                        TruncateJSPrimitiveToUntaggedOpInputAssumptions::BigInt,
                    )
                    .base
            }
            Some(IrOpcodeValue::TruncateTaggedToBit) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .truncate_js_primitive_to_untagged(
                        V::from_op_index(self.map(node.input_at(0))),
                        TruncateJSPrimitiveToUntaggedOpUntaggedKind::Bit,
                        TruncateJSPrimitiveToUntaggedOpInputAssumptions::Object,
                    )
                    .base
            }
            Some(IrOpcodeValue::TruncateTaggedPointerToBit) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .truncate_js_primitive_to_untagged(
                        V::from_op_index(self.map(node.input_at(0))),
                        TruncateJSPrimitiveToUntaggedOpUntaggedKind::Bit,
                        TruncateJSPrimitiveToUntaggedOpInputAssumptions::HeapObject,
                    )
                    .base
            }
            Some(IrOpcodeValue::TruncateSmiOrHoleToWord32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .truncate_js_primitive_to_untagged(
                        V::from_op_index(self.map(node.input_at(0))),
                        TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32,
                        TruncateJSPrimitiveToUntaggedOpInputAssumptions::SmiOrHole,
                    )
                    .base
            }
            Some(IrOpcodeValue::TruncateNumberOrOddballOrHoleToWord32) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .truncate_js_primitive_to_untagged(
                        V::from_op_index(self.map(node.input_at(0))),
                        TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32,
                        TruncateJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddballOrHole,
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedTruncateTaggedToWord32) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                match check_tagged_input_parameters_of(node.op()).mode() {
                    CheckTaggedInputMode::AdditiveSafeInteger => {
                        input_requirement = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::AdditiveSafeInteger;
                    }
                    CheckTaggedInputMode::Number => {
                        input_requirement = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number;
                    }
                    CheckTaggedInputMode::NumberOrBoolean => {
                        input_requirement = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrBoolean;
                    }
                    CheckTaggedInputMode::NumberOrOddball => {
                        input_requirement = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrOddball;
                    }
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .truncate_js_primitive_to_word32_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        input_requirement,
                        *check_tagged_input_parameters_of(node.op()).feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedUint32ToInt32) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        ChangeOrDeoptOpKind::Uint32ToInt32,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedInt64ToInt32) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        ChangeOrDeoptOpKind::Int64ToInt32,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedUint64ToInt32) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        ChangeOrDeoptOpKind::Uint64ToInt32,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedUint64ToInt64) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        ChangeOrDeoptOpKind::Uint64ToInt64,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedFloat64ToInt32) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_minus_zero_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        ChangeOrDeoptOpKind::Float64ToInt32,
                        params.mode(),
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedInt64ToAdditiveSafeInteger) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        ChangeOrDeoptOpKind::Int64ToAdditiveSafeInteger,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedFloat64ToAdditiveSafeInteger) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_minus_zero_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        ChangeOrDeoptOpKind::Float64ToAdditiveSafeInteger,
                        params.mode(),
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedFloat64ToInt64) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_minus_zero_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        ChangeOrDeoptOpKind::Float64ToInt64,
                        params.mode(),
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedFloat64ToUint64) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_minus_zero_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        ChangeOrDeoptOpKind::Float64ToUint64,
                        params.mode(),
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedInt32ToUint64) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        ChangeOrDeoptOpKind::Int32ToUint64,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedInt64ToUint64) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        ChangeOrDeoptOpKind::Int64ToUint64,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedTaggedToInt32) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_minus_zero_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number,
                        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Int32,
                        params.mode(),
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedTaggedToAdditiveSafeInteger) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_minus_zero_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number,
                        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::AdditiveSafeInteger,
                        params.mode(),
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedTaggedToInt64) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_minus_zero_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number,
                        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Int64,
                        params.mode(),
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedTaggedToUint64) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_minus_zero_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number,
                        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Uint64,
                        params.mode(),
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedTaggedToFloat64) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_tagged_input_parameters_of(node.op());
                let mut from_kind = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::AdditiveSafeInteger;
                match params.mode() {
                    CheckTaggedInputMode::AdditiveSafeInteger => {
                        from_kind = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::AdditiveSafeInteger;
                    }
                    CheckTaggedInputMode::Number => {
                        from_kind = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number;
                    }
                    CheckTaggedInputMode::NumberOrBoolean => {
                        from_kind = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrBoolean;
                    }
                    CheckTaggedInputMode::NumberOrOddball => {
                        from_kind = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrOddball;
                    }
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        from_kind,
                        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Float64,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedTaggedToArrayIndex) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrString,
                        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::ArrayIndex,
                        CheckForMinusZeroMode::CheckForMinusZero,
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedTaggedSignedToInt32) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .convert_js_primitive_to_untagged_or_deopt(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Smi,
                        ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Int32,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::Select) => {
                let cond = V::<Word32>::from_op_index(self.map(node.input_at(0)));
                let vtrue = V::<Any>::from_op_index(self.map(node.input_at(1)));
                let vfalse = V::<Any>::from_op_index(self.map(node.input_at(2)));
                let params = select_parameters_of(op);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .select(
                        ConstOrV::from_v(cond),
                        vtrue,
                        vfalse,
                        RegisterRepresentation::from_machine_representation(params.representation()),
                        params.hint(),
                        SelectOpImplementation::Any,
                    )
                    .base
            }
            Some(IrOpcodeValue::Word32Select) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .select(
                        ConstOrV::from_v(self.map_as::<Word32>(node.input_at(0))),
                        self.map_as::<Word32>(node.input_at(1)),
                        self.map_as::<Word32>(node.input_at(2)),
                        RegisterRepresentation::word32(),
                        BranchHint::None,
                        SelectOpImplementation::ForceCMove,
                    )
                    .base
            }
            Some(IrOpcodeValue::Word64Select) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .select(
                        ConstOrV::from_v(self.map_as::<Word32>(node.input_at(0))),
                        self.map_as::<Word64>(node.input_at(1)),
                        self.map_as::<Word64>(node.input_at(2)),
                        RegisterRepresentation::word64(),
                        BranchHint::None,
                        SelectOpImplementation::ForceCMove,
                    )
                    .base
            }
            Some(IrOpcodeValue::Float32Select) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .select(
                        ConstOrV::from_v(self.map_as::<Word32>(node.input_at(0))),
                        self.map_as::<Float32>(node.input_at(1)),
                        self.map_as::<Float32>(node.input_at(2)),
                        RegisterRepresentation::float32(),
                        BranchHint::None,
                        SelectOpImplementation::ForceCMove,
                    )
                    .base
            }
            Some(IrOpcodeValue::Load | IrOpcodeValue::LoadImmutable | IrOpcodeValue::UnalignedLoad) => {
                let loaded_rep = MemoryRepresentation::from_machine_type(load_representation_of(op));
                let mut base = node.input_at(0);
                let index = node.input_at(1);
                let mut kind: LoadOpKind = if opcode as i32 == IrOpcodeValue::UnalignedLoad as i32 {
                    LoadOpKind::raw_unaligned()
                } else {
                    LoadOpKind::raw_aligned()
                };
                if representations::eq(
                    self.asm().output_graph().get_mut(self.map(base)).outputs_rep().at(0).base,
                    RegisterRepresentation::tagged().base,
                ) {
                    kind = LoadOpKind::tagged_base();
                }
                if opcode as i32 == IrOpcodeValue::LoadImmutable as i32 {
                    kind = kind.immutable();
                }
                if matches!(index.opcode(), IrOpcodeValue::Int32Constant) {
                    let mut offset = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(index.op());
                    if kind.tagged_base_bit() {
                        offset = offset.wrapping_add(HEAP_OBJECT_TAG);
                    }
                    return rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                    )
                    .load(self.map(base), kind, loaded_rep, offset);
                }
                if matches!(index.opcode(), IrOpcodeValue::Int64Constant) {
                    let mut offset = *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(index.op());
                    if kind.tagged_base_bit() {
                        offset = offset.wrapping_add(HEAP_OBJECT_TAG as isize);
                    }
                    if is_value_in_range_for_numeric_type::<
                        _,
                        { IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED },
                        IsValueInRangeFastOp_3<i32, isize>,
                        _,
                        DstRangeRelationToSrcRangeImpl<i32, isize>,
                    >(offset)
                    {
                        return rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                        )
                        .load(self.map(base), kind, loaded_rep, offset as i32);
                    }
                }
                let mut offset: i32 = if kind.tagged_base_bit() { HEAP_OBJECT_TAG } else { 0 };
                let element_size_log2: u8 = 0;
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .load_optional_op_index(
                        self.map(base),
                        OptionalOpIndex::from_op_index(self.map(index)),
                        kind,
                        loaded_rep,
                        offset,
                        element_size_log2,
                    )
            }
            Some(IrOpcodeValue::TrappingLoad) => {
                let loaded_rep = MemoryRepresentation::from_machine_type(load_representation_of(op));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .load_optional_op_index(
                        self.map(node.input_at(0)),
                        OptionalOpIndex::from_op_index(self.map(node.input_at(1))),
                        LoadOpKind::trapping(),
                        loaded_rep,
                        0,
                        0,
                    )
            }
            Some(IrOpcodeValue::LoadTrustedPointer) => {
                let params = *op_parameter::<
                    LoadTrustedPointerParameters,
                    OpEqualTo<LoadTrustedPointerParameters>,
                    OpHash<LoadTrustedPointerParameters>,
                >(op);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .load_trusted_pointer(
                        V::from_op_index(self.map(node.input_at(0))),
                        LoadOpKind::tagged_base(),
                        params.tag,
                        params.offset.wrapping_add(HEAP_OBJECT_TAG),
                    )
                    .base
            }
            Some(IrOpcodeValue::Store | IrOpcodeValue::UnalignedStore) => {
                let mut base = self.map(node.input_at(0));
                if matches!(self.pipeline_kind, TurboshaftPipelineKind::CSA) {
                    // TODO(nicohartmann@): This is currently required to properly compile
                    // builtins. We should fix them and remove this.
                    if representations::eq(
                        self.asm().output_graph().get_mut(base).outputs_rep().index(0).base,
                        RegisterRepresentation::tagged().base,
                    ) {
                        base = rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                        )
                        .bitcast_tagged_to_word_ptr(V::from_op_index(base))
                        .base;
                    }
                }
                let aligned = opcode as i32 != IrOpcodeValue::UnalignedStore as i32;
                let store_rep: StoreRepresentation = if aligned {
                    *store_representation_of(op)
                } else {
                    StoreRepresentation::new(*unaligned_store_representation_of(op), WriteBarrierKind::NoWriteBarrier)
                };
                let mut kind: LoadOpKind = if opcode as i32 == IrOpcodeValue::Store as i32 {
                    LoadOpKind::raw_aligned()
                } else {
                    LoadOpKind::raw_unaligned()
                };
                let mut initializing_transitioning = self.inside_region;
                let index = node.input_at(1);
                let mut value = node.input_at(2);
                if matches!(index.opcode(), IrOpcodeValue::Int32Constant) {
                    let mut offset = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(index.op());
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .store(
                            base,
                            self.map(value),
                            kind,
                            MemoryRepresentation::from_machine_representation(store_rep.representation()),
                            store_rep.write_barrier_kind(),
                            offset,
                            initializing_transitioning,
                            TRUSTED_POINTER_NULL_TAG,
                        );
                    return OpIndex::invalid();
                }
                if matches!(index.opcode(), IrOpcodeValue::Int64Constant) {
                    let mut offset = *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(index.op());
                    if is_value_in_range_for_numeric_type::<
                        _,
                        { IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED },
                        IsValueInRangeFastOp_3<i32, isize>,
                        _,
                        DstRangeRelationToSrcRangeImpl<i32, isize>,
                    >(offset)
                    {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .store(
                                base,
                                self.map(value),
                                kind,
                                MemoryRepresentation::from_machine_representation(store_rep.representation()),
                                store_rep.write_barrier_kind(),
                                offset as i32,
                                initializing_transitioning,
                                TRUSTED_POINTER_NULL_TAG,
                            );
                        return OpIndex::invalid();
                    }
                }
                let mut offset: i32 = 0;
                let element_size_log2: u8 = 0;
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .store_optional_op_index(
                        base,
                        OptionalOpIndex::from_op_index(self.map(index)),
                        self.map(value),
                        kind,
                        MemoryRepresentation::from_machine_representation(store_rep.representation()),
                        store_rep.write_barrier_kind(),
                        offset,
                        element_size_log2,
                        initializing_transitioning,
                        TRUSTED_POINTER_NULL_TAG,
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::TrappingStore) => {
                // We don't mark TrappingStores as initializing even when inside regions,
                // since we don't store-store eliminate them because they have a raw base.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .store_optional_op_index(
                        self.map(node.input_at(0)),
                        OptionalOpIndex::from_op_index(self.map(node.input_at(1))),
                        self.map(node.input_at(2)),
                        LoadOpKind::trapping(),
                        MemoryRepresentation::from_machine_representation(*op_parameter::<
                            MachineRepresentation,
                            OpEqualTo<MachineRepresentation>,
                            OpHash<MachineRepresentation>,
                        >(node.op())),
                        WriteBarrierKind::NoWriteBarrier,
                        0,
                        0,
                        false,
                        TRUSTED_POINTER_NULL_TAG,
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Retain) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .retain(V::from_op_index(self.map(node.input_at(0))));
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::StackPointerGreaterThan) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .stack_pointer_greater_than(self.map_as::<Word64>(node.input_at(0)), stack_check_kind_of(op))
                    .base
            }
            Some(IrOpcodeValue::LoadStackCheckOffset) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .stack_check_offset()
                    .base
            }
            Some(IrOpcodeValue::LoadFramePointer) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .frame_pointer()
                    .base
            }
            Some(IrOpcodeValue::LoadParentFramePointer) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .parent_frame_pointer()
                    .base
            }
            Some(IrOpcodeValue::StackSlot) => {
                let mut rep = *stack_slot_representation_of(op);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .stack_slot(rep.size(), rep.alignment(), rep.is_tagged())
                    .base
            }
            Some(IrOpcodeValue::Branch) => {
                rt::dcheck!(block.successor_count() == 2);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .branch_word32(
                        V::from_op_index(self.map(node.input_at(0))),
                        self.map_basic_block(block.successor_at(0)),
                        self.map_basic_block(block.successor_at(1)),
                        branch_hint_of(node.op()),
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Switch) => {
                let default_branch = *block.successors_mut().back_mut();
                rt::dcheck!(matches!((*default_branch.front_mut()).opcode(), IrOpcodeValue::IfDefault));
                let case_count = block.successor_count().wrapping_sub(1);
                rt::object!(SmallVector<SwitchOpCase, 16>, cases = <SmallVector<SwitchOpCase, 16>>::construct());
                for i in 0..case_count {
                    let branch = block.successor_at(i);
                    let p = if_value_parameters_of((*branch.front_mut()).op());
                    cases.emplace_back_2::<i32, _, BranchHint, _, _>(
                        Ptr::to(&mut p.value()),
                        Ptr::to(&mut self.map_basic_block(branch)),
                        Ptr::to(&mut p.hint()),
                    );
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer).switch(
                    V::from_op_index(self.map(node.input_at(0))),
                    self.graph_zone.clone_vector(vector_of::<_, SwitchOpCase, SmallVector<SwitchOpCase, 16>>(cases)),
                    self.map_basic_block(default_branch),
                    branch_hint_of((*default_branch.front_mut()).op()),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Call) => {
                let call_descriptor = call_descriptor_of(op);
                let can_throw: CanThrow =
                    if op.has_property(OperatorProperty::NoThrow) { CanThrow::new(false) } else { CanThrow::new(true) };
                let ts_descriptor = TSCallDescriptor::create(
                    call_descriptor,
                    can_throw,
                    LazyDeoptOnThrow::new(false),
                    self.graph_zone,
                    Ptr::null(),
                );
                rt::object!(SmallVector<OpIndex, 16>, arguments = <SmallVector<OpIndex, 16>>::construct());
                // The input `0` is the callee, the following value inputs are the
                // arguments. `CallDescriptor::InputCount()` counts the callee and
                // arguments, but excludes a possible `FrameState` input.
                let callee = self.map(node.input_at(0));
                let mut i: i32 = 1;
                while i < call_descriptor.input_count() as i32 {
                    arguments.emplace_back(Ptr::to(&mut self.map(node.input_at(i))));
                    i += 1;
                }
                let mut frame_state_idx = OptionalV::<LazyFrameState>::nullopt();
                if call_descriptor.needs_frame_state() {
                    let frame_state = FrameState::new(node.input_at(call_descriptor.input_count() as i32));
                    frame_state_idx = OptionalV::from_v(self.map_as::<LazyFrameState>(frame_state.to_node_ptr()));
                }
                let mut effects = OpEffects::new().can_depend_on_checks().can_change_control_flow().can_deopt();
                if bitand_4(call_descriptor.flags(), CallDescriptorFlag::NoAllocate).to_mask_type() == 0 {
                    effects = effects.can_allocate();
                }
                if !op.has_property(OperatorProperty::NoWrite) {
                    effects = effects.can_write_memory();
                }
                if !op.has_property(OperatorProperty::NoRead) {
                    effects = effects.can_read_memory();
                }
                rt::object!(throwing_scope = GraphBuilderThrowingScope::construct(self.p(), block, is_final_control));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .call_lazy_frame_state::<AnyOrNone>(
                        V::from_op_index(callee),
                        frame_state_idx,
                        vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(arguments).to_vector(),
                        ts_descriptor,
                        effects,
                    )
                    .base
            }
            Some(IrOpcodeValue::TailCall) => {
                let call_descriptor = call_descriptor_of(op);
                rt::object!(SmallVector<OpIndex, 16>, arguments = <SmallVector<OpIndex, 16>>::construct());
                // The input `0` is the callee, the following value inputs are the
                // arguments. `CallDescriptor::InputCount()` counts the callee and
                // arguments.
                let callee = self.map(node.input_at(0));
                let mut i: i32 = 1;
                while i < call_descriptor.input_count() as i32 {
                    arguments.emplace_back(Ptr::to(&mut self.map(node.input_at(i))));
                    i += 1;
                }
                let can_throw: CanThrow =
                    if op.has_property(OperatorProperty::NoThrow) { CanThrow::new(false) } else { CanThrow::new(true) };
                let ts_descriptor = TSCallDescriptor::create(
                    call_descriptor,
                    can_throw,
                    LazyDeoptOnThrow::new(false),
                    self.graph_zone,
                    Ptr::null(),
                );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .tail_call(
                        V::from_op_index(callee),
                        vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(arguments).to_vector(),
                        ts_descriptor,
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::FrameState) => {
                let frame_state = FrameState::new(node);
                rt::object!(builder = FrameStateDataBuilder::construct());
                self.build_frame_state_data(builder, frame_state);
                if builder.inputs().size() > (u16::MAX as i32 - 1) as usize {
                    *bailout.m() = optional_2::from_value(BailoutReason::TooManyArguments);
                    return OpIndex::invalid();
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .frame_state(
                        builder.inputs(),
                        builder.inlined(),
                        builder.allocate_frame_state_data(frame_state.frame_state_info(), self.graph_zone),
                    )
                    .base
            }
            Some(IrOpcodeValue::DeoptimizeIf) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize_if(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        deoptimize_parameters_of(op),
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::DeoptimizeUnless) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize_if_not(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        deoptimize_parameters_of(op),
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::TrapIf) => {
                // For wasm the dominating_frame_state is invalid and will not be used.
                // For traps inlined into JS the dominating_frame_state is valid and is
                // needed for the trap.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .trap_if_eager_frame_state(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        OptionalV::from_v(*dominating_frame_state),
                        trap_id_of(op),
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::TrapUnless) => {
                // For wasm the dominating_frame_state is invalid and will not be used.
                // For traps inlined into JS the dominating_frame_state is valid and is
                // needed for the trap.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .trap_if_not_eager_frame_state(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        OptionalV::from_v(*dominating_frame_state),
                        trap_id_of(op),
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Deoptimize) => {
                let frame_state = self.map_as::<EagerFrameState>(node.input_at(0));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize(frame_state, deoptimize_parameters_of(op));
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Return) => {
                let pop_count = node.input_at(0);
                rt::object!(SmallVector<OpIndex, 4>, return_values = <SmallVector<OpIndex, 4>>::construct());
                let mut i: i32 = 1;
                while i < node.op().value_input_count() {
                    return_values.push_back(self.map(node.input_at(i)));
                    i += 1;
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .return_word32(
                        V::from_op_index(self.map(pop_count)),
                        vector_of::<_, OpIndex, SmallVector<OpIndex, 4>>(return_values).to_vector(),
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Unreachable | IrOpcodeValue::Throw) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .unreachable();
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::DeadValue) => {
                // Typically, DeadValue nodes have Unreachable as their input. In this
                // case, we would not get here because Unreachable already terminated the
                // block and we stopped generating additional operations.
                rt::dcheck!(!matches!(node.input_at(0).opcode(), IrOpcodeValue::Unreachable));
                // If we find a DeadValue without an Unreachable input, we just generate
                // one here and stop.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .unreachable();
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Projection) => {
                let input = node.input_at(0);
                let index = projection_index_of(op);
                let mut rep =
                    RegisterRepresentation::from_machine_representation(NodeProperties::get_projection_type(node));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .projection_any(V::from_op_index(self.map(input)), index as u16, rep)
                    .base
            }
            Some(IrOpcodeValue::MajorGCForCompilerTesting) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .major_gc_for_compiler_testing();
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::StaticAssert) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .static_assert(V::from_op_index(self.map(node.input_at(0))), static_assert_source_of(node.op()));
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Allocate) => {
                let allocation = allocation_type_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .finish_initialization(Ptr::to(
                        &mut rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                        )
                        .allocate::<HeapObject>(
                            ConstOrV::from_op_index(self.map(node.input_at(0))),
                            allocation,
                            AllocationAlignment::TaggedAligned,
                        ),
                    ))
                    .base
            }
            // TODO(nicohartmann@): We might not see AllocateRaw here anymore.
            Some(IrOpcodeValue::AllocateRaw) => {
                let size = node.input_at(0);
                let params = allocate_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .finish_initialization(Ptr::to(
                        &mut rt::base_after!(
                            self.asm(),
                            AssemblerData,
                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                        )
                        .allocate::<HeapObject>(
                            ConstOrV::from_op_index(self.map(size)),
                            params.allocation_type(),
                            AllocationAlignment::TaggedAligned,
                        ),
                    ))
                    .base
            }
            Some(IrOpcodeValue::StoreToObject) => {
                let object = node.input_at(0);
                let mut offset = node.input_at(1);
                let mut value = node.input_at(2);
                let access = object_access_of(node.op());
                let mut initializing_transitioning = self.inside_region;
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .store_optional_op_index(
                        self.map(object),
                        OptionalOpIndex::from_op_index(self.map(offset)),
                        self.map(value),
                        LoadOpKind::tagged_base(),
                        MemoryRepresentation::from_machine_type(access.machine_type),
                        access.write_barrier_kind,
                        HEAP_OBJECT_TAG,
                        initializing_transitioning as u8,
                        false,
                        TRUSTED_POINTER_NULL_TAG,
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::StoreElement) => {
                let object = self.map(node.input_at(0));
                let index = self.map(node.input_at(1));
                let mut value = self.map(node.input_at(2));
                let access = element_access_of(node.op());
                rt::dcheck!(!access.machine_type.IsMapWord());
                let mut kind = LoadOpKind::aligned(access.base_is_tagged);
                let mut rep = MemoryRepresentation::from_machine_type(access.machine_type);
                let mut initializing_transitioning = self.inside_region;
                let (final_value, final_rep, final_write_barrier) =
                    self.turn_tagged_signed_input_into_smi(value, rep, access.write_barrier_kind).parts();
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .store_optional_op_index(
                        object,
                        OptionalOpIndex::from_op_index(index),
                        final_value,
                        kind,
                        final_rep,
                        final_write_barrier,
                        access.header_size,
                        final_rep.size_in_bytes_log2(),
                        initializing_transitioning,
                        TRUSTED_POINTER_NULL_TAG,
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::StoreField) => {
                let object = self.map(node.input_at(0));
                let mut value = self.map(node.input_at(1));
                let access = field_access_of(node.op());
                // External pointer must never be stored by optimized code.
                rt::dcheck!(
                    !access.type_.is(Type::external_pointer())
                        || !true
                        || (!true && access.external_pointer_tag == EXTERNAL_POINTER_NULL_TAG)
                );
                // SandboxedPointers are not currently stored by optimized code.
                rt::dcheck!(!access.type_.is(Type::sandboxed_pointer()));
                if access.is_bounded_size_access {
                    value =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .word_ptr_shift_left(
                                ConstOrV::from_op_index(value),
                                <ConstOrV<Word32, u32>>::new(BOUNDED_SIZE_SHIFT as u32),
                            )
                            .base;
                }
                let mut kind = LoadOpKind::aligned(access.base_is_tagged);
                let mut machine_type = access.machine_type;
                if machine_type.IsMapWord() {
                    machine_type = MachineType::TaggedPointer();
                }
                let mut initializing_transitioning = access.maybe_initializing_or_transitioning_store;
                if !self.inside_region {
                    // Mark stores outside a region as non-initializing and
                    // non-transitioning.
                    initializing_transitioning = false;
                }
                let mut rep = MemoryRepresentation::from_machine_type(machine_type);
                let (final_value, final_rep, final_write_barrier) =
                    self.turn_tagged_signed_input_into_smi(value, rep, access.write_barrier_kind).parts();
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer).store(
                    object,
                    final_value,
                    kind,
                    final_rep,
                    final_write_barrier,
                    access.offset,
                    initializing_transitioning,
                    access.trusted_pointer_tag,
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::LoadFromObject | IrOpcodeValue::LoadImmutableFromObject) => {
                let object = node.input_at(0);
                let mut offset = node.input_at(1);
                let access = object_access_of(node.op());
                let mut rep = MemoryRepresentation::from_machine_type(access.machine_type);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .load_optional_op_index(
                        self.map(object),
                        OptionalOpIndex::from_op_index(self.map(offset)),
                        LoadOpKind::tagged_base(),
                        rep,
                        HEAP_OBJECT_TAG,
                        0,
                    )
            }
            Some(IrOpcodeValue::LoadField) => {
                let object = node.input_at(0);
                let access = field_access_of(node.op());
                let mut kind = LoadOpKind::aligned(access.base_is_tagged);
                let mut machine_type = access.machine_type;
                if machine_type.IsMapWord() {
                    machine_type = MachineType::TaggedPointer();
                }
                let mut rep = MemoryRepresentation::from_machine_type(machine_type);
                let is_external_pointer_handle = access.type_.is(Type::external_pointer());
                if is_external_pointer_handle {
                    // Fields in the external pointer table contain a 32-bit handle, not a
                    // 64-bit raw pointer.
                    rep = MemoryRepresentation::uint32();
                }
                let mut value = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                )
                .load(self.map(object), kind, rep, access.offset);
                if is_external_pointer_handle {
                    value =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .load_external_pointer(V::from_op_index(value), access.external_pointer_tag)
                            .base;
                }
                if access.is_bounded_size_access {
                    rt::dcheck!(!is_external_pointer_handle);
                    value =
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .word_ptr_shift_right_logical(
                                ConstOrV::from_op_index(value),
                                <ConstOrV<Word32, u32>>::new(BOUNDED_SIZE_SHIFT as u32),
                            )
                            .base;
                }
                value
            }
            Some(IrOpcodeValue::LoadElement) => {
                let object = node.input_at(0);
                let index = node.input_at(1);
                let access = element_access_of(node.op());
                let mut kind = LoadOpKind::aligned(access.base_is_tagged);
                let mut rep = MemoryRepresentation::from_machine_type(access.machine_type);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .load_optional_op_index(
                        self.map(object),
                        OptionalOpIndex::from_op_index(self.map(index)),
                        kind,
                        rep,
                        access.header_size,
                        rep.size_in_bytes_log2(),
                    )
            }
            Some(IrOpcodeValue::CheckTurboshaftTypeOf) => {
                let input = node.input_at(0);
                let type_description = node.input_at(1);
                let m = HeapObjectMatcher::new(type_description);
                check!(m.has_resolved_value() && m.ref_(self.broker).is_string() && m.ref_(self.broker).as_string().is_content_accessible(), c"m.HasResolvedValue() && m.Ref(broker).IsString() && m.Ref(broker).AsString().IsContentAccessible()");
                let type_string = m.ref_(self.broker).as_string();
                let pattern_string = <DirectHandle<String>>::from_handle(
                    *(*Ptr::to(&mut type_string.object_if_content_accessible(self.broker))).deref_move_2(),
                );
                rt::scoped!(
                    UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                    pattern = pattern_string.to_c_string(Ptr::null())
                );
                let type_opt = types::Type::parse_from_string(
                    Ptr::to(&mut string_view::from_value(pattern.get())),
                    self.graph_zone,
                );
                if eq_value_3(type_opt.p(), NULLOPT) {
                    v8_fatal(
                        c"String '%s' (of %d:CheckTurboshaftTypeOf) is not a valid type description!".p(),
                        rt::va!(pattern.get(), node.id()),
                    );
                }
                let mut input_index = self.map(input);
                let mut rep = *self.asm().output_graph().get_mut(input_index).outputs_rep().index(0);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .check_turboshaft_type_of(input_index, rep, *type_opt.deref_mut(), false)
            }
            Some(IrOpcodeValue::NewConsString) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .new_cons_string(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                    )
                    .base
            }
            Some(IrOpcodeValue::NewDoubleElements) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .new_array(
                        V::from_op_index(self.map(node.input_at(0))),
                        NewArrayOpKind::Double,
                        AllocationType::Young,
                    )
                    .base
            }
            Some(IrOpcodeValue::NewSmiOrObjectElements) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .new_array(
                        V::from_op_index(self.map(node.input_at(0))),
                        NewArrayOpKind::Object,
                        AllocationType::Young,
                    )
                    .base
            }
            Some(IrOpcodeValue::DoubleArrayMin) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .double_array_min_max(V::from_op_index(self.map(node.input_at(0))), DoubleArrayMinMaxOpKind::Min)
                    .base
            }
            Some(IrOpcodeValue::DoubleArrayMax) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .double_array_min_max(V::from_op_index(self.map(node.input_at(0))), DoubleArrayMinMaxOpKind::Max)
                    .base
            }
            Some(IrOpcodeValue::LoadFieldByIndex) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .load_field_by_index(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::LoadDictionaryField) => {
                rt::object!(throwing_scope = GraphBuilderThrowingScope::construct(self.p(), block, is_final_control));
                let p = load_dictionary_field_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .load_dictionary_field(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        V::from_op_index(self.map(node.input_at(3))),
                        p.dictionary_index().raw_value(),
                        p.name(),
                        *p.feedback(),
                        p.is_super(),
                        LazyDeoptOnThrow::new(false),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedAdditiveSafeIntegerAdd) => {
                rt::dcheck!(is64());
                rt::dcheck!(dominating_frame_state.base.valid());
                let shifted_lhs =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .word64_shift_left(
                            ConstOrV::from_op_index(self.map(node.input_at(0))),
                            <ConstOrV<Word32, u32>>::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT as u32),
                        );
                let shifted_rhs =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .word64_shift_left(
                            ConstOrV::from_op_index(self.map(node.input_at(1))),
                            <ConstOrV<Word32, u32>>::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT as u32),
                        );
                let shifted_result =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .word64_signed_add_deopt_on_overflow(
                            ConstOrV::from_v(shifted_lhs),
                            ConstOrV::from_v(shifted_rhs),
                            *dominating_frame_state,
                            FeedbackSource::new(),
                            CheckForMinusZeroMode::DontCheckForMinusZero,
                        );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_shift_right_arithmetic(
                        ConstOrV::from_op_index(shifted_result),
                        <ConstOrV<Word32, u32>>::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT as u32),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedAdditiveSafeIntegerSub) => {
                rt::dcheck!(is64());
                rt::dcheck!(dominating_frame_state.base.valid());
                let shifted_lhs =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .word64_shift_left(
                            ConstOrV::from_op_index(self.map(node.input_at(0))),
                            <ConstOrV<Word32, u32>>::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT as u32),
                        );
                let shifted_rhs =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .word64_shift_left(
                            ConstOrV::from_op_index(self.map(node.input_at(1))),
                            <ConstOrV<Word32, u32>>::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT as u32),
                        );
                let shifted_result =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .word64_signed_sub_deopt_on_overflow(
                            ConstOrV::from_v(shifted_lhs),
                            ConstOrV::from_v(shifted_rhs),
                            *dominating_frame_state,
                            FeedbackSource::new(),
                            CheckForMinusZeroMode::DontCheckForMinusZero,
                        );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_shift_right_arithmetic(
                        ConstOrV::from_op_index(shifted_result),
                        <ConstOrV<Word32, u32>>::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT as u32),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckedInt64Add) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_signed_add_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        FeedbackSource::new(),
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
            }
            Some(IrOpcodeValue::CheckedInt64Sub) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_signed_sub_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        FeedbackSource::new(),
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
            }
            Some(IrOpcodeValue::CheckedInt32Add) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_signed_add_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        FeedbackSource::new(),
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
            }
            Some(IrOpcodeValue::CheckedInt32Sub) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_signed_sub_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        FeedbackSource::new(),
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
            }
            Some(IrOpcodeValue::CheckedInt32Mul) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let mode = check_minus_zero_mode_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_signed_mul_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        FeedbackSource::new(),
                        mode,
                    )
            }
            Some(IrOpcodeValue::CheckedInt64Mul) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_signed_mul_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        FeedbackSource::new(),
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
            }
            Some(IrOpcodeValue::CheckedInt32Div) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_signed_div_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        FeedbackSource::new(),
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
            }
            Some(IrOpcodeValue::CheckedInt64Div) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_signed_div_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        FeedbackSource::new(),
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
            }
            Some(IrOpcodeValue::CheckedUint32Div) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_unsigned_div_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        FeedbackSource::new(),
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
            }
            Some(IrOpcodeValue::CheckedInt32Mod) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_signed_mod_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        FeedbackSource::new(),
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
            }
            Some(IrOpcodeValue::CheckedInt64Mod) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word64_signed_mod_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        FeedbackSource::new(),
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
            }
            Some(IrOpcodeValue::CheckedUint32Mod) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_unsigned_mod_deopt_on_overflow(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        FeedbackSource::new(),
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    )
            }
            Some(IrOpcodeValue::BigIntAdd) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bigint_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        BigIntBinopOpKind::Add,
                    )
                    .base
            }
            Some(IrOpcodeValue::BigIntSubtract) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bigint_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        BigIntBinopOpKind::Sub,
                    )
                    .base
            }
            Some(IrOpcodeValue::BigIntMultiply) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bigint_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        BigIntBinopOpKind::Mul,
                    )
                    .base
            }
            Some(IrOpcodeValue::BigIntDivide) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bigint_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        BigIntBinopOpKind::Div,
                    )
                    .base
            }
            Some(IrOpcodeValue::BigIntModulus) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bigint_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        BigIntBinopOpKind::Mod,
                    )
                    .base
            }
            Some(IrOpcodeValue::BigIntBitwiseAnd) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bigint_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        BigIntBinopOpKind::BitwiseAnd,
                    )
                    .base
            }
            Some(IrOpcodeValue::BigIntBitwiseOr) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bigint_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        BigIntBinopOpKind::BitwiseOr,
                    )
                    .base
            }
            Some(IrOpcodeValue::BigIntBitwiseXor) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bigint_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        BigIntBinopOpKind::BitwiseXor,
                    )
                    .base
            }
            Some(IrOpcodeValue::BigIntShiftLeft) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bigint_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        BigIntBinopOpKind::ShiftLeft,
                    )
                    .base
            }
            Some(IrOpcodeValue::BigIntShiftRight) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bigint_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                        BigIntBinopOpKind::ShiftRightArithmetic,
                    )
                    .base
            }
            Some(IrOpcodeValue::BigIntEqual) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bigint_equal(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::BigIntLessThan) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bigint_less_than(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::BigIntLessThanOrEqual) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bigint_less_than_or_equal(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::BigIntNegate) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bigint_negate(self.map_as::<BigInt>(node.input_at(0)))
                    .base
            }
            Some(IrOpcodeValue::LoadRootRegister) => {
                // Inlined usage of wasm root register operation in JS.
                self.assembler.base_reducer_stack.reduce_load_root_register_explicit_truncation_reducer()
            }
            Some(IrOpcodeValue::StringCharCodeAt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .string_char_code_at(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::StringCodePointAt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .string_code_point_at(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::StringToLowerCaseIntl) => {
                rt::object!(throwing_scope = GraphBuilderThrowingScope::construct(self.p(), block, is_final_control));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .string_to_lower_case_intl(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                    )
                    .base
            }
            Some(IrOpcodeValue::StringToUpperCaseIntl) => {
                rt::object!(throwing_scope = GraphBuilderThrowingScope::construct(self.p(), block, is_final_control));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .string_to_upper_case_intl(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                    )
                    .base
            }
            Some(IrOpcodeValue::StringLocaleCompareIntl) => {
                let locale_compare_fn = self.map_as::<JSFunction>(node.input_at(0));
                let left = self.map_as::<Object>(node.input_at(1));
                let right = self.map_as::<Object>(node.input_at(2));
                let locales = self.map_as::<Union<String, Undefined>>(node.input_at(3));
                let context = self.map_as::<Context>(node.input_at(4));
                let frame_state = self.map_as::<LazyFrameState>(node.input_at(5));
                rt::object!(throwing_scope = GraphBuilderThrowingScope::construct(self.p(), block, is_final_control));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .string_locale_compare_intl(
                        locale_compare_fn,
                        left,
                        right,
                        locales,
                        frame_state,
                        context,
                        LazyDeoptOnThrow::new(false),
                    )
                    .base
            }
            Some(IrOpcodeValue::StringLength) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .string_length(V::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::StringWrapperLength) => {
                let str_ =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .load_field::<String>(
                            V::<Object>::from_v_js_primitive_wrapper(
                                self.map_as::<JSPrimitiveWrapper>(node.input_at(0)),
                            ),
                            Ptr::to(&mut AccessBuilder::for_js_primitive_wrapper_value()),
                        );
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .string_length(str_)
                    .base
            }
            Some(IrOpcodeValue::TypedArrayLength) => {
                let elements_kind =
                    *op_parameter::<ElementsKind, OpEqualTo<ElementsKind>, OpHash<ElementsKind>>(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .typed_array_length(V::from_op_index(self.map(node.input_at(0))), elements_kind)
                    .base
            }
            Some(IrOpcodeValue::StringIndexOf) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .string_index_of(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                    )
                    .base
            }
            Some(IrOpcodeValue::StringFromCodePointAt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .string_from_code_point_at(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::StringSubstring) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .string_substring(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                    )
                    .base
            }
            Some(IrOpcodeValue::StringConcat) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .string_concat(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                    )
                    .base
            }
            Some(IrOpcodeValue::StringEqual) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .string_equal(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        StringComparisonOpKind::Equal,
                    )
                    .base
            }
            Some(IrOpcodeValue::StringLessThan) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .string_less_than(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::StringLessThanOrEqual) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .string_less_than_or_equal(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::StringOrOddballStrictEqual) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .string_or_oddball_strict_equal(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::ArgumentsLength) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .arguments_length()
                    .base
            }
            Some(IrOpcodeValue::RestLength) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .rest_length(formal_parameter_count_of(node.op()))
                    .base
            }
            Some(IrOpcodeValue::NewArgumentsElements) => {
                let p = new_arguments_elements_parameters_of(node.op());
                // EffectControlLinearizer used to use `node->op()->properties()` to
                // construct the builtin call descriptor for this operation. However, this
                // always seemed to be `Eliminatable` so the Turboshaft
                // BuiltinCallDescriptor's for those builtins have this
                // property hard-coded.
                rt::dcheck!(node.op().properties().eq_2(OperatorProperty::Eliminatable));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .new_arguments_elements(
                        V::from_op_index(self.map(node.input_at(0))),
                        p.arguments_type(),
                        p.formal_parameter_count(),
                    )
                    .base
            }
            Some(IrOpcodeValue::LoadTypedElement) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .load_typed_element(
                        self.map(node.input_at(0)),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        V::from_op_index(self.map(node.input_at(3))),
                        external_array_type_of(node.op()),
                    )
            }
            Some(IrOpcodeValue::LoadDataViewElement) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .load_data_view_element(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        V::from_op_index(self.map(node.input_at(3))),
                        external_array_type_of(node.op()),
                    )
            }
            Some(IrOpcodeValue::LoadStackArgument) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .load_stack_argument(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::StoreTypedElement) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .store_typed_element(
                        self.map(node.input_at(0)),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        V::from_op_index(self.map(node.input_at(3))),
                        self.map(node.input_at(4)),
                        external_array_type_of(node.op()),
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::StoreDataViewElement) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .store_data_view_element(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        self.map(node.input_at(3)),
                        ConstOrV::from_op_index(self.map(node.input_at(4))),
                        external_array_type_of(node.op()),
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::TransitionAndStoreElement) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .transition_and_store_array_element(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        TransitionAndStoreArrayElementOpKind::Element,
                        MaybeHandle::from_handle(fast_map_parameter_of(node.op()).object()),
                        MaybeHandle::from_handle(double_map_parameter_of(node.op()).object()),
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::TransitionAndStoreNumberElement) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .transition_and_store_array_element(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        TransitionAndStoreArrayElementOpKind::NumberElement,
                        MaybeHandle::new(),
                        MaybeHandle::from_handle(double_map_parameter_of(node.op()).object()),
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::TransitionAndStoreNonNumberElement) => {
                let mut kind: TransitionAndStoreArrayElementOpKind =
                    if value_type_parameter_of(node.op()).is(Type::boolean_or_null_or_undefined()) {
                        TransitionAndStoreArrayElementOpKind::OddballElement
                    } else {
                        TransitionAndStoreArrayElementOpKind::NonNumberElement
                    };
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .transition_and_store_array_element(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        kind,
                        MaybeHandle::from_handle(fast_map_parameter_of(node.op()).object()),
                        MaybeHandle::new(),
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::StoreSignedSmallElement) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .store_signed_small_element(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::CompareMaps) => {
                let maps = compare_maps_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .compare_maps(V::from_op_index(self.map(node.input_at(0))), OptionalV::new(), *maps)
                    .base
            }
            Some(IrOpcodeValue::CheckMaps) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let p = check_maps_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .check_maps(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        OptionalV::new(),
                        *p.maps(),
                        p.flags(),
                        *p.feedback(),
                    );
                OpIndex::new()
            }
            Some(IrOpcodeValue::CheckHomomorphic) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let p = check_homomorphic_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .check_homomorphic(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        p.name(),
                        p.homomorphic_array(),
                        p.handler_value(),
                        p.check_heap_object(),
                        *p.feedback(),
                    );
                OpIndex::new()
            }
            Some(IrOpcodeValue::CheckedUint32Bounds | IrOpcodeValue::CheckedUint64Bounds) => {
                let mut rep: WordRepresentation = if matches!(node.opcode(), IrOpcodeValue::CheckedUint32Bounds) {
                    WordRepresentation::word32()
                } else {
                    WordRepresentation::word64()
                };
                let params = check_bounds_parameters_of(node.op());
                let index = self.map(node.input_at(0));
                let limit = self.map(node.input_at(1));
                let check = V::<Word32>::from_op_index(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .uint_less_than(index, limit, rep.base),
                );
                if bitand_4(params.flags(), check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS).to_mask_type() != 0 {
                    let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .control_flow_helper_bind_if_not(ConditionWithHint::new(check, BranchHint::True), state.p())
                    {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .unreachable();
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .control_flow_helper_end_if(state.p());
                } else {
                    rt::dcheck!(dominating_frame_state.base.valid());
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .deoptimize_if_not_deoptimize_reason(
                            check,
                            *dominating_frame_state,
                            DeoptimizeReason::OutOfBounds,
                            params.check_parameters().feedback(),
                        );
                }
                index
            }
            Some(IrOpcodeValue::CheckIf) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = check_if_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        params.reason(),
                        params.feedback(),
                    );
                OpIndex::invalid()
            }
            // DCHECK(dominating_frame_state.valid());
            Some(IrOpcodeValue::CheckClosure) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .checked_closure(
                        V::from_op_index(self.map(node.input_at(0))),
                        *dominating_frame_state,
                        feedback_cell_of(node.op()),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckEqualsSymbol) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize_if_not_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .tagged_equal(
                                V::from_op_index(self.map(node.input_at(0))),
                                V::from_op_index(self.map(node.input_at(1))),
                            ),
                        *dominating_frame_state,
                        DeoptimizeReason::WrongName,
                        Ptr::to(&mut FeedbackSource::new()),
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::CheckEqualsInternalizedString) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .check_equals_internalized_string(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        *dominating_frame_state,
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::CheckFloat64Hole) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let mut value = V::<index::Float64>::from_op_index(self.map(node.input_at(0)));
                // TODO(tebbi): If we did partial block cloning, we could emit a
                // `DeoptimizeIf` operation here. Alternatively, we could use a branch and
                // a separate block with an unconditional `deoptimize`.
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .change_or_deopt(
                        V::from_v_float64(value),
                        *dominating_frame_state,
                        ChangeOrDeoptOpKind::Float64NotHole,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                        *check_float64_hole_parameters_of(node.op()).feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::CheckNotTaggedHole) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let mut value = V::<Object>::from_op_index(self.map(node.input_at(0)));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .deoptimize_if_deoptimize_reason(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .tagged_equal(
                                V::from_v_object(value),
                                V::from_v_the_hole(
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .heap_constant(self.isolate.factory().the_hole_value()),
                                ),
                            ),
                        *dominating_frame_state,
                        DeoptimizeReason::Hole,
                        Ptr::to(&mut FeedbackSource::new()),
                    );
                value.base
            }
            Some(IrOpcodeValue::LoadMessage) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .load_message(V::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::StoreMessage) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .store_message(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::SameValue) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .same_value(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        SameValueOpMode::SameValue,
                    )
                    .base
            }
            Some(IrOpcodeValue::SameValueNumbersOnly) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .same_value(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        SameValueOpMode::SameValueNumbersOnly,
                    )
                    .base
            }
            Some(IrOpcodeValue::NumberSameValue) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .float64_same_value(
                        ConstOrV::from_op_index(self.map(node.input_at(0))),
                        ConstOrV::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::TypeOf) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .call_builtin(Ptr::to(&mut TypeofArguments {
                        object: V::from_op_index(self.map(node.input_at(0))),
                    }))
                    .base
            }
            Some(IrOpcodeValue::FastApiCall) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let n = FastApiCallNode::new(node);
                let params = n.parameters();
                let c_function = params.c_function();
                let c_arg_count = params.argument_count() as i32;
                rt::object!(SmallVector<OpIndex, 16>, slow_call_arguments = <SmallVector<OpIndex, 16>>::construct());
                rt::dcheck!(
                    node.op().value_input_count()
                        == c_arg_count
                            .wrapping_add(FastApiCallNode::CALLBACK_DATA)
                            .wrapping_add(n.slow_call_argument_count())
                );
                let slow_call_callee = self.map(n.slow_call_argument(0).to_node_ptr());
                for i in 1..n.slow_call_argument_count() {
                    slow_call_arguments.push_back(self.map(n.slow_call_argument(i).to_node_ptr()));
                }
                let frame_state = V::<LazyFrameState>::cast_op_index(*slow_call_arguments.back_mut());
                let convert_fallback_return = move |value: Variable,
                                                    int64_rep: Int64Representation,
                                                    return_type: CTypeInfoType,
                                                    result: V<Object>| {
                    match return_type {
                        c_type_info_type::VOID => {
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                VariableReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                    >,
                                >
                            )
                            .set_variable_assembler_emit_projection_reducer(
                                value,
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .undefined_constant()
                                .base,
                            );
                            return;
                        }
                        c_type_info_type::BOOL => {
                            // Check that the return value is actually a boolean.
                            {
                                let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                if rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .word32_bitwise_or(
                                            <ConstOrV<Word32, u32>>::from_v(
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                                )
                                                .tagged_equal(
                                                    V::<MaybeObject>::from_v_object(result),
                                                    V::<MaybeObject>::from_v_true(
                                                        rt::base_after!(
                                                            self.asm(),
                                                            AssemblerData,
                                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                                        )
                                                        .true_constant(),
                                                    ),
                                                ),
                                            ),
                                            <ConstOrV<Word32, u32>>::from_v(
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                                )
                                                .tagged_equal(
                                                    V::<MaybeObject>::from_v_object(result),
                                                    V::<MaybeObject>::from_v_false(
                                                        rt::base_after!(
                                                            self.asm(),
                                                            AssemblerData,
                                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                                        )
                                                        .false_constant(),
                                                    ),
                                                ),
                                            ),
                                        ),
                                        BranchHint::True,
                                    ),
                                    state.p(),
                                ) {
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        VariableReducer<
                                            EmitProjectionReducer<
                                                ValueNumberingReducer<
                                                    AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                >,
                                            >,
                                        >
                                    )
                                    .set_variable_assembler_emit_projection_reducer(
                                        value,
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .convert_js_primitive_to_untagged(
                                            V::from_v_boolean(V::cast(result)),
                                            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Bit,
                                            ConvertJSPrimitiveToUntaggedOpInputAssumptions::Boolean,
                                        )
                                        .base,
                                    );
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .control_flow_helper_finish_if_block(state.p());
                                }
                                if rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_bind_else(state.p())
                                {
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .runtime_abort(AbortReason::FastCallFallbackInvalid);
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .control_flow_helper_finish_if_block(state.p());
                                }
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_end_if(state.p());
                            }
                            return;
                        }
                        c_type_info_type::INT32 => {
                            {
                                let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                if rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .object_is_number(result),
                                        BranchHint::True,
                                    ),
                                    state.p(),
                                ) {
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        VariableReducer<
                                            EmitProjectionReducer<
                                                ValueNumberingReducer<
                                                    AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                >,
                                            >,
                                        >
                                    )
                                    .set_variable_assembler_emit_projection_reducer(
                                        value,
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .convert_js_primitive_to_untagged(
                                            V::from_v_number(V::cast(result)),
                                            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int32,
                                            ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                                        )
                                        .base,
                                    );
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .control_flow_helper_finish_if_block(state.p());
                                }
                                if rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_bind_else(state.p())
                                {
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .runtime_abort(AbortReason::FastCallFallbackInvalid);
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .control_flow_helper_finish_if_block(state.p());
                                }
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_end_if(state.p());
                            }
                            return;
                        }
                        c_type_info_type::UINT32 => {
                            {
                                let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                if rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .object_is_number(result),
                                        BranchHint::True,
                                    ),
                                    state.p(),
                                ) {
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        VariableReducer<
                                            EmitProjectionReducer<
                                                ValueNumberingReducer<
                                                    AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                >,
                                            >,
                                        >
                                    )
                                    .set_variable_assembler_emit_projection_reducer(
                                        value,
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .convert_js_primitive_to_untagged(
                                            V::from_v_number(V::cast(result)),
                                            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Uint32,
                                            ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                                        )
                                        .base,
                                    );
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .control_flow_helper_finish_if_block(state.p());
                                }
                                if rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_bind_else(state.p())
                                {
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .runtime_abort(AbortReason::FastCallFallbackInvalid);
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .control_flow_helper_finish_if_block(state.p());
                                }
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_end_if(state.p());
                            }
                            return;
                        }
                        c_type_info_type::INT64 => {
                            if matches!(int64_rep, Int64Representation::BigInt) {
                                let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                if rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .object_is_bigint(result),
                                        BranchHint::True,
                                    ),
                                    state.p(),
                                ) {
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        VariableReducer<
                                            EmitProjectionReducer<
                                                ValueNumberingReducer<
                                                    AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                >,
                                            >,
                                        >
                                    )
                                    .set_variable_assembler_emit_projection_reducer(
                                        value,
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .truncate_js_primitive_to_untagged(
                                            V::from_v_bigint(V::cast(result)),
                                            TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int64,
                                            TruncateJSPrimitiveToUntaggedOpInputAssumptions::BigInt,
                                        )
                                        .base,
                                    );
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .control_flow_helper_finish_if_block(state.p());
                                }
                                if rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_bind_else(state.p())
                                {
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .runtime_abort(AbortReason::FastCallFallbackInvalid);
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .control_flow_helper_finish_if_block(state.p());
                                }
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_end_if(state.p());
                            } else {
                                rt::dcheck!(matches!(int64_rep, Int64Representation::Number));
                                let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                if rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .object_is_number(result),
                                        BranchHint::True,
                                    ),
                                    state.p(),
                                ) {
                                    {
                                        let tuple = rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .try_truncate_float64_to_int64(V::cast(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceSimplifiedOptimizationReducer
                                            )
                                            .convert_js_primitive_to_untagged(
                                                V::from_v_number(V::cast(result)),
                                                ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64,
                                                ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                                            ),
                                        ));
                                        let mut state =
                                            rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                        if rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .control_flow_helper_bind_if(
                                            ConditionWithHint::new(
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                                )
                                                .word32_equal(
                                                    <ConstOrV<Word32, u32>>::from_v(
                                                        rt::base_after!(
                                                            self.asm(),
                                                            AssemblerData,
                                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                                        )
                                                        .projection::<1, Tuple<Word64, Word32>, 32>(tuple),
                                                    ),
                                                    <ConstOrV<Word32, u32>>::new(TryChangeOp::SUCCESS_VALUE),
                                                ),
                                                BranchHint::None,
                                            ),
                                            state.p(),
                                        ) {
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                VariableReducer<
                                                    EmitProjectionReducer<
                                                        ValueNumberingReducer<
                                                            AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                        >,
                                                    >,
                                                >
                                            )
                                            .set_variable_assembler_emit_projection_reducer(
                                                value,
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                                )
                                                .change_int64_to_float64(ConstOrV::from_v(
                                                    rt::base_after!(
                                                        self.asm(),
                                                        AssemblerData,
                                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                                    )
                                                    .projection::<0, _, 64>(tuple),
                                                ))
                                                .base,
                                            );
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceSimplifiedOptimizationReducer
                                            )
                                            .control_flow_helper_finish_if_block(state.p());
                                        }
                                        if rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .control_flow_helper_bind_else(state.p())
                                        {
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceSimplifiedOptimizationReducer
                                            )
                                            .runtime_abort(AbortReason::FastCallFallbackInvalid);
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceSimplifiedOptimizationReducer
                                            )
                                            .control_flow_helper_finish_if_block(state.p());
                                        }
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .control_flow_helper_end_if(state.p());
                                    }
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .control_flow_helper_finish_if_block(state.p());
                                }
                                if rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_bind_else(state.p())
                                {
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .runtime_abort(AbortReason::FastCallFallbackInvalid);
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .control_flow_helper_finish_if_block(state.p());
                                }
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_end_if(state.p());
                            }
                            return;
                        }
                        c_type_info_type::UINT64 => {
                            if matches!(int64_rep, Int64Representation::BigInt) {
                                let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                if rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .object_is_bigint(result),
                                        BranchHint::True,
                                    ),
                                    state.p(),
                                ) {
                                    // Truncation from BigInt to int64 and uint64 is the
                                    // same.
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        VariableReducer<
                                            EmitProjectionReducer<
                                                ValueNumberingReducer<
                                                    AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                >,
                                            >,
                                        >
                                    )
                                    .set_variable_assembler_emit_projection_reducer(
                                        value,
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .truncate_js_primitive_to_untagged(
                                            V::from_v_bigint(V::cast(result)),
                                            TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int64,
                                            TruncateJSPrimitiveToUntaggedOpInputAssumptions::BigInt,
                                        )
                                        .base,
                                    );
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .control_flow_helper_finish_if_block(state.p());
                                }
                                if rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_bind_else(state.p())
                                {
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .runtime_abort(AbortReason::FastCallFallbackInvalid);
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .control_flow_helper_finish_if_block(state.p());
                                }
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_end_if(state.p());
                            } else {
                                rt::dcheck!(matches!(int64_rep, Int64Representation::Number));
                                let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                if rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .object_is_number(result),
                                        BranchHint::True,
                                    ),
                                    state.p(),
                                ) {
                                    {
                                        let tuple = rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .try_truncate_float64_to_uint64(V::cast(
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceSimplifiedOptimizationReducer
                                            )
                                            .convert_js_primitive_to_untagged(
                                                V::from_v_number(V::cast(result)),
                                                ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64,
                                                ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                                            ),
                                        ));
                                        let mut state =
                                            rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                        if rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .control_flow_helper_bind_if(
                                            ConditionWithHint::new(
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                                )
                                                .word32_equal(
                                                    <ConstOrV<Word32, u32>>::from_v(
                                                        rt::base_after!(
                                                            self.asm(),
                                                            AssemblerData,
                                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                                        )
                                                        .projection::<1, Tuple<Word64, Word32>, 32>(tuple),
                                                    ),
                                                    <ConstOrV<Word32, u32>>::new(TryChangeOp::SUCCESS_VALUE),
                                                ),
                                                BranchHint::None,
                                            ),
                                            state.p(),
                                        ) {
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                VariableReducer<
                                                    EmitProjectionReducer<
                                                        ValueNumberingReducer<
                                                            AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                        >,
                                                    >,
                                                >
                                            )
                                            .set_variable_assembler_emit_projection_reducer(
                                                value,
                                                rt::base_after!(
                                                    self.asm(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                                )
                                                .change_uint64_to_float64(ConstOrV::from_v(
                                                    rt::base_after!(
                                                        self.asm(),
                                                        AssemblerData,
                                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                                    )
                                                    .projection::<0, _, 64>(tuple),
                                                ))
                                                .base,
                                            );
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceSimplifiedOptimizationReducer
                                            )
                                            .control_flow_helper_finish_if_block(state.p());
                                        }
                                        if rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .control_flow_helper_bind_else(state.p())
                                        {
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceSimplifiedOptimizationReducer
                                            )
                                            .runtime_abort(AbortReason::FastCallFallbackInvalid);
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceSimplifiedOptimizationReducer
                                            )
                                            .control_flow_helper_finish_if_block(state.p());
                                        }
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .control_flow_helper_end_if(state.p());
                                    }
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .control_flow_helper_finish_if_block(state.p());
                                }
                                if rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_bind_else(state.p())
                                {
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .runtime_abort(AbortReason::FastCallFallbackInvalid);
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .control_flow_helper_finish_if_block(state.p());
                                }
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_end_if(state.p());
                            }
                            return;
                        }
                        c_type_info_type::FLOAT32 | c_type_info_type::FLOAT64 => {
                            {
                                let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                if rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_bind_if(
                                    ConditionWithHint::new(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .object_is_number(result),
                                        BranchHint::True,
                                    ),
                                    state.p(),
                                ) {
                                    let f = V::<index::Float64>::cast(
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .convert_js_primitive_to_untagged(
                                            V::from_v_number(V::cast(result)),
                                            ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64,
                                            ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                                        ),
                                    );
                                    if return_type == c_type_info_type::FLOAT32 {
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            VariableReducer<
                                                EmitProjectionReducer<
                                                    ValueNumberingReducer<
                                                        AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                    >,
                                                >,
                                            >
                                        )
                                        .set_variable_assembler_emit_projection_reducer(
                                            value,
                                            rt::base_after!(
                                                self.asm(),
                                                AssemblerData,
                                                AssemblerOpInterfaceSimplifiedOptimizationReducer
                                            )
                                            .truncate_float64_to_float32(ConstOrV::from_v(f))
                                            .base,
                                        );
                                    } else {
                                        rt::base_after!(
                                            self.asm(),
                                            AssemblerData,
                                            VariableReducer<
                                                EmitProjectionReducer<
                                                    ValueNumberingReducer<
                                                        AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                    >,
                                                >,
                                            >
                                        )
                                        .set_variable_assembler_emit_projection_reducer(value, f.base);
                                    }
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .control_flow_helper_finish_if_block(state.p());
                                }
                                if rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_bind_else(state.p())
                                {
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .runtime_abort(AbortReason::FastCallFallbackInvalid);
                                    rt::base_after!(
                                        self.asm(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .control_flow_helper_finish_if_block(state.p());
                                }
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .control_flow_helper_end_if(state.p());
                            }
                            return;
                        }
                        c_type_info_type::POINTER => {
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                VariableReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                    >,
                                >
                            )
                            .set_variable_assembler_emit_projection_reducer(value, result.base);
                            return;
                        }
                        c_type_info_type::ANY
                        | c_type_info_type::SEQ_ONE_BYTE_STRING
                        | c_type_info_type::V8_VALUE
                        | c_type_info_type::API_OBJECT
                        | c_type_info_type::UINT8 => {
                            unreachable!();
                        }
                        _ => {}
                    }
                    unreachable!()
                };
                // Prepare FastCallApiOp parameters.
                rt::object!(SmallVector<OpIndex, 16>, arguments = <SmallVector<OpIndex, 16>>::construct());
                for i in 0..c_arg_count {
                    arguments.push_back(self.map(NodeProperties::get_value_input(node, i)));
                }
                let data_argument = V::<Object>::from_op_index(self.map(n.callback_data().to_node_ptr()));
                let context = V::<Context>::from_op_index(self.map(n.context().to_node_ptr()));
                let parameters = FastApiCallParameters::create(c_function, self.asm().graph_zone());
                // There is one return in addition to the return value of the C function,
                // which indicates if a fast API call actually happened.
                let return_type = *parameters.c_signature().return_info();
                let return_count: i32 = 2;
                // Allocate the out_reps vector in the zone, so that it lives through the
                // whole compilation.
                let out_reps = self.graph_zone.allocate_vector::<RegisterRepresentation>(return_count as usize);
                *out_reps.index(0).m() = RegisterRepresentation::word32();
                *out_reps.index(1).m() = RegisterRepresentation::from_c_type_info(
                    return_type,
                    parameters.c_signature().get_int64_representation(),
                );
                rt::object!(throwing_scope = GraphBuilderThrowingScope::construct(self.p(), block, is_final_control));
                let fast_call_result = V::<Tuple<Word32, Any>>::from_op_index(
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .fast_api_call(
                            frame_state,
                            data_argument,
                            context,
                            vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(arguments).to_vector(),
                            parameters,
                            out_reps.to_vector(),
                        ),
                );
                let result_state =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .projection::<0, _, 32>(fast_call_result);
                let result_value =
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .projection_tuple::<1, _, _, Any>(fast_call_result, *out_reps.index(1));
                let result = rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >
                )
                .new_variable(out_reps.index(1).base);
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >
                )
                .set_variable_assembler_emit_projection_reducer(result, result_value.base);
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                    if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new(
                                rt::base_after!(
                                    self.asm(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .word32_equal(
                                    <ConstOrV<Word32, u32>>::from_v(result_state),
                                    <ConstOrV<Word32, u32>>::new(FastApiCallOp::FAILURE_VALUE),
                                ),
                                BranchHint::False,
                            ),
                            state.p(),
                        )
                    {
                        // We need to generate a fallback (both fast and slow call) in case
                        // the generated code might fail, in case e.g. a Smi was passed where
                        // a JSObject was expected and an error must be thrown.
                        // None of this usually holds true for Wasm functions with
                        // primitive types only, so we avoid generating an extra branch here.

                        let fallback_result = V::<Object>::cast(
                            rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceSimplifiedOptimizationReducer
                            )
                            .call_lazy_frame_state::<AnyOrNone>(
                                V::from_op_index(slow_call_callee),
                                OptionalV::from_v(frame_state),
                                vector_of::<_, OpIndex, SmallVector<OpIndex, 16>>(slow_call_arguments).to_vector(),
                                TSCallDescriptor::create(
                                    params.descriptor(),
                                    CanThrow::new(true),
                                    LazyDeoptOnThrow::new(false),
                                    self.asm().graph_zone(),
                                    Ptr::null(),
                                ),
                                OpEffects::new().can_call_anything(),
                            ),
                        );
                        convert_fallback_return(
                            result,
                            parameters.c_signature().get_int64_representation(),
                            return_type.get_type(),
                            fallback_result,
                        );
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .control_flow_helper_finish_if_block(state.p());
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .control_flow_helper_end_if(state.p());
                }
                let mut value = V::<Any>::from_op_index(
                    rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >
                    )
                    .get_variable(result),
                );
                value.base
            }
            Some(IrOpcodeValue::RuntimeAbort) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .runtime_abort(abort_reason_of(node.op()));
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::DateNow) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .call_runtime::<DateCurrentTime, _, Number, 0, false, ()>(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .no_context_constant(),
                        Ptr::to(&mut NoArguments { _empty: 0 }),
                    )
                    .base
            }
            Some(IrOpcodeValue::EnsureWritableFastElements) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .ensure_writable_fast_elements(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::MaybeGrowFastElements) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let params = grow_fast_elements_parameters_of(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .maybe_grow_fast_elements(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        V::from_op_index(self.map(node.input_at(3))),
                        *dominating_frame_state,
                        params.mode(),
                        *params.feedback(),
                    )
                    .base
            }
            Some(IrOpcodeValue::TransitionElementsKind) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .transition_elements_kind(
                        V::from_op_index(self.map(node.input_at(0))),
                        elements_transition_of(node.op()),
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::TransitionElementsKindOrCheckMap) => {
                rt::dcheck!(dominating_frame_state.base.valid());
                let receiver = V::<HeapObject>::from_op_index(self.map(node.input_at(0)));
                let map = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .load_map_field(V::from_v_heap_object(receiver), SharedFlag::new(false));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .transition_elements_kind_or_check_map(
                        receiver,
                        map,
                        *dominating_frame_state,
                        elements_transition_with_multiple_sources_of(node.op()),
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::AssertType) => {
                let type_ = *op_parameter::<Type, OpEqualTo<Type>, OpHash<Type>>(node.op());
                check!(type_.can_be_asserted(), c"type.CanBeAsserted()");
                let allocated_type: V<TurbofanType> = {
                    rt::dcheck!(LocalHeap::current().is_main_thread());
                    rt::scoped!(OptionalUnparkedScope, unparked_scope = OptionalUnparkedScope::new());
                    if LocalHeap::current().is_parked() {
                        unparked_scope.emplace_with_arg_2::<Ptr<LocalIsolate>, Ptr<LocalIsolate>>(Ptr::to(
                            &mut self.isolate.main_thread_local_isolate(),
                        ));
                    }
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .heap_constant(type_.allocate_on_heap(self.isolate.factory()))
                };
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .call_builtin_context(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .no_context_constant(),
                        Ptr::to(&mut CheckTurbofanTypeArguments {
                            value: V::from_op_index(self.map(node.input_at(0))),
                            expected_type: allocated_type,
                            node_id: rt::base_after!(
                                self.asm(),
                                AssemblerData,
                                AssemblerOpInterfaceSimplifiedOptimizationReducer
                            )
                            .tag_smi(<ConstOrV<Word32, u32>>::new(node.id())),
                        }),
                    );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::FindOrderedHashMapEntry) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .find_ordered_hash_map_entry(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::FindOrderedHashSetEntry) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .find_ordered_hash_set_entry(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::FindOrderedHashMapEntryForInt32Key) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .find_ordered_hash_map_entry_for_int32_key(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::WeakCollectionGet) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .weak_collection_get(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                    )
                    .base
            }
            Some(IrOpcodeValue::BeginRegion) => {
                self.m().inside_region = true;
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::FinishRegion) => {
                self.m().inside_region = false;
                self.map(node.input_at(0))
            }
            Some(IrOpcodeValue::TypeGuard) => self.map(node.input_at(0)),
            Some(IrOpcodeValue::AbortCSADcheck) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .abort_csa_dcheck(V::from_op_index(self.map(node.input_at(0))));
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::DebugBreak) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .debug_break();
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Comment) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .comment(*op_parameter::<Ptr<i8>, OpEqualTo<Ptr<i8>>, OpHash<Ptr<i8>>>(node.op()));
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Assert) => {
                assert_parameters_of(node.op());
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::BitcastTaggedToWordForTagAndSmiBits) => {
                // Currently this is only used by the CSA pipeline.
                rt::dcheck!(matches!(self.pipeline_kind, TurboshaftPipelineKind::CSA));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(V::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::BitcastWordToTaggedSigned) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .bitcast_word_ptr_to_smi_2(V::from_op_index(self.map(node.input_at(0))))
                    .base
            }
            Some(IrOpcodeValue::Word32AtomicLoad | IrOpcodeValue::Word64AtomicLoad) => {
                let mut base = self.map(node.input_at(0));
                let mut offset = self.map(node.input_at(1));
                let p = atomic_load_parameters_of(node.op());
                // DCHECK_EQ(__ output_graph().Get(base).outputs_rep()[0], RegisterRepresentation::word_ptr());
                let mut kind: LoadOpKind = match p.kind() {
                    MemoryAccessKind::Normal => LoadOpKind::raw_aligned().atomic(),
                    MemoryAccessKind::Unaligned => unreachable!(),
                    MemoryAccessKind::Trapping => LoadOpKind::trapping(),
                };
                let mut result_rep = RegisterRepresentation::from_machine_type(p.representation());
                if representations::eq(result_rep.base, RegisterRepresentation::tagged().base) {
                    // TODO(nicohartmann): Tagged loads are currently not supported by the
                    // instruction selectors, but are emitted by some tests.. We work around
                    // this using bitcasts, which is safe because atomic loads are not
                    // load-eliminated. We still should try to properly support tagged
                    // atomic loads eventually and remove this workaround.
                    result_rep = if matches!(node.opcode(), IrOpcodeValue::Word32AtomicLoad) {
                        RegisterRepresentation::word32()
                    } else {
                        RegisterRepresentation::word64()
                    };
                    return rt::base_after!(
                        self.asm(),
                        AssemblerData,
                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                    )
                    .tagged_bitcast(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .load_optional_op_index_register_representation(
                                base,
                                OptionalOpIndex::from_op_index(offset),
                                kind,
                                MemoryRepresentation::from_register_representation(result_rep, true),
                                result_rep,
                                0,
                                0,
                            ),
                        result_rep,
                        RegisterRepresentation::tagged(),
                        TaggedBitcastOpKind::Any,
                    );
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .load_optional_op_index_register_representation(
                        base,
                        OptionalOpIndex::from_op_index(offset),
                        kind,
                        MemoryRepresentation::from_machine_type(p.representation()),
                        result_rep,
                        0,
                        0,
                    )
            }
            Some(IrOpcodeValue::Word32AtomicStore | IrOpcodeValue::Word64AtomicStore) => {
                let mut base = self.map(node.input_at(0));
                let mut offset = self.map(node.input_at(1));
                let mut value = self.map(node.input_at(2));
                let p = atomic_store_parameters_of(node.op());
                // DCHECK_EQ(__ output_graph().Get(base).outputs_rep()[0], RegisterRepresentation::word_ptr());
                let mut kind: LoadOpKind = match p.kind() {
                    MemoryAccessKind::Normal => LoadOpKind::raw_aligned().atomic(),
                    MemoryAccessKind::Unaligned => unreachable!(),
                    MemoryAccessKind::Trapping => LoadOpKind::trapping(),
                };
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .store_optional_op_index_atomic_memory_order(
                        base,
                        OptionalOpIndex::from_op_index(offset),
                        value,
                        kind,
                        MemoryRepresentation::from_machine_representation(p.representation()),
                        p.write_barrier_kind(),
                        optional_2::from_value(p.order()),
                        0,
                        0,
                        true,
                        TRUSTED_POINTER_NULL_TAG,
                    );
                OpIndex::invalid()
            }
            Some(
                IrOpcodeValue::Word32AtomicAdd
                | IrOpcodeValue::Word32AtomicSub
                | IrOpcodeValue::Word32AtomicAnd
                | IrOpcodeValue::Word32AtomicOr
                | IrOpcodeValue::Word32AtomicXor
                | IrOpcodeValue::Word32AtomicExchange
                | IrOpcodeValue::Word32AtomicCompareExchange
                | IrOpcodeValue::Word64AtomicAdd
                | IrOpcodeValue::Word64AtomicSub
                | IrOpcodeValue::Word64AtomicAnd
                | IrOpcodeValue::Word64AtomicOr
                | IrOpcodeValue::Word64AtomicXor
                | IrOpcodeValue::Word64AtomicExchange
                | IrOpcodeValue::Word64AtomicCompareExchange,
            ) => {
                let mut input_index: i32 = 0;
                let mut base = self.map(node.input_at(input_index));
                input_index = input_index.wrapping_add(1);
                let mut offset = self.map(node.input_at(input_index));
                input_index = input_index.wrapping_add(1);
                let mut expected = OpIndex::new();
                if matches!(node.opcode(), IrOpcodeValue::Word32AtomicCompareExchange)
                    || matches!(node.opcode(), IrOpcodeValue::Word64AtomicCompareExchange)
                {
                    expected = self.map(node.input_at(input_index));
                    input_index = input_index.wrapping_add(1);
                }
                let mut value = self.map(node.input_at(input_index));
                input_index = input_index.wrapping_add(1);
                let p = atomic_op_parameters_of(node.op());
                match node.opcode() {
                    IrOpcodeValue::Word32AtomicAdd => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .atomic_rmw(
                                V::from_op_index(base),
                                V::from_op_index(offset),
                                value,
                                AtomicRMWOpBinOp::Add,
                                RegisterRepresentation::word32(),
                                MemoryRepresentation::from_machine_type(p.type_()),
                                p.kind(),
                                RegisterRepresentation::word_ptr(),
                            )
                    }
                    IrOpcodeValue::Word32AtomicSub => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .atomic_rmw(
                                V::from_op_index(base),
                                V::from_op_index(offset),
                                value,
                                AtomicRMWOpBinOp::Sub,
                                RegisterRepresentation::word32(),
                                MemoryRepresentation::from_machine_type(p.type_()),
                                p.kind(),
                                RegisterRepresentation::word_ptr(),
                            )
                    }
                    IrOpcodeValue::Word32AtomicAnd => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .atomic_rmw(
                                V::from_op_index(base),
                                V::from_op_index(offset),
                                value,
                                AtomicRMWOpBinOp::And,
                                RegisterRepresentation::word32(),
                                MemoryRepresentation::from_machine_type(p.type_()),
                                p.kind(),
                                RegisterRepresentation::word_ptr(),
                            )
                    }
                    IrOpcodeValue::Word32AtomicOr => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .atomic_rmw(
                                V::from_op_index(base),
                                V::from_op_index(offset),
                                value,
                                AtomicRMWOpBinOp::Or,
                                RegisterRepresentation::word32(),
                                MemoryRepresentation::from_machine_type(p.type_()),
                                p.kind(),
                                RegisterRepresentation::word_ptr(),
                            )
                    }
                    IrOpcodeValue::Word32AtomicXor => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .atomic_rmw(
                                V::from_op_index(base),
                                V::from_op_index(offset),
                                value,
                                AtomicRMWOpBinOp::Xor,
                                RegisterRepresentation::word32(),
                                MemoryRepresentation::from_machine_type(p.type_()),
                                p.kind(),
                                RegisterRepresentation::word_ptr(),
                            )
                    }
                    IrOpcodeValue::Word32AtomicExchange => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .atomic_rmw(
                                V::from_op_index(base),
                                V::from_op_index(offset),
                                value,
                                AtomicRMWOpBinOp::Exchange,
                                RegisterRepresentation::word32(),
                                MemoryRepresentation::from_machine_type(p.type_()),
                                p.kind(),
                                RegisterRepresentation::word_ptr(),
                            )
                    }
                    IrOpcodeValue::Word64AtomicAdd => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .atomic_rmw(
                                V::from_op_index(base),
                                V::from_op_index(offset),
                                value,
                                AtomicRMWOpBinOp::Add,
                                RegisterRepresentation::word64(),
                                MemoryRepresentation::from_machine_type(p.type_()),
                                p.kind(),
                                RegisterRepresentation::word_ptr(),
                            )
                    }
                    IrOpcodeValue::Word64AtomicSub => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .atomic_rmw(
                                V::from_op_index(base),
                                V::from_op_index(offset),
                                value,
                                AtomicRMWOpBinOp::Sub,
                                RegisterRepresentation::word64(),
                                MemoryRepresentation::from_machine_type(p.type_()),
                                p.kind(),
                                RegisterRepresentation::word_ptr(),
                            )
                    }
                    IrOpcodeValue::Word64AtomicAnd => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .atomic_rmw(
                                V::from_op_index(base),
                                V::from_op_index(offset),
                                value,
                                AtomicRMWOpBinOp::And,
                                RegisterRepresentation::word64(),
                                MemoryRepresentation::from_machine_type(p.type_()),
                                p.kind(),
                                RegisterRepresentation::word_ptr(),
                            )
                    }
                    IrOpcodeValue::Word64AtomicOr => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .atomic_rmw(
                                V::from_op_index(base),
                                V::from_op_index(offset),
                                value,
                                AtomicRMWOpBinOp::Or,
                                RegisterRepresentation::word64(),
                                MemoryRepresentation::from_machine_type(p.type_()),
                                p.kind(),
                                RegisterRepresentation::word_ptr(),
                            )
                    }
                    IrOpcodeValue::Word64AtomicXor => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .atomic_rmw(
                                V::from_op_index(base),
                                V::from_op_index(offset),
                                value,
                                AtomicRMWOpBinOp::Xor,
                                RegisterRepresentation::word64(),
                                MemoryRepresentation::from_machine_type(p.type_()),
                                p.kind(),
                                RegisterRepresentation::word_ptr(),
                            )
                    }
                    IrOpcodeValue::Word64AtomicExchange => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .atomic_rmw(
                                V::from_op_index(base),
                                V::from_op_index(offset),
                                value,
                                AtomicRMWOpBinOp::Exchange,
                                RegisterRepresentation::word64(),
                                MemoryRepresentation::from_machine_type(p.type_()),
                                p.kind(),
                                RegisterRepresentation::word_ptr(),
                            )
                    }
                    IrOpcodeValue::Word32AtomicCompareExchange => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .atomic_compare_exchange(
                                V::from_op_index(base),
                                V::from_op_index(offset),
                                expected,
                                value,
                                RegisterRepresentation::word32(),
                                MemoryRepresentation::from_machine_type(p.type_()),
                                p.kind(),
                                RegisterRepresentation::word_ptr(),
                            )
                    }
                    IrOpcodeValue::Word64AtomicCompareExchange => {
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                            .atomic_compare_exchange(
                                V::from_op_index(base),
                                V::from_op_index(offset),
                                expected,
                                value,
                                RegisterRepresentation::word64(),
                                MemoryRepresentation::from_machine_type(p.type_()),
                                p.kind(),
                                RegisterRepresentation::word_ptr(),
                            )
                    }
                    _ => unreachable!(),
                }
            }
            Some(IrOpcodeValue::Word32AtomicPairLoad) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .atomic_word32_pair_load(
                        V::from_op_index(self.map(node.input_at(0))),
                        OptionalV::from_index_op_index(self.map(node.input_at(1))),
                        0,
                    )
            }
            Some(IrOpcodeValue::Word32AtomicPairStore) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .atomic_word32_pair_store(
                        V::from_op_index(self.map(node.input_at(0))),
                        OptionalV::from_index_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        V::from_op_index(self.map(node.input_at(3))),
                        0,
                    )
            }
            Some(IrOpcodeValue::Word32AtomicPairAdd) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .atomic_word32_pair_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        OptionalV::from_index_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        V::from_op_index(self.map(node.input_at(3))),
                        AtomicRMWOpBinOp::Add,
                        0,
                    )
            }
            Some(IrOpcodeValue::Word32AtomicPairSub) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .atomic_word32_pair_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        OptionalV::from_index_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        V::from_op_index(self.map(node.input_at(3))),
                        AtomicRMWOpBinOp::Sub,
                        0,
                    )
            }
            Some(IrOpcodeValue::Word32AtomicPairAnd) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .atomic_word32_pair_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        OptionalV::from_index_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        V::from_op_index(self.map(node.input_at(3))),
                        AtomicRMWOpBinOp::And,
                        0,
                    )
            }
            Some(IrOpcodeValue::Word32AtomicPairOr) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .atomic_word32_pair_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        OptionalV::from_index_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        V::from_op_index(self.map(node.input_at(3))),
                        AtomicRMWOpBinOp::Or,
                        0,
                    )
            }
            Some(IrOpcodeValue::Word32AtomicPairXor) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .atomic_word32_pair_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        OptionalV::from_index_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        V::from_op_index(self.map(node.input_at(3))),
                        AtomicRMWOpBinOp::Xor,
                        0,
                    )
            }
            Some(IrOpcodeValue::Word32AtomicPairExchange) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .atomic_word32_pair_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        OptionalV::from_index_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        V::from_op_index(self.map(node.input_at(3))),
                        AtomicRMWOpBinOp::Exchange,
                        0,
                    )
            }
            Some(IrOpcodeValue::Word32AtomicPairCompareExchange) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .atomic_word32_pair_compare_exchange(
                        V::from_op_index(self.map(node.input_at(0))),
                        OptionalV::from_index_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(4))),
                        V::from_op_index(self.map(node.input_at(5))),
                        V::from_op_index(self.map(node.input_at(2))),
                        V::from_op_index(self.map(node.input_at(3))),
                        0,
                    )
            }
            Some(IrOpcodeValue::MemoryBarrier) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .memory_barrier(*op_parameter::<
                        AtomicMemoryOrder,
                        OpEqualTo<AtomicMemoryOrder>,
                        OpHash<AtomicMemoryOrder>,
                    >(node.op()))
            }
            Some(IrOpcodeValue::I8x16Eq) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I8x16Eq,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16Ne) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I8x16Ne,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16GtS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I8x16GtS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16GtU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I8x16GtU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16GeS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I8x16GeS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16GeU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I8x16GeU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8Eq) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8Eq,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8Ne) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8Ne,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8GtS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8GtS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8GtU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8GtU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8GeS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8GeS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8GeU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8GeU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4Eq) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I32x4Eq,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4Ne) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I32x4Ne,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4GtS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I32x4GtS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4GtU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I32x4GtU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4GeS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I32x4GeS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4GeU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I32x4GeU,
                    )
                    .base
            }
            Some(IrOpcodeValue::F32x4Eq) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F32x4Eq,
                    )
                    .base
            }
            Some(IrOpcodeValue::F32x4Ne) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F32x4Ne,
                    )
                    .base
            }
            Some(IrOpcodeValue::F32x4Lt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F32x4Lt,
                    )
                    .base
            }
            Some(IrOpcodeValue::F32x4Le) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F32x4Le,
                    )
                    .base
            }
            Some(IrOpcodeValue::F64x2Eq) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F64x2Eq,
                    )
                    .base
            }
            Some(IrOpcodeValue::F64x2Ne) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F64x2Ne,
                    )
                    .base
            }
            Some(IrOpcodeValue::F64x2Lt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F64x2Lt,
                    )
                    .base
            }
            Some(IrOpcodeValue::F64x2Le) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F64x2Le,
                    )
                    .base
            }
            Some(IrOpcodeValue::S128And) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::S128And,
                    )
                    .base
            }
            Some(IrOpcodeValue::S128AndNot) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::S128AndNot,
                    )
                    .base
            }
            Some(IrOpcodeValue::S128Or) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::S128Or,
                    )
                    .base
            }
            Some(IrOpcodeValue::S128Xor) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::S128Xor,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16SConvertI16x8) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I8x16SConvertI16x8,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16UConvertI16x8) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I8x16UConvertI16x8,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16Add) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I8x16Add,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16AddSatS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I8x16AddSatS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16AddSatU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I8x16AddSatU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16Sub) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I8x16Sub,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16SubSatS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I8x16SubSatS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16SubSatU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I8x16SubSatU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16MinS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I8x16MinS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16MinU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I8x16MinU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16MaxS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I8x16MaxS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16MaxU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I8x16MaxU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16RoundingAverageU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I8x16RoundingAverageU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8Q15MulRSatS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8Q15MulRSatS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8SConvertI32x4) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8SConvertI32x4,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8UConvertI32x4) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8UConvertI32x4,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8Add) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8Add,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8AddSatS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8AddSatS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8AddSatU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8AddSatU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8Sub) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8Sub,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8SubSatS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8SubSatS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8SubSatU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8SubSatU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8Mul) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8Mul,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8MinS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8MinS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8MinU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8MinU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8MaxS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8MaxS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8MaxU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8MaxU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8RoundingAverageU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8RoundingAverageU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4Add) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I32x4Add,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4Sub) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I32x4Sub,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4Mul) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I32x4Mul,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4MinS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I32x4MinS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4MinU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I32x4MinU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4MaxS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I32x4MaxS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4MaxU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I32x4MaxU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4DotI16x8S) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I32x4DotI16x8S,
                    )
                    .base
            }
            Some(IrOpcodeValue::I64x2Add) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I64x2Add,
                    )
                    .base
            }
            Some(IrOpcodeValue::I64x2Sub) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I64x2Sub,
                    )
                    .base
            }
            Some(IrOpcodeValue::I64x2Mul) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I64x2Mul,
                    )
                    .base
            }
            Some(IrOpcodeValue::I64x2Eq) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I64x2Eq,
                    )
                    .base
            }
            Some(IrOpcodeValue::I64x2Ne) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I64x2Ne,
                    )
                    .base
            }
            Some(IrOpcodeValue::I64x2GtS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I64x2GtS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I64x2GeS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I64x2GeS,
                    )
                    .base
            }
            Some(IrOpcodeValue::F32x4Add) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F32x4Add,
                    )
                    .base
            }
            Some(IrOpcodeValue::F32x4Sub) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F32x4Sub,
                    )
                    .base
            }
            Some(IrOpcodeValue::F32x4Mul) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F32x4Mul,
                    )
                    .base
            }
            Some(IrOpcodeValue::F32x4Div) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F32x4Div,
                    )
                    .base
            }
            Some(IrOpcodeValue::F32x4Min) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F32x4Min,
                    )
                    .base
            }
            Some(IrOpcodeValue::F32x4Max) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F32x4Max,
                    )
                    .base
            }
            Some(IrOpcodeValue::F32x4Pmin) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F32x4Pmin,
                    )
                    .base
            }
            Some(IrOpcodeValue::F32x4Pmax) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F32x4Pmax,
                    )
                    .base
            }
            Some(IrOpcodeValue::F64x2Add) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F64x2Add,
                    )
                    .base
            }
            Some(IrOpcodeValue::F64x2Sub) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F64x2Sub,
                    )
                    .base
            }
            Some(IrOpcodeValue::F64x2Mul) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F64x2Mul,
                    )
                    .base
            }
            Some(IrOpcodeValue::F64x2Div) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F64x2Div,
                    )
                    .base
            }
            Some(IrOpcodeValue::F64x2Min) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F64x2Min,
                    )
                    .base
            }
            Some(IrOpcodeValue::F64x2Max) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F64x2Max,
                    )
                    .base
            }
            Some(IrOpcodeValue::F64x2Pmin) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F64x2Pmin,
                    )
                    .base
            }
            Some(IrOpcodeValue::F64x2Pmax) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F64x2Pmax,
                    )
                    .base
            }
            Some(IrOpcodeValue::F32x4RelaxedMin) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F32x4RelaxedMin,
                    )
                    .base
            }
            Some(IrOpcodeValue::F32x4RelaxedMax) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F32x4RelaxedMax,
                    )
                    .base
            }
            Some(IrOpcodeValue::F64x2RelaxedMin) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F64x2RelaxedMin,
                    )
                    .base
            }
            Some(IrOpcodeValue::F64x2RelaxedMax) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::F64x2RelaxedMax,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8RelaxedQ15MulRS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8RelaxedQ15MulRS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8DotI8x16I7x16S) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8DotI8x16I7x16S,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8ExtMulLowI8x16S) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8ExtMulLowI8x16S,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8ExtMulHighI8x16S) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8ExtMulHighI8x16S,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8ExtMulLowI8x16U) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8ExtMulLowI8x16U,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8ExtMulHighI8x16U) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I16x8ExtMulHighI8x16U,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4ExtMulLowI16x8S) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I32x4ExtMulLowI16x8S,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4ExtMulHighI16x8S) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I32x4ExtMulHighI16x8S,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4ExtMulLowI16x8U) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I32x4ExtMulLowI16x8U,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4ExtMulHighI16x8U) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I32x4ExtMulHighI16x8U,
                    )
                    .base
            }
            Some(IrOpcodeValue::I64x2ExtMulLowI32x4S) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I64x2ExtMulLowI32x4S,
                    )
                    .base
            }
            Some(IrOpcodeValue::I64x2ExtMulHighI32x4S) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I64x2ExtMulHighI32x4S,
                    )
                    .base
            }
            Some(IrOpcodeValue::I64x2ExtMulLowI32x4U) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I64x2ExtMulLowI32x4U,
                    )
                    .base
            }
            Some(IrOpcodeValue::I64x2ExtMulHighI32x4U) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        Simd128BinopOpKind::I64x2ExtMulHighI32x4U,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16Swizzle) => {
                let relaxed = *op_parameter::<bool, OpEqualTo<bool>, OpHash<bool>>(node.op());
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_binop(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        if relaxed {
                            Simd128BinopOpKind::I8x16RelaxedSwizzle
                        } else {
                            Simd128BinopOpKind::I8x16Swizzle
                        },
                    )
                    .base
            }
            Some(IrOpcodeValue::S128Not) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::S128Not)
                    .base
            }
            Some(IrOpcodeValue::F32x4DemoteF64x2Zero) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F32x4DemoteF64x2Zero)
                    .base
            }
            Some(IrOpcodeValue::F64x2PromoteLowF32x4) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F64x2PromoteLowF32x4)
                    .base
            }
            Some(IrOpcodeValue::I8x16Abs) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I8x16Abs)
                    .base
            }
            Some(IrOpcodeValue::I8x16Neg) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I8x16Neg)
                    .base
            }
            Some(IrOpcodeValue::I8x16Popcnt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I8x16Popcnt)
                    .base
            }
            Some(IrOpcodeValue::I16x8ExtAddPairwiseI8x16S) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(
                        self.map_as::<Simd128>(node.input_at(0)),
                        Simd128UnaryOpKind::I16x8ExtAddPairwiseI8x16S,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8ExtAddPairwiseI8x16U) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(
                        self.map_as::<Simd128>(node.input_at(0)),
                        Simd128UnaryOpKind::I16x8ExtAddPairwiseI8x16U,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4ExtAddPairwiseI16x8S) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(
                        self.map_as::<Simd128>(node.input_at(0)),
                        Simd128UnaryOpKind::I32x4ExtAddPairwiseI16x8S,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4ExtAddPairwiseI16x8U) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(
                        self.map_as::<Simd128>(node.input_at(0)),
                        Simd128UnaryOpKind::I32x4ExtAddPairwiseI16x8U,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8Abs) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I16x8Abs)
                    .base
            }
            Some(IrOpcodeValue::I16x8Neg) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I16x8Neg)
                    .base
            }
            Some(IrOpcodeValue::I32x4Abs) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I32x4Abs)
                    .base
            }
            Some(IrOpcodeValue::I32x4Neg) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I32x4Neg)
                    .base
            }
            Some(IrOpcodeValue::I64x2Abs) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I64x2Abs)
                    .base
            }
            Some(IrOpcodeValue::I64x2Neg) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I64x2Neg)
                    .base
            }
            Some(IrOpcodeValue::F32x4Abs) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F32x4Abs)
                    .base
            }
            Some(IrOpcodeValue::F32x4Neg) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F32x4Neg)
                    .base
            }
            Some(IrOpcodeValue::F32x4Sqrt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F32x4Sqrt)
                    .base
            }
            Some(IrOpcodeValue::F64x2Abs) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F64x2Abs)
                    .base
            }
            Some(IrOpcodeValue::F64x2Neg) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F64x2Neg)
                    .base
            }
            Some(IrOpcodeValue::F64x2Sqrt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F64x2Sqrt)
                    .base
            }
            Some(IrOpcodeValue::I32x4SConvertF32x4) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I32x4SConvertF32x4)
                    .base
            }
            Some(IrOpcodeValue::I32x4UConvertF32x4) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I32x4UConvertF32x4)
                    .base
            }
            Some(IrOpcodeValue::F32x4SConvertI32x4) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F32x4SConvertI32x4)
                    .base
            }
            Some(IrOpcodeValue::F32x4UConvertI32x4) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F32x4UConvertI32x4)
                    .base
            }
            Some(IrOpcodeValue::I32x4TruncSatF64x2SZero) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(
                        self.map_as::<Simd128>(node.input_at(0)),
                        Simd128UnaryOpKind::I32x4TruncSatF64x2SZero,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4TruncSatF64x2UZero) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(
                        self.map_as::<Simd128>(node.input_at(0)),
                        Simd128UnaryOpKind::I32x4TruncSatF64x2UZero,
                    )
                    .base
            }
            Some(IrOpcodeValue::F64x2ConvertLowI32x4S) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F64x2ConvertLowI32x4S)
                    .base
            }
            Some(IrOpcodeValue::F64x2ConvertLowI32x4U) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F64x2ConvertLowI32x4U)
                    .base
            }
            Some(IrOpcodeValue::I32x4RelaxedTruncF32x4S) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(
                        self.map_as::<Simd128>(node.input_at(0)),
                        Simd128UnaryOpKind::I32x4RelaxedTruncF32x4S,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4RelaxedTruncF32x4U) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(
                        self.map_as::<Simd128>(node.input_at(0)),
                        Simd128UnaryOpKind::I32x4RelaxedTruncF32x4U,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4RelaxedTruncF64x2SZero) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(
                        self.map_as::<Simd128>(node.input_at(0)),
                        Simd128UnaryOpKind::I32x4RelaxedTruncF64x2SZero,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4RelaxedTruncF64x2UZero) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(
                        self.map_as::<Simd128>(node.input_at(0)),
                        Simd128UnaryOpKind::I32x4RelaxedTruncF64x2UZero,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8SConvertI8x16Low) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I16x8SConvertI8x16Low)
                    .base
            }
            Some(IrOpcodeValue::I16x8SConvertI8x16High) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I16x8SConvertI8x16High)
                    .base
            }
            Some(IrOpcodeValue::I16x8UConvertI8x16Low) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I16x8UConvertI8x16Low)
                    .base
            }
            Some(IrOpcodeValue::I16x8UConvertI8x16High) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I16x8UConvertI8x16High)
                    .base
            }
            Some(IrOpcodeValue::I32x4SConvertI16x8Low) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I32x4SConvertI16x8Low)
                    .base
            }
            Some(IrOpcodeValue::I32x4SConvertI16x8High) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I32x4SConvertI16x8High)
                    .base
            }
            Some(IrOpcodeValue::I32x4UConvertI16x8Low) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I32x4UConvertI16x8Low)
                    .base
            }
            Some(IrOpcodeValue::I32x4UConvertI16x8High) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I32x4UConvertI16x8High)
                    .base
            }
            Some(IrOpcodeValue::I64x2SConvertI32x4Low) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I64x2SConvertI32x4Low)
                    .base
            }
            Some(IrOpcodeValue::I64x2SConvertI32x4High) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I64x2SConvertI32x4High)
                    .base
            }
            Some(IrOpcodeValue::I64x2UConvertI32x4Low) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I64x2UConvertI32x4Low)
                    .base
            }
            Some(IrOpcodeValue::I64x2UConvertI32x4High) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I64x2UConvertI32x4High)
                    .base
            }
            Some(IrOpcodeValue::F16x8Abs) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F16x8Abs)
                    .base
            }
            Some(IrOpcodeValue::F16x8Neg) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F16x8Neg)
                    .base
            }
            Some(IrOpcodeValue::F16x8Sqrt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F16x8Sqrt)
                    .base
            }
            Some(IrOpcodeValue::F16x8Ceil) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F16x8Ceil)
                    .base
            }
            Some(IrOpcodeValue::F16x8Floor) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F16x8Floor)
                    .base
            }
            Some(IrOpcodeValue::F16x8Trunc) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F16x8Trunc)
                    .base
            }
            Some(IrOpcodeValue::F16x8NearestInt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F16x8NearestInt)
                    .base
            }
            Some(IrOpcodeValue::I16x8SConvertF16x8) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I16x8SConvertF16x8)
                    .base
            }
            Some(IrOpcodeValue::I16x8UConvertF16x8) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::I16x8UConvertF16x8)
                    .base
            }
            Some(IrOpcodeValue::F16x8SConvertI16x8) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F16x8SConvertI16x8)
                    .base
            }
            Some(IrOpcodeValue::F16x8UConvertI16x8) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F16x8UConvertI16x8)
                    .base
            }
            Some(IrOpcodeValue::F16x8DemoteF32x4Zero) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F16x8DemoteF32x4Zero)
                    .base
            }
            Some(IrOpcodeValue::F16x8DemoteF64x2Zero) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F16x8DemoteF64x2Zero)
                    .base
            }
            Some(IrOpcodeValue::F32x4PromoteLowF16x8) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F32x4PromoteLowF16x8)
                    .base
            }
            Some(IrOpcodeValue::F32x4Ceil) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F32x4Ceil)
                    .base
            }
            Some(IrOpcodeValue::F32x4Floor) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F32x4Floor)
                    .base
            }
            Some(IrOpcodeValue::F32x4Trunc) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F32x4Trunc)
                    .base
            }
            Some(IrOpcodeValue::F32x4NearestInt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F32x4NearestInt)
                    .base
            }
            Some(IrOpcodeValue::F64x2Ceil) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F64x2Ceil)
                    .base
            }
            Some(IrOpcodeValue::F64x2Floor) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F64x2Floor)
                    .base
            }
            Some(IrOpcodeValue::F64x2Trunc) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F64x2Trunc)
                    .base
            }
            Some(IrOpcodeValue::F64x2NearestInt) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::F64x2NearestInt)
                    .base
            }
            Some(IrOpcodeValue::Simd128ReverseBytes) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_unary(self.map_as::<Simd128>(node.input_at(0)), Simd128UnaryOpKind::Simd128ReverseBytes)
                    .base
            }
            Some(IrOpcodeValue::I8x16Shl) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_shift(
                        self.map_as::<Simd128>(node.input_at(0)),
                        self.map_as::<Word32>(node.input_at(1)),
                        Simd128ShiftOpKind::I8x16Shl,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16ShrS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_shift(
                        self.map_as::<Simd128>(node.input_at(0)),
                        self.map_as::<Word32>(node.input_at(1)),
                        Simd128ShiftOpKind::I8x16ShrS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16ShrU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_shift(
                        self.map_as::<Simd128>(node.input_at(0)),
                        self.map_as::<Word32>(node.input_at(1)),
                        Simd128ShiftOpKind::I8x16ShrU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8Shl) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_shift(
                        self.map_as::<Simd128>(node.input_at(0)),
                        self.map_as::<Word32>(node.input_at(1)),
                        Simd128ShiftOpKind::I16x8Shl,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8ShrS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_shift(
                        self.map_as::<Simd128>(node.input_at(0)),
                        self.map_as::<Word32>(node.input_at(1)),
                        Simd128ShiftOpKind::I16x8ShrS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8ShrU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_shift(
                        self.map_as::<Simd128>(node.input_at(0)),
                        self.map_as::<Word32>(node.input_at(1)),
                        Simd128ShiftOpKind::I16x8ShrU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4Shl) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_shift(
                        self.map_as::<Simd128>(node.input_at(0)),
                        self.map_as::<Word32>(node.input_at(1)),
                        Simd128ShiftOpKind::I32x4Shl,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4ShrS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_shift(
                        self.map_as::<Simd128>(node.input_at(0)),
                        self.map_as::<Word32>(node.input_at(1)),
                        Simd128ShiftOpKind::I32x4ShrS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4ShrU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_shift(
                        self.map_as::<Simd128>(node.input_at(0)),
                        self.map_as::<Word32>(node.input_at(1)),
                        Simd128ShiftOpKind::I32x4ShrU,
                    )
                    .base
            }
            Some(IrOpcodeValue::I64x2Shl) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_shift(
                        self.map_as::<Simd128>(node.input_at(0)),
                        self.map_as::<Word32>(node.input_at(1)),
                        Simd128ShiftOpKind::I64x2Shl,
                    )
                    .base
            }
            Some(IrOpcodeValue::I64x2ShrS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_shift(
                        self.map_as::<Simd128>(node.input_at(0)),
                        self.map_as::<Word32>(node.input_at(1)),
                        Simd128ShiftOpKind::I64x2ShrS,
                    )
                    .base
            }
            Some(IrOpcodeValue::I64x2ShrU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_shift(
                        self.map_as::<Simd128>(node.input_at(0)),
                        self.map_as::<Word32>(node.input_at(1)),
                        Simd128ShiftOpKind::I64x2ShrU,
                    )
                    .base
            }
            Some(IrOpcodeValue::V128AnyTrue) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_test(self.map_as::<Simd128>(node.input_at(0)), Simd128TestOpKind::V128AnyTrue)
                    .base
            }
            Some(IrOpcodeValue::I8x16AllTrue) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_test(self.map_as::<Simd128>(node.input_at(0)), Simd128TestOpKind::I8x16AllTrue)
                    .base
            }
            Some(IrOpcodeValue::I8x16BitMask) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_test(self.map_as::<Simd128>(node.input_at(0)), Simd128TestOpKind::I8x16BitMask)
                    .base
            }
            Some(IrOpcodeValue::I16x8AllTrue) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_test(self.map_as::<Simd128>(node.input_at(0)), Simd128TestOpKind::I16x8AllTrue)
                    .base
            }
            Some(IrOpcodeValue::I16x8BitMask) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_test(self.map_as::<Simd128>(node.input_at(0)), Simd128TestOpKind::I16x8BitMask)
                    .base
            }
            Some(IrOpcodeValue::I32x4AllTrue) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_test(self.map_as::<Simd128>(node.input_at(0)), Simd128TestOpKind::I32x4AllTrue)
                    .base
            }
            Some(IrOpcodeValue::I32x4BitMask) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_test(self.map_as::<Simd128>(node.input_at(0)), Simd128TestOpKind::I32x4BitMask)
                    .base
            }
            Some(IrOpcodeValue::I64x2AllTrue) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_test(self.map_as::<Simd128>(node.input_at(0)), Simd128TestOpKind::I64x2AllTrue)
                    .base
            }
            Some(IrOpcodeValue::I64x2BitMask) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_test(self.map_as::<Simd128>(node.input_at(0)), Simd128TestOpKind::I64x2BitMask)
                    .base
            }
            Some(IrOpcodeValue::I8x16Splat) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_splat(self.map_as::<Any>(node.input_at(0)), Simd128SplatOpKind::I8x16)
                    .base
            }
            Some(IrOpcodeValue::I16x8Splat) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_splat(self.map_as::<Any>(node.input_at(0)), Simd128SplatOpKind::I16x8)
                    .base
            }
            Some(IrOpcodeValue::I32x4Splat) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_splat(self.map_as::<Any>(node.input_at(0)), Simd128SplatOpKind::I32x4)
                    .base
            }
            Some(IrOpcodeValue::I64x2Splat) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_splat(self.map_as::<Any>(node.input_at(0)), Simd128SplatOpKind::I64x2)
                    .base
            }
            Some(IrOpcodeValue::F32x4Splat) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_splat(self.map_as::<Any>(node.input_at(0)), Simd128SplatOpKind::F32x4)
                    .base
            }
            Some(IrOpcodeValue::F64x2Splat) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_splat(self.map_as::<Any>(node.input_at(0)), Simd128SplatOpKind::F64x2)
                    .base
            }
            Some(IrOpcodeValue::F16x8Splat) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_splat(self.map_as::<Any>(node.input_at(0)), Simd128SplatOpKind::F16x8)
                    .base
            }
            Some(IrOpcodeValue::S128Select) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_ternary(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        Simd128TernaryOpKind::S128Select,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16RelaxedLaneSelect) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_ternary(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        Simd128TernaryOpKind::I8x16RelaxedLaneSelect,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8RelaxedLaneSelect) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_ternary(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        Simd128TernaryOpKind::I16x8RelaxedLaneSelect,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4RelaxedLaneSelect) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_ternary(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        Simd128TernaryOpKind::I32x4RelaxedLaneSelect,
                    )
                    .base
            }
            Some(IrOpcodeValue::I64x2RelaxedLaneSelect) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_ternary(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        Simd128TernaryOpKind::I64x2RelaxedLaneSelect,
                    )
                    .base
            }
            Some(IrOpcodeValue::F32x4Qfma) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_ternary(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        Simd128TernaryOpKind::F32x4Qfma,
                    )
                    .base
            }
            Some(IrOpcodeValue::F32x4Qfms) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_ternary(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        Simd128TernaryOpKind::F32x4Qfms,
                    )
                    .base
            }
            Some(IrOpcodeValue::F64x2Qfma) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_ternary(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        Simd128TernaryOpKind::F64x2Qfma,
                    )
                    .base
            }
            Some(IrOpcodeValue::F64x2Qfms) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_ternary(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        Simd128TernaryOpKind::F64x2Qfms,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4DotI8x16I7x16AddS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_ternary(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        Simd128TernaryOpKind::I32x4DotI8x16I7x16AddS,
                    )
                    .base
            }
            Some(IrOpcodeValue::F16x8Qfma) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_ternary(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        Simd128TernaryOpKind::F16x8Qfma,
                    )
                    .base
            }
            Some(IrOpcodeValue::F16x8Qfms) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_ternary(
                        V::from_op_index(self.map(node.input_at(0))),
                        V::from_op_index(self.map(node.input_at(1))),
                        V::from_op_index(self.map(node.input_at(2))),
                        Simd128TernaryOpKind::F16x8Qfms,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16ExtractLaneS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_extract_lane(
                        self.map_as::<Simd128>(node.input_at(0)),
                        Simd128ExtractLaneOpKind::I8x16S,
                        *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op()) as u8,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16ExtractLaneU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_extract_lane(
                        self.map_as::<Simd128>(node.input_at(0)),
                        Simd128ExtractLaneOpKind::I8x16U,
                        *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op()) as u8,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8ExtractLaneS) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_extract_lane(
                        self.map_as::<Simd128>(node.input_at(0)),
                        Simd128ExtractLaneOpKind::I16x8S,
                        *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op()) as u8,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8ExtractLaneU) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_extract_lane(
                        self.map_as::<Simd128>(node.input_at(0)),
                        Simd128ExtractLaneOpKind::I16x8U,
                        *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op()) as u8,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4ExtractLane) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_extract_lane(
                        self.map_as::<Simd128>(node.input_at(0)),
                        Simd128ExtractLaneOpKind::I32x4,
                        *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op()) as u8,
                    )
                    .base
            }
            Some(IrOpcodeValue::I64x2ExtractLane) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_extract_lane(
                        self.map_as::<Simd128>(node.input_at(0)),
                        Simd128ExtractLaneOpKind::I64x2,
                        *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op()) as u8,
                    )
                    .base
            }
            Some(IrOpcodeValue::F32x4ExtractLane) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_extract_lane(
                        self.map_as::<Simd128>(node.input_at(0)),
                        Simd128ExtractLaneOpKind::F32x4,
                        *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op()) as u8,
                    )
                    .base
            }
            Some(IrOpcodeValue::F64x2ExtractLane) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_extract_lane(
                        self.map_as::<Simd128>(node.input_at(0)),
                        Simd128ExtractLaneOpKind::F64x2,
                        *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op()) as u8,
                    )
                    .base
            }
            Some(IrOpcodeValue::I8x16ReplaceLane) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_replace_lane(
                        self.map_as::<Simd128>(node.input_at(0)),
                        self.map_as::<Any>(node.input_at(1)),
                        Simd128ReplaceLaneOpKind::I8x16,
                        *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op()) as u8,
                    )
                    .base
            }
            Some(IrOpcodeValue::I16x8ReplaceLane) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_replace_lane(
                        self.map_as::<Simd128>(node.input_at(0)),
                        self.map_as::<Any>(node.input_at(1)),
                        Simd128ReplaceLaneOpKind::I16x8,
                        *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op()) as u8,
                    )
                    .base
            }
            Some(IrOpcodeValue::I32x4ReplaceLane) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_replace_lane(
                        self.map_as::<Simd128>(node.input_at(0)),
                        self.map_as::<Any>(node.input_at(1)),
                        Simd128ReplaceLaneOpKind::I32x4,
                        *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op()) as u8,
                    )
                    .base
            }
            Some(IrOpcodeValue::I64x2ReplaceLane) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_replace_lane(
                        self.map_as::<Simd128>(node.input_at(0)),
                        self.map_as::<Any>(node.input_at(1)),
                        Simd128ReplaceLaneOpKind::I64x2,
                        *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op()) as u8,
                    )
                    .base
            }
            Some(IrOpcodeValue::F32x4ReplaceLane) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_replace_lane(
                        self.map_as::<Simd128>(node.input_at(0)),
                        self.map_as::<Any>(node.input_at(1)),
                        Simd128ReplaceLaneOpKind::F32x4,
                        *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op()) as u8,
                    )
                    .base
            }
            Some(IrOpcodeValue::F64x2ReplaceLane) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .simd128_replace_lane(
                        self.map_as::<Simd128>(node.input_at(0)),
                        self.map_as::<Any>(node.input_at(1)),
                        Simd128ReplaceLaneOpKind::F64x2,
                        *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op()) as u8,
                    )
                    .base
            }
            Some(IrOpcodeValue::LoadStackPointer) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .load_stack_pointer()
            }
            Some(IrOpcodeValue::SetStackPointer) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .set_stack_pointer(V::from_op_index(self.map(node.input_at(0))));
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::JSStackCheck) => {
                let mut kind = JSStackCheckOpKind::FunctionEntry;
                match *op_parameter::<StackCheckKind, OpEqualTo<StackCheckKind>, OpHash<StackCheckKind>>(node.op()) {
                    StackCheckKind::JSFunctionEntry => {
                        kind = JSStackCheckOpKind::FunctionEntry;
                    }
                    StackCheckKind::JSIterationBody => {
                        kind = JSStackCheckOpKind::Loop;
                    }
                    StackCheckKind::CodeStubAssembler => {
                        kind = JSStackCheckOpKind::BuiltinEntry;
                    }
                    StackCheckKind::Wasm => {
                        unreachable!();
                    }
                }
                let context = V::<Context>::from_op_index(self.map(node.input_at(0)));
                let frame_state = self.map_as::<LazyFrameState>(node.input_at(1));
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .js_stack_check(context, OptionalV::from_v(frame_state), kind);
                if NodeProperties::is_exceptional_call(node, Ptr::null()) {
                    // js_stack_check in Turbofan have control projections (even though they
                    // can't throw, but I think that this is just to have uniform handling
                    // with other JS nodes).
                    rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                        .goto(self.map_basic_block(block.successor_at(0)));
                }
                OpIndex::invalid()
            }
            Some(
                IrOpcodeValue::Int32PairAdd
                | IrOpcodeValue::Int32PairSub
                | IrOpcodeValue::Int32PairMul
                | IrOpcodeValue::Word32PairShl
                | IrOpcodeValue::Word32PairSar
                | IrOpcodeValue::Word32PairShr,
            ) => {
                let left_low = V::<Word32>::from_op_index(self.map(node.input_at(0)));
                let left_high = V::<Word32>::from_op_index(self.map(node.input_at(1)));
                let right_low = V::<Word32>::from_op_index(self.map(node.input_at(2)));
                let right_high = V::<Word32>::from_op_index(self.map(node.input_at(3)));
                let mut kind = Word32PairBinopOpKind::Add;
                match node.opcode() {
                    IrOpcodeValue::Int32PairAdd => {
                        kind = Word32PairBinopOpKind::Add;
                    }
                    IrOpcodeValue::Int32PairSub => {
                        kind = Word32PairBinopOpKind::Sub;
                    }
                    IrOpcodeValue::Int32PairMul => {
                        kind = Word32PairBinopOpKind::Mul;
                    }
                    IrOpcodeValue::Word32PairShl => {
                        kind = Word32PairBinopOpKind::ShiftLeft;
                    }
                    IrOpcodeValue::Word32PairSar => {
                        kind = Word32PairBinopOpKind::ShiftRightArithmetic;
                    }
                    IrOpcodeValue::Word32PairShr => {
                        kind = Word32PairBinopOpKind::ShiftRightLogical;
                    }
                    _ => {
                        unreachable!();
                    }
                }
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .word32_pair_binop(left_low, left_high, right_low, right_high, kind)
                    .base
            }
            Some(IrOpcodeValue::GetContinuationPreservedEmbedderData) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .get_continuation_preserved_embedder_data()
                    .base
            }
            Some(IrOpcodeValue::SetContinuationPreservedEmbedderData) => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer)
                    .set_continuation_preserved_embedder_data(V::from_op_index(self.map(node.input_at(0))));
                OpIndex::invalid()
            }
            _ => {
                print_str(print_operator(print_str(cerr.p(), c"unsupported node type: ".p()), node.op()), c"\n".p());
                node.print_with_os(cerr.p(), 1);
                unimplemented!()
            }
        }
    }
}

pub unsafe fn build_graph(
    data: Ptr<PipelineData>,
    schedule: Ptr<Schedule>,
    phase_zone: Ptr<Zone>,
    linkage: Ptr<Linkage>,
) -> optional_2<BailoutReason> {
    rt::object!(builder = GraphBuilder::construct(data, phase_zone, schedule, linkage));
    // DCHECK(data->graph().IsCreatedFromTurbofan());
    builder.run()
}
