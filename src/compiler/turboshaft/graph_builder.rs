// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/graph-builder.cc

use crate::experimental::redline::fast::scope::New;
use crate::imports::cerr;
use crate::include::v8_fast_api_calls::{CFunctionInfo, CTypeInfoType, Int64Representation, c_type_info_type};
use crate::include::v8_internal::{BOUNDED_SIZE_SHIFT, HEAP_OBJECT_TAG, is64};
use crate::lib::algorithm::sort_with_comp_ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrI8Array, allocator};
use crate::lib::numeric::iota;
use crate::lib::optional::{
    NULLOPT, OptionalAssemblerSimplifiedOptimizationReducer, OptionalMoveBaseUnparkedScope, eq_x, optional, optional_2,
};
use crate::lib::ostream::print_str;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::TupleMemoryRepresentation;
use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::flags::bitand_4;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::{check, check_eq, check_not_null, fatal, unimplemented, unreachable, v8_fatal};
use crate::src::base::numerics::safe_conversions::{
    IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED, IsValueInRangeFastOp_3, is_value_in_range_for_numeric_type,
};
use crate::src::base::numerics::safe_conversions_impl::DstRangeRelationToSrcRangeImpl;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{vector_of, vector_of_initializer_list};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::{AbortReason, BailoutReason};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::source_position::SourcePosition;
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
use crate::src::compiler::heap_refs::{MapRef, ObjectRef, StringRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_operator::{
    ShiftKind, StoreRepresentation, TruncateKind, atomic_load_parameters_of, atomic_op_parameters_of,
    atomic_store_parameters_of, load_representation_of, shift_kind_of, stack_check_kind_of,
    stack_slot_representation_of, store_representation_of, unaligned_store_representation_of,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::NodeAuxData;
use crate::src::compiler::node_matchers::{HeapObjectMatcherImpl, ValueMatcherHeapObject};
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{
    OpEqualTo, OpEqualToF32, OpEqualToF64, OpHash, OpHashF32, OpHashF64, Operator, OperatorProperty, op_parameter,
    print_operator,
};
use crate::src::compiler::schedule::{BasicBlock, BasicBlockControl, Schedule};
use crate::src::compiler::simplified_operator::{
    CheckBoundsFlag, CheckBoundsParameters, CheckFloat64HoleParameters, CheckHomomorphicParameters, CheckIfParameters,
    CheckMapsParameters, CheckMinusZeroParameters, CheckParameters, CheckTaggedInputMode, CheckTaggedInputParameters,
    FastApiCallNode, FastApiCallParameters, GrowFastElementsParameters, LoadDictionaryFieldParameters, abort_reason_of,
    allocate_parameters_of, allocation_type_of, check_bounds_flag, check_bounds_parameters_of,
    check_float64_hole_parameters_of, check_homomorphic_parameters_of, check_if_parameters_of,
    check_maps_parameters_of, check_minus_zero_mode_of, check_minus_zero_parameters_of, check_parameters_of,
    check_tagged_input_parameters_of, compare_maps_parameters_of, convert_receiver_mode_of, double_map_parameter_of,
    element_access_of, elements_transition_of, elements_transition_with_multiple_sources_of, external_array_type_of,
    fast_map_parameter_of, feedback_cell_of, field_access_of, formal_parameter_count_of,
    grow_fast_elements_parameters_of, load_dictionary_field_parameters_of, new_arguments_elements_parameters_of,
    object_access_of, value_type_parameter_of,
};
use crate::src::compiler::state_values_utils::{StateValuesAccess, StateValuesAccessIterator};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::{operations, representations, types};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, AssemblerSimplifiedOptimizationReducer, ConditionWithHint, ControlFlowHelperIfState,
    EmitProjectionReducer, GraphEmitterSimplifiedOptimizationReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{CheckTurbofanTypeArguments, TypeofArguments};
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::deopt_data::FrameStateDataBuilder;
use crate::src::compiler::turboshaft::explicit_truncation_reducer::ExplicitTruncationReducer;
use crate::src::compiler::turboshaft::graph::{Block, Graph, OpIndexIterator};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrVFloat32, ConstOrVFloat64, ConstOrVWord32, ConstOrVWord64, EagerFrameState, FloatWithBits,
    LazyFrameState, None_, OpIndex, OptionalOpIndex, OptionalV, TupleWord32Any, TupleWord64Word32, UntaggedUnion,
    UntaggedUnionFloat32, UntaggedUnionWord32, UntaggedUnionWord64, V, VAnyFrameState, VNumber, VUntagged,
    WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    AtomicRMWOpBinOp, BigIntBinopOpKind, ChangeOrDeoptOpKind, ConstantOp, ConvertJSPrimitiveToUntaggedOp,
    ConvertJSPrimitiveToUntaggedOpInputAssumptions, ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
    ConvertOpKind, ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    ConvertWordToSmiOrDeoptOpInputInterpretation, DoubleArrayMinMaxOpKind, FastApiCallOp, JSStackCheckOpKind, LoadOp,
    LoadOpKind, NewArrayOpKind, NumericKind, OP_MASK_T_MASK_1095216660735, OP_MASK_T_VALUE_4294967378,
    ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, OpMaskT12884901970, Operation, OperationT, PendingLoopPhiOp,
    SameValueOpMode, SelectOpImplementation, ShiftOpKind, Simd128BinopOpKind, Simd128ExtractLaneOpKind,
    Simd128ReplaceLaneOpKind, Simd128ShiftOpKind, Simd128SplatOpKind, Simd128TernaryOpKind, Simd128TestOpKind,
    Simd128UnaryOpKind, StringComparisonOpKind, SwitchOpCase, TSCallDescriptor, TaggedBitcastOpKind,
    TransitionAndStoreArrayElementOpKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    TruncateJSPrimitiveToUntaggedOpUntaggedKind, TryChangeOp, Word32PairBinopOpKind,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, MemoryRepresentationEnum, RegisterRepresentation, WordRepresentation,
    eq_memory_representation, memory_representation_enum,
};
use crate::src::compiler::turboshaft::runtime_call_descriptors::DateCurrentTime;
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable;
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducerStackBottom;
use crate::src::compiler::turboshaft::snapshot_table::SnapshotTableKeyVariableData;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::{any_of, eq};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerSimplifiedOptimizationReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::container_utils::all_equal_node_uses;
use crate::src::copies::base::logging::{
    cmp_eq_impl_input_assumptions, cmp_eq_impl_register_representation, cmp_eq_impl_untagged_kind,
};
use crate::src::copies::base::small_vector::INLINE_SIZE_16;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::js_collection::JSWeakCollection;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalProxy, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{TaggedObject, TaggedSmi};
use crate::src::objects::turbofan_types::TurbofanType;
use crate::src::objects::union::{Union, UnionHeapNumberBigInt_2, UnionHeapNumberString, UnionHeapObject};
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

pub unsafe fn is_valid_smi(c: isize) -> bool {
    let as_obj = TaggedObject::with_o(c as usize);
    if !is_smi_object(as_obj) {
        return false;
    }
    Smi::from_int(Smi::to_int(as_obj)).base.ptr() == c as usize
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuilder {
    pub phase_zone: *mut Zone,
    pub schedule: *mut Schedule,
    pub linkage: *mut Linkage,
    pub isolate: *mut Isolate,
    pub broker: *mut JSHeapBroker,
    pub graph_zone: *mut Zone,
    pub assembler: AssemblerSimplifiedOptimizationReducer,
    pub source_positions: *mut SourcePositionTable,
    pub origins: *mut NodeOriginTable,
    pub pipeline_kind: TurboshaftPipelineKind,
    pub op_mapping: NodeAuxData<OpIndex>,
    pub block_mapping: ZoneVector<GraphBuilderBlockData>,
    pub inside_region: bool,
}

impl GraphBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        AssemblerSimplifiedOptimizationReducer::destroy(&raw mut (*this).assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuilderBlockData {
    pub block: *mut Block,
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
    pub builder: *mut GraphBuilder,
    pub block: *mut BasicBlock,
    pub is_final_control: bool,
    pub catch_scope: OptionalAssemblerSimplifiedOptimizationReducer,
}

impl GraphBuilderThrowingScope {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        builder: *mut GraphBuilder,
        block: *mut BasicBlock,
        is_final_control: bool,
    ) {
        (*this).builder = builder;
        (*this).block = block;
        (*this).is_final_control = is_final_control;
        (*this).catch_scope = OptionalAssemblerSimplifiedOptimizationReducer::new();
        if is_final_control {
            let mut catch_block = GraphBuilder::map_basic_block(builder, BasicBlock::successor_at(block, 1));
            OptionalAssemblerSimplifiedOptimizationReducer::emplace_assembler(
                &raw mut (*this).catch_scope,
                &raw mut (*builder).assembler,
                &raw mut catch_block,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).is_final_control {
            AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::goto(
                &raw mut (*(*this).builder).assembler.base_reducer_stack.base.base.base.base.base.base.base.base,
                GraphBuilder::map_basic_block((*this).builder, BasicBlock::successor_at((*this).block, 0)),
            );
        }
        OptionalAssemblerSimplifiedOptimizationReducer::destroy(&raw mut (*this).catch_scope);
    }
}

impl rt::Destroy for GraphBuilderThrowingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphBuilderThrowingScope) { GraphBuilderThrowingScope::destroy(this) }
}

impl GraphBuilder {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        data: *mut PipelineData,
        phase_zone: *mut Zone,
        schedule: *mut Schedule,
        linkage: *mut Linkage,
    ) {
        (*this).phase_zone = phase_zone;
        (*this).schedule = schedule;
        (*this).linkage = linkage;
        (*this).isolate = PipelineData::isolate(data);
        (*this).broker = PipelineData::broker(data);
        (*this).graph_zone = ZoneWithName::to_zone_ptr(PipelineData::graph_zone(data));
        AssemblerSimplifiedOptimizationReducer::construct(
            &raw mut (*this).assembler,
            data,
            PipelineData::graph(data),
            PipelineData::graph(data),
            phase_zone,
        );
        (*this).source_positions = PipelineData::source_positions(data);
        (*this).origins = PipelineData::node_origins(data);
        (*this).pipeline_kind = PipelineData::pipeline_kind(data);
        (*this).op_mapping = NodeAuxData::<OpIndex>::new((*this).phase_zone);
        (*this).block_mapping = ZoneVector::<GraphBuilderBlockData>::with_size(
            Schedule::rpo_block_count((*this).schedule),
            (*this).phase_zone,
        );
        (*this).inside_region = false;
    }
}

impl GraphBuilderBlockData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            block: std::ptr::null_mut::<Block>(),
            final_frame_state: V::<EagerFrameState>::new(),
            has_emitted_control: false,
        }
    }
}

impl GraphBuilder {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerSimplifiedOptimizationReducer { &raw mut (*this).assembler }

    #[inline]
    pub unsafe fn map<T: Copy>(this: *mut Self, old_node: *mut Node) -> V<T> {
        let result = V::<T>::cast_op_index(NodeAuxData::<OpIndex>::get(&raw const (*this).op_mapping, old_node));
        result
    }

    #[inline]
    pub unsafe fn map_2(this: *mut Self, old_node: *mut Node) -> OpIndex {
        let result = NodeAuxData::<OpIndex>::get(&raw const (*this).op_mapping, old_node);
        result
    }

    #[inline]
    pub unsafe fn map_basic_block(this: *mut Self, block: *mut BasicBlock) -> *mut Block {
        let result = (*ZoneVector::<GraphBuilderBlockData>::index(
            &raw mut (*this).block_mapping,
            BasicBlock::rpo_number(block) as usize,
        ))
        .block;
        result
    }

    #[inline]
    pub unsafe fn fix_loop_phis(this: *mut Self, loop_: *mut BasicBlock) {
        let range = BasicBlock::nodes(loop_);
        for node in rt::values(ZoneVector::<*mut Node>::begin(range), ZoneVector::<*mut Node>::end(range)) {
            if !matches!(Node::opcode(node), IrOpcodeValue::Phi) {
                continue;
            }
            let phi_index = Self::map_2(this, node);
            let pending_phi = Operation::cast::<PendingLoopPhiOp>(Graph::get_mut(
                AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)),
                phi_index,
            ));
            Graph::replace::<RegisterRepresentation>(
                AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)),
                phi_index,
                vector_of_initializer_list::<OpIndex>(initializer_list::<OpIndex> {
                    __begin: &[PendingLoopPhiOp::first(pending_phi), Self::map_2(this, Node::input_at(node, 1))]
                        as *const [OpIndex; 2] as *const OpIndex,
                    __size: 2,
                }),
                (*pending_phi).rep,
            );
        }
    }

    #[inline]
    pub unsafe fn process_deopt_input(
        this: *mut Self,
        builder: *mut FrameStateDataBuilder,
        input: *mut Node,
        type_: MachineType,
    ) {
        if matches!(Node::opcode(input), IrOpcodeValue::ObjectId) {
            FrameStateDataBuilder::add_dematerialized_object_reference(builder, object_id_of(Node::op(input)));
        } else if matches!(Node::opcode(input), IrOpcodeValue::TypedObjectState) {
            let info =
                op_parameter::<TypedObjectStateInfo, OpEqualTo<TypedObjectStateInfo>, OpHash<TypedObjectStateInfo>>(
                    Node::op(input),
                );
            let field_count = Operator::value_input_count(Node::op(input));
            FrameStateDataBuilder::add_dematerialized_object(builder, (*info).object_id(), field_count as u32);
            for i in 0..field_count {
                Self::process_deopt_input(
                    this,
                    builder,
                    Node::input_at(input, i),
                    *ZoneVector::<MachineType>::index_const((*info).machine_types(), i as usize),
                );
            }
        } else if matches!(Node::opcode(input), IrOpcodeValue::ArgumentsElementsState) {
            FrameStateDataBuilder::add_arguments_elements(builder, arguments_state_type_of(Node::op(input)));
        } else if matches!(Node::opcode(input), IrOpcodeValue::ArgumentsLengthState) {
            FrameStateDataBuilder::add_arguments_length(builder);
        } else {
            FrameStateDataBuilder::add_input(builder, type_, Self::map_2(this, input));
        }
    }

    #[inline]
    pub unsafe fn process_state_values(this: *mut Self, builder: *mut FrameStateDataBuilder, state_values: *mut Node) {
        let mut it = StateValuesAccess::new(state_values).begin();
        while !StateValuesAccessIterator::done(&raw const it) {
            let node = StateValuesAccessIterator::node(&raw mut it);
            if !node.is_null() {
                Self::process_deopt_input(this, builder, node, StateValuesAccessIterator::deref(&raw mut it).type_);
            } else {
                FrameStateDataBuilder::add_unused_register(builder);
            }
            StateValuesAccessIterator::inc(&raw mut it);
        }
    }

    #[inline]
    pub unsafe fn build_frame_state_data(
        this: *mut Self,
        builder: *mut FrameStateDataBuilder,
        frame_state: FrameState,
    ) {
        if !matches!(Node::opcode(frame_state.outer_frame_state()), IrOpcodeValue::Start) {
            FrameStateDataBuilder::add_parent_frame_state(
                builder,
                VAnyFrameState::from_op_index(Self::map_2(this, frame_state.outer_frame_state())),
            );
        }
        Self::process_deopt_input(this, builder, frame_state.function(), MachineType::AnyTagged());
        Self::process_state_values(this, builder, frame_state.parameters());
        Self::process_deopt_input(this, builder, frame_state.context(), MachineType::AnyTagged());
        Self::process_state_values(this, builder, frame_state.locals());
        let stack = frame_state.stack();
        Self::process_state_values(this, builder, stack);
    }

    #[inline]
    pub unsafe fn get_loop_feedback(this: *mut Self, loop_header_block: *mut BasicBlock) -> FeedbackSource {
        let loop_node = *BasicBlock::front(loop_header_block);
        *op_parameter::<FeedbackSource, OpEqualTo<FeedbackSource>, OpHash<FeedbackSource>>(Node::op(loop_node))
    }
}

impl rt::Destroy for GraphBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphBuilder) { GraphBuilder::destroy(this) }
}

impl New for GraphBuilderBlockData {
    #[inline(always)]
    unsafe fn new() -> Self { GraphBuilderBlockData::new() }
}

impl GraphBuilder {
    pub unsafe fn run(this: *mut Self) -> optional<BailoutReason> {
        let range = Schedule::rpo_order((*this).schedule);
        for block in rt::values(ZoneVector::<*mut BasicBlock>::begin(range), ZoneVector::<*mut BasicBlock>::end(range))
        {
            (*ZoneVector::<GraphBuilderBlockData>::index(
                &raw mut (*this).block_mapping,
                BasicBlock::rpo_number(block) as usize,
            ))
            .block = if BasicBlock::is_loop_header(block) {
                AssemblerSimplifiedOptimizationReducer::new_loop_header(Self::asm(this))
            } else {
                AssemblerSimplifiedOptimizationReducer::new_block(Self::asm(this))
            };
        }
        let range_2 = Schedule::rpo_order((*this).schedule);
        for block in
            rt::values(ZoneVector::<*mut BasicBlock>::begin(range_2), ZoneVector::<*mut BasicBlock>::end(range_2))
        {
            let target_block = Self::map_basic_block(this, block);
            if !AssemblerSimplifiedOptimizationReducer::bind(Self::asm(this), target_block) {
                // If this used to be a backedge, we need to turn the loop header into a
                // regular block.
                if matches!(BasicBlock::control(block), BasicBlockControl::Goto) {
                    let target = Self::map_basic_block(this, BasicBlock::successor_at(block, 0));
                    if Block::is_loop(target) && Block::is_bound(target) {
                        AssemblerSimplifiedOptimizationReducer::finalize_loop(Self::asm(this), target);
                    }
                }
                continue;
            }
            // Since we visit blocks in rpo-order, the new block predecessors are sorted
            // in rpo order too. However, the input schedule does not order
            // predecessors, so we have to apply a corresponding permutation to phi
            // inputs.
            let predecessors = BasicBlock::predecessors(block) as *const ZoneVector<*mut BasicBlock>;
            rt::object!(SmallVector<i32, 16>, predecessor_permutation = <SmallVector<i32, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(ZoneVector::<*mut BasicBlock>::size(predecessors), rt::zeroed!(allocator<i32>)));
            iota(
                <SmallVector<i32, 16>>::begin(predecessor_permutation),
                <SmallVector<i32, 16>>::end(predecessor_permutation),
                0,
            );
            sort_with_comp_ptr::<i32, GraphBuilderRunClosure>(
                <SmallVector<i32, 16>>::begin(predecessor_permutation),
                <SmallVector<i32, 16>>::end(predecessor_permutation),
                GraphBuilderRunClosure { predecessors },
            );
            // Skip loop back-edge predecessors (their final_frame_state hasn't been
            // computed yet at header-visit time) and predecessors that did not emit
            // control edges (unreachable or terminated early).
            let mut dominating_frame_state = V::<EagerFrameState>::invalid();
            let mut first_fs = true;
            for pred in rt::values(
                ZoneVector::<*mut BasicBlock>::begin_const(predecessors),
                ZoneVector::<*mut BasicBlock>::end_const(predecessors),
            ) {
                if BasicBlock::rpo_number(pred) >= BasicBlock::rpo_number(block) {
                    // Skipping loop backedge.
                    continue;
                }
                let pred_data = ZoneVector::<GraphBuilderBlockData>::index(
                    &raw mut (*this).block_mapping,
                    BasicBlock::rpo_number(pred) as usize,
                ) as *const GraphBuilderBlockData;
                if !(*pred_data).has_emitted_control {
                    continue;
                }
                let pred_fs = (*pred_data).final_frame_state;
                if first_fs {
                    dominating_frame_state = pred_fs;
                    first_fs = false;
                } else if pred_fs.base.ne(dominating_frame_state.base) {
                    dominating_frame_state = V::<EagerFrameState>::invalid();
                    break;
                }
            }
            let mut bailout = optional::<BailoutReason>::from_nullopt_t_bailout_reason(NULLOPT);
            let range_3 = BasicBlock::nodes(block);
            for node in rt::values(ZoneVector::<*mut Node>::begin(range_3), ZoneVector::<*mut Node>::end(range_3)) {
                if Node::input_count(node) >= u16::MAX as i32 {
                    return optional::from_v(BailoutReason::TooManyArguments);
                }
                let i = Self::process(
                    this,
                    node,
                    block,
                    predecessor_permutation,
                    &raw mut dominating_frame_state,
                    &raw mut bailout,
                    false,
                );
                if bailout.to_bool() {
                    return bailout;
                }
                if AssemblerSimplifiedOptimizationReducer::current_block(Self::asm(this)).is_null() {
                    break;
                }
                NodeAuxData::<OpIndex>::set(&raw mut (*this).op_mapping, node, &raw const i);
            }
            // We have terminated this block with `Unreachable`, so we stop generation
            // here and continue with the next block.
            if AssemblerSimplifiedOptimizationReducer::current_block(Self::asm(this)).is_null() {
                continue;
            }
            let node = BasicBlock::control_input(block);
            if !node.is_null() {
                if Node::input_count(node) >= u16::MAX as i32 {
                    return optional::from_v(BailoutReason::TooManyArguments);
                }
                let i = Self::process(
                    this,
                    node,
                    block,
                    predecessor_permutation,
                    &raw mut dominating_frame_state,
                    &raw mut bailout,
                    true,
                );
                if bailout.to_bool() {
                    return bailout;
                }
                NodeAuxData::<OpIndex>::set(&raw mut (*this).op_mapping, node, &raw const i);
            }
            match BasicBlock::control(block) {
                BasicBlockControl::Goto => {
                    let successor_block = BasicBlock::successor_at(block, 0);
                    let destination = Self::map_basic_block(this, successor_block);
                    if Block::is_loop(destination)
                        && Block::index(destination).gt(Block::index(target_block))
                        && dominating_frame_state.base.valid()
                    {
                        let feedback = Self::get_loop_feedback(this, successor_block);
                        if feedback.is_valid() {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::prepare_for_loop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, dominating_frame_state, feedback);
                        }
                    }
                    AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::goto(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>,
                        destination,
                    );
                    if Block::is_bound(destination) {
                        Self::fix_loop_phis(this, BasicBlock::successor_at(block, 0));
                    }
                    (*ZoneVector::<GraphBuilderBlockData>::index(
                        &raw mut (*this).block_mapping,
                        BasicBlock::rpo_number(block) as usize,
                    ))
                    .has_emitted_control = true;
                }
                BasicBlockControl::Branch | BasicBlockControl::Switch | BasicBlockControl::Call => {
                    (*ZoneVector::<GraphBuilderBlockData>::index(
                        &raw mut (*this).block_mapping,
                        BasicBlock::rpo_number(block) as usize,
                    ))
                    .has_emitted_control = true;
                }
                BasicBlockControl::Return
                | BasicBlockControl::Deoptimize
                | BasicBlockControl::Throw
                | BasicBlockControl::TailCall => {}
                BasicBlockControl::None => {
                    unreachable!();
                }
            }
            (*ZoneVector::<GraphBuilderBlockData>::index(
                &raw mut (*this).block_mapping,
                BasicBlock::rpo_number(block) as usize,
            ))
            .final_frame_state = dominating_frame_state;
        }
        if !(*this).source_positions.is_null() && SourcePositionTable::is_enabled((*this).source_positions) {
            let range_3 =
                Graph::all_operation_indices(AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)));
            let mut begin = iterator_range::<OpIndexIterator>::begin_2(&raw const range_3);
            let end = iterator_range::<OpIndexIterator>::end_2(&raw const range_3);
            while begin.ne(end) {
                let index = begin.deref();
                let origin = (*GrowingOpIndexSidetable::<OpIndex>::index(
                    Graph::operation_origins(AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this))),
                    index,
                ))
                .decode_external_id();
                *GrowingOpIndexSidetable::<SourcePosition>::index(
                    Graph::source_positions_mut(AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this))),
                    index,
                ) = SourcePositionTable::get_source_position_u32((*this).source_positions, origin);
                OpIndexIterator::inc(&raw mut begin);
            }
        }
        if !(*this).origins.is_null() {
            let range_3 =
                Graph::all_operation_indices(AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)));
            let mut begin = iterator_range::<OpIndexIterator>::begin_2(&raw const range_3);
            let end = iterator_range::<OpIndexIterator>::end_2(&raw const range_3);
            while begin.ne(end) {
                let index = begin.deref();
                let origin = *GrowingOpIndexSidetable::<OpIndex>::index(
                    Graph::operation_origins(AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this))),
                    index,
                );
                NodeOriginTable::set_node_origin_u32_with_phase_name(
                    (*this).origins,
                    index.id(),
                    origin.decode_external_id(),
                    NodeOriginTable::previous_phase_name((*this).origins),
                );
                OpIndexIterator::inc(&raw mut begin);
            }
        }
        optional::<BailoutReason>::from_nullopt_t_bailout_reason(NULLOPT)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuilderRunClosure {
    pub predecessors: *const ZoneVector<*mut BasicBlock>,
}

impl GraphBuilderRunClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: usize, j: usize) -> bool {
        BasicBlock::rpo_number(*ZoneVector::<*mut BasicBlock>::index_const((*this).predecessors, i))
            < BasicBlock::rpo_number(*ZoneVector::<*mut BasicBlock>::index_const((*this).predecessors, j))
    }
}

impl GraphBuilder {
    pub unsafe fn turn_tagged_signed_input_into_smi(
        this: *mut Self,
        mut value: OpIndex,
        mut rep: MemoryRepresentation,
        mut write_barrier: WriteBarrierKind,
    ) -> TupleMemoryRepresentation {
        if eq::<MemoryRepresentationEnum>(
            rep.value(),
            any_of::<MemoryRepresentationEnum>::new(
                &memory_representation_enum::ANY_TAGGED,
                &memory_representation_enum::TAGGED_SIGNED,
            ),
        ) {
            let value_cst = Operation::try_cast_op_mask_t::<
                ConstantOp,
                { OP_MASK_T_MASK_1095216660735 },
                { OP_MASK_T_VALUE_4294967378 },
            >(AssemblerSimplifiedOptimizationReducer::get(Self::asm(this), value));
            if !value_cst.is_null() {
                // This is storing a Smi as a raw Word64. Instead, we'll convert the
                // raw Word64 to a proper Smi.
                if is_valid_smi(ConstantOp::signed_integral(value_cst)) {
                    value =
                        AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::smi_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>,
                            TaggedSmi::with_ptr(ConstantOp::signed_integral(value_cst) as usize),
                        )
                        .base;
                    rep = MemoryRepresentation::tagged_signed();
                    write_barrier = WriteBarrierKind::NoWriteBarrier;
                }
            }
        }
        TupleMemoryRepresentation::with_u(value, rep, write_barrier)
    }

    pub unsafe fn process(
        this: *mut Self,
        node: *mut Node,
        block: *mut BasicBlock,
        predecessor_permutation: *const SmallVector<i32, 16>,
        dominating_frame_state: *mut V<EagerFrameState>,
        bailout: *mut optional<BailoutReason>,
        is_final_control: bool,
    ) -> OpIndex {
        if AssemblerSimplifiedOptimizationReducer::current_block(Self::asm(this)).is_null() {
            return OpIndex::invalid();
        }
        AssemblerSimplifiedOptimizationReducer::set_current_origin(
            Self::asm(this),
            OpIndex::encode_external_id(Node::id(node)),
        );
        let op = Node::op(node);
        let opcode = Operator::opcode(op);
        let mut input_requirement = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::AdditiveSafeInteger;
        match opcode {
            0 /* kStart */ | 10 /* kMerge */ | 1 /* kLoop */ | 4 /* kIfTrue */ | 5 /* kIfFalse */ | 9 /* kIfDefault */ | 8 /* kIfValue */ | 43 /* kStateValues */ | 44 /* kTypedStateValues */ | 48 /* kObjectId */ | 49 /* kTypedObjectState */ | 45 /* kArgumentsElementsState */ | 46 /* kArgumentsLengthState */ | 37 /* kEffectPhi */ | 19 /* kTerminate */ => OpIndex::invalid(),
            39 /* kCheckpoint */ => {
                // Preserve the frame state from this checkpoint for following nodes.
                *dominating_frame_state = Self::map::<EagerFrameState>(this, NodeProperties::get_frame_state_input(node));
                OpIndex::invalid()
            }
            7 /* kIfException */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::catch_block_begin(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>).base,
            6 /* kIfSuccess */ => OpIndex::invalid(),
            51 /* kParameter */ => {
                let info = parameter_info_of(op);
                let mut rep = RegisterRepresentation::from_machine_representation(Linkage::get_parameter_type((*this).linkage, parameter_index_of(Node::op(node))).representation());
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::parameter_register_representation(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, (*info).index(), rep, (*info).debug_name())
            }
            52 /* kOsrValue */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::osr_value(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, osr_value_index_of(op)).base,
            36 /* kPhi */ => {
                let input_count = Operator::value_input_count(op);
                let mut rep = RegisterRepresentation::from_machine_representation(phi_representation_of(op));
                if Block::is_loop(AssemblerSimplifiedOptimizationReducer::current_block(Self::asm(this))) { AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::pending_loop_phi_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map_2(this, Node::input_at(node, 0)), rep) } else {
                    rt::object!(SmallVector<OpIndex, 16>, inputs = <SmallVector<OpIndex, 16>>::construct());
                    for i in 0..input_count {
                        // If this predecessor was unreachable or terminated early (even
                        // after being split into multiple Turboshaft blocks), it never
                        // emitted an edge to this merge block, so skip its Phi input.
                        let pred = BasicBlock::predecessor_at(block, *<SmallVector<i32, 16>>::index_const(predecessor_permutation, i as usize) as usize);
                        if !(*ZoneVector::<GraphBuilderBlockData>::index(&raw mut (*this).block_mapping, BasicBlock::rpo_number(pred) as usize)).has_emitted_control {
                            continue;
                        }
                        <SmallVector<OpIndex, 16>>::push_back(inputs, Self::map_2(this, Node::input_at(node, *<SmallVector<i32, 16>>::index_const(predecessor_permutation, i as usize))));
                    }
                    AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::phi_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, vector_of::<SmallVector<OpIndex, 16>, OpIndex>(inputs).to_op_index_vector(), rep)
                }
            }
            28 /* kInt64Constant */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(op) as usize).base,
            27 /* kInt32Constant */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(op) as u32).base,
            31 /* kFloat64Constant */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, *op_parameter::<Float64, OpEqualTo<Float64>, OpHash<Float64>>(op)).base,
            30 /* kFloat32Constant */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float32_constant_f32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, *op_parameter::<f32, OpEqualToF32, OpHashF32>(op)).base,
            23 /* kNumberConstant */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::number_constant_f64::<()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, *op_parameter::<f64, OpEqualToF64, OpHashF64>(op)).base,
            29 /* kTaggedIndexConstant */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::tagged_index_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(op)),
            25 /* kHeapConstant */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::heap_constant_heap_object(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, heap_constant_of(op)).base,
            32 /* kCompressedHeapConstant */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::compressed_heap_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, heap_constant_of(op)),
            26 /* kTrustedHeapConstant */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::trusted_heap_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, heap_constant_of(op)),
            22 /* kExternalConstant */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::external_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, *op_parameter::<ExternalReference, OpEqualTo<ExternalReference>, OpHash<ExternalReference>>(op)),
            34 /* kRelocatableInt64Constant */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::relocatable_constant::<(), (), ()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, (*op_parameter::<RelocatablePtrConstantInfo, OpEqualTo<RelocatablePtrConstantInfo>, OpHash<RelocatablePtrConstantInfo>>(op)).value(), (*op_parameter::<RelocatablePtrConstantInfo, OpEqualTo<RelocatablePtrConstantInfo>, OpHash<RelocatablePtrConstantInfo>>(op)).rmode()).base,
            406 /* kInt32Add */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            428 /* kInt64Add */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            410 /* kInt32Mul */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_mul(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            432 /* kInt64Mul */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_mul(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            398 /* kWord32And */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            418 /* kWord64And */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            399 /* kWord32Or */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_bitwise_or(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            419 /* kWord64Or */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_bitwise_or(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            400 /* kWord32Xor */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_bitwise_xor(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            420 /* kWord64Xor */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_bitwise_xor(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            408 /* kInt32Sub */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            430 /* kInt64Sub */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            413 /* kInt32Div */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::int32_div(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            415 /* kUint32Div */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::uint32_div(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            435 /* kInt64Div */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::int64_div(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            437 /* kUint64Div */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::uint64_div(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            414 /* kInt32Mod */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::int32_mod(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            416 /* kUint32Mod */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::uint32_mod(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            436 /* kInt64Mod */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::int64_mod(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            438 /* kUint64Mod */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::uint64_mod(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            412 /* kInt32MulHigh */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::int32_mul_overflown_bits(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            433 /* kInt64MulHigh */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::int64_mul_overflown_bits(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            417 /* kUint32MulHigh */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::uint32_mul_overflown_bits(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            439 /* kUint64MulHigh */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::uint64_mul_overflown_bits(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            456 /* kFloat32Add */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float32_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            472 /* kFloat64Add */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            457 /* kFloat32Sub */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float32_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            473 /* kFloat64Sub */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            474 /* kFloat64Mul */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_mul(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            458 /* kFloat32Mul */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float32_mul(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            459 /* kFloat32Div */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float32_div(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            475 /* kFloat64Div */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_div(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            461 /* kFloat32Min */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float32_min(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            471 /* kFloat64Min */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_min(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            460 /* kFloat32Max */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float32_max(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            470 /* kFloat64Max */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_max(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            476 /* kFloat64Mod */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_mod(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            477 /* kFloat64Pow */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_power(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            469 /* kFloat64Atan2 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_atan2(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            402 /* kWord32Shr */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_shift_right_logical(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            422 /* kWord64Shr */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_shift_right_logical(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            401 /* kWord32Shl */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_shift_left(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            421 /* kWord64Shl */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_shift_left(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            404 /* kWord32Rol */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_rotate_left(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            424 /* kWord64Rol */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_rotate_left(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            405 /* kWord32Ror */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_rotate_right(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            425 /* kWord64Ror */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_rotate_right(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            450 /* kFloat32Equal */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            453 /* kFloat64Equal */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            442 /* kInt32LessThan */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::int32_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            446 /* kInt64LessThan */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::int64_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            444 /* kUint32LessThan */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::uint32_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            448 /* kUint64LessThan */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::uint64_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            451 /* kFloat32LessThan */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float32_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            454 /* kFloat64LessThan */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            443 /* kInt32LessThanOrEqual */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::int32_less_than_or_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            447 /* kInt64LessThanOrEqual */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::int64_less_than_or_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            445 /* kUint32LessThanOrEqual */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::uint32_less_than_or_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            449 /* kUint64LessThanOrEqual */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::uint64_less_than_or_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            452 /* kFloat32LessThanOrEqual */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float32_less_than_or_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            455 /* kFloat64LessThanOrEqual */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_less_than_or_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            407 /* kInt32AddWithOverflow */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::int32_add_check_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            429 /* kInt64AddWithOverflow */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::int64_add_check_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            411 /* kInt32MulWithOverflow */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::int32_mul_check_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            434 /* kInt64MulWithOverflow */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::int64_mul_check_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            409 /* kInt32SubWithOverflow */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::int32_sub_check_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            431 /* kInt64SubWithOverflow */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::int64_sub_check_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            440 /* kWord32Equal */ => {
                let left = Self::map_2(this, Node::input_at(node, 0));
                let right = Self::map_2(this, Node::input_at(node, 1));
                // Unfortunately, CSA produces Word32Equal for tagged comparison.
                if matches!((*this).pipeline_kind, TurboshaftPipelineKind::CSA) {
                    // We need to detect these cases and construct a consistent graph.
                    let left_is_tagged = representations::eq((*Operation::outputs_rep(Graph::get_mut(AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)), left)).at(0)).base, RegisterRepresentation::tagged().base);
                    let right_is_tagged = representations::eq((*Operation::outputs_rep(Graph::get_mut(AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)), right)).at(0)).base, RegisterRepresentation::tagged().base);
                    if left_is_tagged && right_is_tagged {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::tagged_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapObject>::from_v_object(V::<Object>::cast_op_index(left)), V::<UnionHeapObject>::from_v_object(V::<Object>::cast_op_index(right))).base;
                    } else if left_is_tagged {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_word_ptr_to_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bitcast_tagged_to_word_ptr(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::cast_op_index(left))))), ConstOrVWord32::from_v(V::<WordWithBits<32>>::cast_op_index(right))).base;
                    } else if right_is_tagged {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_v(V::<WordWithBits<32>>::cast_op_index(left)), ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_word_ptr_to_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bitcast_tagged_to_word_ptr(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::cast_op_index(right)))))).base;
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_v(V::<WordWithBits<32>>::cast_op_index(left)), ConstOrVWord32::from_v(V::<WordWithBits<32>>::cast_op_index(right))).base
            }
            441 /* kWord64Equal */ => {
                let left = Self::map_2(this, Node::input_at(node, 0));
                let right = Self::map_2(this, Node::input_at(node, 1));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_v(V::<WordWithBits<64>>::cast_op_index(left)), ConstOrVWord64::from_v(V::<WordWithBits<64>>::cast_op_index(right))).base
            }
            423 /* kWord64Sar */ | 403 /* kWord32Sar */ => {
                let mut rep: WordRepresentation = if opcode as i32 == IrOpcodeValue::Word64Sar as i32 { WordRepresentation::word64() } else { WordRepresentation::word32() };
                let mut kind = ShiftOpKind::ShiftRightArithmeticShiftOutZeros;
                match shift_kind_of(op) {
                    ShiftKind::ShiftOutZeros => {
                        kind = ShiftOpKind::ShiftRightArithmeticShiftOutZeros;
                    }
                    ShiftKind::Normal => {
                        kind = ShiftOpKind::ShiftRightArithmetic;
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::shift(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UntaggedUnionWord32>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1))), kind, rep).base
            }
            397 /* kWord32ReverseBytes */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_reverse_bytes(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            548 /* kWord64ReverseBytes */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_reverse_bytes(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            393 /* kWord32Clz */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_count_leading_zeros(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            543 /* kWord64Clz */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_count_leading_zeros(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            394 /* kWord32Ctz */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_count_trailing_zeros(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            544 /* kWord64Ctz */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_count_trailing_zeros(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            541 /* kWord32Popcnt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_pop_count(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            542 /* kWord64Popcnt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_pop_count(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            619 /* kSignExtendWord8ToInt32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_sign_extend8(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            620 /* kSignExtendWord16ToInt32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_sign_extend16(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            621 /* kSignExtendWord8ToInt64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_sign_extend8(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            622 /* kSignExtendWord16ToInt64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_sign_extend16(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            395 /* kInt32AbsWithOverflow */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::int32_abs_check_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            550 /* kInt64AbsWithOverflow */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::int64_abs_check_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            462 /* kFloat32Abs */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float32_abs(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            478 /* kFloat64Abs */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_abs(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            463 /* kFloat32Neg */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float32_negate(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            494 /* kFloat64Neg */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_negate(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            561 /* kFloat64SilenceNaN */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_silence_nan(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            464 /* kFloat32RoundDown */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float32_round_down(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            495 /* kFloat64RoundDown */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_round_down(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            467 /* kFloat32RoundUp */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float32_round_up(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            499 /* kFloat64RoundUp */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_round_up(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            466 /* kFloat32RoundTruncate */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float32_round_to_zero(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            498 /* kFloat64RoundTruncate */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_round_to_zero(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            465 /* kFloat32RoundTiesEven */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float32_round_ties_even(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            497 /* kFloat64RoundTiesEven */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_round_ties_even(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            490 /* kFloat64Log */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_log(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            468 /* kFloat32Sqrt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float32_sqrt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            502 /* kFloat64Sqrt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_sqrt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            488 /* kFloat64Exp */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_exp(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            489 /* kFloat64Expm1 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_expm1(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            500 /* kFloat64Sin */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_sin(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            486 /* kFloat64Cos */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_cos(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            501 /* kFloat64Sinh */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_sinh(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            487 /* kFloat64Cosh */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_cosh(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            481 /* kFloat64Asin */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_asin(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            479 /* kFloat64Acos */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_acos(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            482 /* kFloat64Asinh */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_asinh(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            480 /* kFloat64Acosh */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_acosh(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            503 /* kFloat64Tan */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_tan(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            504 /* kFloat64Tanh */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_tanh(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            493 /* kFloat64Log2 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_log2(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            492 /* kFloat64Log10 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_log10(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            491 /* kFloat64Log1p */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_log1p(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            483 /* kFloat64Atan */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_atan(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            484 /* kFloat64Atanh */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_atanh(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            485 /* kFloat64Cbrt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_cbrt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            588 /* kBitcastFloat32ToInt32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bitcast_float32_to_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            590 /* kBitcastInt32ToFloat32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bitcast_word32_to_float32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            589 /* kBitcastFloat64ToInt64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bitcast_float64_to_word64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            591 /* kBitcastInt64ToFloat64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bitcast_word64_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            576 /* kChangeUint32ToUint64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_uint32_to_uint64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            573 /* kChangeInt32ToInt64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_int32_to_int64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            623 /* kSignExtendWord32ToInt64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_int32_to_int64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            556 /* kChangeFloat32ToFloat64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_float32_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            557 /* kChangeFloat64ToInt32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::reversible_float64_to_int32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            558 /* kChangeFloat64ToInt64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::reversible_float64_to_int64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            559 /* kChangeFloat64ToUint32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::reversible_float64_to_uint32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            560 /* kChangeFloat64ToUint64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::reversible_float64_to_uint64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            572 /* kChangeInt32ToFloat64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_int32_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            574 /* kChangeInt64ToFloat64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::reversible_int64_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            575 /* kChangeUint32ToFloat64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_uint32_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            581 /* kRoundFloat64ToInt32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_float64_to_int32_overflow_undefined_2(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            582 /* kRoundInt32ToFloat32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_int32_to_float32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            583 /* kRoundInt64ToFloat32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_int64_to_float32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            584 /* kRoundInt64ToFloat64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_int64_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            585 /* kRoundUint32ToFloat32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_uint32_to_float32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            586 /* kRoundUint64ToFloat32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_uint64_to_float32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            587 /* kRoundUint64ToFloat64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_uint64_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            578 /* kTruncateFloat64ToFloat32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_float64_to_float32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            563 /* kTruncateFloat64ToUint32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_float64_to_uint32_overflow_undefined(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            555 /* kTruncateFloat64ToWord32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::js_truncate_float64_to_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            566 /* kTryTruncateFloat32ToInt64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::try_truncate_float32_to_int64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<FloatWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            568 /* kTryTruncateFloat32ToUint64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::try_truncate_float32_to_uint64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<FloatWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            570 /* kTryTruncateFloat64ToInt32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::try_truncate_float64_to_int32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<FloatWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            567 /* kTryTruncateFloat64ToInt64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::try_truncate_float64_to_int64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<FloatWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            571 /* kTryTruncateFloat64ToUint32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::try_truncate_float64_to_uint32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<FloatWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            569 /* kTryTruncateFloat64ToUint64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::try_truncate_float64_to_uint64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<FloatWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            592 /* kFloat64ExtractLowWord32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_extract_low_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            593 /* kFloat64ExtractHighWord32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_extract_high_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            579 /* kTruncateFloat64ToFloat16RawBits */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_float64_to_float16_raw_bits(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<FloatWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            577 /* kChangeFloat16RawBitsToFloat64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_float16_raw_bits_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            237 /* kNumberSilenceNaN */ => {
                let input = V::<FloatWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                let input_op = Graph::get_mut(AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)), input.base);
                // TODO(nicohartmann): Could do this earlier (e.g.
                // SimplifiedOperatorReducer).
                let constant = Operation::try_cast_mut_op_mask_t::<ConstantOp, { OpMaskT12884901970::VALUE }>(input_op) as *const ConstantOp;
                if !constant.is_null() {
                    if Float64::is_nan(&ConstantOp::float64(constant)) && !ConstantOp::float64(constant).is_undefined_nan() {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_constant_f64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, f64::NAN).base;
                    }
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstantOp::float64(constant)).base;
                }
                let convert_op = Operation::try_cast_mut::<ConvertJSPrimitiveToUntaggedOp, { OperationT::<ConvertJSPrimitiveToUntaggedOp>::OPCODE as u8 }>(input_op);
                check_not_null!(convert_op, c"(convert_op) != nullptr");
                let _cmp = cmp_eq_impl_untagged_kind((*convert_op).kind, ConvertJSPrimitiveToUntaggedOpUntaggedKind::HoleyFloat64);
                rt::check!(_cmp, v8_fatal, c"convert_op->kind == ConvertJSPrimitiveToUntaggedOp::UntaggedKind::kHoleyFloat64");
                let _cmp = cmp_eq_impl_input_assumptions((*convert_op).input_assumptions, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball);
                rt::check!(_cmp, v8_fatal, c"convert_op->input_assumptions == ConvertJSPrimitiveToUntaggedOp::InputAssumptions::kNumberOrOddball");
                input.base
            }
            580 /* kTruncateInt64ToInt32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_word64_to_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            564 /* kTruncateFloat32ToInt32 */ => match *op_parameter::<TruncateKind, OpEqualTo<TruncateKind>, OpHash<TruncateKind>>(Node::op(node)) {
                TruncateKind::ArchitectureDefault => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_float32_to_int32_overflow_undefined(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
                TruncateKind::SetOverflowToMin => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_float32_to_int32_overflow_to_min(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            }
            565 /* kTruncateFloat32ToUint32 */ => match *op_parameter::<TruncateKind, OpEqualTo<TruncateKind>, OpHash<TruncateKind>>(Node::op(node)) {
                TruncateKind::ArchitectureDefault => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_float32_to_uint32_overflow_undefined(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
                TruncateKind::SetOverflowToMin => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_float32_to_uint32_overflow_to_min(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat32::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            }
            562 /* kTruncateFloat64ToInt64 */ => match *op_parameter::<TruncateKind, OpEqualTo<TruncateKind>, OpHash<TruncateKind>>(Node::op(node)) {
                TruncateKind::ArchitectureDefault => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_float64_to_int64_overflow_undefined(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
                TruncateKind::SetOverflowToMin => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_float64_to_int64_overflow_to_min(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            }
            594 /* kFloat64InsertLowWord32 */ => {
                let low = Self::map::<WordWithBits<32>>(this, Node::input_at(node, 1));
                let high: V<WordWithBits<32>> = if matches!(Node::opcode(Node::input_at(node, 0)), IrOpcodeValue::Float64InsertHighWord32) {
                    // We can turn this into a single operation.
                    Self::map::<WordWithBits<32>>(this, Node::input_at(Node::input_at(node, 0), 1))
                } else {
                    // We need to extract the high word to combine it.
                    AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_extract_high_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0))))
                };
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bitcast_word32_pair_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_v(high), ConstOrVWord32::from_v(low)).base
            }
            595 /* kFloat64InsertHighWord32 */ => {
                let high = Self::map::<WordWithBits<32>>(this, Node::input_at(node, 1));
                let low: V<WordWithBits<32>> = if matches!(Node::opcode(Node::input_at(node, 0)), IrOpcodeValue::Float64InsertLowWord32) {
                    // We can turn this into a single operation.
                    Self::map::<WordWithBits<32>>(this, Node::input_at(Node::input_at(node, 0), 1))
                } else {
                    // We need to extract the low word to combine it.
                    AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_extract_low_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_v(Self::map::<FloatWithBits<64>>(this, Node::input_at(node, 0))))
                };
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bitcast_word32_pair_to_float64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_v(high), ConstOrVWord32::from_v(low)).base
            }
            551 /* kBitcastTaggedToWord */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bitcast_tagged_to_word_ptr(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            553 /* kBitcastWordToTagged */ => {
                let input = V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                if matches!((*this).pipeline_kind, TurboshaftPipelineKind::CSA) {
                    // TODO(nicohartmann@): This is currently required to properly compile
                    // builtins. We should fix them and remove this.
                    let load = Operation::try_cast_mut::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(Graph::get_mut(AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)), input.base));
                    if !load.is_null() {
                        check_eq!(2, Node::use_count(Node::input_at(node, 0)), c"2 == node->InputAt(0)->UseCount()");
                        check!(all_equal_node_uses(Node::uses(Node::input_at(node, 0)), &raw const node), c"base::all_equal(node->InputAt(0)->uses(), node)");
                        // CSA produces the pattern
                        //   bitcast_word_to_tagged(Load<RawPtr>(...))
                        // which is not safe to translate to Turboshaft, because
                        // LateLoadElimination can potentially merge this with an identical
                        // untagged load that would be unsound in presence of a GC.
                        check!(eq_memory_representation((*load).loaded_rep, MemoryRepresentation::uint_ptr()) || eq_memory_representation((*load).loaded_rep, if is64() { MemoryRepresentation::int64() } else { MemoryRepresentation::int32() }), c"load->loaded_rep == MemoryRepresentation::UintPtr() || load->loaded_rep == (Is64() ? MemoryRepresentation::Int64() : MemoryRepresentation::Int32())");
                        let _cmp = cmp_eq_impl_register_representation((*load).result_rep, RegisterRepresentation::word_ptr());
                        rt::check!(_cmp, v8_fatal, c"load->result_rep == RegisterRepresentation::WordPtr()");
                        // In this case we turn the load into a tagged load directly...
                        (*load).loaded_rep = MemoryRepresentation::uncompressed_tagged_pointer();
                        (*load).result_rep = RegisterRepresentation::tagged();
                        // ... and skip the bitcast.
                        return input.base;
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bitcast_word_ptr_to_tagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base
            }
            332 /* kNumberIsFinite */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<FloatWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), NumericKind::Finite).base,
            334 /* kNumberIsInteger */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<FloatWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), NumericKind::Integer).base,
            337 /* kNumberIsSafeInteger */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<FloatWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), NumericKind::SafeInteger).base,
            333 /* kNumberIsFloat64Hole */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<FloatWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), NumericKind::Float64Hole).base,
            335 /* kNumberIsMinusZero */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<FloatWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), NumericKind::MinusZero).base,
            336 /* kNumberIsNaN */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<FloatWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), NumericKind::NaN).base,
            345 /* kObjectIsMinusZero */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is_numeric_value(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), NumericKind::MinusZero, FloatRepresentation::float64()).base,
            346 /* kObjectIsNaN */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is_numeric_value(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), NumericKind::NaN, FloatRepresentation::float64()).base,
            343 /* kObjectIsFiniteNumber */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is_numeric_value(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), NumericKind::Finite, FloatRepresentation::float64()).base,
            344 /* kObjectIsInteger */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is_numeric_value(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), NumericKind::Integer, FloatRepresentation::float64()).base,
            350 /* kObjectIsSafeInteger */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is_numeric_value(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), NumericKind::SafeInteger, FloatRepresentation::float64()).base,
            338 /* kObjectIsArrayBufferView */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ObjectIsOpKind::ArrayBufferView, ObjectIsOpInputAssumptions::None).base,
            339 /* kObjectIsBigInt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ObjectIsOpKind::BigInt, ObjectIsOpInputAssumptions::None).base,
            340 /* kObjectIsCallable */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ObjectIsOpKind::Callable, ObjectIsOpInputAssumptions::None).base,
            341 /* kObjectIsConstructor */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ObjectIsOpKind::Constructor, ObjectIsOpInputAssumptions::None).base,
            342 /* kObjectIsDetectableCallable */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ObjectIsOpKind::DetectableCallable, ObjectIsOpInputAssumptions::None).base,
            347 /* kObjectIsNonCallable */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ObjectIsOpKind::NonCallable, ObjectIsOpInputAssumptions::None).base,
            348 /* kObjectIsNumber */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ObjectIsOpKind::Number, ObjectIsOpInputAssumptions::None).base,
            349 /* kObjectIsReceiver */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ObjectIsOpKind::Receiver, ObjectIsOpInputAssumptions::None).base,
            351 /* kObjectIsSmi */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ObjectIsOpKind::Smi, ObjectIsOpInputAssumptions::None).base,
            352 /* kObjectIsString */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ObjectIsOpKind::String, ObjectIsOpInputAssumptions::None).base,
            353 /* kObjectIsSymbol */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ObjectIsOpKind::Symbol, ObjectIsOpInputAssumptions::None).base,
            354 /* kObjectIsUndetectable */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ObjectIsOpKind::Undetectable, ObjectIsOpInputAssumptions::None).base,
            289 /* kCheckInternalizedString */ => {
                let input = V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, input, ObjectIsOpKind::InternalizedString, ObjectIsOpInputAssumptions::HeapObject);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, check, *dominating_frame_state, DeoptimizeReason::WrongInstanceType, &FeedbackSource::new());
                input.base
            }
            293 /* kCheckNumber */ => {
                let input = V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, input, ObjectIsOpKind::Number, ObjectIsOpInputAssumptions::None);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, check, *dominating_frame_state, DeoptimizeReason::NotANumber, CheckParameters::feedback(check_parameters_of(op)));
                input.base
            }
            294 /* kCheckNumberOrUndefined */ => {
                let input = V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, input, ObjectIsOpKind::NumberOrUndefined, ObjectIsOpInputAssumptions::None);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, check, *dominating_frame_state, DeoptimizeReason::NotANumber, CheckParameters::feedback(check_parameters_of(op)));
                input.base
            }
            295 /* kCheckNumberFitsInt32 */ => {
                let input = V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, input, ObjectIsOpKind::NumberFitsInt32, ObjectIsOpInputAssumptions::None);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, check, *dominating_frame_state, DeoptimizeReason::NotInt32, CheckParameters::feedback(check_parameters_of(op)));
                input.base
            }
            296 /* kCheckReceiver */ => {
                let input = V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, input, ObjectIsOpKind::Receiver, ObjectIsOpInputAssumptions::HeapObject);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, check, *dominating_frame_state, DeoptimizeReason::NotAJavaScriptObject, &FeedbackSource::new());
                input.base
            }
            297 /* kCheckReceiverOrNullOrUndefined */ => {
                let input = V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, input, ObjectIsOpKind::ReceiverOrNullOrUndefined, ObjectIsOpInputAssumptions::HeapObject);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, check, *dominating_frame_state, DeoptimizeReason::NotAJavaScriptObjectOrNullOrUndefined, &FeedbackSource::new());
                input.base
            }
            299 /* kCheckString */ => {
                let input = V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, input, ObjectIsOpKind::String, ObjectIsOpInputAssumptions::HeapObject);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, check, *dominating_frame_state, DeoptimizeReason::NotAString, CheckParameters::feedback(check_parameters_of(op)));
                input.base
            }
            300 /* kCheckStringOrStringWrapper */ => {
                let input = V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, input, ObjectIsOpKind::StringOrStringWrapper, ObjectIsOpInputAssumptions::HeapObject);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, check, *dominating_frame_state, DeoptimizeReason::NotAStringOrStringWrapper, CheckParameters::feedback(check_parameters_of(op)));
                input.base
            }
            301 /* kCheckStringOrOddball */ => {
                let input = V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, input, ObjectIsOpKind::StringOrOddball, ObjectIsOpInputAssumptions::HeapObject);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, check, *dominating_frame_state, DeoptimizeReason::NotAStringOrOddball, CheckParameters::feedback(check_parameters_of(op)));
                input.base
            }
            302 /* kCheckSymbol */ => {
                let input = V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, input, ObjectIsOpKind::Symbol, ObjectIsOpInputAssumptions::HeapObject);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, check, *dominating_frame_state, DeoptimizeReason::NotASymbol, &FeedbackSource::new());
                input.base
            }
            239 /* kCheckBigInt */ => {
                let input = V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, input, ObjectIsOpKind::BigInt, ObjectIsOpInputAssumptions::None);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, check, *dominating_frame_state, DeoptimizeReason::NotABigInt, CheckParameters::feedback(check_parameters_of(op)));
                input.base
            }
            240 /* kCheckedBigIntToBigInt64 */ => {
                let input = V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, input, ObjectIsOpKind::BigInt64, ObjectIsOpInputAssumptions::BigInt);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, check, *dominating_frame_state, DeoptimizeReason::NotABigInt64, CheckParameters::feedback(check_parameters_of(op)));
                input.base
            }
            356 /* kPlainPrimitiveToNumber */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_plain_primitive_to_number(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberString>::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            357 /* kPlainPrimitiveToWord32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int32, ConvertJSPrimitiveToUntaggedOpInputAssumptions::PlainPrimitive).base,
            355 /* kPlainPrimitiveToFloat64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64, ConvertJSPrimitiveToUntaggedOpInputAssumptions::PlainPrimitive).base,
            306 /* kConvertTaggedHoleToUndefined */ => {
                let input = V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                let is_the_hole = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::tagged_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapObject>::from_v_object(input), V::<UnionHeapObject>::from_v_the_hole(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::heap_constant::<TheHole, (), (), ()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, FactoryBase::<Factory>::the_hole_value(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>))));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::conditional::<Undefined>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_v(is_the_hole), AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::heap_constant::<Undefined, (), (), ()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, FactoryBase::<Factory>::undefined_value(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>)), input, BranchHint::False).base
            }
            305 /* kConvertReceiver */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_object(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<Context>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<JSGlobalProxy>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), convert_receiver_mode_of(Node::op(node))).base,
            381 /* kToBoolean */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_to_boolean(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            233 /* kNumberToString */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_number_to_string(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VNumber::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            379 /* kStringToNumber */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_string_to_number(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            76 /* kChangeTaggedToTaggedSigned */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertOpKind::NumberOrOddball, ConvertOpKind::Smi).base,
            77 /* kChangeTaggedToTaggedPointer */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_to_heap_object(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            139 /* kCheckedTaggedToTaggedSigned */ => {
                let input = V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, input), *dominating_frame_state, DeoptimizeReason::NotASmi, CheckParameters::feedback(check_parameters_of(Node::op(node))));
                input.base
            }
            140 /* kCheckedTaggedToTaggedPointer */ => {
                let input = V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, input), *dominating_frame_state, DeoptimizeReason::Smi, CheckParameters::feedback(check_parameters_of(Node::op(node))));
                input.base
            }
            81 /* kChangeInt32ToTagged */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_untagged_to_js_primitive(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number, V::<WordWithBits<32>>::REP.base, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed, CheckForMinusZeroMode::DontCheckForMinusZero).base,
            83 /* kChangeUint32ToTagged */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_untagged_to_js_primitive(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number, V::<WordWithBits<32>>::REP.base, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned, CheckForMinusZeroMode::DontCheckForMinusZero).base,
            82 /* kChangeInt64ToTagged */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_untagged_to_js_primitive(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number, V::<WordWithBits<64>>::REP.base, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed, CheckForMinusZeroMode::DontCheckForMinusZero).base,
            84 /* kChangeUint64ToTagged */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_untagged_to_js_primitive(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number, V::<WordWithBits<64>>::REP.base, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned, CheckForMinusZeroMode::DontCheckForMinusZero).base,
            86 /* kChangeFloat64ToTaggedPointer */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_untagged_to_js_primitive(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber, V::<FloatWithBits<64>>::REP.base, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Double, CheckForMinusZeroMode::DontCheckForMinusZero).base,
            90 /* kChangeInt64ToBigInt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_untagged_to_js_primitive(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::BigInt, V::<WordWithBits<64>>::REP.base, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed, CheckForMinusZeroMode::DontCheckForMinusZero).base,
            91 /* kChangeUint64ToBigInt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_untagged_to_js_primitive(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::BigInt, V::<WordWithBits<64>>::REP.base, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned, CheckForMinusZeroMode::DontCheckForMinusZero).base,
            80 /* kChangeInt31ToTaggedSigned */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_untagged_to_js_primitive(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi, V::<WordWithBits<32>>::REP.base, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed, CheckForMinusZeroMode::DontCheckForMinusZero).base,
            89 /* kChangeBitToTagged */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_untagged_to_js_primitive(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Boolean, V::<WordWithBits<32>>::REP.base, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed, CheckForMinusZeroMode::DontCheckForMinusZero).base,
            371 /* kStringFromSingleCharCode */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_untagged_to_js_primitive(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String, V::<WordWithBits<32>>::REP.base, ConvertUntaggedToJSPrimitiveOpInputInterpretation::CharCode, CheckForMinusZeroMode::DontCheckForMinusZero).base,
            372 /* kStringFromSingleCodePoint */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_untagged_to_js_primitive(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String, V::<WordWithBits<32>>::REP.base, ConvertUntaggedToJSPrimitiveOpInputInterpretation::CodePoint, CheckForMinusZeroMode::DontCheckForMinusZero).base,
            280 /* kChangeFloat64HoleToTagged */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_untagged_to_js_primitive(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined, V::<FloatWithBits<64>>::REP.base, ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrHole, CheckForMinusZeroMode::DontCheckForMinusZero).base,
            281 /* kChangeFloat64OrUndefinedOrHoleToTagged */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_untagged_to_js_primitive(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined, V::<FloatWithBits<64>>::REP.base, ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrUndefinedOrHole, CheckForMinusZeroMode::DontCheckForMinusZero).base,
            85 /* kChangeFloat64ToTagged */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_untagged_to_js_primitive(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number, RegisterRepresentation::float64(), ConvertUntaggedToJSPrimitiveOpInputInterpretation::Double, check_minus_zero_mode_of(Node::op(node))).base,
            87 /* kChangeFloat64OrUndefinedToTagged */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_untagged_to_js_primitive(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined, RegisterRepresentation::float64(), ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrUndefined, check_minus_zero_mode_of(Node::op(node))).base,
            114 /* kCheckedInt32ToTaggedSigned */ => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_word_to_smi_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UntaggedUnionWord32>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, V::<WordWithBits<32>>::REP.base, ConvertWordToSmiOrDeoptOpInputInterpretation::Signed, *CheckParameters::feedback(params)).base
            }
            120 /* kCheckedUint32ToTaggedSigned */ => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_word_to_smi_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UntaggedUnionWord32>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, V::<WordWithBits<32>>::REP.base, ConvertWordToSmiOrDeoptOpInputInterpretation::Unsigned, *CheckParameters::feedback(params)).base
            }
            117 /* kCheckedInt64ToTaggedSigned */ => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_word_to_smi_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UntaggedUnionWord32>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, V::<WordWithBits<64>>::REP.base, ConvertWordToSmiOrDeoptOpInputInterpretation::Signed, *CheckParameters::feedback(params)).base
            }
            124 /* kCheckedUint64ToTaggedSigned */ => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_word_to_smi_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UntaggedUnionWord32>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, V::<WordWithBits<64>>::REP.base, ConvertWordToSmiOrDeoptOpInputInterpretation::Unsigned, *CheckParameters::feedback(params)).base
            }
            70 /* kChangeTaggedSignedToInt32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int32, ConvertJSPrimitiveToUntaggedOpInputAssumptions::Smi).base,
            71 /* kChangeTaggedSignedToInt64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int64, ConvertJSPrimitiveToUntaggedOpInputAssumptions::Smi).base,
            88 /* kChangeTaggedToBit */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Bit, ConvertJSPrimitiveToUntaggedOpInputAssumptions::Boolean).base,
            78 /* kChangeSmiOrHoleToFloat64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64, ConvertJSPrimitiveToUntaggedOpInputAssumptions::SmiOrHole).base,
            79 /* kChangeNumberOrHoleToFloat64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrHole).base,
            72 /* kChangeTaggedToInt32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int32, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball).base,
            74 /* kChangeTaggedToUint32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Uint32, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball).base,
            73 /* kChangeTaggedToInt64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int64, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball).base,
            75 /* kChangeTaggedToFloat64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball).base,
            96 /* kTruncateTaggedToFloat64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball).base,
            97 /* kTruncateTaggedToFloat64PreserveUndefined */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConvertJSPrimitiveToUntaggedOpUntaggedKind::HoleyFloat64, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball).base,
            93 /* kTruncateNumberOrOddballToWord32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_js_primitive_to_untagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32, TruncateJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball).base,
            92 /* kTruncateBigIntToWord64 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_js_primitive_to_untagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int64, TruncateJSPrimitiveToUntaggedOpInputAssumptions::BigInt).base,
            98 /* kTruncateTaggedToBit */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_js_primitive_to_untagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), TruncateJSPrimitiveToUntaggedOpUntaggedKind::Bit, TruncateJSPrimitiveToUntaggedOpInputAssumptions::Object).base,
            99 /* kTruncateTaggedPointerToBit */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_js_primitive_to_untagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), TruncateJSPrimitiveToUntaggedOpUntaggedKind::Bit, TruncateJSPrimitiveToUntaggedOpInputAssumptions::HeapObject).base,
            94 /* kTruncateSmiOrHoleToWord32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_js_primitive_to_untagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32, TruncateJSPrimitiveToUntaggedOpInputAssumptions::SmiOrHole).base,
            95 /* kTruncateNumberOrOddballOrHoleToWord32 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_js_primitive_to_untagged(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32, TruncateJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddballOrHole).base,
            134 /* kCheckedTruncateTaggedToWord32 */ => {
                match CheckTaggedInputParameters::mode(check_tagged_input_parameters_of(Node::op(node))) {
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
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_js_primitive_to_word32_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, input_requirement, *CheckTaggedInputParameters::feedback(check_tagged_input_parameters_of(Node::op(node)))).base
            }
            119 /* kCheckedUint32ToInt32 */ => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, ChangeOrDeoptOpKind::Uint32ToInt32, CheckForMinusZeroMode::DontCheckForMinusZero, *CheckParameters::feedback(params)).base
            }
            115 /* kCheckedInt64ToInt32 */ => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, ChangeOrDeoptOpKind::Int64ToInt32, CheckForMinusZeroMode::DontCheckForMinusZero, *CheckParameters::feedback(params)).base
            }
            122 /* kCheckedUint64ToInt32 */ => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, ChangeOrDeoptOpKind::Uint64ToInt32, CheckForMinusZeroMode::DontCheckForMinusZero, *CheckParameters::feedback(params)).base
            }
            123 /* kCheckedUint64ToInt64 */ => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, ChangeOrDeoptOpKind::Uint64ToInt64, CheckForMinusZeroMode::DontCheckForMinusZero, *CheckParameters::feedback(params)).base
            }
            125 /* kCheckedFloat64ToInt32 */ => {
                let params = check_minus_zero_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, ChangeOrDeoptOpKind::Float64ToInt32, CheckMinusZeroParameters::mode(params), *CheckMinusZeroParameters::feedback(params)).base
            }
            116 /* kCheckedInt64ToAdditiveSafeInteger */ => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, ChangeOrDeoptOpKind::Int64ToAdditiveSafeInteger, CheckForMinusZeroMode::DontCheckForMinusZero, *CheckParameters::feedback(params)).base
            }
            130 /* kCheckedFloat64ToAdditiveSafeInteger */ => {
                let params = check_minus_zero_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, ChangeOrDeoptOpKind::Float64ToAdditiveSafeInteger, CheckMinusZeroParameters::mode(params), *CheckMinusZeroParameters::feedback(params)).base
            }
            126 /* kCheckedFloat64ToInt64 */ => {
                let params = check_minus_zero_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, ChangeOrDeoptOpKind::Float64ToInt64, CheckMinusZeroParameters::mode(params), *CheckMinusZeroParameters::feedback(params)).base
            }
            129 /* kCheckedFloat64ToUint64 */ => {
                let params = check_minus_zero_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, ChangeOrDeoptOpKind::Float64ToUint64, CheckMinusZeroParameters::mode(params), *CheckMinusZeroParameters::feedback(params)).base
            }
            127 /* kCheckedInt32ToUint64 */ => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, ChangeOrDeoptOpKind::Int32ToUint64, CheckForMinusZeroMode::DontCheckForMinusZero, *CheckParameters::feedback(params)).base
            }
            128 /* kCheckedInt64ToUint64 */ => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, ChangeOrDeoptOpKind::Int64ToUint64, CheckForMinusZeroMode::DontCheckForMinusZero, *CheckParameters::feedback(params)).base
            }
            132 /* kCheckedTaggedToInt32 */ => {
                let params = check_minus_zero_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Int32, CheckMinusZeroParameters::mode(params), *CheckMinusZeroParameters::feedback(params)).base
            }
            136 /* kCheckedTaggedToAdditiveSafeInteger */ => {
                let params = check_minus_zero_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::AdditiveSafeInteger, CheckMinusZeroParameters::mode(params), *CheckMinusZeroParameters::feedback(params)).base
            }
            137 /* kCheckedTaggedToInt64 */ => {
                let params = check_minus_zero_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Int64, CheckMinusZeroParameters::mode(params), *CheckMinusZeroParameters::feedback(params)).base
            }
            138 /* kCheckedTaggedToUint64 */ => {
                let params = check_minus_zero_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Uint64, CheckMinusZeroParameters::mode(params), *CheckMinusZeroParameters::feedback(params)).base
            }
            135 /* kCheckedTaggedToFloat64 */ => {
                let params = check_tagged_input_parameters_of(Node::op(node));
                let mut from_kind = ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::AdditiveSafeInteger;
                match CheckTaggedInputParameters::mode(params) {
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
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, from_kind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Float64, CheckForMinusZeroMode::DontCheckForMinusZero, *CheckTaggedInputParameters::feedback(params)).base
            }
            133 /* kCheckedTaggedToArrayIndex */ => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrString, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::ArrayIndex, CheckForMinusZeroMode::CheckForMinusZero, *CheckParameters::feedback(params)).base
            }
            131 /* kCheckedTaggedSignedToInt32 */ => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Smi, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Int32, CheckForMinusZeroMode::DontCheckForMinusZero, *CheckParameters::feedback(params)).base
            }
            35 /* kSelect */ => {
                let cond = V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                let vtrue = V::<Any>::from_op_index(Self::map_2(this, Node::input_at(node, 1)));
                let vfalse = V::<Any>::from_op_index(Self::map_2(this, Node::input_at(node, 2)));
                let params = select_parameters_of(op);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::select::<Any, Any>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_v(cond), vtrue, vfalse, RegisterRepresentation::from_machine_representation((*params).representation()), (*params).hint(), SelectOpImplementation::Any).base
            }
            596 /* kWord32Select */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::select::<WordWithBits<32>, WordWithBits<32>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_v(Self::map::<WordWithBits<32>>(this, Node::input_at(node, 0))), Self::map::<WordWithBits<32>>(this, Node::input_at(node, 1)), Self::map::<WordWithBits<32>>(this, Node::input_at(node, 2)), RegisterRepresentation::word32(), BranchHint::None, SelectOpImplementation::ForceCMove).base,
            597 /* kWord64Select */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::select::<WordWithBits<64>, WordWithBits<64>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_v(Self::map::<WordWithBits<32>>(this, Node::input_at(node, 0))), Self::map::<WordWithBits<64>>(this, Node::input_at(node, 1)), Self::map::<WordWithBits<64>>(this, Node::input_at(node, 2)), RegisterRepresentation::word64(), BranchHint::None, SelectOpImplementation::ForceCMove).base,
            598 /* kFloat32Select */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::select::<FloatWithBits<32>, FloatWithBits<32>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_v(Self::map::<WordWithBits<32>>(this, Node::input_at(node, 0))), Self::map::<FloatWithBits<32>>(this, Node::input_at(node, 1)), Self::map::<FloatWithBits<32>>(this, Node::input_at(node, 2)), RegisterRepresentation::float32(), BranchHint::None, SelectOpImplementation::ForceCMove).base,
            535 /* kLoad */ | 536 /* kLoadImmutable */ | 606 /* kUnalignedLoad */ => {
                let loaded_rep = MemoryRepresentation::from_machine_type(load_representation_of(op));
                let mut base = Node::input_at(node, 0);
                let index = Node::input_at(node, 1);
                let mut kind: LoadOpKind = if opcode as i32 == IrOpcodeValue::UnalignedLoad as i32 { LoadOpKind::raw_unaligned() } else { LoadOpKind::raw_aligned() };
                if representations::eq((*Operation::outputs_rep(Graph::get_mut(AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)), Self::map_2(this, base))).at(0)).base, RegisterRepresentation::tagged().base) {
                    kind = LoadOpKind::tagged_base();
                }
                if opcode as i32 == IrOpcodeValue::LoadImmutable as i32 {
                    kind = kind.immutable();
                }
                if matches!(Node::opcode(index), IrOpcodeValue::Int32Constant) {
                    let mut offset = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(index));
                    if kind.tagged_base_bit() {
                        offset = offset.wrapping_add(HEAP_OBJECT_TAG);
                    }
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map_2(this, base), kind, loaded_rep, offset);
                }
                if matches!(Node::opcode(index), IrOpcodeValue::Int64Constant) {
                    let mut offset = *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(Node::op(index));
                    if kind.tagged_base_bit() {
                        offset = offset.wrapping_add(HEAP_OBJECT_TAG as isize);
                    }
                    if is_value_in_range_for_numeric_type::<isize, { IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED }, IsValueInRangeFastOp_3<i32, isize>, 0, DstRangeRelationToSrcRangeImpl<i32, isize>>(offset) {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map_2(this, base), kind, loaded_rep, offset as i32);
                    }
                }
                let mut offset: i32 = if kind.tagged_base_bit() { HEAP_OBJECT_TAG } else { 0 };
                let element_size_log2: u8 = 0;
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map_2(this, base), OptionalOpIndex::from_op_index(Self::map_2(this, index)), kind, loaded_rep, offset, element_size_log2)
            }
            614 /* kTrappingLoad */ => {
                let loaded_rep = MemoryRepresentation::from_machine_type(load_representation_of(op));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map_2(this, Node::input_at(node, 0)), OptionalOpIndex::from_op_index(Self::map_2(this, Node::input_at(node, 1))), LoadOpKind::trapping(), loaded_rep, 0, 0)
            }
            68 /* kLoadTrustedPointer */ => {
                let params = *op_parameter::<LoadTrustedPointerParameters, OpEqualTo<LoadTrustedPointerParameters>, OpHash<LoadTrustedPointerParameters>>(op);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load_trusted_pointer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<HeapObject>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), LoadOpKind::tagged_base(), params.tag, params.offset.wrapping_add(HEAP_OBJECT_TAG)).base
            }
            537 /* kStore */ | 607 /* kUnalignedStore */ => {
                let mut base = Self::map_2(this, Node::input_at(node, 0));
                if matches!((*this).pipeline_kind, TurboshaftPipelineKind::CSA) {
                    // TODO(nicohartmann@): This is currently required to properly compile
                    // builtins. We should fix them and remove this.
                    if representations::eq((*Operation::outputs_rep(Graph::get_mut(AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)), base)).index(0)).base, RegisterRepresentation::tagged().base) {
                        base = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bitcast_tagged_to_word_ptr(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(base)).base;
                    }
                }
                let aligned = opcode as i32 != IrOpcodeValue::UnalignedStore as i32;
                let store_rep: StoreRepresentation = if aligned { *store_representation_of(op) } else { StoreRepresentation::new(*unaligned_store_representation_of(op), WriteBarrierKind::NoWriteBarrier) };
                let mut kind: LoadOpKind = if opcode as i32 == IrOpcodeValue::Store as i32 { LoadOpKind::raw_aligned() } else { LoadOpKind::raw_unaligned() };
                let mut initializing_transitioning = (*this).inside_region;
                let index = Node::input_at(node, 1);
                let mut value = Node::input_at(node, 2);
                if matches!(Node::opcode(index), IrOpcodeValue::Int32Constant) {
                    let mut offset = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(index));
                    AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::store(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, base, Self::map_2(this, value), kind, MemoryRepresentation::from_machine_representation(store_rep.representation()), store_rep.write_barrier_kind(), offset, initializing_transitioning, TRUSTED_POINTER_NULL_TAG);
                    return OpIndex::invalid();
                }
                if matches!(Node::opcode(index), IrOpcodeValue::Int64Constant) {
                    let mut offset = *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(Node::op(index));
                    if is_value_in_range_for_numeric_type::<isize, { IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED }, IsValueInRangeFastOp_3<i32, isize>, 0, DstRangeRelationToSrcRangeImpl<i32, isize>>(offset) {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::store(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, base, Self::map_2(this, value), kind, MemoryRepresentation::from_machine_representation(store_rep.representation()), store_rep.write_barrier_kind(), offset as i32, initializing_transitioning, TRUSTED_POINTER_NULL_TAG);
                        return OpIndex::invalid();
                    }
                }
                let mut offset: i32 = 0;
                let element_size_log2: u8 = 0;
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::store_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, base, OptionalOpIndex::from_op_index(Self::map_2(this, index)), Self::map_2(this, value), kind, MemoryRepresentation::from_machine_representation(store_rep.representation()), store_rep.write_barrier_kind(), offset, element_size_log2, initializing_transitioning, TRUSTED_POINTER_NULL_TAG);
                OpIndex::invalid()
            }
            615 /* kTrappingStore */ => {
                // We don't mark TrappingStores as initializing even when inside regions,
                // since we don't store-store eliminate them because they have a raw base.
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::store_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map_2(this, Node::input_at(node, 0)), OptionalOpIndex::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Self::map_2(this, Node::input_at(node, 2)), LoadOpKind::trapping(), MemoryRepresentation::from_machine_representation(*op_parameter::<MachineRepresentation, OpEqualTo<MachineRepresentation>, OpHash<MachineRepresentation>>(Node::op(node))), WriteBarrierKind::NoWriteBarrier, 0, 0, false, TRUSTED_POINTER_NULL_TAG);
                OpIndex::invalid()
            }
            57 /* kRetain */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::retain(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))));
                OpIndex::invalid()
            }
            624 /* kStackPointerGreaterThan */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::stack_pointer_greater_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<64>>(this, Node::input_at(node, 0)), stack_check_kind_of(op)).base,
            600 /* kLoadStackCheckOffset */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::stack_check_offset(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>).base,
            601 /* kLoadFramePointer */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::frame_pointer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>).base,
            604 /* kLoadParentFramePointer */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::parent_frame_pointer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>).base,
            540 /* kStackSlot */ => {
                let mut rep = *stack_slot_representation_of(op);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::stack_slot(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, rep.size(), rep.alignment(), rep.is_tagged()).base
            }
            2 /* kBranch */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::branch_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), Self::map_basic_block(this, BasicBlock::successor_at(block, 0)), Self::map_basic_block(this, BasicBlock::successor_at(block, 1)), branch_hint_of(Node::op(node)));
                OpIndex::invalid()
            }
            3 /* kSwitch */ => {
                let default_branch = *ZoneVector::<*mut BasicBlock>::back(BasicBlock::successors(block));
                let case_count = BasicBlock::successor_count(block).wrapping_sub(1);
                rt::object!(SmallVector<SwitchOpCase, 16>, cases = <SmallVector<SwitchOpCase, 16>>::construct());
                for i in 0..case_count {
                    let branch = BasicBlock::successor_at(block, i);
                    let p = if_value_parameters_of(Node::op(*BasicBlock::front(branch)));
                    <SmallVector<SwitchOpCase, 16>>::emplace_back_2::<i32, *mut Block, BranchHint, i32, BranchHint>(cases, &mut (*p).value(), &mut Self::map_basic_block(this, branch), &mut (*p).hint());
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::switch(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), Zone::clone_vector::<SwitchOpCase>((*this).graph_zone, vector_of::<SmallVector<SwitchOpCase, 16>, SwitchOpCase>(cases)), Self::map_basic_block(this, default_branch), branch_hint_of(Node::op(*BasicBlock::front(default_branch))));
                OpIndex::invalid()
            }
            50 /* kCall */ => {
                let call_descriptor = call_descriptor_of(op);
                let can_throw: StrongAlias<CanThrowTag, bool> = if Operator::has_property(op, OperatorProperty::NoThrow) { StrongAlias::<CanThrowTag, bool>::from_move(false) } else { StrongAlias::<CanThrowTag, bool>::from_move(true) };
                let ts_descriptor = TSCallDescriptor::create(call_descriptor, can_throw, StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false), (*this).graph_zone, std::ptr::null::<JSWasmCallParameters>());
                rt::object!(SmallVector<OpIndex, 16>, arguments = <SmallVector<OpIndex, 16>>::construct());
                // The input `0` is the callee, the following value inputs are the
                // arguments. `CallDescriptor::InputCount()` counts the callee and
                // arguments, but excludes a possible `FrameState` input.
                let callee = Self::map_2(this, Node::input_at(node, 0));
                let mut i: i32 = 1;
                while i < CallDescriptor::input_count(call_descriptor) as i32 {
                    <SmallVector<OpIndex, 16>>::emplace_back(arguments, &mut Self::map_2(this, Node::input_at(node, i)));
                    i += 1;
                }
                let mut frame_state_idx = OptionalV::<LazyFrameState>::nullopt();
                if CallDescriptor::needs_frame_state(call_descriptor) {
                    let frame_state = FrameState::new(Node::input_at(node, CallDescriptor::input_count(call_descriptor) as i32));
                    frame_state_idx = OptionalV::<LazyFrameState>::from_v(Self::map::<LazyFrameState>(this, frame_state.base.base.to_node_ptr()));
                }
                let mut effects = OpEffects::new().can_depend_on_checks().can_change_control_flow().can_deopt();
                if bitand_4::<CallDescriptorFlag, u32>(CallDescriptor::flags(call_descriptor), CallDescriptorFlag::NoAllocate).to_u32() == 0 {
                    effects = effects.can_allocate();
                }
                if !Operator::has_property(op, OperatorProperty::NoWrite) {
                    effects = effects.can_write_memory();
                }
                if !Operator::has_property(op, OperatorProperty::NoRead) {
                    effects = effects.can_read_memory();
                }
                rt::object!(throwing_scope = GraphBuilderThrowingScope::construct(this, block, is_final_control));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::call_lazy_frame_state::<UntaggedUnion<Any, None_>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UntaggedUnionWord64>::from_op_index(callee), frame_state_idx, vector_of::<SmallVector<OpIndex, 16>, OpIndex>(arguments).to_op_index_vector(), ts_descriptor, effects).base
            }
            18 /* kTailCall */ => {
                let call_descriptor = call_descriptor_of(op);
                rt::object!(SmallVector<OpIndex, 16>, arguments = <SmallVector<OpIndex, 16>>::construct());
                // The input `0` is the callee, the following value inputs are the
                // arguments. `CallDescriptor::InputCount()` counts the callee and
                // arguments.
                let callee = Self::map_2(this, Node::input_at(node, 0));
                let mut i: i32 = 1;
                while i < CallDescriptor::input_count(call_descriptor) as i32 {
                    <SmallVector<OpIndex, 16>>::emplace_back(arguments, &mut Self::map_2(this, Node::input_at(node, i)));
                    i += 1;
                }
                let can_throw: StrongAlias<CanThrowTag, bool> = if Operator::has_property(op, OperatorProperty::NoThrow) { StrongAlias::<CanThrowTag, bool>::from_move(false) } else { StrongAlias::<CanThrowTag, bool>::from_move(true) };
                let ts_descriptor = TSCallDescriptor::create(call_descriptor, can_throw, StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false), (*this).graph_zone, std::ptr::null::<JSWasmCallParameters>());
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::tail_call(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UntaggedUnionWord64>::from_op_index(callee), vector_of::<SmallVector<OpIndex, 16>, OpIndex>(arguments).to_op_index_vector(), ts_descriptor);
                OpIndex::invalid()
            }
            42 /* kFrameState */ => {
                let frame_state = FrameState::new(node);
                rt::object!(builder = FrameStateDataBuilder::construct());
                Self::build_frame_state_data(this, builder, frame_state);
                if FrameStateDataBuilder::inputs(builder).size() > (u16::MAX as i32 - 1) as usize {
                    *bailout = optional::<BailoutReason>::from_v(BailoutReason::TooManyArguments);
                    return OpIndex::invalid();
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, FrameStateDataBuilder::inputs(builder), FrameStateDataBuilder::inlined(builder), FrameStateDataBuilder::allocate_frame_state_data(builder, frame_state.frame_state_info(), (*this).graph_zone)).base
            }
            12 /* kDeoptimizeIf */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<EagerFrameState>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), deoptimize_parameters_of(op));
                OpIndex::invalid()
            }
            13 /* kDeoptimizeUnless */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if_not(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<EagerFrameState>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), deoptimize_parameters_of(op));
                OpIndex::invalid()
            }
            15 /* kTrapIf */ => {
                // For wasm the dominating_frame_state is invalid and will not be used.
                // For traps inlined into JS the dominating_frame_state is valid and is
                // needed for the trap.
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::trap_if_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), OptionalV::<EagerFrameState>::from_v(*dominating_frame_state), trap_id_of(op));
                OpIndex::invalid()
            }
            16 /* kTrapUnless */ => {
                // For wasm the dominating_frame_state is invalid and will not be used.
                // For traps inlined into JS the dominating_frame_state is valid and is
                // needed for the trap.
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::trap_if_not_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), OptionalV::<EagerFrameState>::from_v(*dominating_frame_state), trap_id_of(op));
                OpIndex::invalid()
            }
            11 /* kDeoptimize */ => {
                let frame_state = Self::map::<EagerFrameState>(this, Node::input_at(node, 0));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, frame_state, deoptimize_parameters_of(op));
                OpIndex::invalid()
            }
            17 /* kReturn */ => {
                let pop_count = Node::input_at(node, 0);
                rt::object!(SmallVector<OpIndex, 4>, return_values = <SmallVector<OpIndex, 4>>::construct_5());
                let mut i: i32 = 1;
                while i < Operator::value_input_count(Node::op(node)) {
                    <SmallVector<OpIndex, 4>>::push_back(return_values, Self::map_2(this, Node::input_at(node, i)));
                    i += 1;
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::return_word32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<32>>::from_op_index(Self::map_2(this, pop_count)), vector_of::<SmallVector<OpIndex, 4>, OpIndex>(return_values).to_op_index_vector());
                OpIndex::invalid()
            }
            62 /* kUnreachable */ | 20 /* kThrow */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::unreachable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>);
                OpIndex::invalid()
            }
            63 /* kDeadValue */ => {
                // Typically, DeadValue nodes have Unreachable as their input. In this
                // case, we would not get here because Unreachable already terminated the
                // block and we stopped generating additional operations.
                // If we find a DeadValue without an Unreachable input, we just generate
                // one here and stop.
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::unreachable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>);
                OpIndex::invalid()
            }
            56 /* kProjection */ => {
                let input = Node::input_at(node, 0);
                let index = projection_index_of(op);
                let mut rep = RegisterRepresentation::from_machine_representation(NodeProperties::get_projection_type(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::projection_any(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Any>::from_op_index(Self::map_2(this, input)), index as u16, rep).base
            }
            67 /* kMajorGCForCompilerTesting */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::major_gc_for_compiler_testing(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>);
                OpIndex::invalid()
            }
            69 /* kStaticAssert */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::static_assert(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), static_assert_source_of(Node::op(node)));
                OpIndex::invalid()
            }
            275 /* kAllocate */ => {
                let allocation = allocation_type_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::finish_initialization::<HeapObject>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &mut AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::allocate::<HeapObject>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), allocation, AllocationAlignment::TaggedAligned)).base
            }
            // TODO(nicohartmann@): We might not see AllocateRaw here anymore.
            276 /* kAllocateRaw */ => {
                let size = Node::input_at(node, 0);
                let params = allocate_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::finish_initialization::<HeapObject>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &mut AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::allocate::<HeapObject>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, size)), (*params).allocation_type(), AllocationAlignment::TaggedAligned)).base
            }
            365 /* kStoreToObject */ => {
                let object = Node::input_at(node, 0);
                let mut offset = Node::input_at(node, 1);
                let mut value = Node::input_at(node, 2);
                let access = object_access_of(Node::op(node));
                let mut initializing_transitioning = (*this).inside_region;
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::store_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map_2(this, object), OptionalOpIndex::from_op_index(Self::map_2(this, offset)), Self::map_2(this, value), LoadOpKind::tagged_base(), MemoryRepresentation::from_machine_type((*access).machine_type), (*access).write_barrier_kind, HEAP_OBJECT_TAG, initializing_transitioning as u8, false, TRUSTED_POINTER_NULL_TAG);
                OpIndex::invalid()
            }
            361 /* kStoreElement */ => {
                let object = Self::map_2(this, Node::input_at(node, 0));
                let index = Self::map_2(this, Node::input_at(node, 1));
                let mut value = Self::map_2(this, Node::input_at(node, 2));
                let access = element_access_of(Node::op(node));
                let mut kind = LoadOpKind::aligned((*access).base_is_tagged);
                let mut rep = MemoryRepresentation::from_machine_type((*access).machine_type);
                let mut initializing_transitioning = (*this).inside_region;
                let (final_value, final_rep, final_write_barrier) = Self::turn_tagged_signed_input_into_smi(this, value, rep, (*access).write_barrier_kind).parts();
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::store_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, object, OptionalOpIndex::from_op_index(index), final_value, kind, final_rep, final_write_barrier, (*access).header_size, final_rep.size_in_bytes_log2(), initializing_transitioning, TRUSTED_POINTER_NULL_TAG);
                OpIndex::invalid()
            }
            362 /* kStoreField */ => {
                let object = Self::map_2(this, Node::input_at(node, 0));
                let mut value = Self::map_2(this, Node::input_at(node, 1));
                let access = field_access_of(Node::op(node));
                // External pointer must never be stored by optimized code.
                // SandboxedPointers are not currently stored by optimized code.
                if (*access).is_bounded_size_access {
                    value = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word_ptr_shift_left(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(value), ConstOrVWord32::new(BOUNDED_SIZE_SHIFT as u32)).base;
                }
                let mut kind = LoadOpKind::aligned((*access).base_is_tagged);
                let mut machine_type = (*access).machine_type;
                if machine_type.IsMapWord() {
                    machine_type = MachineType::TaggedPointer();
                }
                let mut initializing_transitioning = (*access).maybe_initializing_or_transitioning_store;
                if !(*this).inside_region {
                    // Mark stores outside a region as non-initializing and
                    // non-transitioning.
                    initializing_transitioning = false;
                }
                let mut rep = MemoryRepresentation::from_machine_type(machine_type);
                let (final_value, final_rep, final_write_barrier) = Self::turn_tagged_signed_input_into_smi(this, value, rep, (*access).write_barrier_kind).parts();
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::store(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, object, final_value, kind, final_rep, final_write_barrier, (*access).offset, initializing_transitioning, (*access).trusted_pointer_tag);
                OpIndex::invalid()
            }
            322 /* kLoadFromObject */ | 323 /* kLoadImmutableFromObject */ => {
                let object = Node::input_at(node, 0);
                let mut offset = Node::input_at(node, 1);
                let access = object_access_of(Node::op(node));
                let mut rep = MemoryRepresentation::from_machine_type((*access).machine_type);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map_2(this, object), OptionalOpIndex::from_op_index(Self::map_2(this, offset)), LoadOpKind::tagged_base(), rep, HEAP_OBJECT_TAG, 0)
            }
            320 /* kLoadField */ => {
                let object = Node::input_at(node, 0);
                let access = field_access_of(Node::op(node));
                let mut kind = LoadOpKind::aligned((*access).base_is_tagged);
                let mut machine_type = (*access).machine_type;
                if machine_type.IsMapWord() {
                    machine_type = MachineType::TaggedPointer();
                }
                let mut rep = MemoryRepresentation::from_machine_type(machine_type);
                let is_external_pointer_handle = Type::is(&raw const (*access).type_, Type::external_pointer());
                if is_external_pointer_handle {
                    // Fields in the external pointer table contain a 32-bit handle, not a
                    // 64-bit raw pointer.
                    rep = MemoryRepresentation::uint32();
                }
                let mut value = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map_2(this, object), kind, rep, (*access).offset);
                if is_external_pointer_handle {
                    value = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load_external_pointer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<32>>::from_op_index(value), (*access).external_pointer_tag).base;
                }
                if (*access).is_bounded_size_access {
                    value = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word_ptr_shift_right_logical(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(value), ConstOrVWord32::new(BOUNDED_SIZE_SHIFT as u32)).base;
                }
                value
            }
            319 /* kLoadElement */ => {
                let object = Node::input_at(node, 0);
                let index = Node::input_at(node, 1);
                let access = element_access_of(Node::op(node));
                let mut kind = LoadOpKind::aligned((*access).base_is_tagged);
                let mut rep = MemoryRepresentation::from_machine_type((*access).machine_type);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load_optional_op_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map_2(this, object), OptionalOpIndex::from_op_index(Self::map_2(this, index)), kind, rep, (*access).header_size, rep.size_in_bytes_log2())
            }
            303 /* kCheckTurboshaftTypeOf */ => {
                let input = Node::input_at(node, 0);
                let type_description = Node::input_at(node, 1);
                let m = HeapObjectMatcherImpl::new(type_description);
                check!(ValueMatcherHeapObject::has_resolved_value(&raw const m.base) && ObjectRef::is_string(&HeapObjectMatcherImpl::ref_(&raw const m, (*this).broker).base) && StringRef::is_content_accessible(&ObjectRef::as_string(&HeapObjectMatcherImpl::ref_(&raw const m, (*this).broker).base)), c"m.HasResolvedValue() && m.Ref(broker).IsString() && m.Ref(broker).AsString().IsContentAccessible()");
                let mut type_string = ObjectRef::as_string(&HeapObjectMatcherImpl::ref_(&raw const m, (*this).broker).base);
                let pattern_string = DirectHandle::<String>::from_handle(*optional::<Handle<String>>::deref_mut_3(&mut StringRef::object_if_content_accessible(&raw mut type_string, (*this).broker)));
                rt::scoped!(UniquePtrI8Array, pattern = String::to_c_string(pattern_string.arrow().arrow().arrow(), std::ptr::null_mut::<usize>()));
                let mut type_opt = types::Type::parse_from_string(&basic_string_view::<i8, CharTraitsI8>::from_s(pattern.get()), (*this).graph_zone);
                if eq_x::<optional<types::Type>>(&raw const type_opt, NULLOPT) {
                    fatal!(c"String '%s' (of %d:CheckTurboshaftTypeOf) is not a valid type description!".as_ptr(), pattern.get(), Node::id(node));
                }
                let mut input_index = Self::map_2(this, input);
                let mut rep = *Operation::outputs_rep(Graph::get_mut(AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)), input_index)).index(0);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::check_turboshaft_type_of(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, input_index, rep, *optional::<types::Type>::deref_mut_2(&raw mut type_opt), false)
            }
            329 /* kNewConsString */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::new_cons_string(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 2)))).base,
            330 /* kNewDoubleElements */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::new_array(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), NewArrayOpKind::Double, AllocationType::Young).base,
            331 /* kNewSmiOrObjectElements */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::new_array(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), NewArrayOpKind::Object, AllocationType::Young).base,
            309 /* kDoubleArrayMin */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::double_array_min_max(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<JSArray>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), DoubleArrayMinMaxOpKind::Min).base,
            308 /* kDoubleArrayMax */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::double_array_min_max(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<JSArray>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), DoubleArrayMinMaxOpKind::Max).base,
            321 /* kLoadFieldByIndex */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load_field_by_index(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            318 /* kLoadDictionaryField */ => {
                rt::object!(throwing_scope = GraphBuilderThrowingScope::construct(this, block, is_final_control));
                let p = load_dictionary_field_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load_dictionary_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<JSReceiver>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<Context>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), V::<LazyFrameState>::from_op_index(Self::map_2(this, Node::input_at(node, 3))), LoadDictionaryFieldParameters::dictionary_index(p).raw_value(), LoadDictionaryFieldParameters::name(p), *LoadDictionaryFieldParameters::feedback(p), LoadDictionaryFieldParameters::is_super(p), StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false)).base
            }
            108 /* kCheckedAdditiveSafeIntegerAdd */ => {
                let shifted_lhs = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_shift_left(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT as u32));
                let shifted_rhs = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_shift_left(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1))), ConstOrVWord32::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT as u32));
                let shifted_result = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_signed_add_deopt_on_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_v(shifted_lhs), ConstOrVWord64::from_v(shifted_rhs), *dominating_frame_state, FeedbackSource::new(), CheckForMinusZeroMode::DontCheckForMinusZero);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_shift_right_arithmetic(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(shifted_result), ConstOrVWord32::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT as u32)).base
            }
            109 /* kCheckedAdditiveSafeIntegerSub */ => {
                let shifted_lhs = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_shift_left(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT as u32));
                let shifted_rhs = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_shift_left(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1))), ConstOrVWord32::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT as u32));
                let shifted_result = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_signed_sub_deopt_on_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_v(shifted_lhs), ConstOrVWord64::from_v(shifted_rhs), *dominating_frame_state, FeedbackSource::new(), CheckForMinusZeroMode::DontCheckForMinusZero);
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_shift_right_arithmetic(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(shifted_result), ConstOrVWord32::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT as u32)).base
            }
            107 /* kCheckedInt64Add */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_signed_add_deopt_on_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, FeedbackSource::new(), CheckForMinusZeroMode::DontCheckForMinusZero),
            110 /* kCheckedInt64Sub */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_signed_sub_deopt_on_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, FeedbackSource::new(), CheckForMinusZeroMode::DontCheckForMinusZero),
            100 /* kCheckedInt32Add */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_signed_add_deopt_on_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, FeedbackSource::new(), CheckForMinusZeroMode::DontCheckForMinusZero),
            101 /* kCheckedInt32Sub */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_signed_sub_deopt_on_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, FeedbackSource::new(), CheckForMinusZeroMode::DontCheckForMinusZero),
            106 /* kCheckedInt32Mul */ => {
                let mode = check_minus_zero_mode_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_signed_mul_deopt_on_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, FeedbackSource::new(), mode)
            }
            111 /* kCheckedInt64Mul */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_signed_mul_deopt_on_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, FeedbackSource::new(), CheckForMinusZeroMode::DontCheckForMinusZero),
            102 /* kCheckedInt32Div */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_signed_div_deopt_on_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, FeedbackSource::new(), CheckForMinusZeroMode::DontCheckForMinusZero),
            112 /* kCheckedInt64Div */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_signed_div_deopt_on_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, FeedbackSource::new(), CheckForMinusZeroMode::DontCheckForMinusZero),
            104 /* kCheckedUint32Div */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_unsigned_div_deopt_on_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, FeedbackSource::new(), CheckForMinusZeroMode::DontCheckForMinusZero),
            103 /* kCheckedInt32Mod */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_signed_mod_deopt_on_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, FeedbackSource::new(), CheckForMinusZeroMode::DontCheckForMinusZero),
            113 /* kCheckedInt64Mod */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word64_signed_mod_deopt_on_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord64::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, FeedbackSource::new(), CheckForMinusZeroMode::DontCheckForMinusZero),
            105 /* kCheckedUint32Mod */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_unsigned_mod_deopt_on_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, FeedbackSource::new(), CheckForMinusZeroMode::DontCheckForMinusZero),
            177 /* kBigIntAdd */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bigint_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, BigIntBinopOpKind::Add).base,
            178 /* kBigIntSubtract */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bigint_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, BigIntBinopOpKind::Sub).base,
            179 /* kBigIntMultiply */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bigint_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, BigIntBinopOpKind::Mul).base,
            180 /* kBigIntDivide */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bigint_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, BigIntBinopOpKind::Div).base,
            181 /* kBigIntModulus */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bigint_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, BigIntBinopOpKind::Mod).base,
            182 /* kBigIntBitwiseAnd */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bigint_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, BigIntBinopOpKind::BitwiseAnd).base,
            183 /* kBigIntBitwiseOr */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bigint_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, BigIntBinopOpKind::BitwiseOr).base,
            184 /* kBigIntBitwiseXor */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bigint_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, BigIntBinopOpKind::BitwiseXor).base,
            185 /* kBigIntShiftLeft */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bigint_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, BigIntBinopOpKind::ShiftLeft).base,
            186 /* kBigIntShiftRight */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bigint_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state, BigIntBinopOpKind::ShiftRightArithmetic).base,
            155 /* kBigIntEqual */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bigint_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            156 /* kBigIntLessThan */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bigint_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            157 /* kBigIntLessThanOrEqual */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bigint_less_than_or_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<BigInt>::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            238 /* kBigIntNegate */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bigint_negate(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<BigInt>(this, Node::input_at(node, 0))).base,
            605 /* kLoadRootRegister */ => {
                // Inlined usage of wasm root register operation in JS.
                UniformReducerAdapter::<SimplifiedOptimizationReducerStackBottom>::reduce_load_root_register::<ExplicitTruncationReducer, (), (), (), (), (), (), (), ()>(&raw mut (*this).assembler.base_reducer_stack.base)
            }
            367 /* kStringCharCodeAt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::string_char_code_at(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            368 /* kStringCodePointAt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::string_code_point_at(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            378 /* kStringToLowerCaseIntl */ => {
                rt::object!(throwing_scope = GraphBuilderThrowingScope::construct(this, block, is_final_control));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::string_to_lower_case_intl(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<LazyFrameState>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<Context>::from_op_index(Self::map_2(this, Node::input_at(node, 2)))).base
            }
            380 /* kStringToUpperCaseIntl */ => {
                rt::object!(throwing_scope = GraphBuilderThrowingScope::construct(this, block, is_final_control));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::string_to_upper_case_intl(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<LazyFrameState>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<Context>::from_op_index(Self::map_2(this, Node::input_at(node, 2)))).base
            }
            377 /* kStringLocaleCompareIntl */ => {
                let locale_compare_fn = Self::map::<JSFunction>(this, Node::input_at(node, 0));
                let left = Self::map::<Object>(this, Node::input_at(node, 1));
                let right = Self::map::<Object>(this, Node::input_at(node, 2));
                let locales = Self::map::<Union<String, Undefined>>(this, Node::input_at(node, 3));
                let context = Self::map::<Context>(this, Node::input_at(node, 4));
                let frame_state = Self::map::<LazyFrameState>(this, Node::input_at(node, 5));
                rt::object!(throwing_scope = GraphBuilderThrowingScope::construct(this, block, is_final_control));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::string_locale_compare_intl(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, locale_compare_fn, left, right, locales, frame_state, context, StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false)).base
            }
            374 /* kStringLength */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::string_length(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            375 /* kStringWrapperLength */ => {
                let str_ = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load_field::<String>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_v_js_primitive_wrapper(Self::map::<JSPrimitiveWrapper>(this, Node::input_at(node, 0))), &AccessBuilder::for_js_primitive_wrapper_value());
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::string_length(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, str_).base
            }
            387 /* kTypedArrayLength */ => {
                let elements_kind = *op_parameter::<ElementsKind, OpEqualTo<ElementsKind>, OpHash<ElementsKind>>(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::typed_array_length(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<JSTypedArray>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), elements_kind).base
            }
            373 /* kStringIndexOf */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::string_index_of(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<Smi>::from_op_index(Self::map_2(this, Node::input_at(node, 2)))).base,
            370 /* kStringFromCodePointAt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::string_from_code_point_at(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            376 /* kStringSubstring */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::string_substring(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 2)))).base,
            369 /* kStringConcat */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::string_concat(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Smi>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 2)))).base,
            151 /* kStringEqual */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::string_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), StringComparisonOpKind::Equal).base,
            152 /* kStringLessThan */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::string_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            153 /* kStringLessThanOrEqual */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::string_less_than_or_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            154 /* kStringOrOddballStrictEqual */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::string_or_oddball_strict_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            277 /* kArgumentsLength */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::arguments_length(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>).base,
            358 /* kRestLength */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::rest_length(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, formal_parameter_count_of(Node::op(node))).base,
            328 /* kNewArgumentsElements */ => {
                let p = new_arguments_elements_parameters_of(Node::op(node));
                // EffectControlLinearizer used to use `node->op()->properties()` to
                // construct the builtin call descriptor for this operation. However, this
                // always seemed to be `Eliminatable` so the Turboshaft
                // BuiltinCallDescriptor's for those builtins have this
                // property hard-coded.
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::new_arguments_elements(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Smi>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), (*p).arguments_type(), (*p).formal_parameter_count()).base
            }
            326 /* kLoadTypedElement */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load_typed_element(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map_2(this, Node::input_at(node, 0)), V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 3))), external_array_type_of(Node::op(node))),
            317 /* kLoadDataViewElement */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load_data_view_element(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 3))), external_array_type_of(Node::op(node))),
            325 /* kLoadStackArgument */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load_stack_argument(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            366 /* kStoreTypedElement */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::store_typed_element(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map_2(this, Node::input_at(node, 0)), V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 3))), Self::map_2(this, Node::input_at(node, 4)), external_array_type_of(Node::op(node)));
                OpIndex::invalid()
            }
            360 /* kStoreDataViewElement */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::store_data_view_element(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), Self::map_2(this, Node::input_at(node, 3)), ConstOrVWord32::from_op_index(Self::map_2(this, Node::input_at(node, 4))), external_array_type_of(Node::op(node)));
                OpIndex::invalid()
            }
            382 /* kTransitionAndStoreElement */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::transition_and_store_array_element(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<JSArray>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<Any>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), TransitionAndStoreArrayElementOpKind::Element, MaybeHandle::<Map>::from_handle::<Map>(MapRef::object(&fast_map_parameter_of(Node::op(node)))), MaybeHandle::<Map>::from_handle::<Map>(MapRef::object(&double_map_parameter_of(Node::op(node)))));
                OpIndex::invalid()
            }
            384 /* kTransitionAndStoreNumberElement */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::transition_and_store_array_element(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<JSArray>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<Any>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), TransitionAndStoreArrayElementOpKind::NumberElement, MaybeHandle::<Map>::new(), MaybeHandle::<Map>::from_handle::<Map>(MapRef::object(&double_map_parameter_of(Node::op(node)))));
                OpIndex::invalid()
            }
            383 /* kTransitionAndStoreNonNumberElement */ => {
                let mut kind: TransitionAndStoreArrayElementOpKind = if Type::is(&value_type_parameter_of(Node::op(node)), Type::boolean_or_null_or_undefined()) { TransitionAndStoreArrayElementOpKind::OddballElement } else { TransitionAndStoreArrayElementOpKind::NonNumberElement };
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::transition_and_store_array_element(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<JSArray>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<Any>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), kind, MaybeHandle::<Map>::from_handle::<Map>(MapRef::object(&fast_map_parameter_of(Node::op(node)))), MaybeHandle::<Map>::new());
                OpIndex::invalid()
            }
            364 /* kStoreSignedSmallElement */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::store_signed_small_element(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<JSArray>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))));
                OpIndex::invalid()
            }
            304 /* kCompareMaps */ => {
                let maps = compare_maps_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::compare_maps(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<HeapObject>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), OptionalV::<Map>::new(), *maps).base
            }
            290 /* kCheckMaps */ => {
                let p = check_maps_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::check_maps(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<HeapObject>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, OptionalV::<Map>::new(), *CheckMapsParameters::maps(p), CheckMapsParameters::flags(p), *CheckMapsParameters::feedback(p));
                OpIndex::new()
            }
            291 /* kCheckHomomorphic */ => {
                let p = check_homomorphic_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::check_homomorphic(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<HeapObject>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, CheckHomomorphicParameters::name(p), CheckHomomorphicParameters::homomorphic_array(p), CheckHomomorphicParameters::handler_value(p), CheckHomomorphicParameters::check_heap_object(p), *CheckHomomorphicParameters::feedback(p));
                OpIndex::new()
            }
            118 /* kCheckedUint32Bounds */ | 121 /* kCheckedUint64Bounds */ => {
                let mut rep: WordRepresentation = if matches!(Node::opcode(node), IrOpcodeValue::CheckedUint32Bounds) { WordRepresentation::word32() } else { WordRepresentation::word64() };
                let params = check_bounds_parameters_of(Node::op(node));
                let index = Self::map_2(this, Node::input_at(node, 0));
                let limit = Self::map_2(this, Node::input_at(node, 1));
                let check = V::<WordWithBits<32>>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::uint_less_than(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, index, limit, rep.base));
                if bitand_4::<CheckBoundsFlag, u8>(CheckBoundsParameters::flags(params), check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS).to_u8() != 0 {
                    {
                        let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_end_if_simplified_optimization_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_bind_if_not(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConditionWithHint::new(check, BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::unreachable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_finish_if_block_simplified_optimization_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, check, *dominating_frame_state, DeoptimizeReason::OutOfBounds, CheckParameters::feedback(CheckBoundsParameters::check_parameters(params)));
                }
                index
            }
            288 /* kCheckIf */ => {
                let params = check_if_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, CheckIfParameters::reason(params), CheckIfParameters::feedback(params));
                OpIndex::invalid()
            }
            283 /* kCheckClosure */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::checked_closure(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), *dominating_frame_state, feedback_cell_of(Node::op(node))).base,
            285 /* kCheckEqualsSymbol */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if_not_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::tagged_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapObject>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<UnionHeapObject>::from_op_index(Self::map_2(this, Node::input_at(node, 1)))), *dominating_frame_state, DeoptimizeReason::WrongName, &FeedbackSource::new());
                OpIndex::invalid()
            }
            284 /* kCheckEqualsInternalizedString */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::check_equals_internalized_string(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), *dominating_frame_state);
                OpIndex::invalid()
            }
            286 /* kCheckFloat64Hole */ => {
                let mut value = V::<FloatWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                // TODO(tebbi): If we did partial block cloning, we could emit a
                // `deoptimize_if` operation here. Alternatively, we could use a branch and
                // a separate block with an unconditional `deoptimize`.
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::change_or_deopt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, VUntagged::from_v_float64(value), *dominating_frame_state, ChangeOrDeoptOpKind::Float64NotHole, CheckForMinusZeroMode::DontCheckForMinusZero, *CheckFloat64HoleParameters::feedback(check_float64_hole_parameters_of(Node::op(node)))).base
            }
            292 /* kCheckNotTaggedHole */ => {
                let mut value = V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::deoptimize_if_deoptimize_reason(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::tagged_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapObject>::from_v_object(value), V::<UnionHeapObject>::from_v_the_hole(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::heap_constant::<TheHole, (), (), ()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, FactoryBase::<Factory>::the_hole_value(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>)))), *dominating_frame_state, DeoptimizeReason::Hole, &FeedbackSource::new());
                value.base
            }
            324 /* kLoadMessage */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load_message(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            363 /* kStoreMessage */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::store_message(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 1))));
                OpIndex::invalid()
            }
            148 /* kSameValue */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::same_value(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), SameValueOpMode::SameValue).base,
            149 /* kSameValueNumbersOnly */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::same_value(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), SameValueOpMode::SameValueNumbersOnly).base,
            150 /* kNumberSameValue */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::float64_same_value(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 0))), ConstOrVFloat64::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            388 /* kTypeOf */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::call_builtin_builtin_typeof(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &TypeofArguments { object: V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))) }).base,
            311 /* kFastApiCall */ => {
                let n = FastApiCallNode::new(node);
                let params = n.parameters();
                let c_function = FastApiCallParameters::c_function(params);
                let c_arg_count = FastApiCallParameters::argument_count(params) as i32;
                rt::object!(SmallVector<OpIndex, 16>, slow_call_arguments = <SmallVector<OpIndex, 16>>::construct());
                let slow_call_callee = Self::map_2(this, n.slow_call_argument(0).to_node_ptr());
                for i in 1..n.slow_call_argument_count() {
                    <SmallVector<OpIndex, 16>>::push_back(slow_call_arguments, Self::map_2(this, n.slow_call_argument(i).to_node_ptr()));
                }
                let frame_state = V::<LazyFrameState>::cast_op_index(*<SmallVector<OpIndex, 16>>::back(slow_call_arguments));
                let convert_fallback_return = GraphBuilderProcessClosure { this_: this };
                // Prepare FastCallApiOp parameters.
                rt::object!(SmallVector<OpIndex, 16>, arguments = <SmallVector<OpIndex, 16>>::construct());
                for i in 0..c_arg_count {
                    <SmallVector<OpIndex, 16>>::push_back(arguments, Self::map_2(this, NodeProperties::get_value_input(node, i)));
                }
                let data_argument = V::<Object>::from_op_index(Self::map_2(this, n.callback_data().to_node_ptr()));
                let context = V::<Context>::from_op_index(Self::map_2(this, n.context().to_node_ptr()));
                let parameters = operations::FastApiCallParameters::create(c_function, AssemblerSimplifiedOptimizationReducer::graph_zone(Self::asm(this)));
                // There is one return in addition to the return value of the C function,
                // which indicates if a fast API call actually happened.
                let return_type = *CFunctionInfo::return_info((*parameters).c_signature());
                let return_count: i32 = 2;
                // Allocate the out_reps vector in the zone, so that it lives through the
                // whole compilation.
                let out_reps = Zone::allocate_vector_2::<RegisterRepresentation>((*this).graph_zone, return_count as usize);
                *out_reps.index(0) = RegisterRepresentation::word32();
                *out_reps.index(1) = RegisterRepresentation::from_c_type_info(return_type, (*(*parameters).c_signature()).get_int64_representation());
                rt::object!(throwing_scope = GraphBuilderThrowingScope::construct(this, block, is_final_control));
                let fast_call_result = V::<TupleWord32Any>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::fast_api_call(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, frame_state, data_argument, context, vector_of::<SmallVector<OpIndex, 16>, OpIndex>(arguments).to_op_index_vector(), parameters, out_reps.to_register_representation_vector()));
                let result_state = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::projection::<TupleWord32Any, 0>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, fast_call_result);
                let result_value = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::projection_tuple::<WordWithBits<32>, Any, Any, 1>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, fast_call_result, *out_reps.index(1));
                let result = VariableReducer::<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>::new_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>, (*out_reps.index(1)).base);
                VariableReducer::<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>::set_variable::<AssemblerSimplifiedOptimizationReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>, result, result_value.base);
                {
                    let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_end_if_simplified_optimization_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_v(result_state), ConstOrVWord32::new(FastApiCallOp::FAILURE_VALUE)), BranchHint::False), &raw mut state) as i32;
                            bound
                        } != 0 {
                            // We need to generate a fallback (both fast and slow call) in case
                            // the generated code might fail, in case e.g. a Smi was passed where
                            // a JSObject was expected and an error must be thrown.
                            // None of this usually holds true for Wasm functions with
                            // primitive types only, so we avoid generating an extra branch here.

                            let fallback_result = V::<Object>::cast::<UntaggedUnion<Any, None_>>(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::call_lazy_frame_state::<UntaggedUnion<Any, None_>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UntaggedUnionWord64>::from_op_index(slow_call_callee), OptionalV::<LazyFrameState>::from_v(frame_state), vector_of::<SmallVector<OpIndex, 16>, OpIndex>(slow_call_arguments).to_op_index_vector(), TSCallDescriptor::create(FastApiCallParameters::descriptor(params), StrongAlias::<CanThrowTag, bool>::from_move(true), StrongAlias::<LazyDeoptOnThrowTag, bool>::from_move(false), AssemblerSimplifiedOptimizationReducer::graph_zone(Self::asm(this)), std::ptr::null::<JSWasmCallParameters>()), OpEffects::new().can_call_anything()));
                            GraphBuilderProcessClosure::call(&raw const convert_fallback_return, result, (*(*parameters).c_signature()).get_int64_representation(), return_type.get_type(), fallback_result);
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_finish_if_block_simplified_optimization_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let mut value = V::<Any>::from_op_index(VariableReducer::<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>, result));
                value.base
            }
            359 /* kRuntimeAbort */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::runtime_abort(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, abort_reason_of(Node::op(node)));
                OpIndex::invalid()
            }
            307 /* kDateNow */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::call_runtime_no_arguments::<Union<Smi, HeapNumber>, { DateCurrentTime::FUNCTION as i32 }, DateCurrentTime, (), (), ()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::no_context_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>), &NoArguments { _empty: 0 }).base,
            310 /* kEnsureWritableFastElements */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::ensure_writable_fast_elements(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            327 /* kMaybeGrowFastElements */ => {
                let params = grow_fast_elements_parameters_of(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::maybe_grow_fast_elements(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 3))), *dominating_frame_state, GrowFastElementsParameters::mode(params), *GrowFastElementsParameters::feedback(params)).base
            }
            385 /* kTransitionElementsKind */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::transition_elements_kind(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<HeapObject>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), elements_transition_of(Node::op(node)));
                OpIndex::invalid()
            }
            386 /* kTransitionElementsKindOrCheckMap */ => {
                let receiver = V::<HeapObject>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                let map = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load_map_field(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_v_heap_object(receiver), StrongAlias::<SharedFlagTag, bool>::from_move(false));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::transition_elements_kind_or_check_map(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, receiver, map, *dominating_frame_state, elements_transition_with_multiple_sources_of(Node::op(node)));
                OpIndex::invalid()
            }
            278 /* kAssertType */ => {
                let mut type_ = *op_parameter::<Type, OpEqualTo<Type>, OpHash<Type>>(Node::op(node));
                check!(Type::can_be_asserted(&raw const type_), c"type.CanBeAsserted()");
                let allocated_type: V<TurbofanType> = {
                    rt::scoped!(optional_2<UnparkedScope, OptionalMoveBaseUnparkedScope>, unparked_scope = optional_2::<UnparkedScope, OptionalMoveBaseUnparkedScope>::new());
                    if LocalHeap::is_parked(LocalHeap::current()) {
                        optional_2::<UnparkedScope, OptionalMoveBaseUnparkedScope>::emplace::<LocalIsolate>(&raw mut unparked_scope, &mut Isolate::main_thread_local_isolate((*this).isolate));
                    }
                    AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::heap_constant::<TurbofanType, (), (), ()>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Type::allocate_on_heap(&raw mut type_, Isolate::factory((*this).isolate)))
                };
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::call_builtin_context_check_turbofan_type(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::no_context_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>), &CheckTurbofanTypeArguments { value: V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), expected_type: allocated_type, node_id: AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::tag_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::new(Node::id(node))) });
                OpIndex::invalid()
            }
            312 /* kFindOrderedHashMapEntry */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::find_ordered_hash_map_entry(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<Smi>::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            314 /* kFindOrderedHashSetEntry */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::find_ordered_hash_set_entry(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<Smi>::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            313 /* kFindOrderedHashMapEntryForInt32Key */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::find_ordered_hash_map_entry_for_int32_key(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            315 /* kWeakCollectionGet */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::weak_collection_get(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<JSWeakCollection>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 1)))).base,
            40 /* kBeginRegion */ => {
                (*this).inside_region = true;
                OpIndex::invalid()
            }
            41 /* kFinishRegion */ => {
                (*this).inside_region = false;
                Self::map_2(this, Node::input_at(node, 0))
            }
            59 /* kTypeGuard */ => Self::map_2(this, Node::input_at(node, 0)),
            532 /* kAbortCSADcheck */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::abort_csa_dcheck(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<String>::from_op_index(Self::map_2(this, Node::input_at(node, 0))));
                OpIndex::invalid()
            }
            533 /* kDebugBreak */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::debug_break(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>);
                OpIndex::invalid()
            }
            534 /* kComment */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::comment(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, *op_parameter::<*const i8, OpEqualTo<*const i8>, OpHash<*const i8>>(Node::op(node)));
                OpIndex::invalid()
            }
            14 /* kAssert */ => {
                assert_parameters_of(Node::op(node));
                OpIndex::invalid()
            }
            552 /* kBitcastTaggedToWordForTagAndSmiBits */ => {
                // Currently this is only used by the CSA pipeline.
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base
            }
            554 /* kBitcastWordToTaggedSigned */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::bitcast_word_ptr_to_smi_2(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0)))).base,
            505 /* kWord32AtomicLoad */ | 523 /* kWord64AtomicLoad */ => {
                let mut base = Self::map_2(this, Node::input_at(node, 0));
                let mut offset = Self::map_2(this, Node::input_at(node, 1));
                let p = atomic_load_parameters_of(Node::op(node));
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
                    result_rep = if matches!(Node::opcode(node), IrOpcodeValue::Word32AtomicLoad) { RegisterRepresentation::word32() } else { RegisterRepresentation::word64() };
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::tagged_bitcast(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load_optional_op_index_register_representation(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, base, OptionalOpIndex::from_op_index(offset), kind, MemoryRepresentation::from_register_representation(result_rep, true), result_rep, 0, 0), result_rep, RegisterRepresentation::tagged(), TaggedBitcastOpKind::Any);
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load_optional_op_index_register_representation(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, base, OptionalOpIndex::from_op_index(offset), kind, MemoryRepresentation::from_machine_type(p.representation()), result_rep, 0, 0)
            }
            506 /* kWord32AtomicStore */ | 524 /* kWord64AtomicStore */ => {
                let mut base = Self::map_2(this, Node::input_at(node, 0));
                let mut offset = Self::map_2(this, Node::input_at(node, 1));
                let mut value = Self::map_2(this, Node::input_at(node, 2));
                let p = atomic_store_parameters_of(Node::op(node));
                let mut kind: LoadOpKind = match (*p).kind() {
                    MemoryAccessKind::Normal => LoadOpKind::raw_aligned().atomic(),
                    MemoryAccessKind::Unaligned => unreachable!(),
                    MemoryAccessKind::Trapping => LoadOpKind::trapping(),
                };
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::store_optional_op_index_atomic_memory_order(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, base, OptionalOpIndex::from_op_index(offset), value, kind, MemoryRepresentation::from_machine_representation((*p).representation()), (*p).write_barrier_kind(), optional::<u8>::from_v((*p).order()), 0, 0, true, TRUSTED_POINTER_NULL_TAG);
                OpIndex::invalid()
            }
            509 /* kWord32AtomicAdd */ | 510 /* kWord32AtomicSub */ | 511 /* kWord32AtomicAnd */ | 512 /* kWord32AtomicOr */ | 513 /* kWord32AtomicXor */ | 507 /* kWord32AtomicExchange */ | 508 /* kWord32AtomicCompareExchange */ | 525 /* kWord64AtomicAdd */ | 526 /* kWord64AtomicSub */ | 527 /* kWord64AtomicAnd */ | 528 /* kWord64AtomicOr */ | 529 /* kWord64AtomicXor */ | 530 /* kWord64AtomicExchange */ | 531 /* kWord64AtomicCompareExchange */ => {
                let mut input_index: i32 = 0;
                let mut base = Self::map_2(this, Node::input_at(node, input_index));
                input_index = input_index.wrapping_add(1);
                let mut offset = Self::map_2(this, Node::input_at(node, input_index));
                input_index = input_index.wrapping_add(1);
                let mut expected = OpIndex::new();
                if matches!(Node::opcode(node), IrOpcodeValue::Word32AtomicCompareExchange) || matches!(Node::opcode(node), IrOpcodeValue::Word64AtomicCompareExchange) {
                    expected = Self::map_2(this, Node::input_at(node, input_index));
                    input_index = input_index.wrapping_add(1);
                }
                let mut value = Self::map_2(this, Node::input_at(node, input_index));
                input_index = input_index.wrapping_add(1);
                let p = atomic_op_parameters_of(Node::op(node));
                match Node::opcode(node) {
                    IrOpcodeValue::Word32AtomicAdd => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_rmw(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Any>::from_op_index(base), V::<WordWithBits<64>>::from_op_index(offset), value, AtomicRMWOpBinOp::Add, RegisterRepresentation::word32(), MemoryRepresentation::from_machine_type(p.type_()), p.kind(), RegisterRepresentation::word_ptr()),
                    IrOpcodeValue::Word32AtomicSub => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_rmw(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Any>::from_op_index(base), V::<WordWithBits<64>>::from_op_index(offset), value, AtomicRMWOpBinOp::Sub, RegisterRepresentation::word32(), MemoryRepresentation::from_machine_type(p.type_()), p.kind(), RegisterRepresentation::word_ptr()),
                    IrOpcodeValue::Word32AtomicAnd => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_rmw(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Any>::from_op_index(base), V::<WordWithBits<64>>::from_op_index(offset), value, AtomicRMWOpBinOp::And, RegisterRepresentation::word32(), MemoryRepresentation::from_machine_type(p.type_()), p.kind(), RegisterRepresentation::word_ptr()),
                    IrOpcodeValue::Word32AtomicOr => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_rmw(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Any>::from_op_index(base), V::<WordWithBits<64>>::from_op_index(offset), value, AtomicRMWOpBinOp::Or, RegisterRepresentation::word32(), MemoryRepresentation::from_machine_type(p.type_()), p.kind(), RegisterRepresentation::word_ptr()),
                    IrOpcodeValue::Word32AtomicXor => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_rmw(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Any>::from_op_index(base), V::<WordWithBits<64>>::from_op_index(offset), value, AtomicRMWOpBinOp::Xor, RegisterRepresentation::word32(), MemoryRepresentation::from_machine_type(p.type_()), p.kind(), RegisterRepresentation::word_ptr()),
                    IrOpcodeValue::Word32AtomicExchange => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_rmw(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Any>::from_op_index(base), V::<WordWithBits<64>>::from_op_index(offset), value, AtomicRMWOpBinOp::Exchange, RegisterRepresentation::word32(), MemoryRepresentation::from_machine_type(p.type_()), p.kind(), RegisterRepresentation::word_ptr()),
                    IrOpcodeValue::Word64AtomicAdd => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_rmw(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Any>::from_op_index(base), V::<WordWithBits<64>>::from_op_index(offset), value, AtomicRMWOpBinOp::Add, RegisterRepresentation::word64(), MemoryRepresentation::from_machine_type(p.type_()), p.kind(), RegisterRepresentation::word_ptr()),
                    IrOpcodeValue::Word64AtomicSub => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_rmw(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Any>::from_op_index(base), V::<WordWithBits<64>>::from_op_index(offset), value, AtomicRMWOpBinOp::Sub, RegisterRepresentation::word64(), MemoryRepresentation::from_machine_type(p.type_()), p.kind(), RegisterRepresentation::word_ptr()),
                    IrOpcodeValue::Word64AtomicAnd => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_rmw(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Any>::from_op_index(base), V::<WordWithBits<64>>::from_op_index(offset), value, AtomicRMWOpBinOp::And, RegisterRepresentation::word64(), MemoryRepresentation::from_machine_type(p.type_()), p.kind(), RegisterRepresentation::word_ptr()),
                    IrOpcodeValue::Word64AtomicOr => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_rmw(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Any>::from_op_index(base), V::<WordWithBits<64>>::from_op_index(offset), value, AtomicRMWOpBinOp::Or, RegisterRepresentation::word64(), MemoryRepresentation::from_machine_type(p.type_()), p.kind(), RegisterRepresentation::word_ptr()),
                    IrOpcodeValue::Word64AtomicXor => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_rmw(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Any>::from_op_index(base), V::<WordWithBits<64>>::from_op_index(offset), value, AtomicRMWOpBinOp::Xor, RegisterRepresentation::word64(), MemoryRepresentation::from_machine_type(p.type_()), p.kind(), RegisterRepresentation::word_ptr()),
                    IrOpcodeValue::Word64AtomicExchange => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_rmw(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Any>::from_op_index(base), V::<WordWithBits<64>>::from_op_index(offset), value, AtomicRMWOpBinOp::Exchange, RegisterRepresentation::word64(), MemoryRepresentation::from_machine_type(p.type_()), p.kind(), RegisterRepresentation::word_ptr()),
                    IrOpcodeValue::Word32AtomicCompareExchange => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_compare_exchange(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Any>::from_op_index(base), V::<WordWithBits<64>>::from_op_index(offset), expected, value, RegisterRepresentation::word32(), MemoryRepresentation::from_machine_type(p.type_()), p.kind(), RegisterRepresentation::word_ptr()),
                    IrOpcodeValue::Word64AtomicCompareExchange => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_compare_exchange(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Any>::from_op_index(base), V::<WordWithBits<64>>::from_op_index(offset), expected, value, RegisterRepresentation::word64(), MemoryRepresentation::from_machine_type(p.type_()), p.kind(), RegisterRepresentation::word_ptr()),
                    _ => unreachable!(),
                }
            }
            514 /* kWord32AtomicPairLoad */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_word32_pair_load(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), OptionalV::<WordWithBits<64>>::from_index_op_index(Self::map_2(this, Node::input_at(node, 1))), 0),
            515 /* kWord32AtomicPairStore */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_word32_pair_store(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), OptionalV::<WordWithBits<64>>::from_index_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 3))), 0),
            516 /* kWord32AtomicPairAdd */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_word32_pair_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), OptionalV::<WordWithBits<64>>::from_index_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 3))), AtomicRMWOpBinOp::Add, 0),
            517 /* kWord32AtomicPairSub */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_word32_pair_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), OptionalV::<WordWithBits<64>>::from_index_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 3))), AtomicRMWOpBinOp::Sub, 0),
            518 /* kWord32AtomicPairAnd */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_word32_pair_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), OptionalV::<WordWithBits<64>>::from_index_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 3))), AtomicRMWOpBinOp::And, 0),
            519 /* kWord32AtomicPairOr */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_word32_pair_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), OptionalV::<WordWithBits<64>>::from_index_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 3))), AtomicRMWOpBinOp::Or, 0),
            520 /* kWord32AtomicPairXor */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_word32_pair_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), OptionalV::<WordWithBits<64>>::from_index_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 3))), AtomicRMWOpBinOp::Xor, 0),
            521 /* kWord32AtomicPairExchange */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_word32_pair_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), OptionalV::<WordWithBits<64>>::from_index_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 3))), AtomicRMWOpBinOp::Exchange, 0),
            522 /* kWord32AtomicPairCompareExchange */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::atomic_word32_pair_compare_exchange(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), OptionalV::<WordWithBits<64>>::from_index_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 4))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 5))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 3))), 0),
            618 /* kMemoryBarrier */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::memory_barrier(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, *op_parameter::<AtomicMemoryOrder, OpEqualTo<AtomicMemoryOrder>, OpHash<AtomicMemoryOrder>>(Node::op(node))),
            850 /* kI8x16Eq */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I8x16Eq).base,
            851 /* kI8x16Ne */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I8x16Ne).base,
            854 /* kI8x16GtS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I8x16GtS).base,
            864 /* kI8x16GtU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I8x16GtU).base,
            855 /* kI8x16GeS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I8x16GeS).base,
            865 /* kI8x16GeU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I8x16GeU).base,
            807 /* kI16x8Eq */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8Eq).base,
            808 /* kI16x8Ne */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8Ne).base,
            811 /* kI16x8GtS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8GtS).base,
            823 /* kI16x8GtU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8GtU).base,
            812 /* kI16x8GeS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8GeS).base,
            824 /* kI16x8GeU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8GeU).base,
            760 /* kI32x4Eq */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I32x4Eq).base,
            761 /* kI32x4Ne */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I32x4Ne).base,
            764 /* kI32x4GtS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I32x4GtS).base,
            774 /* kI32x4GtU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I32x4GtU).base,
            765 /* kI32x4GeS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I32x4GeS).base,
            775 /* kI32x4GeU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I32x4GeU).base,
            669 /* kF32x4Eq */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F32x4Eq).base,
            670 /* kF32x4Ne */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F32x4Ne).base,
            671 /* kF32x4Lt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F32x4Lt).base,
            672 /* kF32x4Le */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F32x4Le).base,
            639 /* kF64x2Eq */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F64x2Eq).base,
            640 /* kF64x2Ne */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F64x2Ne).base,
            641 /* kF64x2Lt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F64x2Lt).base,
            642 /* kF64x2Le */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F64x2Le).base,
            873 /* kS128And */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::S128And).base,
            877 /* kS128AndNot */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::S128AndNot).base,
            874 /* kS128Or */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::S128Or).base,
            875 /* kS128Xor */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::S128Xor).base,
            840 /* kI8x16SConvertI16x8 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I8x16SConvertI16x8).base,
            856 /* kI8x16UConvertI16x8 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I8x16UConvertI16x8).base,
            844 /* kI8x16Add */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I8x16Add).base,
            845 /* kI8x16AddSatS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I8x16AddSatS).base,
            857 /* kI8x16AddSatU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I8x16AddSatU).base,
            846 /* kI8x16Sub */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I8x16Sub).base,
            847 /* kI8x16SubSatS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I8x16SubSatS).base,
            858 /* kI8x16SubSatU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I8x16SubSatU).base,
            848 /* kI8x16MinS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I8x16MinS).base,
            860 /* kI8x16MinU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I8x16MinU).base,
            849 /* kI8x16MaxS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I8x16MaxS).base,
            861 /* kI8x16MaxU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I8x16MaxU).base,
            866 /* kI8x16RoundingAverageU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I8x16RoundingAverageU).base,
            826 /* kI16x8Q15MulRSatS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8Q15MulRSatS).base,
            799 /* kI16x8SConvertI32x4 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8SConvertI32x4).base,
            816 /* kI16x8UConvertI32x4 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8UConvertI32x4).base,
            800 /* kI16x8Add */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8Add).base,
            801 /* kI16x8AddSatS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8AddSatS).base,
            817 /* kI16x8AddSatU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8AddSatU).base,
            802 /* kI16x8Sub */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8Sub).base,
            803 /* kI16x8SubSatS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8SubSatS).base,
            818 /* kI16x8SubSatU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8SubSatU).base,
            804 /* kI16x8Mul */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8Mul).base,
            805 /* kI16x8MinS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8MinS).base,
            819 /* kI16x8MinU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8MinU).base,
            806 /* kI16x8MaxS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8MaxS).base,
            820 /* kI16x8MaxU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8MaxU).base,
            825 /* kI16x8RoundingAverageU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8RoundingAverageU).base,
            755 /* kI32x4Add */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I32x4Add).base,
            756 /* kI32x4Sub */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I32x4Sub).base,
            757 /* kI32x4Mul */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I32x4Mul).base,
            758 /* kI32x4MinS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I32x4MinS).base,
            770 /* kI32x4MinU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I32x4MinU).base,
            759 /* kI32x4MaxS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I32x4MaxS).base,
            771 /* kI32x4MaxU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I32x4MaxU).base,
            778 /* kI32x4DotI16x8S */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I32x4DotI16x8S).base,
            733 /* kI64x2Add */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I64x2Add).base,
            734 /* kI64x2Sub */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I64x2Sub).base,
            735 /* kI64x2Mul */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I64x2Mul).base,
            736 /* kI64x2Eq */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I64x2Eq).base,
            737 /* kI64x2Ne */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I64x2Ne).base,
            738 /* kI64x2GtS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I64x2GtS).base,
            739 /* kI64x2GeS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I64x2GeS).base,
            663 /* kF32x4Add */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F32x4Add).base,
            664 /* kF32x4Sub */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F32x4Sub).base,
            665 /* kF32x4Mul */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F32x4Mul).base,
            666 /* kF32x4Div */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F32x4Div).base,
            667 /* kF32x4Min */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F32x4Min).base,
            668 /* kF32x4Max */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F32x4Max).base,
            677 /* kF32x4Pmin */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F32x4Pmin).base,
            678 /* kF32x4Pmax */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F32x4Pmax).base,
            633 /* kF64x2Add */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F64x2Add).base,
            634 /* kF64x2Sub */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F64x2Sub).base,
            635 /* kF64x2Mul */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F64x2Mul).base,
            636 /* kF64x2Div */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F64x2Div).base,
            637 /* kF64x2Min */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F64x2Min).base,
            638 /* kF64x2Max */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F64x2Max).base,
            645 /* kF64x2Pmin */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F64x2Pmin).base,
            646 /* kF64x2Pmax */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F64x2Pmax).base,
            883 /* kF32x4RelaxedMin */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F32x4RelaxedMin).base,
            884 /* kF32x4RelaxedMax */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F32x4RelaxedMax).base,
            885 /* kF64x2RelaxedMin */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F64x2RelaxedMin).base,
            886 /* kF64x2RelaxedMax */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::F64x2RelaxedMax).base,
            891 /* kI16x8RelaxedQ15MulRS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8RelaxedQ15MulRS).base,
            892 /* kI16x8DotI8x16I7x16S */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8DotI8x16I7x16S).base,
            829 /* kI16x8ExtMulLowI8x16S */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8ExtMulLowI8x16S).base,
            830 /* kI16x8ExtMulHighI8x16S */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8ExtMulHighI8x16S).base,
            831 /* kI16x8ExtMulLowI8x16U */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8ExtMulLowI8x16U).base,
            832 /* kI16x8ExtMulHighI8x16U */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I16x8ExtMulHighI8x16U).base,
            781 /* kI32x4ExtMulLowI16x8S */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I32x4ExtMulLowI16x8S).base,
            782 /* kI32x4ExtMulHighI16x8S */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I32x4ExtMulHighI16x8S).base,
            783 /* kI32x4ExtMulLowI16x8U */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I32x4ExtMulLowI16x8U).base,
            784 /* kI32x4ExtMulHighI16x8U */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I32x4ExtMulHighI16x8U).base,
            741 /* kI64x2ExtMulLowI32x4S */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I64x2ExtMulLowI32x4S).base,
            742 /* kI64x2ExtMulHighI32x4S */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I64x2ExtMulHighI32x4S).base,
            743 /* kI64x2ExtMulLowI32x4U */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I64x2ExtMulLowI32x4U).base,
            744 /* kI64x2ExtMulHighI32x4U */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), Simd128BinopOpKind::I64x2ExtMulHighI32x4U).base,
            878 /* kI8x16Swizzle */ => {
                let relaxed = *op_parameter::<bool, OpEqualTo<bool>, OpHash<bool>>(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), if relaxed { Simd128BinopOpKind::I8x16RelaxedSwizzle } else { Simd128BinopOpKind::I8x16Swizzle }).base
            }
            872 /* kS128Not */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::S128Not).base,
            683 /* kF32x4DemoteF64x2Zero */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F32x4DemoteF64x2Zero).base,
            653 /* kF64x2PromoteLowF32x4 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F64x2PromoteLowF32x4).base,
            868 /* kI8x16Abs */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I8x16Abs).base,
            841 /* kI8x16Neg */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I8x16Neg).base,
            867 /* kI8x16Popcnt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I8x16Popcnt).base,
            833 /* kI16x8ExtAddPairwiseI8x16S */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I16x8ExtAddPairwiseI8x16S).base,
            834 /* kI16x8ExtAddPairwiseI8x16U */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I16x8ExtAddPairwiseI8x16U).base,
            785 /* kI32x4ExtAddPairwiseI16x8S */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I32x4ExtAddPairwiseI16x8S).base,
            786 /* kI32x4ExtAddPairwiseI16x8U */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I32x4ExtAddPairwiseI16x8U).base,
            827 /* kI16x8Abs */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I16x8Abs).base,
            796 /* kI16x8Neg */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I16x8Neg).base,
            776 /* kI32x4Abs */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I32x4Abs).base,
            752 /* kI32x4Neg */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I32x4Neg).base,
            724 /* kI64x2Abs */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I64x2Abs).base,
            725 /* kI64x2Neg */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I64x2Neg).base,
            660 /* kF32x4Abs */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F32x4Abs).base,
            661 /* kF32x4Neg */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F32x4Neg).base,
            662 /* kF32x4Sqrt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F32x4Sqrt).base,
            630 /* kF64x2Abs */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F64x2Abs).base,
            631 /* kF64x2Neg */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F64x2Neg).base,
            632 /* kF64x2Sqrt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F64x2Sqrt).base,
            749 /* kI32x4SConvertF32x4 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I32x4SConvertF32x4).base,
            766 /* kI32x4UConvertF32x4 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I32x4UConvertF32x4).base,
            658 /* kF32x4SConvertI32x4 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F32x4SConvertI32x4).base,
            659 /* kF32x4UConvertI32x4 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F32x4UConvertI32x4).base,
            787 /* kI32x4TruncSatF64x2SZero */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I32x4TruncSatF64x2SZero).base,
            788 /* kI32x4TruncSatF64x2UZero */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I32x4TruncSatF64x2UZero).base,
            651 /* kF64x2ConvertLowI32x4S */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F64x2ConvertLowI32x4S).base,
            652 /* kF64x2ConvertLowI32x4U */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F64x2ConvertLowI32x4U).base,
            887 /* kI32x4RelaxedTruncF32x4S */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I32x4RelaxedTruncF32x4S).base,
            888 /* kI32x4RelaxedTruncF32x4U */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I32x4RelaxedTruncF32x4U).base,
            889 /* kI32x4RelaxedTruncF64x2SZero */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I32x4RelaxedTruncF64x2SZero).base,
            890 /* kI32x4RelaxedTruncF64x2UZero */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I32x4RelaxedTruncF64x2UZero).base,
            794 /* kI16x8SConvertI8x16Low */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I16x8SConvertI8x16Low).base,
            795 /* kI16x8SConvertI8x16High */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I16x8SConvertI8x16High).base,
            813 /* kI16x8UConvertI8x16Low */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I16x8UConvertI8x16Low).base,
            814 /* kI16x8UConvertI8x16High */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I16x8UConvertI8x16High).base,
            750 /* kI32x4SConvertI16x8Low */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I32x4SConvertI16x8Low).base,
            751 /* kI32x4SConvertI16x8High */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I32x4SConvertI16x8High).base,
            767 /* kI32x4UConvertI16x8Low */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I32x4UConvertI16x8Low).base,
            768 /* kI32x4UConvertI16x8High */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I32x4UConvertI16x8High).base,
            726 /* kI64x2SConvertI32x4Low */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I64x2SConvertI32x4Low).base,
            727 /* kI64x2SConvertI32x4High */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I64x2SConvertI32x4High).base,
            728 /* kI64x2UConvertI32x4Low */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I64x2UConvertI32x4Low).base,
            729 /* kI64x2UConvertI32x4High */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I64x2UConvertI32x4High).base,
            688 /* kF16x8Abs */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F16x8Abs).base,
            689 /* kF16x8Neg */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F16x8Neg).base,
            690 /* kF16x8Sqrt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F16x8Sqrt).base,
            691 /* kF16x8Ceil */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F16x8Ceil).base,
            692 /* kF16x8Floor */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F16x8Floor).base,
            693 /* kF16x8Trunc */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F16x8Trunc).base,
            694 /* kF16x8NearestInt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F16x8NearestInt).base,
            709 /* kI16x8SConvertF16x8 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I16x8SConvertF16x8).base,
            710 /* kI16x8UConvertF16x8 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::I16x8UConvertF16x8).base,
            711 /* kF16x8SConvertI16x8 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F16x8SConvertI16x8).base,
            712 /* kF16x8UConvertI16x8 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F16x8UConvertI16x8).base,
            713 /* kF16x8DemoteF32x4Zero */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F16x8DemoteF32x4Zero).base,
            714 /* kF16x8DemoteF64x2Zero */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F16x8DemoteF64x2Zero).base,
            715 /* kF32x4PromoteLowF16x8 */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F32x4PromoteLowF16x8).base,
            679 /* kF32x4Ceil */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F32x4Ceil).base,
            680 /* kF32x4Floor */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F32x4Floor).base,
            681 /* kF32x4Trunc */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F32x4Trunc).base,
            682 /* kF32x4NearestInt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F32x4NearestInt).base,
            647 /* kF64x2Ceil */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F64x2Ceil).base,
            648 /* kF64x2Floor */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F64x2Floor).base,
            649 /* kF64x2Trunc */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F64x2Trunc).base,
            650 /* kF64x2NearestInt */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::F64x2NearestInt).base,
            549 /* kSimd128ReverseBytes */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_unary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128UnaryOpKind::Simd128ReverseBytes).base,
            842 /* kI8x16Shl */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_shift(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Self::map::<WordWithBits<32>>(this, Node::input_at(node, 1)), Simd128ShiftOpKind::I8x16Shl).base,
            843 /* kI8x16ShrS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_shift(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Self::map::<WordWithBits<32>>(this, Node::input_at(node, 1)), Simd128ShiftOpKind::I8x16ShrS).base,
            859 /* kI8x16ShrU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_shift(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Self::map::<WordWithBits<32>>(this, Node::input_at(node, 1)), Simd128ShiftOpKind::I8x16ShrU).base,
            797 /* kI16x8Shl */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_shift(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Self::map::<WordWithBits<32>>(this, Node::input_at(node, 1)), Simd128ShiftOpKind::I16x8Shl).base,
            798 /* kI16x8ShrS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_shift(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Self::map::<WordWithBits<32>>(this, Node::input_at(node, 1)), Simd128ShiftOpKind::I16x8ShrS).base,
            815 /* kI16x8ShrU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_shift(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Self::map::<WordWithBits<32>>(this, Node::input_at(node, 1)), Simd128ShiftOpKind::I16x8ShrU).base,
            753 /* kI32x4Shl */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_shift(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Self::map::<WordWithBits<32>>(this, Node::input_at(node, 1)), Simd128ShiftOpKind::I32x4Shl).base,
            754 /* kI32x4ShrS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_shift(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Self::map::<WordWithBits<32>>(this, Node::input_at(node, 1)), Simd128ShiftOpKind::I32x4ShrS).base,
            769 /* kI32x4ShrU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_shift(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Self::map::<WordWithBits<32>>(this, Node::input_at(node, 1)), Simd128ShiftOpKind::I32x4ShrU).base,
            731 /* kI64x2Shl */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_shift(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Self::map::<WordWithBits<32>>(this, Node::input_at(node, 1)), Simd128ShiftOpKind::I64x2Shl).base,
            732 /* kI64x2ShrS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_shift(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Self::map::<WordWithBits<32>>(this, Node::input_at(node, 1)), Simd128ShiftOpKind::I64x2ShrS).base,
            740 /* kI64x2ShrU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_shift(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Self::map::<WordWithBits<32>>(this, Node::input_at(node, 1)), Simd128ShiftOpKind::I64x2ShrU).base,
            905 /* kV128AnyTrue */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_test(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128TestOpKind::V128AnyTrue).base,
            909 /* kI8x16AllTrue */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_test(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128TestOpKind::I8x16AllTrue).base,
            869 /* kI8x16BitMask */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_test(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128TestOpKind::I8x16BitMask).base,
            908 /* kI16x8AllTrue */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_test(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128TestOpKind::I16x8AllTrue).base,
            828 /* kI16x8BitMask */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_test(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128TestOpKind::I16x8BitMask).base,
            907 /* kI32x4AllTrue */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_test(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128TestOpKind::I32x4AllTrue).base,
            777 /* kI32x4BitMask */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_test(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128TestOpKind::I32x4BitMask).base,
            906 /* kI64x2AllTrue */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_test(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128TestOpKind::I64x2AllTrue).base,
            730 /* kI64x2BitMask */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_test(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128TestOpKind::I64x2BitMask).base,
            835 /* kI8x16Splat */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_splat(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<Any>(this, Node::input_at(node, 0)), Simd128SplatOpKind::I8x16).base,
            789 /* kI16x8Splat */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_splat(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<Any>(this, Node::input_at(node, 0)), Simd128SplatOpKind::I16x8).base,
            745 /* kI32x4Splat */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_splat(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<Any>(this, Node::input_at(node, 0)), Simd128SplatOpKind::I32x4).base,
            718 /* kI64x2Splat */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_splat(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<Any>(this, Node::input_at(node, 0)), Simd128SplatOpKind::I64x2).base,
            654 /* kF32x4Splat */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_splat(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<Any>(this, Node::input_at(node, 0)), Simd128SplatOpKind::F32x4).base,
            626 /* kF64x2Splat */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_splat(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<Any>(this, Node::input_at(node, 0)), Simd128SplatOpKind::F64x2).base,
            684 /* kF16x8Splat */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_splat(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<Any>(this, Node::input_at(node, 0)), Simd128SplatOpKind::F16x8).base,
            876 /* kS128Select */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_ternary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), Simd128TernaryOpKind::S128Select).base,
            879 /* kI8x16RelaxedLaneSelect */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_ternary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), Simd128TernaryOpKind::I8x16RelaxedLaneSelect).base,
            880 /* kI16x8RelaxedLaneSelect */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_ternary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), Simd128TernaryOpKind::I16x8RelaxedLaneSelect).base,
            881 /* kI32x4RelaxedLaneSelect */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_ternary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), Simd128TernaryOpKind::I32x4RelaxedLaneSelect).base,
            882 /* kI64x2RelaxedLaneSelect */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_ternary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), Simd128TernaryOpKind::I64x2RelaxedLaneSelect).base,
            675 /* kF32x4Qfma */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_ternary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), Simd128TernaryOpKind::F32x4Qfma).base,
            676 /* kF32x4Qfms */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_ternary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), Simd128TernaryOpKind::F32x4Qfms).base,
            643 /* kF64x2Qfma */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_ternary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), Simd128TernaryOpKind::F64x2Qfma).base,
            644 /* kF64x2Qfms */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_ternary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), Simd128TernaryOpKind::F64x2Qfms).base,
            893 /* kI32x4DotI8x16I7x16AddS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_ternary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), Simd128TernaryOpKind::I32x4DotI8x16I7x16AddS).base,
            716 /* kF16x8Qfma */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_ternary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), Simd128TernaryOpKind::F16x8Qfma).base,
            717 /* kF16x8Qfms */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_ternary(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 1))), V::<WordWithBits<128>>::from_op_index(Self::map_2(this, Node::input_at(node, 2))), Simd128TernaryOpKind::F16x8Qfms).base,
            837 /* kI8x16ExtractLaneS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_extract_lane(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128ExtractLaneOpKind::I8x16S, *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8).base,
            836 /* kI8x16ExtractLaneU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_extract_lane(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128ExtractLaneOpKind::I8x16U, *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8).base,
            791 /* kI16x8ExtractLaneS */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_extract_lane(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128ExtractLaneOpKind::I16x8S, *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8).base,
            790 /* kI16x8ExtractLaneU */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_extract_lane(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128ExtractLaneOpKind::I16x8U, *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8).base,
            746 /* kI32x4ExtractLane */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_extract_lane(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128ExtractLaneOpKind::I32x4, *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8).base,
            720 /* kI64x2ExtractLane */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_extract_lane(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128ExtractLaneOpKind::I64x2, *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8).base,
            655 /* kF32x4ExtractLane */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_extract_lane(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128ExtractLaneOpKind::F32x4, *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8).base,
            627 /* kF64x2ExtractLane */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_extract_lane(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Simd128ExtractLaneOpKind::F64x2, *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8).base,
            838 /* kI8x16ReplaceLane */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_replace_lane(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Self::map::<Any>(this, Node::input_at(node, 1)), Simd128ReplaceLaneOpKind::I8x16, *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8).base,
            792 /* kI16x8ReplaceLane */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_replace_lane(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Self::map::<Any>(this, Node::input_at(node, 1)), Simd128ReplaceLaneOpKind::I16x8, *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8).base,
            747 /* kI32x4ReplaceLane */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_replace_lane(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Self::map::<Any>(this, Node::input_at(node, 1)), Simd128ReplaceLaneOpKind::I32x4, *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8).base,
            721 /* kI64x2ReplaceLane */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_replace_lane(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Self::map::<Any>(this, Node::input_at(node, 1)), Simd128ReplaceLaneOpKind::I64x2, *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8).base,
            656 /* kF32x4ReplaceLane */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_replace_lane(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Self::map::<Any>(this, Node::input_at(node, 1)), Simd128ReplaceLaneOpKind::F32x4, *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8).base,
            628 /* kF64x2ReplaceLane */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::simd128_replace_lane(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map::<WordWithBits<128>>(this, Node::input_at(node, 0)), Self::map::<Any>(this, Node::input_at(node, 1)), Simd128ReplaceLaneOpKind::F64x2, *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8).base,
            602 /* kLoadStackPointer */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::load_stack_pointer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>),
            603 /* kSetStackPointer */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::set_stack_pointer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<WordWithBits<64>>::from_op_index(Self::map_2(this, Node::input_at(node, 0))));
                OpIndex::invalid()
            }
            1033 /* kJSStackCheck */ => {
                let mut kind = JSStackCheckOpKind::FunctionEntry;
                match *op_parameter::<StackCheckKind, OpEqualTo<StackCheckKind>, OpHash<StackCheckKind>>(Node::op(node)) {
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
                let context = V::<Context>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                let frame_state = Self::map::<LazyFrameState>(this, Node::input_at(node, 1));
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::js_stack_check(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, context, OptionalV::<LazyFrameState>::from_v(frame_state), kind);
                if NodeProperties::is_exceptional_call(node, std::ptr::null_mut::<*mut Node>()) {
                    // js_stack_check in Turbofan have control projections (even though they
                    // can't throw, but I think that this is just to have uniform handling
                    // with other JS nodes).
                    AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::goto(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, Self::map_basic_block(this, BasicBlock::successor_at(block, 0)));
                }
                OpIndex::invalid()
            }
            608 /* kInt32PairAdd */ | 609 /* kInt32PairSub */ | 610 /* kInt32PairMul */ | 611 /* kWord32PairShl */ | 613 /* kWord32PairSar */ | 612 /* kWord32PairShr */ => {
                let left_low = V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 0)));
                let left_high = V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 1)));
                let right_low = V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 2)));
                let right_high = V::<WordWithBits<32>>::from_op_index(Self::map_2(this, Node::input_at(node, 3)));
                let mut kind = Word32PairBinopOpKind::Add;
                match Node::opcode(node) {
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
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_pair_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, left_low, left_high, right_low, right_high, kind).base
            }
            391 /* kGetContinuationPreservedEmbedderData */ => AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::get_continuation_preserved_embedder_data(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>).base,
            392 /* kSetContinuationPreservedEmbedderData */ => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::set_continuation_preserved_embedder_data(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<Object>::from_op_index(Self::map_2(this, Node::input_at(node, 0))));
                OpIndex::invalid()
            }
            _ => {
                print_str(print_operator(print_str(cerr.p(), c"unsupported node type: ".as_ptr()), Node::op(node)), c"\n".as_ptr());
                Node::print_with_os(node, cerr.p(), 1);
                unimplemented!()
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuilderProcessClosure {
    pub this_: *mut GraphBuilder,
}

impl GraphBuilderProcessClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        value: SnapshotTableKeyVariableData,
        int64_rep: Int64Representation,
        return_type: CTypeInfoType,
        result: V<Object>,
    ) {
        match return_type {
            c_type_info_type::VOID => {
                VariableReducer::<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>::set_variable::<AssemblerSimplifiedOptimizationReducer>(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>, value, AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::undefined_constant_2(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>).base);
                return;
            }
            c_type_info_type::BOOL => {
                // Check that the return value is actually a boolean.
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_end_if_simplified_optimization_reducer(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_bind_if(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word32_bitwise_or(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::tagged_equal(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapObject>::from_v_object(result), V::<UnionHeapObject>::from_v_true(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::true_constant(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>)))), ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::tagged_equal(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapObject>::from_v_object(result), V::<UnionHeapObject>::from_v_false(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::false_constant(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>))))), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            VariableReducer::<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>::set_variable::<AssemblerSimplifiedOptimizationReducer>(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>, value, AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_v_boolean(V::<Boolean>::cast::<Object>(result)), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Bit, ConvertJSPrimitiveToUntaggedOpInputAssumptions::Boolean).base);
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_bind_else(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::runtime_abort(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, AbortReason::FastCallFallbackInvalid);
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_finish_if_block_simplified_optimization_reducer(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                return;
            }
            c_type_info_type::INT32 => {
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_end_if_simplified_optimization_reducer(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_bind_if(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is_number(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, result), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            VariableReducer::<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>::set_variable::<AssemblerSimplifiedOptimizationReducer>(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>, value, AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_v_number(VNumber::cast::<Object>(result)), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int32, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball).base);
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_bind_else(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::runtime_abort(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, AbortReason::FastCallFallbackInvalid);
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_finish_if_block_simplified_optimization_reducer(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                return;
            }
            c_type_info_type::UINT32 => {
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_end_if_simplified_optimization_reducer(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_bind_if(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is_number(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, result), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            VariableReducer::<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>::set_variable::<AssemblerSimplifiedOptimizationReducer>(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>, value, AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::convert_js_primitive_to_untagged(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_v_number(VNumber::cast::<Object>(result)), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Uint32, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball).base);
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_bind_else(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::runtime_abort(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, AbortReason::FastCallFallbackInvalid);
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_finish_if_block_simplified_optimization_reducer(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                return;
            }
            c_type_info_type::INT64 => {
                if matches!(int64_rep, Int64Representation::BigInt) {
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_end_if_simplified_optimization_reducer(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_bind_if(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is_bigint(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, result), BranchHint::True), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                VariableReducer::<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>::set_variable::<AssemblerSimplifiedOptimizationReducer>(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>, value, AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_js_primitive_to_untagged(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_v_bigint(V::<BigInt>::cast::<Object>(result)), TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int64, TruncateJSPrimitiveToUntaggedOpInputAssumptions::BigInt).base);
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_bind_else(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::runtime_abort(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, AbortReason::FastCallFallbackInvalid);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_finish_if_block_simplified_optimization_reducer(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                } else {
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_end_if_simplified_optimization_reducer(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_bind_if(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is_number(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, result), BranchHint::True), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                let tuple = AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                >::try_truncate_float64_to_int64(
                                    &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                        >,
                                    V::<FloatWithBits<64>>::cast::<
                                        UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>,
                                    >(AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                    >::convert_js_primitive_to_untagged(
                                        &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                            >,
                                        V::<UnionHeapNumberBigInt_2>::from_v_number(VNumber::cast::<Object>(result)),
                                        ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64,
                                        ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                                    )),
                                );
                                {
                                    let mut state = rt::room!(
                                        ControlFlowHelperIfState<
                                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                        >
                                    );
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterface::<
                                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                            >::control_flow_helper_end_if_simplified_optimization_reducer(
                                                &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                                    as *mut AssemblerOpInterface<
                                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                    >,
                                                &raw mut state,
                                            );
                                        } else if iteration == 0 && {
                                            bound = AssemblerOpInterface::<
                                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                            >::control_flow_helper_bind_if(
                                                &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                                    as *mut AssemblerOpInterface<
                                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                    >,
                                                ConditionWithHint::new(
                                                    AssemblerOpInterface::<
                                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                    >::word32_equal(
                                                        &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                                            as *mut AssemblerOpInterface<
                                                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                            >,
                                                        ConstOrVWord32::from_v(AssemblerOpInterface::<
                                                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                        >::projection::<TupleWord64Word32, 1>(
                                                            &raw mut (*GraphBuilder::asm((*this).this_))
                                                                .base_reducer_stack
                                                                as *mut AssemblerOpInterface<
                                                                    ReducerBase<
                                                                        GraphEmitterSimplifiedOptimizationReducer,
                                                                    >,
                                                                >,
                                                            tuple,
                                                        )),
                                                        ConstOrVWord32::new(TryChangeOp::SUCCESS_VALUE),
                                                    ),
                                                    BranchHint::None,
                                                ),
                                                &raw mut state,
                                            ) as i32;
                                            bound
                                        } != 0
                                        {
                                            VariableReducer::<
                                                EmitProjectionReducer<
                                                    ValueNumberingReducerSimplifiedOptimizationReducer,
                                                >,
                                            >::set_variable::<AssemblerSimplifiedOptimizationReducer>(
                                                &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                                    as *mut VariableReducer<
                                                        EmitProjectionReducer<
                                                            ValueNumberingReducerSimplifiedOptimizationReducer,
                                                        >,
                                                    >,
                                                value,
                                                AssemblerOpInterface::<
                                                    ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                >::change_int64_to_float64(
                                                    &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                                        as *mut AssemblerOpInterface<
                                                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                        >,
                                                    ConstOrVWord64::from_v(AssemblerOpInterface::<
                                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                    >::projection_word_with_bits::<
                                                        TupleWord64Word32,
                                                        0,
                                                    >(
                                                        &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                                            as *mut AssemblerOpInterface<
                                                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                            >,
                                                        tuple,
                                                    )),
                                                )
                                                .base,
                                            );
                                        } else if iteration == 1 && {
                                            bound = AssemblerOpInterface::<
                                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                            >::control_flow_helper_bind_else(
                                                &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                                    as *mut AssemblerOpInterface<
                                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                    >,
                                                &raw mut state,
                                            ) as i32;
                                            bound
                                        } != 0
                                        {
                                            AssemblerOpInterface::<
                                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                            >::runtime_abort(
                                                &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                                    as *mut AssemblerOpInterface<
                                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                    >,
                                                AbortReason::FastCallFallbackInvalid,
                                            );
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterface::<
                                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                            >::control_flow_helper_finish_if_block_simplified_optimization_reducer(
                                                &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                                    as *mut AssemblerOpInterface<
                                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                    >,
                                                &raw mut state,
                                            );
                                        }
                                        bound = false as i32;
                                        iteration += 1;
                                    }
                                }
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_bind_else(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::runtime_abort(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, AbortReason::FastCallFallbackInvalid);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_finish_if_block_simplified_optimization_reducer(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                return;
            }
            c_type_info_type::UINT64 => {
                if matches!(int64_rep, Int64Representation::BigInt) {
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_end_if_simplified_optimization_reducer(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_bind_if(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is_bigint(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, result), BranchHint::True), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                // Truncation from BigInt to int64 and uint64 is the
                                // same.
                                VariableReducer::<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>::set_variable::<AssemblerSimplifiedOptimizationReducer>(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>, value, AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_js_primitive_to_untagged(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, V::<UnionHeapNumberBigInt_2>::from_v_bigint(V::<BigInt>::cast::<Object>(result)), TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int64, TruncateJSPrimitiveToUntaggedOpInputAssumptions::BigInt).base);
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_bind_else(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::runtime_abort(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, AbortReason::FastCallFallbackInvalid);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_finish_if_block_simplified_optimization_reducer(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                } else {
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_end_if_simplified_optimization_reducer(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_bind_if(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is_number(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, result), BranchHint::True), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                let tuple = AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                >::try_truncate_float64_to_uint64(
                                    &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                        >,
                                    V::<FloatWithBits<64>>::cast::<
                                        UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>,
                                    >(AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                    >::convert_js_primitive_to_untagged(
                                        &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                            >,
                                        V::<UnionHeapNumberBigInt_2>::from_v_number(VNumber::cast::<Object>(result)),
                                        ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64,
                                        ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                                    )),
                                );
                                {
                                    let mut state = rt::room!(
                                        ControlFlowHelperIfState<
                                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                        >
                                    );
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterface::<
                                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                            >::control_flow_helper_end_if_simplified_optimization_reducer(
                                                &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                                    as *mut AssemblerOpInterface<
                                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                    >,
                                                &raw mut state,
                                            );
                                        } else if iteration == 0 && {
                                            bound = AssemblerOpInterface::<
                                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                            >::control_flow_helper_bind_if(
                                                &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                                    as *mut AssemblerOpInterface<
                                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                    >,
                                                ConditionWithHint::new(
                                                    AssemblerOpInterface::<
                                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                    >::word32_equal(
                                                        &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                                            as *mut AssemblerOpInterface<
                                                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                            >,
                                                        ConstOrVWord32::from_v(AssemblerOpInterface::<
                                                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                        >::projection::<TupleWord64Word32, 1>(
                                                            &raw mut (*GraphBuilder::asm((*this).this_))
                                                                .base_reducer_stack
                                                                as *mut AssemblerOpInterface<
                                                                    ReducerBase<
                                                                        GraphEmitterSimplifiedOptimizationReducer,
                                                                    >,
                                                                >,
                                                            tuple,
                                                        )),
                                                        ConstOrVWord32::new(TryChangeOp::SUCCESS_VALUE),
                                                    ),
                                                    BranchHint::None,
                                                ),
                                                &raw mut state,
                                            ) as i32;
                                            bound
                                        } != 0
                                        {
                                            VariableReducer::<
                                                EmitProjectionReducer<
                                                    ValueNumberingReducerSimplifiedOptimizationReducer,
                                                >,
                                            >::set_variable::<AssemblerSimplifiedOptimizationReducer>(
                                                &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                                    as *mut VariableReducer<
                                                        EmitProjectionReducer<
                                                            ValueNumberingReducerSimplifiedOptimizationReducer,
                                                        >,
                                                    >,
                                                value,
                                                AssemblerOpInterface::<
                                                    ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                >::change_uint64_to_float64(
                                                    &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                                        as *mut AssemblerOpInterface<
                                                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                        >,
                                                    ConstOrVWord64::from_v(AssemblerOpInterface::<
                                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                    >::projection_word_with_bits::<
                                                        TupleWord64Word32,
                                                        0,
                                                    >(
                                                        &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                                            as *mut AssemblerOpInterface<
                                                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                            >,
                                                        tuple,
                                                    )),
                                                )
                                                .base,
                                            );
                                        } else if iteration == 1 && {
                                            bound = AssemblerOpInterface::<
                                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                            >::control_flow_helper_bind_else(
                                                &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                                    as *mut AssemblerOpInterface<
                                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                    >,
                                                &raw mut state,
                                            ) as i32;
                                            bound
                                        } != 0
                                        {
                                            AssemblerOpInterface::<
                                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                            >::runtime_abort(
                                                &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                                    as *mut AssemblerOpInterface<
                                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                    >,
                                                AbortReason::FastCallFallbackInvalid,
                                            );
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterface::<
                                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                            >::control_flow_helper_finish_if_block_simplified_optimization_reducer(
                                                &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                                    as *mut AssemblerOpInterface<
                                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                                    >,
                                                &raw mut state,
                                            );
                                        }
                                        bound = false as i32;
                                        iteration += 1;
                                    }
                                }
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_bind_else(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::runtime_abort(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, AbortReason::FastCallFallbackInvalid);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_finish_if_block_simplified_optimization_reducer(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                }
                return;
            }
            c_type_info_type::FLOAT32 | c_type_info_type::FLOAT64 => {
                {
                    let mut state =
                        rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_end_if_simplified_optimization_reducer(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_bind_if(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::object_is_number(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, result), BranchHint::True), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let f = V::<FloatWithBits<64>>::cast::<
                                UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>,
                            >(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                            >::convert_js_primitive_to_untagged(
                                &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                    >,
                                V::<UnionHeapNumberBigInt_2>::from_v_number(VNumber::cast::<Object>(result)),
                                ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64,
                                ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                            ));
                            if return_type == c_type_info_type::FLOAT32 {
                                VariableReducer::<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>::set_variable::<AssemblerSimplifiedOptimizationReducer>(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>, value, AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::truncate_float64_to_float32(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, ConstOrVFloat64::from_v(f)).base);
                            } else {
                                VariableReducer::<
                                    EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                                >::set_variable::<AssemblerSimplifiedOptimizationReducer>(
                                    &raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack
                                        as *mut VariableReducer<
                                            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                                        >,
                                    value,
                                    f.base,
                                );
                            }
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_bind_else(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::runtime_abort(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, AbortReason::FastCallFallbackInvalid);
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::control_flow_helper_finish_if_block_simplified_optimization_reducer(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, &raw mut state);
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                return;
            }
            c_type_info_type::POINTER => {
                VariableReducer::<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>::set_variable::<AssemblerSimplifiedOptimizationReducer>(&raw mut (*GraphBuilder::asm((*this).this_)).base_reducer_stack as *mut VariableReducer<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>, value, result.base);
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
    }
}

pub unsafe fn build_graph(
    data: *mut PipelineData,
    schedule: *mut Schedule,
    phase_zone: *mut Zone,
    linkage: *mut Linkage,
) -> optional<BailoutReason> {
    rt::object!(builder = GraphBuilder::construct(data, phase_zone, schedule, linkage));
    GraphBuilder::run(builder)
}
