// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/graph-builder.cc

use crate::imports::cerr;
use crate::include::v8_fast_api_calls::{CFunctionInfo, CTypeInfoType, Int64Representation, c_type_info_type};
use crate::include::v8_internal::{BOUNDED_SIZE_SHIFT, HEAP_OBJECT_TAG, is64};
use crate::include::v8_maybe::New;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrArray_2, allocator};
use crate::lib::numeric::iota;
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseAssemblerSimplifiedOptimizationReducer, OptionalUnparkedScope, eq_x, optional, optional_2,
};
use crate::lib::ostream::print_str;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{tuple, tuple_2_2};
use crate::src::base::container_utils::all_equal_node_uses;
use crate::src::base::flags::bitand_4;
use crate::src::base::iterator::iterator_range;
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
use crate::src::compiler::node_matchers::{HeapObjectMatcher, ValueMatcher};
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
use crate::src::compiler::turboshaft::{index, operations, representations, types};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer, AssemblerSimplifiedOptimizationReducer,
    CatchScopeImpl, ConditionWithHint, ControlFlowHelperIfStateSimplifiedOptimizationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{CheckTurbofanTypeArguments, TypeofArguments};
use crate::src::compiler::turboshaft::call_descriptors_util::NoArguments;
use crate::src::compiler::turboshaft::deopt_data::FrameStateDataBuilder;
use crate::src::compiler::turboshaft::explicit_truncation_reducer::ExplicitTruncationReducer;
use crate::src::compiler::turboshaft::graph::{Block, Graph, OpIndexIterator};
use crate::src::compiler::turboshaft::index::{
    Any, AnyFrameState, AnyOrNone, CallTarget, ConstOrV, EagerFrameState, Float32, LazyFrameState, OpIndex,
    OptionalOpIndex, OptionalV, Simd128, Tuple, Untagged, V, Word, Word32, Word64,
};
use crate::src::compiler::turboshaft::operations::{
    AtomicRMWOpBinOp, BigIntBinopOpKind, ChangeOrDeoptOpKind, ConstantOp, ConvertJSPrimitiveToUntaggedOp,
    ConvertJSPrimitiveToUntaggedOpInputAssumptions, ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
    ConvertOpKind, ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    ConvertWordToSmiOrDeoptOpInputInterpretation, DoubleArrayMinMaxOpKind, FastApiCallOp, JSStackCheckOpKind, LoadOp,
    LoadOpKind, NewArrayOpKind, NumericKind, OP_MASK_T_MASK_1095216660735, OP_MASK_T_VALUE_4294967378,
    ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, OpMaskT, Operation, OperationT, PendingLoopPhiOp,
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
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducer;
use crate::src::compiler::turboshaft::snapshot_table::Variable;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapterExplicitTruncationReducer;
use crate::src::compiler::turboshaft::utils::{any_of, eq};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::logging::{
    cmp_eq_impl_input_assumptions, cmp_eq_impl_register_representation, cmp_eq_impl_untagged_kind,
};
use crate::src::copies::base::small_vector::{INLINE_SIZE_16, INLINE_SIZE_4};
use crate::src::copies::lib::algorithm::sort_with_comp_i32;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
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
use crate::src::objects::oddball::{Boolean, False, True, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{TaggedObject, TaggedSmi};
use crate::src::objects::turbofan_types::TurbofanType;
use crate::src::objects::union::{JSPrimitive, MaybeObject, Number, Union, UnionBooleanSmi};
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{BasicBlockVector, NodeVector, ZoneVector};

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
    pub catch_scope: optional_2<
        CatchScopeImpl<AssemblerSimplifiedOptimizationReducer>,
        OptionalMoveBaseAssemblerSimplifiedOptimizationReducer,
    >,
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
        (*this).catch_scope = optional_2::<
            CatchScopeImpl<AssemblerSimplifiedOptimizationReducer>,
            OptionalMoveBaseAssemblerSimplifiedOptimizationReducer,
        >::new();
        if is_final_control {
            let mut catch_block = GraphBuilder::map_basic_block(builder, BasicBlock::successor_at(block, 1));
            optional_2::<
                CatchScopeImpl<AssemblerSimplifiedOptimizationReducer>,
                OptionalMoveBaseAssemblerSimplifiedOptimizationReducer,
            >::emplace_assembler::<*mut Block>(
                &raw mut (*this).catch_scope,
                &raw mut (*builder).assembler,
                &raw mut catch_block,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).is_final_control {
            AssemblerOpInterfaceSimplifiedOptimizationReducer::goto_variable_reducer(
                &raw mut (*(*this).builder).assembler.base_reducer_stack.base.base.base.base.base.base.base.base,
                GraphBuilder::map_basic_block((*this).builder, BasicBlock::successor_at((*this).block, 0)),
            );
        }
        optional_2::<
            CatchScopeImpl<AssemblerSimplifiedOptimizationReducer>,
            OptionalMoveBaseAssemblerSimplifiedOptimizationReducer,
        >::destroy(&raw mut (*this).catch_scope);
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
    pub unsafe fn map_as<T: Copy>(this: *mut Self, old_node: *mut Node) -> V<T> {
        let result = V::<T>::cast_op_index(NodeAuxData::<OpIndex>::get(&raw const (*this).op_mapping, old_node));
        result
    }

    #[inline]
    pub unsafe fn map(this: *mut Self, old_node: *mut Node) -> OpIndex {
        let result = NodeAuxData::<OpIndex>::get(&raw const (*this).op_mapping, old_node);
        result
    }

    #[inline]
    pub unsafe fn map_basic_block(this: *mut Self, block: *mut BasicBlock) -> *mut Block {
        let result = (*ZoneVector::<GraphBuilderBlockData>::index_mut(
            &raw mut (*this).block_mapping,
            BasicBlock::rpo_number(block) as usize,
        ))
        .block;
        result
    }

    #[inline]
    pub unsafe fn fix_loop_phis(this: *mut Self, loop_: *mut BasicBlock) {
        let range = BasicBlock::nodes(loop_);
        for node in rt::values(NodeVector::begin_mut(range), NodeVector::end_mut(range)) {
            if !matches!(Node::opcode(node), IrOpcodeValue::Phi) {
                continue;
            }
            let phi_index = Self::map(this, node);
            let pending_phi = Operation::cast_mut::<PendingLoopPhiOp>(Graph::get_mut(
                AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)),
                phi_index,
            ));
            Graph::replace::<RegisterRepresentation>(
                AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)),
                phi_index,
                vector_of_initializer_list::<OpIndex>(initializer_list::of(&[
                    PendingLoopPhiOp::first(pending_phi),
                    Self::map(this, Node::input_at(node, 1)),
                ])),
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
                    *ZoneVector::<MachineType>::index((*info).machine_types(), i as usize),
                );
            }
        } else if matches!(Node::opcode(input), IrOpcodeValue::ArgumentsElementsState) {
            FrameStateDataBuilder::add_arguments_elements(builder, arguments_state_type_of(Node::op(input)));
        } else if matches!(Node::opcode(input), IrOpcodeValue::ArgumentsLengthState) {
            FrameStateDataBuilder::add_arguments_length(builder);
        } else {
            FrameStateDataBuilder::add_input(builder, type_, Self::map(this, input));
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
                V::<AnyFrameState>::from_op_index(Self::map(this, frame_state.outer_frame_state())),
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
        let loop_node = *BasicBlock::front_mut(loop_header_block);
        *op_parameter::<FeedbackSource, OpEqualTo<FeedbackSource>, OpHash<FeedbackSource>>(Node::op(loop_node))
    }
}

impl rt::Destroy for GraphBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphBuilder) { GraphBuilder::destroy(this) }
}

rt::forward!(GraphBuilderBlockData as New: new() -> Self = Self::new);

impl GraphBuilder {
    pub unsafe fn run(this: *mut Self) -> optional<BailoutReason> {
        let range = Schedule::rpo_order_mut((*this).schedule);
        for block in rt::values(BasicBlockVector::begin_mut(range), BasicBlockVector::end_mut(range)) {
            (*ZoneVector::<GraphBuilderBlockData>::index_mut(
                &raw mut (*this).block_mapping,
                BasicBlock::rpo_number(block) as usize,
            ))
            .block = if BasicBlock::is_loop_header(block) {
                AssemblerSimplifiedOptimizationReducer::new_loop_header(Self::asm(this))
            } else {
                AssemblerSimplifiedOptimizationReducer::new_block(Self::asm(this))
            };
        }
        let range_2 = Schedule::rpo_order_mut((*this).schedule);
        for block in rt::values(BasicBlockVector::begin_mut(range_2), BasicBlockVector::end_mut(range_2)) {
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
            let predecessors = BasicBlock::predecessors_mut(block) as *const BasicBlockVector;
            rt::object!(SmallVector<i32, 16>, predecessor_permutation = <SmallVector<i32, 16>>::construct_with_size::<{ INLINE_SIZE_16 }>(BasicBlockVector::size(predecessors), rt::zeroed!(allocator<i32>)));
            iota(
                <SmallVector<i32, 16>>::begin_mut(predecessor_permutation),
                <SmallVector<i32, 16>>::end_mut(predecessor_permutation),
                0,
            );
            sort_with_comp_i32(
                <SmallVector<i32, 16>>::begin_mut(predecessor_permutation),
                <SmallVector<i32, 16>>::end_mut(predecessor_permutation),
                move |i: usize, j: usize| {
                    BasicBlock::rpo_number(*BasicBlockVector::index(predecessors, i))
                        < BasicBlock::rpo_number(*BasicBlockVector::index(predecessors, j))
                },
            );
            // Skip loop back-edge predecessors (their final_frame_state hasn't been
            // computed yet at header-visit time) and predecessors that did not emit
            // control edges (unreachable or terminated early).
            let mut dominating_frame_state = V::<EagerFrameState>::invalid();
            let mut first_fs = true;
            for pred in rt::values(BasicBlockVector::begin(predecessors), BasicBlockVector::end(predecessors)) {
                if BasicBlock::rpo_number(pred) >= BasicBlock::rpo_number(block) {
                    // Skipping loop backedge.
                    continue;
                }
                let pred_data = ZoneVector::<GraphBuilderBlockData>::index_mut(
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
            for node in rt::values(NodeVector::begin_mut(range_3), NodeVector::end_mut(range_3)) {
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
                            AssemblerOpInterfaceSimplifiedOptimizationReducer::prepare_for_loop(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                dominating_frame_state,
                                feedback,
                            );
                        }
                    }
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::goto_variable_reducer(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        destination,
                    );
                    if Block::is_bound(destination) {
                        Self::fix_loop_phis(this, BasicBlock::successor_at(block, 0));
                    }
                    (*ZoneVector::<GraphBuilderBlockData>::index_mut(
                        &raw mut (*this).block_mapping,
                        BasicBlock::rpo_number(block) as usize,
                    ))
                    .has_emitted_control = true;
                }
                BasicBlockControl::Branch | BasicBlockControl::Switch | BasicBlockControl::Call => {
                    (*ZoneVector::<GraphBuilderBlockData>::index_mut(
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
            (*ZoneVector::<GraphBuilderBlockData>::index_mut(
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
                let origin = (*GrowingOpIndexSidetable::<OpIndex>::index_mut(
                    Graph::operation_origins(AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this))),
                    index,
                ))
                .decode_external_id();
                *GrowingOpIndexSidetable::<SourcePosition>::index_mut(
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
                let origin = *GrowingOpIndexSidetable::<OpIndex>::index_mut(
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

    pub unsafe fn turn_tagged_signed_input_into_smi(
        this: *mut Self,
        mut value: OpIndex,
        mut rep: MemoryRepresentation,
        mut write_barrier: WriteBarrierKind,
    ) -> tuple<OpIndex, MemoryRepresentation, WriteBarrierKind> {
        if eq::<MemoryRepresentationEnum>(
            rep.value(),
            any_of::<tuple_2_2<*const MemoryRepresentationEnum, *const MemoryRepresentationEnum>>::new(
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
                        AssemblerOpInterfaceSimplifiedOptimizationReducer::smi_constant_explicit_truncation_reducer(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            TaggedSmi::with_ptr(ConstantOp::signed_integral(value_cst) as usize),
                        )
                        .base;
                    rep = MemoryRepresentation::tagged_signed();
                    write_barrier = WriteBarrierKind::NoWriteBarrier;
                }
            }
        }
        tuple::with_3_u(value, rep, write_barrier)
    }

    #[cfg(not(feature = "libv8.so"))]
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
                *dominating_frame_state =
                    Self::map_as::<EagerFrameState>(this, NodeProperties::get_frame_state_input(node));
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::IfException) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::catch_block_begin_simplified_optimization_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                )
                .base
            }
            Some(IrOpcodeValue::IfSuccess) => OpIndex::invalid(),
            Some(IrOpcodeValue::Parameter) => {
                let info = parameter_info_of(op);
                let mut rep = RegisterRepresentation::from_machine_representation(
                    Linkage::get_parameter_type((*this).linkage, parameter_index_of(Node::op(node))).representation(),
                );
                AssemblerOpInterfaceSimplifiedOptimizationReducer::parameter_register_representation::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), (*info).index(), rep, (*info).debug_name()
                )
            }
            Some(IrOpcodeValue::OsrValue) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::osr_value::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), osr_value_index_of(op))
                .base
            }
            Some(IrOpcodeValue::Phi) => {
                let input_count = Operator::value_input_count(op);
                let mut rep = RegisterRepresentation::from_machine_representation(phi_representation_of(op));
                if Block::is_loop(AssemblerSimplifiedOptimizationReducer::current_block(Self::asm(this))) {
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::pending_loop_phi_op_index::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Self::map(this, Node::input_at(node, 0)),
                        rep,
                    )
                } else {
                    rt::object!(SmallVector<OpIndex, 16>, inputs = <SmallVector<OpIndex, 16>>::construct::<{ INLINE_SIZE_16 }>());
                    for i in 0..input_count {
                        // If this predecessor was unreachable or terminated early (even
                        // after being split into multiple Turboshaft blocks), it never
                        // emitted an edge to this merge block, so skip its Phi input.
                        let pred = BasicBlock::predecessor_at(
                            block,
                            *<SmallVector<i32, 16>>::index(predecessor_permutation, i as usize) as usize,
                        );
                        if !(*ZoneVector::<GraphBuilderBlockData>::index_mut(
                            &raw mut (*this).block_mapping,
                            BasicBlock::rpo_number(pred) as usize,
                        ))
                        .has_emitted_control
                        {
                            continue;
                        }
                        <SmallVector<OpIndex, 16>>::push_back(
                            inputs,
                            Self::map(
                                this,
                                Node::input_at(
                                    node,
                                    *<SmallVector<i32, 16>>::index(predecessor_permutation, i as usize),
                                ),
                            ),
                        );
                    }
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::phi_op_index_explicit_truncation_reducer(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        vector_of::<SmallVector<OpIndex, 16>, OpIndex>(inputs).to_op_index_vector(),
                        rep,
                    )
                }
            }
            Some(IrOpcodeValue::Int64Constant) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_constant_2::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(op) as usize,
                )
                .base
            }
            Some(IrOpcodeValue::Int32Constant) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_constant::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(op) as u32,
                )
                .base
            }
            Some(IrOpcodeValue::Float64Constant) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_constant::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    *op_parameter::<Float64, OpEqualTo<Float64>, OpHash<Float64>>(op),
                )
                .base
            }
            Some(IrOpcodeValue::Float32Constant) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float32_constant_f32_2::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    *op_parameter::<f32, OpEqualToF32, OpHashF32>(op),
                )
                .base
            }
            Some(IrOpcodeValue::NumberConstant) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::number_constant_f64::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    *op_parameter::<f64, OpEqualToF64, OpHashF64>(op),
                )
                .base
            }
            Some(IrOpcodeValue::TaggedIndexConstant) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::tagged_index_constant::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(op),
                )
            }
            Some(IrOpcodeValue::HeapConstant) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::heap_constant_heap_object::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), heap_constant_of(op))
                .base
            }
            Some(IrOpcodeValue::CompressedHeapConstant) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::compressed_heap_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    heap_constant_of(op),
                )
            }
            Some(IrOpcodeValue::TrustedHeapConstant) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::trusted_heap_constant::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), heap_constant_of(op))
            }
            Some(IrOpcodeValue::ExternalConstant) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::external_constant::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    *op_parameter::<ExternalReference, OpEqualTo<ExternalReference>, OpHash<ExternalReference>>(op),
                )
            }
            Some(IrOpcodeValue::RelocatableInt64Constant) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::relocatable_constant::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    (*op_parameter::<
                        RelocatablePtrConstantInfo,
                        OpEqualTo<RelocatablePtrConstantInfo>,
                        OpHash<RelocatablePtrConstantInfo>,
                    >(op))
                    .value(),
                    (*op_parameter::<
                        RelocatablePtrConstantInfo,
                        OpEqualTo<RelocatablePtrConstantInfo>,
                        OpHash<RelocatablePtrConstantInfo>,
                    >(op))
                    .rmode(),
                )
                .base
            }
            Some(IrOpcodeValue::Int32Add) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int64Add) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int32Mul) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_mul(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int64Mul) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_mul(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Word32And) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Word64And) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_bitwise_and(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Word32Or) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_bitwise_or(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Word64Or) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_bitwise_or(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Word32Xor) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_bitwise_xor(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Word64Xor) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_bitwise_xor(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int32Sub) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_sub(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int64Sub) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_sub(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int32Div) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::int32_div(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Uint32Div) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::uint32_div(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int64Div) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::int64_div(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Uint64Div) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::uint64_div(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int32Mod) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::int32_mod(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Uint32Mod) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::uint32_mod(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int64Mod) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::int64_mod(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Uint64Mod) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::uint64_mod(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int32MulHigh) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::int32_mul_overflown_bits(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int64MulHigh) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::int64_mul_overflown_bits(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Uint32MulHigh) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::uint32_mul_overflown_bits(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Uint64MulHigh) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::uint64_mul_overflown_bits(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float32Add) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float32_add::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Add) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_add::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float32Sub) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float32_sub::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Sub) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_sub::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Mul) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_mul::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float32Mul) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float32_mul::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float32Div) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float32_div::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Div) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_div::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float32Min) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float32_min::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Min) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_min::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float32Max) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float32_max::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Max) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_max::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Mod) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_mod::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Pow) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_power::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Atan2) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_atan2::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Word32Shr) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_shift_right_logical(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Word64Shr) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_shift_right_logical(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Word32Shl) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_shift_left(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Word64Shl) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_shift_left(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Word32Rol) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_rotate_left::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Word64Rol) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_rotate_left::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Word32Ror) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_rotate_right(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Word64Ror) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_rotate_right(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float32Equal) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Equal) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int32LessThan) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::int32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int64LessThan) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::int64_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Uint32LessThan) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::uint32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Uint64LessThan) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::uint64_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float32LessThan) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float32_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64LessThan) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int32LessThanOrEqual) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::int32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int64LessThanOrEqual) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::int64_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Uint32LessThanOrEqual) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::uint32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Uint64LessThanOrEqual) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::uint64_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float32LessThanOrEqual) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float32_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64LessThanOrEqual) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int32AddWithOverflow) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::int32_add_check_overflow_3::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int64AddWithOverflow) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::int64_add_check_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int32MulWithOverflow) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::int32_mul_check_overflow_assembler(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int64MulWithOverflow) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::int64_mul_check_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int32SubWithOverflow) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::int32_sub_check_overflow_assembler(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Int64SubWithOverflow) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::int64_sub_check_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::Word32Equal) => {
                let left = Self::map(this, Node::input_at(node, 0));
                let right = Self::map(this, Node::input_at(node, 1));
                // Unfortunately, CSA produces Word32Equal for tagged comparison.
                if matches!((*this).pipeline_kind, TurboshaftPipelineKind::CSA) {
                    // We need to detect these cases and construct a consistent graph.
                    let left_is_tagged = representations::eq(
                        (*Operation::outputs_rep(Graph::get_mut(
                            AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)),
                            left,
                        ))
                        .at(0))
                        .base,
                        RegisterRepresentation::tagged().base,
                    );
                    let right_is_tagged = representations::eq(
                        (*Operation::outputs_rep(Graph::get_mut(
                            AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)),
                            right,
                        ))
                        .at(0))
                        .base,
                        RegisterRepresentation::tagged().base,
                    );
                    if left_is_tagged && right_is_tagged {
                        return AssemblerOpInterfaceSimplifiedOptimizationReducer::tagged_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<MaybeObject>::from_v::<Object>(V::<Object>::cast_op_index(left)),
                            V::<MaybeObject>::from_v::<Object>(V::<Object>::cast_op_index(right)),
                        )
                        .base;
                    } else if left_is_tagged {
                        return AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_word_ptr_to_word32(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word64, usize>::from_v(
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::bitcast_tagged_to_word_ptr::<
                                            SimplifiedOptimizationReducer<
                                                VariableReducer<
                                                    EmitProjectionReducer<
                                                        ValueNumberingReducer<
                                                            AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                        >,
                                                    >,
                                                >,
                                            >,
                                            ExplicitTruncationReducer,
                                            (),
                                            (),
                                            (),
                                            (),
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            V::<Object>::cast_op_index(left),
                                        ),
                                    ),
                                ),
                            ),
                            ConstOrV::<Word32, u32>::from_v(V::<Word32>::cast_op_index(right)),
                        )
                        .base;
                    } else if right_is_tagged {
                        return AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_equal(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::from_v(V::<Word32>::cast_op_index(left)),
                            ConstOrV::<Word32, u32>::from_v(
                                AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_word_ptr_to_word32(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    ConstOrV::<Word64, usize>::from_v(
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::bitcast_tagged_to_word_ptr::<
                                            SimplifiedOptimizationReducer<
                                                VariableReducer<
                                                    EmitProjectionReducer<
                                                        ValueNumberingReducer<
                                                            AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                        >,
                                                    >,
                                                >,
                                            >,
                                            ExplicitTruncationReducer,
                                            (),
                                            (),
                                            (),
                                            (),
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            V::<Object>::cast_op_index(right),
                                        ),
                                    ),
                                ),
                            ),
                        )
                        .base;
                    }
                }
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(V::<Word32>::cast_op_index(left)),
                    ConstOrV::<Word32, u32>::from_v(V::<Word32>::cast_op_index(right)),
                )
                .base
            }
            Some(IrOpcodeValue::Word64Equal) => {
                let left = Self::map(this, Node::input_at(node, 0));
                let right = Self::map(this, Node::input_at(node, 1));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_v(V::<Word64>::cast_op_index(left)),
                    ConstOrV::<Word64, usize>::from_v(V::<Word64>::cast_op_index(right)),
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
                AssemblerOpInterfaceSimplifiedOptimizationReducer::shift(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    kind,
                    rep,
                )
                .base
            }
            Some(IrOpcodeValue::Word32ReverseBytes) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_reverse_bytes::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Word64ReverseBytes) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_reverse_bytes::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Word32Clz) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_count_leading_zeros::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Word64Clz) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_count_leading_zeros::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Word32Ctz) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_count_trailing_zeros::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Word64Ctz) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_count_trailing_zeros::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Word32Popcnt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_pop_count::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Word64Popcnt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_pop_count::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::SignExtendWord8ToInt32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_sign_extend8::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::SignExtendWord16ToInt32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_sign_extend16::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::SignExtendWord8ToInt64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_sign_extend8::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::SignExtendWord16ToInt64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_sign_extend16::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Int32AbsWithOverflow) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::int32_abs_check_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Int64AbsWithOverflow) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::int64_abs_check_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float32Abs) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float32_abs::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Abs) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_abs::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float32Neg) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float32_negate::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Neg) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_negate::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64SilenceNaN) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_silence_nan::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float32RoundDown) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float32_round_down::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64RoundDown) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_round_down::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float32RoundUp) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float32_round_up::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64RoundUp) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_round_up::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float32RoundTruncate) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float32_round_to_zero::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64RoundTruncate) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_round_to_zero::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float32RoundTiesEven) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float32_round_ties_even::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64RoundTiesEven) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_round_ties_even::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Log) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_log::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float32Sqrt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float32_sqrt::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Sqrt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_sqrt::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Exp) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_exp::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Expm1) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_expm1(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Sin) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_sin::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Cos) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_cos::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Sinh) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_sinh(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Cosh) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_cosh(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Asin) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_asin::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Acos) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_acos::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Asinh) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_asinh(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Acosh) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_acosh(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Tan) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_tan::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Tanh) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_tanh(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Log2) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_log2(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Log10) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_log10(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Log1p) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_log1p(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Atan) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_atan::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Atanh) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_atanh(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64Cbrt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_cbrt(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::BitcastFloat32ToInt32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bitcast_float32_to_word32::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::BitcastInt32ToFloat32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bitcast_word32_to_float32::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::BitcastFloat64ToInt64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bitcast_float64_to_word64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::BitcastInt64ToFloat64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bitcast_word64_to_float64::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::ChangeUint32ToUint64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_uint32_to_uint64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::ChangeInt32ToInt64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_int32_to_int64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::SignExtendWord32ToInt64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_int32_to_int64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::ChangeFloat32ToFloat64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_float32_to_float64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::ChangeFloat64ToInt32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::reversible_float64_to_int32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::ChangeFloat64ToInt64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::reversible_float64_to_int64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::ChangeFloat64ToUint32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::reversible_float64_to_uint32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::ChangeFloat64ToUint64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::reversible_float64_to_uint64::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::ChangeInt32ToFloat64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_int32_to_float64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::ChangeInt64ToFloat64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::reversible_int64_to_float64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::ChangeUint32ToFloat64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_uint32_to_float64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::RoundFloat64ToInt32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_float64_to_int32_overflow_undefined_2::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::RoundInt32ToFloat32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_int32_to_float32::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::RoundInt64ToFloat32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_int64_to_float32::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::RoundInt64ToFloat64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_int64_to_float64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::RoundUint32ToFloat32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_uint32_to_float32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::RoundUint64ToFloat32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_uint64_to_float32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::RoundUint64ToFloat64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_uint64_to_float64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::TruncateFloat64ToFloat32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_float64_to_float32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::TruncateFloat64ToUint32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_float64_to_uint32_overflow_undefined::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::TruncateFloat64ToWord32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::js_truncate_float64_to_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::TryTruncateFloat32ToInt64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::try_truncate_float32_to_int64::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Float32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::TryTruncateFloat32ToUint64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::try_truncate_float32_to_uint64::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Float32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::TryTruncateFloat64ToInt32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::try_truncate_float64_to_int32::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<index::Float64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::TryTruncateFloat64ToInt64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::try_truncate_float64_to_int64::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<index::Float64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::TryTruncateFloat64ToUint32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::try_truncate_float64_to_uint32::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<index::Float64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::TryTruncateFloat64ToUint64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::try_truncate_float64_to_uint64::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<index::Float64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64ExtractLowWord32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_extract_low_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Float64ExtractHighWord32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_extract_high_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::TruncateFloat64ToFloat16RawBits) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_float64_to_float16_raw_bits(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<index::Float64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::ChangeFloat16RawBitsToFloat64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_float16_raw_bits_to_float64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::NumberSilenceNaN) => {
                let input = V::<index::Float64>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                let input_op =
                    Graph::get_mut(AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)), input.base);
                // TODO(nicohartmann): Could do this earlier (e.g.
                // SimplifiedOperatorReducer).
                let constant = Operation::try_cast_mut_op_mask_t::<
                    ConstantOp,
                    { OpMaskT::<ConstantOp, 0xff000000ff, 12884901970>::VALUE },
                >(input_op) as *const ConstantOp;
                if !constant.is_null() {
                    if Float64::is_nan(&ConstantOp::float64(constant))
                        && !ConstantOp::float64(constant).is_undefined_nan()
                    {
                        return AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_constant_f64_2::<
                            SimplifiedOptimizationReducer<
                                VariableReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                    >,
                                >,
                            >,
                            ExplicitTruncationReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), f64::NAN
                        )
                        .base;
                    }
                    return AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_constant::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstantOp::float64(constant)
                    )
                    .base;
                }
                let convert_op = Operation::try_cast_mut::<
                    ConvertJSPrimitiveToUntaggedOp,
                    { OperationT::<ConvertJSPrimitiveToUntaggedOp>::OPCODE as u8 },
                >(input_op);
                check_not_null!(convert_op, c"(convert_op) != nullptr");
                let _cmp = cmp_eq_impl_untagged_kind(
                    (*convert_op).kind,
                    ConvertJSPrimitiveToUntaggedOpUntaggedKind::HoleyFloat64,
                );
                rt::check!(
                    _cmp,
                    v8_fatal,
                    c"convert_op->kind == ConvertJSPrimitiveToUntaggedOp::UntaggedKind::kHoleyFloat64"
                );
                let _cmp = cmp_eq_impl_input_assumptions(
                    (*convert_op).input_assumptions,
                    ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                );
                rt::check!(_cmp, v8_fatal, c"convert_op->input_assumptions == ConvertJSPrimitiveToUntaggedOp::InputAssumptions::kNumberOrOddball");
                input.base
            }
            Some(IrOpcodeValue::TruncateInt64ToInt32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_word64_to_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::TruncateFloat32ToInt32) => match *op_parameter::<
                TruncateKind,
                OpEqualTo<TruncateKind>,
                OpHash<TruncateKind>,
            >(Node::op(node))
            {
                TruncateKind::ArchitectureDefault => {
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_float32_to_int32_overflow_undefined::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    )
                    .base
                }
                TruncateKind::SetOverflowToMin => {
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_float32_to_int32_overflow_to_min::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    )
                    .base
                }
            },
            Some(IrOpcodeValue::TruncateFloat32ToUint32) => match *op_parameter::<
                TruncateKind,
                OpEqualTo<TruncateKind>,
                OpHash<TruncateKind>,
            >(Node::op(node))
            {
                TruncateKind::ArchitectureDefault => {
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_float32_to_uint32_overflow_undefined::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    )
                    .base
                }
                TruncateKind::SetOverflowToMin => {
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_float32_to_uint32_overflow_to_min::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Float32, f32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    )
                    .base
                }
            },
            Some(IrOpcodeValue::TruncateFloat64ToInt64) => match *op_parameter::<
                TruncateKind,
                OpEqualTo<TruncateKind>,
                OpHash<TruncateKind>,
            >(Node::op(node))
            {
                TruncateKind::ArchitectureDefault => {
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_float64_to_int64_overflow_undefined::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    )
                    .base
                }
                TruncateKind::SetOverflowToMin => {
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_float64_to_int64_overflow_to_min(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    )
                    .base
                }
            },
            Some(IrOpcodeValue::Float64InsertLowWord32) => {
                let low = Self::map_as::<Word32>(this, Node::input_at(node, 1));
                let high: V<Word32> =
                    if matches!(Node::opcode(Node::input_at(node, 0)), IrOpcodeValue::Float64InsertHighWord32) {
                        // We can turn this into a single operation.
                        Self::map_as::<Word32>(this, Node::input_at(Node::input_at(node, 0), 1))
                    } else {
                        // We need to extract the high word to combine it.
                        AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_extract_high_word32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                        )
                    };
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bitcast_word32_pair_to_float64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(high),
                    ConstOrV::<Word32, u32>::from_v(low),
                )
                .base
            }
            Some(IrOpcodeValue::Float64InsertHighWord32) => {
                let high = Self::map_as::<Word32>(this, Node::input_at(node, 1));
                let low: V<Word32> =
                    if matches!(Node::opcode(Node::input_at(node, 0)), IrOpcodeValue::Float64InsertLowWord32) {
                        // We can turn this into a single operation.
                        Self::map_as::<Word32>(this, Node::input_at(Node::input_at(node, 0), 1))
                    } else {
                        // We need to extract the low word to combine it.
                        AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_extract_low_word32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<index::Float64, f64>::from_v(Self::map_as::<index::Float64>(
                                this,
                                Node::input_at(node, 0),
                            )),
                        )
                    };
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bitcast_word32_pair_to_float64(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(high),
                    ConstOrV::<Word32, u32>::from_v(low),
                )
                .base
            }
            Some(IrOpcodeValue::BitcastTaggedToWord) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bitcast_tagged_to_word_ptr::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::BitcastWordToTagged) => {
                let input = V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                if matches!((*this).pipeline_kind, TurboshaftPipelineKind::CSA) {
                    // TODO(nicohartmann@): This is currently required to properly compile
                    // builtins. We should fix them and remove this.
                    let load =
                        Operation::try_cast_mut::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(Graph::get_mut(
                            AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)),
                            input.base,
                        ));
                    if !load.is_null() {
                        check_eq!(2, Node::use_count(Node::input_at(node, 0)), c"2 == node->InputAt(0)->UseCount()");
                        check!(
                            all_equal_node_uses(Node::uses(Node::input_at(node, 0)), &raw const node),
                            c"base::all_equal(node->InputAt(0)->uses(), node)"
                        );
                        // CSA produces the pattern
                        //   bitcast_word_to_tagged(Load<RawPtr>(...))
                        // which is not safe to translate to Turboshaft, because
                        // LateLoadElimination can potentially merge this with an identical
                        // untagged load that would be unsound in presence of a GC.
                        check!(eq_memory_representation((*load).loaded_rep, MemoryRepresentation::uint_ptr()) || eq_memory_representation((*load).loaded_rep, if is64() { MemoryRepresentation::int64() } else { MemoryRepresentation::int32() }), c"load->loaded_rep == MemoryRepresentation::UintPtr() || load->loaded_rep == (Is64() ? MemoryRepresentation::Int64() : MemoryRepresentation::Int32())");
                        let _cmp =
                            cmp_eq_impl_register_representation((*load).result_rep, RegisterRepresentation::word_ptr());
                        rt::check!(_cmp, v8_fatal, c"load->result_rep == RegisterRepresentation::WordPtr()");
                        // In this case we turn the load into a tagged load directly...
                        (*load).loaded_rep = MemoryRepresentation::uncompressed_tagged_pointer();
                        (*load).result_rep = RegisterRepresentation::tagged();
                        // ... and skip the bitcast.
                        return input.base;
                    }
                }
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bitcast_word_ptr_to_tagged::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::NumberIsFinite) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_is::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<index::Float64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    NumericKind::Finite,
                )
                .base
            }
            Some(IrOpcodeValue::NumberIsInteger) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_is::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<index::Float64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    NumericKind::Integer,
                )
                .base
            }
            Some(IrOpcodeValue::NumberIsSafeInteger) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_is::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<index::Float64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    NumericKind::SafeInteger,
                )
                .base
            }
            Some(IrOpcodeValue::NumberIsFloat64Hole) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_is::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<index::Float64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    NumericKind::Float64Hole,
                )
                .base
            }
            Some(IrOpcodeValue::NumberIsMinusZero) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_is::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<index::Float64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    NumericKind::MinusZero,
                )
                .base
            }
            Some(IrOpcodeValue::NumberIsNaN) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_is::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<index::Float64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    NumericKind::NaN,
                )
                .base
            }
            Some(IrOpcodeValue::ObjectIsMinusZero) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is_numeric_value(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    NumericKind::MinusZero,
                    FloatRepresentation::float64(),
                )
                .base
            }
            Some(IrOpcodeValue::ObjectIsNaN) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is_numeric_value(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    NumericKind::NaN,
                    FloatRepresentation::float64(),
                )
                .base
            }
            Some(IrOpcodeValue::ObjectIsFiniteNumber) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is_numeric_value(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    NumericKind::Finite,
                    FloatRepresentation::float64(),
                )
                .base
            }
            Some(IrOpcodeValue::ObjectIsInteger) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is_numeric_value(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    NumericKind::Integer,
                    FloatRepresentation::float64(),
                )
                .base
            }
            Some(IrOpcodeValue::ObjectIsSafeInteger) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is_numeric_value(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    NumericKind::SafeInteger,
                    FloatRepresentation::float64(),
                )
                .base
            }
            Some(IrOpcodeValue::ObjectIsArrayBufferView) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ObjectIsOpKind::ArrayBufferView,
                    ObjectIsOpInputAssumptions::None,
                )
                .base
            }
            Some(IrOpcodeValue::ObjectIsBigInt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ObjectIsOpKind::BigInt,
                    ObjectIsOpInputAssumptions::None,
                )
                .base
            }
            Some(IrOpcodeValue::ObjectIsCallable) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ObjectIsOpKind::Callable,
                    ObjectIsOpInputAssumptions::None,
                )
                .base
            }
            Some(IrOpcodeValue::ObjectIsConstructor) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ObjectIsOpKind::Constructor,
                    ObjectIsOpInputAssumptions::None,
                )
                .base
            }
            Some(IrOpcodeValue::ObjectIsDetectableCallable) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ObjectIsOpKind::DetectableCallable,
                    ObjectIsOpInputAssumptions::None,
                )
                .base
            }
            Some(IrOpcodeValue::ObjectIsNonCallable) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ObjectIsOpKind::NonCallable,
                    ObjectIsOpInputAssumptions::None,
                )
                .base
            }
            Some(IrOpcodeValue::ObjectIsNumber) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ObjectIsOpKind::Number,
                    ObjectIsOpInputAssumptions::None,
                )
                .base
            }
            Some(IrOpcodeValue::ObjectIsReceiver) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ObjectIsOpKind::Receiver,
                    ObjectIsOpInputAssumptions::None,
                )
                .base
            }
            Some(IrOpcodeValue::ObjectIsSmi) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ObjectIsOpKind::Smi,
                    ObjectIsOpInputAssumptions::None,
                )
                .base
            }
            Some(IrOpcodeValue::ObjectIsString) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ObjectIsOpKind::String,
                    ObjectIsOpInputAssumptions::None,
                )
                .base
            }
            Some(IrOpcodeValue::ObjectIsSymbol) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ObjectIsOpKind::Symbol,
                    ObjectIsOpInputAssumptions::None,
                )
                .base
            }
            Some(IrOpcodeValue::ObjectIsUndetectable) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ObjectIsOpKind::Undetectable,
                    ObjectIsOpInputAssumptions::None,
                )
                .base
            }
            Some(IrOpcodeValue::CheckInternalizedString) => {
                let input = V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::InternalizedString,
                    ObjectIsOpInputAssumptions::HeapObject,
                );
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if_not_deoptimize_reason::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check,
                    *dominating_frame_state,
                    DeoptimizeReason::WrongInstanceType,
                    &FeedbackSource::new(),
                );
                input.base
            }
            Some(IrOpcodeValue::CheckNumber) => {
                let input = V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::Number,
                    ObjectIsOpInputAssumptions::None,
                );
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if_not_deoptimize_reason::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check,
                    *dominating_frame_state,
                    DeoptimizeReason::NotANumber,
                    CheckParameters::feedback(check_parameters_of(op)),
                );
                input.base
            }
            Some(IrOpcodeValue::CheckNumberOrUndefined) => {
                let input = V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::NumberOrUndefined,
                    ObjectIsOpInputAssumptions::None,
                );
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if_not_deoptimize_reason::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check,
                    *dominating_frame_state,
                    DeoptimizeReason::NotANumber,
                    CheckParameters::feedback(check_parameters_of(op)),
                );
                input.base
            }
            Some(IrOpcodeValue::CheckNumberFitsInt32) => {
                let input = V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::NumberFitsInt32,
                    ObjectIsOpInputAssumptions::None,
                );
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if_not_deoptimize_reason::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check,
                    *dominating_frame_state,
                    DeoptimizeReason::NotInt32,
                    CheckParameters::feedback(check_parameters_of(op)),
                );
                input.base
            }
            Some(IrOpcodeValue::CheckReceiver) => {
                let input = V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::Receiver,
                    ObjectIsOpInputAssumptions::HeapObject,
                );
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if_not_deoptimize_reason::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check,
                    *dominating_frame_state,
                    DeoptimizeReason::NotAJavaScriptObject,
                    &FeedbackSource::new(),
                );
                input.base
            }
            Some(IrOpcodeValue::CheckReceiverOrNullOrUndefined) => {
                let input = V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::ReceiverOrNullOrUndefined,
                    ObjectIsOpInputAssumptions::HeapObject,
                );
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if_not_deoptimize_reason::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check,
                    *dominating_frame_state,
                    DeoptimizeReason::NotAJavaScriptObjectOrNullOrUndefined,
                    &FeedbackSource::new(),
                );
                input.base
            }
            Some(IrOpcodeValue::CheckString) => {
                let input = V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::String,
                    ObjectIsOpInputAssumptions::HeapObject,
                );
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if_not_deoptimize_reason::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check,
                    *dominating_frame_state,
                    DeoptimizeReason::NotAString,
                    CheckParameters::feedback(check_parameters_of(op)),
                );
                input.base
            }
            Some(IrOpcodeValue::CheckStringOrStringWrapper) => {
                let input = V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::StringOrStringWrapper,
                    ObjectIsOpInputAssumptions::HeapObject,
                );
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if_not_deoptimize_reason::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check,
                    *dominating_frame_state,
                    DeoptimizeReason::NotAStringOrStringWrapper,
                    CheckParameters::feedback(check_parameters_of(op)),
                );
                input.base
            }
            Some(IrOpcodeValue::CheckStringOrOddball) => {
                let input = V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::StringOrOddball,
                    ObjectIsOpInputAssumptions::HeapObject,
                );
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if_not_deoptimize_reason::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check,
                    *dominating_frame_state,
                    DeoptimizeReason::NotAStringOrOddball,
                    CheckParameters::feedback(check_parameters_of(op)),
                );
                input.base
            }
            Some(IrOpcodeValue::CheckSymbol) => {
                let input = V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::Symbol,
                    ObjectIsOpInputAssumptions::HeapObject,
                );
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if_not_deoptimize_reason::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check,
                    *dominating_frame_state,
                    DeoptimizeReason::NotASymbol,
                    &FeedbackSource::new(),
                );
                input.base
            }
            Some(IrOpcodeValue::CheckBigInt) => {
                let input = V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::BigInt,
                    ObjectIsOpInputAssumptions::None,
                );
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if_not_deoptimize_reason::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check,
                    *dominating_frame_state,
                    DeoptimizeReason::NotABigInt,
                    CheckParameters::feedback(check_parameters_of(op)),
                );
                input.base
            }
            Some(IrOpcodeValue::CheckedBigIntToBigInt64) => {
                let input = V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                let check = AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::BigInt64,
                    ObjectIsOpInputAssumptions::BigInt,
                );
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if_not_deoptimize_reason::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    check,
                    *dominating_frame_state,
                    DeoptimizeReason::NotABigInt64,
                    CheckParameters::feedback(check_parameters_of(op)),
                );
                input.base
            }
            Some(IrOpcodeValue::PlainPrimitiveToNumber) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_plain_primitive_to_number(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<UnionBooleanSmi>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::PlainPrimitiveToWord32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int32,
                    ConvertJSPrimitiveToUntaggedOpInputAssumptions::PlainPrimitive,
                )
                .base
            }
            Some(IrOpcodeValue::PlainPrimitiveToFloat64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64,
                    ConvertJSPrimitiveToUntaggedOpInputAssumptions::PlainPrimitive,
                )
                .base
            }
            Some(IrOpcodeValue::ConvertTaggedHoleToUndefined) => {
                let input = V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                let is_the_hole = AssemblerOpInterfaceSimplifiedOptimizationReducer::tagged_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<MaybeObject>::from_v::<Object>(input),
                    V::<MaybeObject>::from_v::<TheHole>(
                        AssemblerOpInterfaceSimplifiedOptimizationReducer::heap_constant::<
                            TheHole,
                            SimplifiedOptimizationReducer<
                                VariableReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                    >,
                                >,
                            >,
                            ExplicitTruncationReducer,
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            FactoryBase::<Factory>::the_hole_value(
                                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
                            ),
                        ),
                    ),
                );
                AssemblerOpInterfaceSimplifiedOptimizationReducer::conditional_undefined(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(is_the_hole),
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::heap_constant::<
                        Undefined,
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        FactoryBase::<Factory>::undefined_value(
                            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
                        ),
                    ),
                    input,
                    BranchHint::False,
                )
                .base
            }
            Some(IrOpcodeValue::ConvertReceiver) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_object(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Context>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<JSGlobalProxy>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    convert_receiver_mode_of(Node::op(node)),
                )
                .base
            }
            Some(IrOpcodeValue::ToBoolean) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_to_boolean(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::NumberToString) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_number_to_string(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Number>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::StringToNumber) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_string_to_number(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::ChangeTaggedToTaggedSigned) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertOpKind::NumberOrOddball,
                    ConvertOpKind::Smi,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeTaggedToTaggedPointer) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_to_heap_object(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedTaggedToTaggedSigned) => {
                let input = V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if_not_deoptimize_reason::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is_smi(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        input,
                    ),
                    *dominating_frame_state,
                    DeoptimizeReason::NotASmi,
                    CheckParameters::feedback(check_parameters_of(Node::op(node))),
                );
                input.base
            }
            Some(IrOpcodeValue::CheckedTaggedToTaggedPointer) => {
                let input = V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if_deoptimize_reason::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is_smi(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        input,
                    ),
                    *dominating_frame_state,
                    DeoptimizeReason::Smi,
                    CheckParameters::feedback(check_parameters_of(Node::op(node))),
                );
                input.base
            }
            Some(IrOpcodeValue::ChangeInt32ToTagged) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_untagged_to_js_primitive::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
                    V::<Word32>::REP.base,
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeUint32ToTagged) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_untagged_to_js_primitive::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
                    V::<Word32>::REP.base,
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeInt64ToTagged) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_untagged_to_js_primitive::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
                    V::<Word64>::REP.base,
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeUint64ToTagged) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_untagged_to_js_primitive::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
                    V::<Word64>::REP.base,
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeFloat64ToTaggedPointer) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_untagged_to_js_primitive::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber,
                    V::<index::Float64>::REP.base,
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::Double,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeInt64ToBigInt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_untagged_to_js_primitive::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::BigInt,
                    V::<Word64>::REP.base,
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeUint64ToBigInt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_untagged_to_js_primitive::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::BigInt,
                    V::<Word64>::REP.base,
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::Unsigned,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeInt31ToTaggedSigned) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_untagged_to_js_primitive::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi,
                    V::<Word32>::REP.base,
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeBitToTagged) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_untagged_to_js_primitive::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Boolean,
                    V::<Word32>::REP.base,
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
                .base
            }
            Some(IrOpcodeValue::StringFromSingleCharCode) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_untagged_to_js_primitive::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String,
                    V::<Word32>::REP.base,
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::CharCode,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
                .base
            }
            Some(IrOpcodeValue::StringFromSingleCodePoint) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_untagged_to_js_primitive::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String,
                    V::<Word32>::REP.base,
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::CodePoint,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeFloat64HoleToTagged) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_untagged_to_js_primitive::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined,
                    V::<index::Float64>::REP.base,
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrHole,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeFloat64OrUndefinedOrHoleToTagged) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_untagged_to_js_primitive::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined,
                    V::<index::Float64>::REP.base,
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrUndefinedOrHole,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeFloat64ToTagged) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_untagged_to_js_primitive::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
                    RegisterRepresentation::float64(),
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::Double,
                    check_minus_zero_mode_of(Node::op(node)),
                )
                .base
            }
            Some(IrOpcodeValue::ChangeFloat64OrUndefinedToTagged) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_untagged_to_js_primitive::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined,
                    RegisterRepresentation::float64(),
                    ConvertUntaggedToJSPrimitiveOpInputInterpretation::DoubleOrUndefined,
                    check_minus_zero_mode_of(Node::op(node)),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedInt32ToTaggedSigned) => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_word_to_smi_or_deopt::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    V::<Word32>::REP.base,
                    ConvertWordToSmiOrDeoptOpInputInterpretation::Signed,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedUint32ToTaggedSigned) => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_word_to_smi_or_deopt::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    V::<Word32>::REP.base,
                    ConvertWordToSmiOrDeoptOpInputInterpretation::Unsigned,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedInt64ToTaggedSigned) => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_word_to_smi_or_deopt::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    V::<Word64>::REP.base,
                    ConvertWordToSmiOrDeoptOpInputInterpretation::Signed,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedUint64ToTaggedSigned) => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_word_to_smi_or_deopt::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    V::<Word64>::REP.base,
                    ConvertWordToSmiOrDeoptOpInputInterpretation::Unsigned,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::ChangeTaggedSignedToInt32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int32,
                    ConvertJSPrimitiveToUntaggedOpInputAssumptions::Smi,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeTaggedSignedToInt64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int64,
                    ConvertJSPrimitiveToUntaggedOpInputAssumptions::Smi,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeTaggedToBit) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertJSPrimitiveToUntaggedOpUntaggedKind::Bit,
                    ConvertJSPrimitiveToUntaggedOpInputAssumptions::Boolean,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeSmiOrHoleToFloat64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64,
                    ConvertJSPrimitiveToUntaggedOpInputAssumptions::SmiOrHole,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeNumberOrHoleToFloat64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64,
                    ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrHole,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeTaggedToInt32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int32,
                    ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeTaggedToUint32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertJSPrimitiveToUntaggedOpUntaggedKind::Uint32,
                    ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeTaggedToInt64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int64,
                    ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                )
                .base
            }
            Some(IrOpcodeValue::ChangeTaggedToFloat64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64,
                    ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                )
                .base
            }
            Some(IrOpcodeValue::TruncateTaggedToFloat64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64,
                    ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                )
                .base
            }
            Some(IrOpcodeValue::TruncateTaggedToFloat64PreserveUndefined) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConvertJSPrimitiveToUntaggedOpUntaggedKind::HoleyFloat64,
                    ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                )
                .base
            }
            Some(IrOpcodeValue::TruncateNumberOrOddballToWord32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_js_primitive_to_untagged(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32,
                    TruncateJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball,
                )
                .base
            }
            Some(IrOpcodeValue::TruncateBigIntToWord64) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_js_primitive_to_untagged(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int64,
                    TruncateJSPrimitiveToUntaggedOpInputAssumptions::BigInt,
                )
                .base
            }
            Some(IrOpcodeValue::TruncateTaggedToBit) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_js_primitive_to_untagged(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    TruncateJSPrimitiveToUntaggedOpUntaggedKind::Bit,
                    TruncateJSPrimitiveToUntaggedOpInputAssumptions::Object,
                )
                .base
            }
            Some(IrOpcodeValue::TruncateTaggedPointerToBit) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_js_primitive_to_untagged(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    TruncateJSPrimitiveToUntaggedOpUntaggedKind::Bit,
                    TruncateJSPrimitiveToUntaggedOpInputAssumptions::HeapObject,
                )
                .base
            }
            Some(IrOpcodeValue::TruncateSmiOrHoleToWord32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_js_primitive_to_untagged(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32,
                    TruncateJSPrimitiveToUntaggedOpInputAssumptions::SmiOrHole,
                )
                .base
            }
            Some(IrOpcodeValue::TruncateNumberOrOddballOrHoleToWord32) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_js_primitive_to_untagged(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32,
                    TruncateJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddballOrHole,
                )
                .base
            }
            Some(IrOpcodeValue::CheckedTruncateTaggedToWord32) => {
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
                AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_js_primitive_to_word32_or_deopt_2::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSPrimitive>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    input_requirement,
                    *CheckTaggedInputParameters::feedback(check_tagged_input_parameters_of(Node::op(node))),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedUint32ToInt32) => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_or_deopt(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    ChangeOrDeoptOpKind::Uint32ToInt32,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedInt64ToInt32) => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_or_deopt(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    ChangeOrDeoptOpKind::Int64ToInt32,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedUint64ToInt32) => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_or_deopt(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    ChangeOrDeoptOpKind::Uint64ToInt32,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedUint64ToInt64) => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_or_deopt(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    ChangeOrDeoptOpKind::Uint64ToInt64,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedFloat64ToInt32) => {
                let params = check_minus_zero_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_or_deopt(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    ChangeOrDeoptOpKind::Float64ToInt32,
                    CheckMinusZeroParameters::mode(params),
                    *CheckMinusZeroParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedInt64ToAdditiveSafeInteger) => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_or_deopt(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    ChangeOrDeoptOpKind::Int64ToAdditiveSafeInteger,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedFloat64ToAdditiveSafeInteger) => {
                let params = check_minus_zero_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_or_deopt(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    ChangeOrDeoptOpKind::Float64ToAdditiveSafeInteger,
                    CheckMinusZeroParameters::mode(params),
                    *CheckMinusZeroParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedFloat64ToInt64) => {
                let params = check_minus_zero_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_or_deopt(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    ChangeOrDeoptOpKind::Float64ToInt64,
                    CheckMinusZeroParameters::mode(params),
                    *CheckMinusZeroParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedFloat64ToUint64) => {
                let params = check_minus_zero_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_or_deopt(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    ChangeOrDeoptOpKind::Float64ToUint64,
                    CheckMinusZeroParameters::mode(params),
                    *CheckMinusZeroParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedInt32ToUint64) => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_or_deopt(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    ChangeOrDeoptOpKind::Int32ToUint64,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedInt64ToUint64) => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_or_deopt(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    ChangeOrDeoptOpKind::Int64ToUint64,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedTaggedToInt32) => {
                let params = check_minus_zero_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged_or_deopt::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number,
                    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Int32,
                    CheckMinusZeroParameters::mode(params),
                    *CheckMinusZeroParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedTaggedToAdditiveSafeInteger) => {
                let params = check_minus_zero_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged_or_deopt::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number,
                    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::AdditiveSafeInteger,
                    CheckMinusZeroParameters::mode(params),
                    *CheckMinusZeroParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedTaggedToInt64) => {
                let params = check_minus_zero_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged_or_deopt::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number,
                    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Int64,
                    CheckMinusZeroParameters::mode(params),
                    *CheckMinusZeroParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedTaggedToUint64) => {
                let params = check_minus_zero_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged_or_deopt::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Number,
                    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Uint64,
                    CheckMinusZeroParameters::mode(params),
                    *CheckMinusZeroParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedTaggedToFloat64) => {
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
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged_or_deopt::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    from_kind,
                    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Float64,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                    *CheckTaggedInputParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedTaggedToArrayIndex) => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged_or_deopt::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::NumberOrString,
                    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::ArrayIndex,
                    CheckForMinusZeroMode::CheckForMinusZero,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedTaggedSignedToInt32) => {
                let params = check_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged_or_deopt::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Smi,
                    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind::Int32,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::Select) => {
                let cond = V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                let vtrue = V::<Any>::from_op_index(Self::map(this, Node::input_at(node, 1)));
                let vfalse = V::<Any>::from_op_index(Self::map(this, Node::input_at(node, 2)));
                let params = select_parameters_of(op);
                AssemblerOpInterfaceSimplifiedOptimizationReducer::select_3::<
                    Any,
                    Any,
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::from_machine_representation((*params).representation()),
                    (*params).hint(),
                    SelectOpImplementation::Any,
                )
                .base
            }
            Some(IrOpcodeValue::Word32Select) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::select_3::<
                    Word32,
                    Word32,
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(Self::map_as::<Word32>(this, Node::input_at(node, 0))),
                    Self::map_as::<Word32>(this, Node::input_at(node, 1)),
                    Self::map_as::<Word32>(this, Node::input_at(node, 2)),
                    RegisterRepresentation::word32(),
                    BranchHint::None,
                    SelectOpImplementation::ForceCMove,
                )
                .base
            }
            Some(IrOpcodeValue::Word64Select) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::select_3::<
                    Word64,
                    Word64,
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(Self::map_as::<Word32>(this, Node::input_at(node, 0))),
                    Self::map_as::<Word64>(this, Node::input_at(node, 1)),
                    Self::map_as::<Word64>(this, Node::input_at(node, 2)),
                    RegisterRepresentation::word64(),
                    BranchHint::None,
                    SelectOpImplementation::ForceCMove,
                )
                .base
            }
            Some(IrOpcodeValue::Float32Select) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::select_3::<
                    Float32,
                    Float32,
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_v(Self::map_as::<Word32>(this, Node::input_at(node, 0))),
                    Self::map_as::<Float32>(this, Node::input_at(node, 1)),
                    Self::map_as::<Float32>(this, Node::input_at(node, 2)),
                    RegisterRepresentation::float32(),
                    BranchHint::None,
                    SelectOpImplementation::ForceCMove,
                )
                .base
            }
            Some(IrOpcodeValue::Load | IrOpcodeValue::LoadImmutable | IrOpcodeValue::UnalignedLoad) => {
                let loaded_rep = MemoryRepresentation::from_machine_type(load_representation_of(op));
                let mut base = Node::input_at(node, 0);
                let index = Node::input_at(node, 1);
                let mut kind: LoadOpKind = if opcode as i32 == IrOpcodeValue::UnalignedLoad as i32 {
                    LoadOpKind::raw_unaligned()
                } else {
                    LoadOpKind::raw_aligned()
                };
                if representations::eq(
                    (*Operation::outputs_rep(Graph::get_mut(
                        AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)),
                        Self::map(this, base),
                    ))
                    .at(0))
                    .base,
                    RegisterRepresentation::tagged().base,
                ) {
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
                    return AssemblerOpInterfaceSimplifiedOptimizationReducer::load(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Self::map(this, base),
                        kind,
                        loaded_rep,
                        offset,
                    );
                }
                if matches!(Node::opcode(index), IrOpcodeValue::Int64Constant) {
                    let mut offset = *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(Node::op(index));
                    if kind.tagged_base_bit() {
                        offset = offset.wrapping_add(HEAP_OBJECT_TAG as isize);
                    }
                    if is_value_in_range_for_numeric_type::<
                        isize,
                        { IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED },
                        IsValueInRangeFastOp_3<i32, isize>,
                        0,
                        DstRangeRelationToSrcRangeImpl<i32, isize>,
                    >(offset)
                    {
                        return AssemblerOpInterfaceSimplifiedOptimizationReducer::load(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            Self::map(this, base),
                            kind,
                            loaded_rep,
                            offset as i32,
                        );
                    }
                }
                let mut offset: i32 = if kind.tagged_base_bit() { HEAP_OBJECT_TAG } else { 0 };
                let element_size_log2: u8 = 0;
                AssemblerOpInterfaceSimplifiedOptimizationReducer::load_optional_op_index_u8::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map(this, base),
                    OptionalOpIndex::from_op_index(Self::map(this, index)),
                    kind,
                    loaded_rep,
                    offset,
                    element_size_log2,
                )
            }
            Some(IrOpcodeValue::TrappingLoad) => {
                let loaded_rep = MemoryRepresentation::from_machine_type(load_representation_of(op));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::load_optional_op_index_u8::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map(this, Node::input_at(node, 0)),
                    OptionalOpIndex::from_op_index(Self::map(this, Node::input_at(node, 1))),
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
                AssemblerOpInterfaceSimplifiedOptimizationReducer::load_trusted_pointer::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<HeapObject>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    LoadOpKind::tagged_base(),
                    params.tag,
                    params.offset.wrapping_add(HEAP_OBJECT_TAG),
                )
                .base
            }
            Some(IrOpcodeValue::Store | IrOpcodeValue::UnalignedStore) => {
                let mut base = Self::map(this, Node::input_at(node, 0));
                if matches!((*this).pipeline_kind, TurboshaftPipelineKind::CSA) {
                    // TODO(nicohartmann@): This is currently required to properly compile
                    // builtins. We should fix them and remove this.
                    if representations::eq(
                        (*Operation::outputs_rep(Graph::get_mut(
                            AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)),
                            base,
                        ))
                        .index(0))
                        .base,
                        RegisterRepresentation::tagged().base,
                    ) {
                        base = AssemblerOpInterfaceSimplifiedOptimizationReducer::bitcast_tagged_to_word_ptr::<
                            SimplifiedOptimizationReducer<
                                VariableReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                    >,
                                >,
                            >,
                            ExplicitTruncationReducer,
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Object>::from_op_index(base),
                        )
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
                let mut initializing_transitioning = (*this).inside_region;
                let index = Node::input_at(node, 1);
                let mut value = Node::input_at(node, 2);
                if matches!(Node::opcode(index), IrOpcodeValue::Int32Constant) {
                    let mut offset = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(index));
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::store::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        base,
                        Self::map(this, value),
                        kind,
                        MemoryRepresentation::from_machine_representation(store_rep.representation()),
                        store_rep.write_barrier_kind(),
                        offset,
                        initializing_transitioning,
                        TRUSTED_POINTER_NULL_TAG,
                    );
                    return OpIndex::invalid();
                }
                if matches!(Node::opcode(index), IrOpcodeValue::Int64Constant) {
                    let mut offset = *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(Node::op(index));
                    if is_value_in_range_for_numeric_type::<
                        isize,
                        { IS_VALUE_IN_RANGE_FAST_OP_IS_SUPPORTED },
                        IsValueInRangeFastOp_3<i32, isize>,
                        0,
                        DstRangeRelationToSrcRangeImpl<i32, isize>,
                    >(offset)
                    {
                        AssemblerOpInterfaceSimplifiedOptimizationReducer::store::<
                            SimplifiedOptimizationReducer<
                                VariableReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                    >,
                                >,
                            >,
                            ExplicitTruncationReducer,
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            base,
                            Self::map(this, value),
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
                AssemblerOpInterfaceSimplifiedOptimizationReducer::store_optional_op_index_op_index::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    base,
                    OptionalOpIndex::from_op_index(Self::map(this, index)),
                    Self::map(this, value),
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
                AssemblerOpInterfaceSimplifiedOptimizationReducer::store_optional_op_index_op_index::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map(this, Node::input_at(node, 0)),
                    OptionalOpIndex::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Self::map(this, Node::input_at(node, 2)),
                    LoadOpKind::trapping(),
                    MemoryRepresentation::from_machine_representation(*op_parameter::<
                        MachineRepresentation,
                        OpEqualTo<MachineRepresentation>,
                        OpHash<MachineRepresentation>,
                    >(Node::op(node))),
                    WriteBarrierKind::NoWriteBarrier,
                    0,
                    0,
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Retain) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::retain::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::StackPointerGreaterThan) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::stack_pointer_greater_than_2::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Word64>(this, Node::input_at(node, 0)),
                    stack_check_kind_of(op),
                )
                .base
            }
            Some(IrOpcodeValue::LoadStackCheckOffset) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::stack_check_offset_assembler(rt::base_after::<
                    AssemblerData,
                    _,
                    _,
                >(
                    Self::asm(this)
                ))
                .base
            }
            Some(IrOpcodeValue::LoadFramePointer) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::frame_pointer::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)))
                .base
            }
            Some(IrOpcodeValue::LoadParentFramePointer) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::parent_frame_pointer(rt::base_after::<
                    AssemblerData,
                    _,
                    _,
                >(Self::asm(
                    this,
                )))
                .base
            }
            Some(IrOpcodeValue::StackSlot) => {
                let mut rep = *stack_slot_representation_of(op);
                AssemblerOpInterfaceSimplifiedOptimizationReducer::stack_slot::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), rep.size(), rep.alignment(), rep.is_tagged()
                )
                .base
            }
            Some(IrOpcodeValue::Branch) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::branch_word32_3::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    Self::map_basic_block(this, BasicBlock::successor_at(block, 0)),
                    Self::map_basic_block(this, BasicBlock::successor_at(block, 1)),
                    branch_hint_of(Node::op(node)),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Switch) => {
                let default_branch = *BasicBlockVector::back_mut(BasicBlock::successors_mut(block));
                let case_count = BasicBlock::successor_count(block).wrapping_sub(1);
                rt::object!(SmallVector<SwitchOpCase, 16>, cases = <SmallVector<SwitchOpCase, 16>>::construct::<{ INLINE_SIZE_16 }>());
                for i in 0..case_count {
                    let branch = BasicBlock::successor_at(block, i);
                    let p = if_value_parameters_of(Node::op(*BasicBlock::front_mut(branch)));
                    <SmallVector<SwitchOpCase, 16>>::emplace_back_2::<i32, *mut Block, BranchHint, i32, BranchHint>(
                        cases,
                        &mut (*p).value(),
                        &mut Self::map_basic_block(this, branch),
                        &mut (*p).hint(),
                    );
                }
                AssemblerOpInterfaceSimplifiedOptimizationReducer::switch_word32::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    Zone::clone_vector::<SwitchOpCase>(
                        (*this).graph_zone,
                        vector_of::<SmallVector<SwitchOpCase, 16>, SwitchOpCase>(cases),
                    ),
                    Self::map_basic_block(this, default_branch),
                    branch_hint_of(Node::op(*BasicBlock::front_mut(default_branch))),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Call) => {
                let call_descriptor = call_descriptor_of(op);
                let can_throw: CanThrow = if Operator::has_property(op, OperatorProperty::NoThrow) {
                    CanThrow::new(false)
                } else {
                    CanThrow::new(true)
                };
                let ts_descriptor = TSCallDescriptor::create(
                    call_descriptor,
                    can_throw,
                    LazyDeoptOnThrow::new(false),
                    (*this).graph_zone,
                    std::ptr::null::<JSWasmCallParameters>(),
                );
                rt::object!(SmallVector<OpIndex, 16>, arguments = <SmallVector<OpIndex, 16>>::construct::<{ INLINE_SIZE_16 }>());
                // The input `0` is the callee, the following value inputs are the
                // arguments. `CallDescriptor::InputCount()` counts the callee and
                // arguments, but excludes a possible `FrameState` input.
                let callee = Self::map(this, Node::input_at(node, 0));
                let mut i: i32 = 1;
                while i < CallDescriptor::input_count(call_descriptor) as i32 {
                    <SmallVector<OpIndex, 16>>::emplace_back(arguments, &mut Self::map(this, Node::input_at(node, i)));
                    i += 1;
                }
                let mut frame_state_idx = OptionalV::<LazyFrameState>::nullopt();
                if CallDescriptor::needs_frame_state(call_descriptor) {
                    let frame_state =
                        FrameState::new(Node::input_at(node, CallDescriptor::input_count(call_descriptor) as i32));
                    frame_state_idx = OptionalV::<LazyFrameState>::from_v(Self::map_as::<LazyFrameState>(
                        this,
                        frame_state.base.base.to_node_ptr(),
                    ));
                }
                let mut effects = OpEffects::new().can_depend_on_checks().can_change_control_flow().can_deopt();
                if bitand_4::<CallDescriptorFlag, u32>(
                    CallDescriptor::flags(call_descriptor),
                    CallDescriptorFlag::NoAllocate,
                )
                .to_u32()
                    == 0
                {
                    effects = effects.can_allocate();
                }
                if !Operator::has_property(op, OperatorProperty::NoWrite) {
                    effects = effects.can_write_memory();
                }
                if !Operator::has_property(op, OperatorProperty::NoRead) {
                    effects = effects.can_read_memory();
                }
                rt::object!(throwing_scope = GraphBuilderThrowingScope::construct(this, block, is_final_control));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::call_lazy_frame_state::<
                    AnyOrNone,
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<CallTarget>::from_op_index(callee),
                    frame_state_idx,
                    vector_of::<SmallVector<OpIndex, 16>, OpIndex>(arguments).to_op_index_vector(),
                    ts_descriptor,
                    effects,
                )
                .base
            }
            Some(IrOpcodeValue::TailCall) => {
                let call_descriptor = call_descriptor_of(op);
                rt::object!(SmallVector<OpIndex, 16>, arguments = <SmallVector<OpIndex, 16>>::construct::<{ INLINE_SIZE_16 }>());
                // The input `0` is the callee, the following value inputs are the
                // arguments. `CallDescriptor::InputCount()` counts the callee and
                // arguments.
                let callee = Self::map(this, Node::input_at(node, 0));
                let mut i: i32 = 1;
                while i < CallDescriptor::input_count(call_descriptor) as i32 {
                    <SmallVector<OpIndex, 16>>::emplace_back(arguments, &mut Self::map(this, Node::input_at(node, i)));
                    i += 1;
                }
                let can_throw: CanThrow = if Operator::has_property(op, OperatorProperty::NoThrow) {
                    CanThrow::new(false)
                } else {
                    CanThrow::new(true)
                };
                let ts_descriptor = TSCallDescriptor::create(
                    call_descriptor,
                    can_throw,
                    LazyDeoptOnThrow::new(false),
                    (*this).graph_zone,
                    std::ptr::null::<JSWasmCallParameters>(),
                );
                AssemblerOpInterfaceSimplifiedOptimizationReducer::tail_call::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<CallTarget>::from_op_index(callee),
                    vector_of::<SmallVector<OpIndex, 16>, OpIndex>(arguments).to_op_index_vector(),
                    ts_descriptor,
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::FrameState) => {
                let frame_state = FrameState::new(node);
                rt::object!(builder = FrameStateDataBuilder::construct());
                Self::build_frame_state_data(this, builder, frame_state);
                if FrameStateDataBuilder::inputs(builder).size() > (u16::MAX as i32 - 1) as usize {
                    *bailout = optional::<BailoutReason>::from_v(BailoutReason::TooManyArguments);
                    return OpIndex::invalid();
                }
                AssemblerOpInterfaceSimplifiedOptimizationReducer::frame_state::<
                    AnyFrameState,
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    FrameStateDataBuilder::inputs(builder),
                    FrameStateDataBuilder::inlined(builder),
                    FrameStateDataBuilder::allocate_frame_state_data(
                        builder,
                        frame_state.frame_state_info(),
                        (*this).graph_zone,
                    ),
                )
                .base
            }
            Some(IrOpcodeValue::DeoptimizeIf) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<EagerFrameState>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    deoptimize_parameters_of(op),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::DeoptimizeUnless) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if_not::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<EagerFrameState>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    deoptimize_parameters_of(op),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::TrapIf) => {
                // For wasm the dominating_frame_state is invalid and will not be used.
                // For traps inlined into JS the dominating_frame_state is valid and is
                // needed for the trap.
                AssemblerOpInterfaceSimplifiedOptimizationReducer::trap_if_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    OptionalV::<EagerFrameState>::from_v(*dominating_frame_state),
                    trap_id_of(op),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::TrapUnless) => {
                // For wasm the dominating_frame_state is invalid and will not be used.
                // For traps inlined into JS the dominating_frame_state is valid and is
                // needed for the trap.
                AssemblerOpInterfaceSimplifiedOptimizationReducer::trap_if_not_eager_frame_state(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    OptionalV::<EagerFrameState>::from_v(*dominating_frame_state),
                    trap_id_of(op),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Deoptimize) => {
                let frame_state = Self::map_as::<EagerFrameState>(this, Node::input_at(node, 0));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), frame_state, deoptimize_parameters_of(op)
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Return) => {
                let pop_count = Node::input_at(node, 0);
                rt::object!(SmallVector<OpIndex, 4>, return_values = <SmallVector<OpIndex, 4>>::construct::<{ INLINE_SIZE_4 }>());
                let mut i: i32 = 1;
                while i < Operator::value_input_count(Node::op(node)) {
                    <SmallVector<OpIndex, 4>>::push_back(return_values, Self::map(this, Node::input_at(node, i)));
                    i += 1;
                }
                AssemblerOpInterfaceSimplifiedOptimizationReducer::return_word32_2::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word32>::from_op_index(Self::map(this, pop_count)),
                    vector_of::<SmallVector<OpIndex, 4>, OpIndex>(return_values).to_op_index_vector(),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Unreachable | IrOpcodeValue::Throw) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::unreachable::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::DeadValue) => {
                // Typically, DeadValue nodes have Unreachable as their input. In this
                // case, we would not get here because Unreachable already terminated the
                // block and we stopped generating additional operations.
                // If we find a DeadValue without an Unreachable input, we just generate
                // one here and stop.
                AssemblerOpInterfaceSimplifiedOptimizationReducer::unreachable::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Projection) => {
                let input = Node::input_at(node, 0);
                let index = projection_index_of(op);
                let mut rep =
                    RegisterRepresentation::from_machine_representation(NodeProperties::get_projection_type(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::projection_any(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Any>::from_op_index(Self::map(this, input)),
                    index as u16,
                    rep,
                )
                .base
            }
            Some(IrOpcodeValue::MajorGCForCompilerTesting) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::major_gc_for_compiler_testing::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::StaticAssert) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::static_assert(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    static_assert_source_of(Node::op(node)),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Allocate) => {
                let allocation = allocation_type_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::finish_initialization::<HeapObject>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &mut AssemblerOpInterfaceSimplifiedOptimizationReducer::allocate::<
                        HeapObject,
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                        allocation,
                        AllocationAlignment::TaggedAligned,
                    ),
                )
                .base
            }
            // TODO(nicohartmann@): We might not see AllocateRaw here anymore.
            Some(IrOpcodeValue::AllocateRaw) => {
                let size = Node::input_at(node, 0);
                let params = allocate_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::finish_initialization::<HeapObject>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &mut AssemblerOpInterfaceSimplifiedOptimizationReducer::allocate::<
                        HeapObject,
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_op_index(Self::map(this, size)),
                        (*params).allocation_type(),
                        AllocationAlignment::TaggedAligned,
                    ),
                )
                .base
            }
            Some(IrOpcodeValue::StoreToObject) => {
                let object = Node::input_at(node, 0);
                let mut offset = Node::input_at(node, 1);
                let mut value = Node::input_at(node, 2);
                let access = object_access_of(Node::op(node));
                let mut initializing_transitioning = (*this).inside_region;
                AssemblerOpInterfaceSimplifiedOptimizationReducer::store_optional_op_index_op_index::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map(this, object),
                    OptionalOpIndex::from_op_index(Self::map(this, offset)),
                    Self::map(this, value),
                    LoadOpKind::tagged_base(),
                    MemoryRepresentation::from_machine_type((*access).machine_type),
                    (*access).write_barrier_kind,
                    HEAP_OBJECT_TAG,
                    initializing_transitioning as u8,
                    false,
                    TRUSTED_POINTER_NULL_TAG,
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::StoreElement) => {
                let object = Self::map(this, Node::input_at(node, 0));
                let index = Self::map(this, Node::input_at(node, 1));
                let mut value = Self::map(this, Node::input_at(node, 2));
                let access = element_access_of(Node::op(node));
                let mut kind = LoadOpKind::aligned((*access).base_is_tagged);
                let mut rep = MemoryRepresentation::from_machine_type((*access).machine_type);
                let mut initializing_transitioning = (*this).inside_region;
                let (final_value, final_rep, final_write_barrier) =
                    Self::turn_tagged_signed_input_into_smi(this, value, rep, (*access).write_barrier_kind).parts();
                AssemblerOpInterfaceSimplifiedOptimizationReducer::store_optional_op_index_op_index::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                    OptionalOpIndex::from_op_index(index),
                    final_value,
                    kind,
                    final_rep,
                    final_write_barrier,
                    (*access).header_size,
                    final_rep.size_in_bytes_log2(),
                    initializing_transitioning,
                    TRUSTED_POINTER_NULL_TAG,
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::StoreField) => {
                let object = Self::map(this, Node::input_at(node, 0));
                let mut value = Self::map(this, Node::input_at(node, 1));
                let access = field_access_of(Node::op(node));
                // External pointer must never be stored by optimized code.
                // SandboxedPointers are not currently stored by optimized code.
                if (*access).is_bounded_size_access {
                    value = AssemblerOpInterfaceSimplifiedOptimizationReducer::word_ptr_shift_left(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_op_index(value),
                        ConstOrV::<Word32, u32>::new(BOUNDED_SIZE_SHIFT as u32),
                    )
                    .base;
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
                let (final_value, final_rep, final_write_barrier) =
                    Self::turn_tagged_signed_input_into_smi(this, value, rep, (*access).write_barrier_kind).parts();
                AssemblerOpInterfaceSimplifiedOptimizationReducer::store::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    object,
                    final_value,
                    kind,
                    final_rep,
                    final_write_barrier,
                    (*access).offset,
                    initializing_transitioning,
                    (*access).trusted_pointer_tag,
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::LoadFromObject | IrOpcodeValue::LoadImmutableFromObject) => {
                let object = Node::input_at(node, 0);
                let mut offset = Node::input_at(node, 1);
                let access = object_access_of(Node::op(node));
                let mut rep = MemoryRepresentation::from_machine_type((*access).machine_type);
                AssemblerOpInterfaceSimplifiedOptimizationReducer::load_optional_op_index_u8::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map(this, object),
                    OptionalOpIndex::from_op_index(Self::map(this, offset)),
                    LoadOpKind::tagged_base(),
                    rep,
                    HEAP_OBJECT_TAG,
                    0,
                )
            }
            Some(IrOpcodeValue::LoadField) => {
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
                let mut value = AssemblerOpInterfaceSimplifiedOptimizationReducer::load(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map(this, object),
                    kind,
                    rep,
                    (*access).offset,
                );
                if is_external_pointer_handle {
                    value = AssemblerOpInterfaceSimplifiedOptimizationReducer::load_external_pointer::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Word32>::from_op_index(value),
                        (*access).external_pointer_tag,
                    )
                    .base;
                }
                if (*access).is_bounded_size_access {
                    value = AssemblerOpInterfaceSimplifiedOptimizationReducer::word_ptr_shift_right_logical(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_op_index(value),
                        ConstOrV::<Word32, u32>::new(BOUNDED_SIZE_SHIFT as u32),
                    )
                    .base;
                }
                value
            }
            Some(IrOpcodeValue::LoadElement) => {
                let object = Node::input_at(node, 0);
                let index = Node::input_at(node, 1);
                let access = element_access_of(Node::op(node));
                let mut kind = LoadOpKind::aligned((*access).base_is_tagged);
                let mut rep = MemoryRepresentation::from_machine_type((*access).machine_type);
                AssemblerOpInterfaceSimplifiedOptimizationReducer::load_optional_op_index_u8::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map(this, object),
                    OptionalOpIndex::from_op_index(Self::map(this, index)),
                    kind,
                    rep,
                    (*access).header_size,
                    rep.size_in_bytes_log2(),
                )
            }
            Some(IrOpcodeValue::CheckTurboshaftTypeOf) => {
                let input = Node::input_at(node, 0);
                let type_description = Node::input_at(node, 1);
                let m = HeapObjectMatcher::new(type_description);
                check!(ValueMatcher::<Handle<HeapObject>, { IrOpcodeValue::HeapConstant as u32 }>::has_resolved_value(&raw const m.base) && ObjectRef::is_string(&HeapObjectMatcher::ref_(&raw const m, (*this).broker).base) && StringRef::is_content_accessible(&ObjectRef::as_string(&HeapObjectMatcher::ref_(&raw const m, (*this).broker).base)), c"m.HasResolvedValue() && m.Ref(broker).IsString() && m.Ref(broker).AsString().IsContentAccessible()");
                let mut type_string = ObjectRef::as_string(&HeapObjectMatcher::ref_(&raw const m, (*this).broker).base);
                let pattern_string = DirectHandle::<String>::from_handle(*optional::<Handle<String>>::deref_move(
                    &mut StringRef::object_if_content_accessible(&raw mut type_string, (*this).broker),
                ));
                rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, pattern = String::to_c_string(pattern_string.arrow().arrow().arrow(), std::ptr::null_mut::<usize>()));
                let mut type_opt =
                    types::Type::parse_from_string(&string_view::from_s(pattern.get()), (*this).graph_zone);
                if eq_x::<optional<types::Type>>(&raw const type_opt, NULLOPT) {
                    v8_fatal(
                        c"String '%s' (of %d:CheckTurboshaftTypeOf) is not a valid type description!".as_ptr(),
                        rt::va!(pattern.get(), Node::id(node)),
                    );
                }
                let mut input_index = Self::map(this, input);
                let mut rep = *Operation::outputs_rep(Graph::get_mut(
                    AssemblerSimplifiedOptimizationReducer::output_graph(Self::asm(this)),
                    input_index,
                ))
                .index(0);
                AssemblerOpInterfaceSimplifiedOptimizationReducer::check_turboshaft_type_of(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input_index,
                    rep,
                    *optional::<types::Type>::deref_mut_2(&raw mut type_opt),
                    false,
                )
            }
            Some(IrOpcodeValue::NewConsString) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::new_cons_string::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                )
                .base
            }
            Some(IrOpcodeValue::NewDoubleElements) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::new_array::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    NewArrayOpKind::Double,
                    AllocationType::Young,
                )
                .base
            }
            Some(IrOpcodeValue::NewSmiOrObjectElements) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::new_array::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    NewArrayOpKind::Object,
                    AllocationType::Young,
                )
                .base
            }
            Some(IrOpcodeValue::DoubleArrayMin) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::double_array_min_max(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSArray>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    DoubleArrayMinMaxOpKind::Min,
                )
                .base
            }
            Some(IrOpcodeValue::DoubleArrayMax) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::double_array_min_max(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSArray>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    DoubleArrayMinMaxOpKind::Max,
                )
                .base
            }
            Some(IrOpcodeValue::LoadFieldByIndex) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::load_field_by_index::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::LoadDictionaryField) => {
                rt::object!(throwing_scope = GraphBuilderThrowingScope::construct(this, block, is_final_control));
                let p = load_dictionary_field_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::load_dictionary_field::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSReceiver>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Context>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    V::<LazyFrameState>::from_op_index(Self::map(this, Node::input_at(node, 3))),
                    LoadDictionaryFieldParameters::dictionary_index(p).raw_value(),
                    LoadDictionaryFieldParameters::name(p),
                    *LoadDictionaryFieldParameters::feedback(p),
                    LoadDictionaryFieldParameters::is_super(p),
                    LazyDeoptOnThrow::new(false),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedAdditiveSafeIntegerAdd) => {
                let shifted_lhs = AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_shift_left(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT as u32),
                );
                let shifted_rhs = AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_shift_left(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    ConstOrV::<Word32, u32>::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT as u32),
                );
                let shifted_result =
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_signed_add_deopt_on_overflow(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(shifted_lhs),
                        ConstOrV::<Word64, usize>::from_v(shifted_rhs),
                        *dominating_frame_state,
                        FeedbackSource::new(),
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    );
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_shift_right_arithmetic(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(shifted_result),
                    ConstOrV::<Word32, u32>::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT as u32),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedAdditiveSafeIntegerSub) => {
                let shifted_lhs = AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_shift_left(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT as u32),
                );
                let shifted_rhs = AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_shift_left(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    ConstOrV::<Word32, u32>::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT as u32),
                );
                let shifted_result =
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_signed_sub_deopt_on_overflow(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        ConstOrV::<Word64, usize>::from_v(shifted_lhs),
                        ConstOrV::<Word64, usize>::from_v(shifted_rhs),
                        *dominating_frame_state,
                        FeedbackSource::new(),
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    );
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_shift_right_arithmetic(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(shifted_result),
                    ConstOrV::<Word32, u32>::new(ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT as u32),
                )
                .base
            }
            Some(IrOpcodeValue::CheckedInt64Add) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_signed_add_deopt_on_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    FeedbackSource::new(),
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
            }
            Some(IrOpcodeValue::CheckedInt64Sub) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_signed_sub_deopt_on_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    FeedbackSource::new(),
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
            }
            Some(IrOpcodeValue::CheckedInt32Add) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_signed_add_deopt_on_overflow::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    FeedbackSource::new(),
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
            }
            Some(IrOpcodeValue::CheckedInt32Sub) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_signed_sub_deopt_on_overflow::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    FeedbackSource::new(),
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
            }
            Some(IrOpcodeValue::CheckedInt32Mul) => {
                let mode = check_minus_zero_mode_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_signed_mul_deopt_on_overflow::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    FeedbackSource::new(),
                    mode,
                )
            }
            Some(IrOpcodeValue::CheckedInt64Mul) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_signed_mul_deopt_on_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    FeedbackSource::new(),
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
            }
            Some(IrOpcodeValue::CheckedInt32Div) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_signed_div_deopt_on_overflow::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    FeedbackSource::new(),
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
            }
            Some(IrOpcodeValue::CheckedInt64Div) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_signed_div_deopt_on_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    FeedbackSource::new(),
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
            }
            Some(IrOpcodeValue::CheckedUint32Div) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_unsigned_div_deopt_on_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    FeedbackSource::new(),
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
            }
            Some(IrOpcodeValue::CheckedInt32Mod) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_signed_mod_deopt_on_overflow::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    FeedbackSource::new(),
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
            }
            Some(IrOpcodeValue::CheckedInt64Mod) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word64_signed_mod_deopt_on_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word64, usize>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    FeedbackSource::new(),
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
            }
            Some(IrOpcodeValue::CheckedUint32Mod) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_unsigned_mod_deopt_on_overflow(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    FeedbackSource::new(),
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                )
            }
            Some(IrOpcodeValue::BigIntAdd) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bigint_binop::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    BigIntBinopOpKind::Add,
                )
                .base
            }
            Some(IrOpcodeValue::BigIntSubtract) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bigint_binop::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    BigIntBinopOpKind::Sub,
                )
                .base
            }
            Some(IrOpcodeValue::BigIntMultiply) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bigint_binop::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    BigIntBinopOpKind::Mul,
                )
                .base
            }
            Some(IrOpcodeValue::BigIntDivide) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bigint_binop::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    BigIntBinopOpKind::Div,
                )
                .base
            }
            Some(IrOpcodeValue::BigIntModulus) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bigint_binop::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    BigIntBinopOpKind::Mod,
                )
                .base
            }
            Some(IrOpcodeValue::BigIntBitwiseAnd) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bigint_binop::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    BigIntBinopOpKind::BitwiseAnd,
                )
                .base
            }
            Some(IrOpcodeValue::BigIntBitwiseOr) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bigint_binop::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    BigIntBinopOpKind::BitwiseOr,
                )
                .base
            }
            Some(IrOpcodeValue::BigIntBitwiseXor) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bigint_binop::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    BigIntBinopOpKind::BitwiseXor,
                )
                .base
            }
            Some(IrOpcodeValue::BigIntShiftLeft) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bigint_binop::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    BigIntBinopOpKind::ShiftLeft,
                )
                .base
            }
            Some(IrOpcodeValue::BigIntShiftRight) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bigint_binop::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                    BigIntBinopOpKind::ShiftRightArithmetic,
                )
                .base
            }
            Some(IrOpcodeValue::BigIntEqual) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bigint_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::BigIntLessThan) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bigint_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::BigIntLessThanOrEqual) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bigint_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<BigInt>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::BigIntNegate) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bigint_negate::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<BigInt>(this, Node::input_at(node, 0)),
                )
                .base
            }
            Some(IrOpcodeValue::LoadRootRegister) => {
                // Inlined usage of wasm root register operation in JS.
                UniformReducerAdapterExplicitTruncationReducer::reduce_load_root_register::<
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                >(&raw mut (*this).assembler.base_reducer_stack.base)
            }
            Some(IrOpcodeValue::StringCharCodeAt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::string_char_code_at::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::StringCodePointAt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::string_code_point_at::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::StringToLowerCaseIntl) => {
                rt::object!(throwing_scope = GraphBuilderThrowingScope::construct(this, block, is_final_control));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::string_to_lower_case_intl(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<LazyFrameState>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Context>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                )
                .base
            }
            Some(IrOpcodeValue::StringToUpperCaseIntl) => {
                rt::object!(throwing_scope = GraphBuilderThrowingScope::construct(this, block, is_final_control));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::string_to_upper_case_intl(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<LazyFrameState>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Context>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                )
                .base
            }
            Some(IrOpcodeValue::StringLocaleCompareIntl) => {
                let locale_compare_fn = Self::map_as::<JSFunction>(this, Node::input_at(node, 0));
                let left = Self::map_as::<Object>(this, Node::input_at(node, 1));
                let right = Self::map_as::<Object>(this, Node::input_at(node, 2));
                let locales = Self::map_as::<Union<String, Undefined>>(this, Node::input_at(node, 3));
                let context = Self::map_as::<Context>(this, Node::input_at(node, 4));
                let frame_state = Self::map_as::<LazyFrameState>(this, Node::input_at(node, 5));
                rt::object!(throwing_scope = GraphBuilderThrowingScope::construct(this, block, is_final_control));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::string_locale_compare_intl::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
                AssemblerOpInterfaceSimplifiedOptimizationReducer::string_length::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::StringWrapperLength) => {
                let str_ = AssemblerOpInterfaceSimplifiedOptimizationReducer::load_field::<
                    String,
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<JSPrimitiveWrapper>(Self::map_as::<JSPrimitiveWrapper>(
                        this,
                        Node::input_at(node, 0),
                    )),
                    &AccessBuilder::for_js_primitive_wrapper_value(),
                );
                AssemblerOpInterfaceSimplifiedOptimizationReducer::string_length::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), str_)
                .base
            }
            Some(IrOpcodeValue::TypedArrayLength) => {
                let elements_kind =
                    *op_parameter::<ElementsKind, OpEqualTo<ElementsKind>, OpHash<ElementsKind>>(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::typed_array_length(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSTypedArray>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    elements_kind,
                )
                .base
            }
            Some(IrOpcodeValue::StringIndexOf) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::string_index_of::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Smi>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                )
                .base
            }
            Some(IrOpcodeValue::StringFromCodePointAt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::string_from_code_point_at(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::StringSubstring) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::string_substring::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                )
                .base
            }
            Some(IrOpcodeValue::StringConcat) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::string_concat::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Smi>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                )
                .base
            }
            Some(IrOpcodeValue::StringEqual) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::string_equal::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    StringComparisonOpKind::Equal,
                )
                .base
            }
            Some(IrOpcodeValue::StringLessThan) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::string_less_than(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::StringLessThanOrEqual) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::string_less_than_or_equal(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::StringOrOddballStrictEqual) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::string_or_oddball_strict_equal::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::ArgumentsLength) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::arguments_length::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)))
                .base
            }
            Some(IrOpcodeValue::RestLength) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::rest_length::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), formal_parameter_count_of(Node::op(node))
                )
                .base
            }
            Some(IrOpcodeValue::NewArgumentsElements) => {
                let p = new_arguments_elements_parameters_of(Node::op(node));
                // EffectControlLinearizer used to use `node->op()->properties()` to
                // construct the builtin call descriptor for this operation. However, this
                // always seemed to be `Eliminatable` so the Turboshaft
                // BuiltinCallDescriptor's for those builtins have this
                // property hard-coded.
                AssemblerOpInterfaceSimplifiedOptimizationReducer::new_arguments_elements::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Smi>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    (*p).arguments_type(),
                    (*p).formal_parameter_count(),
                )
                .base
            }
            Some(IrOpcodeValue::LoadTypedElement) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::load_typed_element::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map(this, Node::input_at(node, 0)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 3))),
                    external_array_type_of(Node::op(node)),
                )
            }
            Some(IrOpcodeValue::LoadDataViewElement) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::load_data_view_element::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 3))),
                    external_array_type_of(Node::op(node)),
                )
            }
            Some(IrOpcodeValue::LoadStackArgument) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::load_stack_argument(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::StoreTypedElement) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::store_typed_element::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map(this, Node::input_at(node, 0)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 3))),
                    Self::map(this, Node::input_at(node, 4)),
                    external_array_type_of(Node::op(node)),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::StoreDataViewElement) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::store_data_view_element::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    Self::map(this, Node::input_at(node, 3)),
                    ConstOrV::<Word32, u32>::from_op_index(Self::map(this, Node::input_at(node, 4))),
                    external_array_type_of(Node::op(node)),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::TransitionAndStoreElement) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::transition_and_store_array_element::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSArray>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Any>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    TransitionAndStoreArrayElementOpKind::Element,
                    MaybeHandle::<Map>::from_handle::<Map>(MapRef::object(&fast_map_parameter_of(Node::op(node)))),
                    MaybeHandle::<Map>::from_handle::<Map>(MapRef::object(&double_map_parameter_of(Node::op(node)))),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::TransitionAndStoreNumberElement) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::transition_and_store_array_element::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSArray>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Any>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    TransitionAndStoreArrayElementOpKind::NumberElement,
                    MaybeHandle::<Map>::new(),
                    MaybeHandle::<Map>::from_handle::<Map>(MapRef::object(&double_map_parameter_of(Node::op(node)))),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::TransitionAndStoreNonNumberElement) => {
                let mut kind: TransitionAndStoreArrayElementOpKind =
                    if Type::is(&value_type_parameter_of(Node::op(node)), Type::boolean_or_null_or_undefined()) {
                        TransitionAndStoreArrayElementOpKind::OddballElement
                    } else {
                        TransitionAndStoreArrayElementOpKind::NonNumberElement
                    };
                AssemblerOpInterfaceSimplifiedOptimizationReducer::transition_and_store_array_element::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSArray>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Any>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    kind,
                    MaybeHandle::<Map>::from_handle::<Map>(MapRef::object(&fast_map_parameter_of(Node::op(node)))),
                    MaybeHandle::<Map>::new(),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::StoreSignedSmallElement) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::store_signed_small_element(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSArray>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::CompareMaps) => {
                let maps = compare_maps_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::compare_maps(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<HeapObject>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    OptionalV::<Map>::new(),
                    *maps,
                )
                .base
            }
            Some(IrOpcodeValue::CheckMaps) => {
                let p = check_maps_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::check_maps::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<HeapObject>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    OptionalV::<Map>::new(),
                    *CheckMapsParameters::maps(p),
                    CheckMapsParameters::flags(p),
                    *CheckMapsParameters::feedback(p),
                );
                OpIndex::new()
            }
            Some(IrOpcodeValue::CheckHomomorphic) => {
                let p = check_homomorphic_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::check_homomorphic::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<HeapObject>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    CheckHomomorphicParameters::name(p),
                    CheckHomomorphicParameters::homomorphic_array(p),
                    CheckHomomorphicParameters::handler_value(p),
                    CheckHomomorphicParameters::check_heap_object(p),
                    *CheckHomomorphicParameters::feedback(p),
                );
                OpIndex::new()
            }
            Some(IrOpcodeValue::CheckedUint32Bounds | IrOpcodeValue::CheckedUint64Bounds) => {
                let mut rep: WordRepresentation = if matches!(Node::opcode(node), IrOpcodeValue::CheckedUint32Bounds) {
                    WordRepresentation::word32()
                } else {
                    WordRepresentation::word64()
                };
                let params = check_bounds_parameters_of(Node::op(node));
                let index = Self::map(this, Node::input_at(node, 0));
                let limit = Self::map(this, Node::input_at(node, 1));
                let check =
                    V::<Word32>::from_op_index(AssemblerOpInterfaceSimplifiedOptimizationReducer::uint_less_than(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        index,
                        limit,
                        rep.base,
                    ));
                if bitand_4::<CheckBoundsFlag, u8>(
                    CheckBoundsParameters::flags(params),
                    check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS,
                )
                .to_u8()
                    != 0
                {
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound =
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_if_not(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConditionWithHint::new(check, BranchHint::True),
                                        &raw mut state,
                                    ) as i32;
                                bound
                            } != 0
                            {
                                AssemblerOpInterfaceSimplifiedOptimizationReducer::unreachable::<
                                    SimplifiedOptimizationReducer<
                                        VariableReducer<
                                            EmitProjectionReducer<
                                                ValueNumberingReducer<
                                                    AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                >,
                                            >,
                                        >,
                                    >,
                                    ExplicitTruncationReducer,
                                    (),
                                    (),
                                    (),
                                >(rt::base_after::<AssemblerData, _, _>(Self::asm(
                                    this,
                                )));
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_finish_if_block(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                } else {
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if_not_deoptimize_reason::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        check,
                        *dominating_frame_state,
                        DeoptimizeReason::OutOfBounds,
                        CheckParameters::feedback(CheckBoundsParameters::check_parameters(params)),
                    );
                }
                index
            }
            Some(IrOpcodeValue::CheckIf) => {
                let params = check_if_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if_not_deoptimize_reason::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    CheckIfParameters::reason(params),
                    CheckIfParameters::feedback(params),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::CheckClosure) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::checked_closure(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    *dominating_frame_state,
                    feedback_cell_of(Node::op(node)),
                )
                .base
            }
            Some(IrOpcodeValue::CheckEqualsSymbol) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if_not_deoptimize_reason::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::tagged_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<MaybeObject>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                        V::<MaybeObject>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    ),
                    *dominating_frame_state,
                    DeoptimizeReason::WrongName,
                    &FeedbackSource::new(),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::CheckEqualsInternalizedString) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::check_equals_internalized_string(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    *dominating_frame_state,
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::CheckFloat64Hole) => {
                let mut value = V::<index::Float64>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                // TODO(tebbi): If we did partial block cloning, we could emit a
                // `deoptimize_if` operation here. Alternatively, we could use a branch and
                // a separate block with an unconditional `deoptimize`.
                AssemblerOpInterfaceSimplifiedOptimizationReducer::change_or_deopt(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Untagged>::from_v::<index::Float64>(value),
                    *dominating_frame_state,
                    ChangeOrDeoptOpKind::Float64NotHole,
                    CheckForMinusZeroMode::DontCheckForMinusZero,
                    *CheckFloat64HoleParameters::feedback(check_float64_hole_parameters_of(Node::op(node))),
                )
                .base
            }
            Some(IrOpcodeValue::CheckNotTaggedHole) => {
                let mut value = V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::deoptimize_if_deoptimize_reason::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::tagged_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<MaybeObject>::from_v::<Object>(value),
                        V::<MaybeObject>::from_v::<TheHole>(
                            AssemblerOpInterfaceSimplifiedOptimizationReducer::heap_constant::<
                                TheHole,
                                SimplifiedOptimizationReducer<
                                    VariableReducer<
                                        EmitProjectionReducer<
                                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                        >,
                                    >,
                                >,
                                ExplicitTruncationReducer,
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                FactoryBase::<Factory>::the_hole_value(
                                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
                                ),
                            ),
                        ),
                    ),
                    *dominating_frame_state,
                    DeoptimizeReason::Hole,
                    &FeedbackSource::new(),
                );
                value.base
            }
            Some(IrOpcodeValue::LoadMessage) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::load_message::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::StoreMessage) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::store_message::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::SameValue) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::same_value(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    SameValueOpMode::SameValue,
                )
                .base
            }
            Some(IrOpcodeValue::SameValueNumbersOnly) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::same_value(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    SameValueOpMode::SameValueNumbersOnly,
                )
                .base
            }
            Some(IrOpcodeValue::NumberSameValue) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::float64_same_value::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    ConstOrV::<index::Float64, f64>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::TypeOf) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::call_builtin_builtin_typeof(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    &TypeofArguments { object: V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))) },
                )
                .base
            }
            Some(IrOpcodeValue::FastApiCall) => {
                let n = FastApiCallNode::new(node);
                let params = n.parameters();
                let c_function = FastApiCallParameters::c_function(params);
                let c_arg_count = FastApiCallParameters::argument_count(params) as i32;
                rt::object!(SmallVector<OpIndex, 16>, slow_call_arguments = <SmallVector<OpIndex, 16>>::construct::<{ INLINE_SIZE_16 }>());
                let slow_call_callee = Self::map(this, n.slow_call_argument(0).to_node_ptr());
                for i in 1..n.slow_call_argument_count() {
                    <SmallVector<OpIndex, 16>>::push_back(
                        slow_call_arguments,
                        Self::map(this, n.slow_call_argument(i).to_node_ptr()),
                    );
                }
                let frame_state =
                    V::<LazyFrameState>::cast_op_index(*<SmallVector<OpIndex, 16>>::back_mut(slow_call_arguments));
                let convert_fallback_return = move |value: Variable,
                                                    int64_rep: Int64Representation,
                                                    return_type: CTypeInfoType,
                                                    result: V<Object>| {
                    match return_type {
                        c_type_info_type::VOID => {
                            VariableReducer::<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >::set_variable::<AssemblerSimplifiedOptimizationReducer>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                value,
                                AssemblerOpInterfaceSimplifiedOptimizationReducer::undefined_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                )
                                .base,
                            );
                            return;
                        }
                        c_type_info_type::BOOL => {
                            // Check that the return value is actually a boolean.
                            {
                                let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_end_if(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_bitwise_or(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceSimplifiedOptimizationReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Object>(result), V::<MaybeObject>::from_v::<True>(AssemblerOpInterfaceSimplifiedOptimizationReducer::true_constant(rt::base_after::<AssemblerData, _, _>(Self::asm(this)))))), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceSimplifiedOptimizationReducer::tagged_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<MaybeObject>::from_v::<Object>(result), V::<MaybeObject>::from_v::<False>(AssemblerOpInterfaceSimplifiedOptimizationReducer::false_constant(rt::base_after::<AssemblerData, _, _>(Self::asm(this))))))), BranchHint::True), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        VariableReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>::set_variable::<AssemblerSimplifiedOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), value, AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<JSPrimitive>::from_v::<Boolean>(V::<Boolean>::cast::<Object>(result)), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Bit, ConvertJSPrimitiveToUntaggedOpInputAssumptions::Boolean).base);
                                    } else if iteration == 1
                                        && {
                                            bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::runtime_abort::<
                                            SimplifiedOptimizationReducer<
                                                VariableReducer<
                                                    EmitProjectionReducer<
                                                        ValueNumberingReducer<
                                                            AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                        >,
                                                    >,
                                                >,
                                            >,
                                            ExplicitTruncationReducer,
                                            (),
                                            (),
                                            (),
                                            (),
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            AbortReason::FastCallFallbackInvalid,
                                        );
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                            return;
                        }
                        c_type_info_type::INT32 => {
                            {
                                let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_end_if(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is_number(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result), BranchHint::True), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        VariableReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>::set_variable::<AssemblerSimplifiedOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), value, AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<JSPrimitive>::from_v::<Number>(V::<Number>::cast::<Object>(result)), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Int32, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball).base);
                                    } else if iteration == 1
                                        && {
                                            bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::runtime_abort::<
                                            SimplifiedOptimizationReducer<
                                                VariableReducer<
                                                    EmitProjectionReducer<
                                                        ValueNumberingReducer<
                                                            AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                        >,
                                                    >,
                                                >,
                                            >,
                                            ExplicitTruncationReducer,
                                            (),
                                            (),
                                            (),
                                            (),
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            AbortReason::FastCallFallbackInvalid,
                                        );
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                            return;
                        }
                        c_type_info_type::UINT32 => {
                            {
                                let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_end_if(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is_number(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result), BranchHint::True), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        VariableReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>::set_variable::<AssemblerSimplifiedOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), value, AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<JSPrimitive>::from_v::<Number>(V::<Number>::cast::<Object>(result)), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Uint32, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball).base);
                                    } else if iteration == 1
                                        && {
                                            bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::runtime_abort::<
                                            SimplifiedOptimizationReducer<
                                                VariableReducer<
                                                    EmitProjectionReducer<
                                                        ValueNumberingReducer<
                                                            AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                        >,
                                                    >,
                                                >,
                                            >,
                                            ExplicitTruncationReducer,
                                            (),
                                            (),
                                            (),
                                            (),
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            AbortReason::FastCallFallbackInvalid,
                                        );
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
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
                                    let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        } else if iteration == 0
                                            && {
                                                bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is_bigint(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result), BranchHint::True), &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            VariableReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>::set_variable::<AssemblerSimplifiedOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), value, AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_js_primitive_to_untagged(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<JSPrimitive>::from_v::<BigInt>(V::<BigInt>::cast::<Object>(result)), TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int64, TruncateJSPrimitiveToUntaggedOpInputAssumptions::BigInt).base);
                                        } else if iteration == 1
                                            && {
                                                bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer::runtime_abort::<
                                                SimplifiedOptimizationReducer<
                                                    VariableReducer<
                                                        EmitProjectionReducer<
                                                            ValueNumberingReducer<
                                                                AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                            >,
                                                        >,
                                                    >,
                                                >,
                                                ExplicitTruncationReducer,
                                                (),
                                                (),
                                                (),
                                                (),
                                            >(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                AbortReason::FastCallFallbackInvalid,
                                            );
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        }
                                        bound = false as i32;
                                        iteration += 1;
                                    }
                                }
                            } else {
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        } else if iteration == 0
                                            && {
                                                bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is_number(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result), BranchHint::True), &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            let tuple = AssemblerOpInterfaceSimplifiedOptimizationReducer::try_truncate_float64_to_int64::<SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>, ExplicitTruncationReducer, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<index::Float64>::cast::<Untagged>(AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<JSPrimitive>::from_v::<Number>(V::<Number>::cast::<Object>(result)), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball)));
                                            {
                                                let mut state =
                                                    rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                                let mut iteration: i32 = 0;
                                                let mut bound = false as i32;
                                                while iteration < 3 {
                                                    if iteration == 2 {
                                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                    } else if iteration == 0
                                                        && {
                                                            bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceSimplifiedOptimizationReducer::projection::<Tuple<Word64, Word32>, 1>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), tuple)), ConstOrV::<Word32, u32>::new(TryChangeOp::SUCCESS_VALUE)), BranchHint::None), &raw mut state) as i32;
                                                            bound
                                                        } != 0
                                                    {
                                                        VariableReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>::set_variable::<AssemblerSimplifiedOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), value, AssemblerOpInterfaceSimplifiedOptimizationReducer::change_int64_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceSimplifiedOptimizationReducer::projection_word_with_bits::<Tuple<Word64, Word32>, 0>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), tuple))).base);
                                                    } else if iteration == 1
                                                        && {
                                                            bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                            bound
                                                        } != 0
                                                    {
                                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::runtime_abort::<SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>, ExplicitTruncationReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AbortReason::FastCallFallbackInvalid);
                                                    }
                                                    if bound != 0 {
                                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                    }
                                                    bound = false as i32;
                                                    iteration += 1;
                                                }
                                            }
                                        } else if iteration == 1
                                            && {
                                                bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer::runtime_abort::<
                                                SimplifiedOptimizationReducer<
                                                    VariableReducer<
                                                        EmitProjectionReducer<
                                                            ValueNumberingReducer<
                                                                AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                            >,
                                                        >,
                                                    >,
                                                >,
                                                ExplicitTruncationReducer,
                                                (),
                                                (),
                                                (),
                                                (),
                                            >(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                AbortReason::FastCallFallbackInvalid,
                                            );
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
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
                                    let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        } else if iteration == 0
                                            && {
                                                bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is_bigint(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result), BranchHint::True), &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            // Truncation from BigInt to int64 and uint64 is the
                                            // same.
                                            VariableReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>::set_variable::<AssemblerSimplifiedOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), value, AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_js_primitive_to_untagged(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<JSPrimitive>::from_v::<BigInt>(V::<BigInt>::cast::<Object>(result)), TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int64, TruncateJSPrimitiveToUntaggedOpInputAssumptions::BigInt).base);
                                        } else if iteration == 1
                                            && {
                                                bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer::runtime_abort::<
                                                SimplifiedOptimizationReducer<
                                                    VariableReducer<
                                                        EmitProjectionReducer<
                                                            ValueNumberingReducer<
                                                                AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                            >,
                                                        >,
                                                    >,
                                                >,
                                                ExplicitTruncationReducer,
                                                (),
                                                (),
                                                (),
                                                (),
                                            >(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                AbortReason::FastCallFallbackInvalid,
                                            );
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        }
                                        bound = false as i32;
                                        iteration += 1;
                                    }
                                }
                            } else {
                                {
                                    let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                        } else if iteration == 0
                                            && {
                                                bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is_number(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result), BranchHint::True), &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            let tuple = AssemblerOpInterfaceSimplifiedOptimizationReducer::try_truncate_float64_to_uint64::<SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>, ExplicitTruncationReducer, (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<index::Float64>::cast::<Untagged>(AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<JSPrimitive>::from_v::<Number>(V::<Number>::cast::<Object>(result)), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball)));
                                            {
                                                let mut state =
                                                    rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                                let mut iteration: i32 = 0;
                                                let mut bound = false as i32;
                                                while iteration < 3 {
                                                    if iteration == 2 {
                                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                    } else if iteration == 0
                                                        && {
                                                            bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceSimplifiedOptimizationReducer::projection::<Tuple<Word64, Word32>, 1>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), tuple)), ConstOrV::<Word32, u32>::new(TryChangeOp::SUCCESS_VALUE)), BranchHint::None), &raw mut state) as i32;
                                                            bound
                                                        } != 0
                                                    {
                                                        VariableReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>::set_variable::<AssemblerSimplifiedOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), value, AssemblerOpInterfaceSimplifiedOptimizationReducer::change_uint64_to_float64(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<Word64, usize>::from_v(AssemblerOpInterfaceSimplifiedOptimizationReducer::projection_word_with_bits::<Tuple<Word64, Word32>, 0>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), tuple))).base);
                                                    } else if iteration == 1
                                                        && {
                                                            bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                            bound
                                                        } != 0
                                                    {
                                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::runtime_abort::<SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>, ExplicitTruncationReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AbortReason::FastCallFallbackInvalid);
                                                    }
                                                    if bound != 0 {
                                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                                    }
                                                    bound = false as i32;
                                                    iteration += 1;
                                                }
                                            }
                                        } else if iteration == 1
                                            && {
                                                bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer::runtime_abort::<
                                                SimplifiedOptimizationReducer<
                                                    VariableReducer<
                                                        EmitProjectionReducer<
                                                            ValueNumberingReducer<
                                                                AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                            >,
                                                        >,
                                                    >,
                                                >,
                                                ExplicitTruncationReducer,
                                                (),
                                                (),
                                                (),
                                                (),
                                            >(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                AbortReason::FastCallFallbackInvalid,
                                            );
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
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
                                let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                                let mut iteration: i32 = 0;
                                let mut bound = false as i32;
                                while iteration < 3 {
                                    if iteration == 2 {
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_end_if(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            &raw mut state,
                                        );
                                    } else if iteration == 0
                                        && {
                                            bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConditionWithHint::new(AssemblerOpInterfaceSimplifiedOptimizationReducer::object_is_number(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), result), BranchHint::True), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        let f = V::<index::Float64>::cast::<Untagged>(AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_js_primitive_to_untagged(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), V::<JSPrimitive>::from_v::<Number>(V::<Number>::cast::<Object>(result)), ConvertJSPrimitiveToUntaggedOpUntaggedKind::Float64, ConvertJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball));
                                        if return_type == c_type_info_type::FLOAT32 {
                                            VariableReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>::set_variable::<AssemblerSimplifiedOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), value, AssemblerOpInterfaceSimplifiedOptimizationReducer::truncate_float64_to_float32(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), ConstOrV::<index::Float64, f64>::from_v(f)).base);
                                        } else {
                                            VariableReducer::<
                                                EmitProjectionReducer<
                                                    ValueNumberingReducer<
                                                        AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                    >,
                                                >,
                                            >::set_variable::<AssemblerSimplifiedOptimizationReducer>(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                                value,
                                                f.base,
                                            );
                                        }
                                    } else if iteration == 1
                                        && {
                                            bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state) as i32;
                                            bound
                                        } != 0
                                    {
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::runtime_abort::<
                                            SimplifiedOptimizationReducer<
                                                VariableReducer<
                                                    EmitProjectionReducer<
                                                        ValueNumberingReducer<
                                                            AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                        >,
                                                    >,
                                                >,
                                            >,
                                            ExplicitTruncationReducer,
                                            (),
                                            (),
                                            (),
                                            (),
                                        >(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                            AbortReason::FastCallFallbackInvalid,
                                        );
                                    }
                                    if bound != 0 {
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), &raw mut state);
                                    }
                                    bound = false as i32;
                                    iteration += 1;
                                }
                            }
                            return;
                        }
                        c_type_info_type::POINTER => {
                            VariableReducer::<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >::set_variable::<AssemblerSimplifiedOptimizationReducer>(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                value,
                                result.base,
                            );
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
                rt::object!(SmallVector<OpIndex, 16>, arguments = <SmallVector<OpIndex, 16>>::construct::<{ INLINE_SIZE_16 }>());
                for i in 0..c_arg_count {
                    <SmallVector<OpIndex, 16>>::push_back(
                        arguments,
                        Self::map(this, NodeProperties::get_value_input(node, i)),
                    );
                }
                let data_argument = V::<Object>::from_op_index(Self::map(this, n.callback_data().to_node_ptr()));
                let context = V::<Context>::from_op_index(Self::map(this, n.context().to_node_ptr()));
                let parameters = operations::FastApiCallParameters::create(
                    c_function,
                    AssemblerSimplifiedOptimizationReducer::graph_zone(Self::asm(this)),
                );
                // There is one return in addition to the return value of the C function,
                // which indicates if a fast API call actually happened.
                let return_type = *CFunctionInfo::return_info((*parameters).c_signature());
                let return_count: i32 = 2;
                // Allocate the out_reps vector in the zone, so that it lives through the
                // whole compilation.
                let out_reps =
                    Zone::allocate_vector_2::<RegisterRepresentation>((*this).graph_zone, return_count as usize);
                *out_reps.index(0) = RegisterRepresentation::word32();
                *out_reps.index(1) = RegisterRepresentation::from_c_type_info(
                    return_type,
                    (*(*parameters).c_signature()).get_int64_representation(),
                );
                rt::object!(throwing_scope = GraphBuilderThrowingScope::construct(this, block, is_final_control));
                let fast_call_result = V::<Tuple<Word32, Any>>::from_op_index(
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::fast_api_call(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        frame_state,
                        data_argument,
                        context,
                        vector_of::<SmallVector<OpIndex, 16>, OpIndex>(arguments).to_op_index_vector(),
                        parameters,
                        out_reps.to_register_representation_vector(),
                    ),
                );
                let result_state = AssemblerOpInterfaceSimplifiedOptimizationReducer::projection::<Tuple<Word32, Any>, 0>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    fast_call_result,
                );
                let result_value =
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::projection_tuple::<Word32, Any, Any, 1>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        fast_call_result,
                        *out_reps.index(1),
                    );
                let result = VariableReducer::<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                >::new_variable(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), (*out_reps.index(1)).base
                );
                VariableReducer::<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                >::set_variable::<AssemblerSimplifiedOptimizationReducer>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    result,
                    result_value.base,
                );
                {
                    let mut state = rt::room!(ControlFlowHelperIfStateSimplifiedOptimizationReducer);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_end_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_bind_if(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                ConditionWithHint::new(
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_equal(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                        ConstOrV::<Word32, u32>::from_v(result_state),
                                        ConstOrV::<Word32, u32>::new(FastApiCallOp::FAILURE_VALUE),
                                    ),
                                    BranchHint::False,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            // We need to generate a fallback (both fast and slow call) in case
                            // the generated code might fail, in case e.g. a Smi was passed where
                            // a JSObject was expected and an error must be thrown.
                            // None of this usually holds true for Wasm functions with
                            // primitive types only, so we avoid generating an extra branch here.

                            let fallback_result = V::<Object>::cast::<AnyOrNone>(
                                AssemblerOpInterfaceSimplifiedOptimizationReducer::call_lazy_frame_state::<
                                    AnyOrNone,
                                    SimplifiedOptimizationReducer<
                                        VariableReducer<
                                            EmitProjectionReducer<
                                                ValueNumberingReducer<
                                                    AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                >,
                                            >,
                                        >,
                                    >,
                                    ExplicitTruncationReducer,
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                    V::<CallTarget>::from_op_index(slow_call_callee),
                                    OptionalV::<LazyFrameState>::from_v(frame_state),
                                    vector_of::<SmallVector<OpIndex, 16>, OpIndex>(slow_call_arguments)
                                        .to_op_index_vector(),
                                    TSCallDescriptor::create(
                                        FastApiCallParameters::descriptor(params),
                                        CanThrow::new(true),
                                        LazyDeoptOnThrow::new(false),
                                        AssemblerSimplifiedOptimizationReducer::graph_zone(Self::asm(this)),
                                        std::ptr::null::<JSWasmCallParameters>(),
                                    ),
                                    OpEffects::new().can_call_anything(),
                                ),
                            );
                            convert_fallback_return(
                                result,
                                (*(*parameters).c_signature()).get_int64_representation(),
                                return_type.get_type(),
                                fallback_result,
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterfaceSimplifiedOptimizationReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration += 1;
                    }
                }
                let mut value = V::<Any>::from_op_index(VariableReducer::<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                >::get_variable(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    result,
                ));
                value.base
            }
            Some(IrOpcodeValue::RuntimeAbort) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::runtime_abort::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)), abort_reason_of(Node::op(node))
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::DateNow) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::call_runtime_no_arguments::<
                    Number,
                    { DateCurrentTime::FUNCTION as i32 },
                    DateCurrentTime,
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::no_context_constant(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(
                        Self::asm(this)
                    )),
                    &NoArguments { _empty: 0 },
                )
                .base
            }
            Some(IrOpcodeValue::EnsureWritableFastElements) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::ensure_writable_fast_elements::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::MaybeGrowFastElements) => {
                let params = grow_fast_elements_parameters_of(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::maybe_grow_fast_elements::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 3))),
                    *dominating_frame_state,
                    GrowFastElementsParameters::mode(params),
                    *GrowFastElementsParameters::feedback(params),
                )
                .base
            }
            Some(IrOpcodeValue::TransitionElementsKind) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::transition_elements_kind(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<HeapObject>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    elements_transition_of(Node::op(node)),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::TransitionElementsKindOrCheckMap) => {
                let receiver = V::<HeapObject>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                let map = AssemblerOpInterfaceSimplifiedOptimizationReducer::load_map_field_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_v::<HeapObject>(receiver),
                    SharedFlag::new(false),
                );
                AssemblerOpInterfaceSimplifiedOptimizationReducer::transition_elements_kind_or_check_map::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    receiver,
                    map,
                    *dominating_frame_state,
                    elements_transition_with_multiple_sources_of(Node::op(node)),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::AssertType) => {
                let mut type_ = *op_parameter::<Type, OpEqualTo<Type>, OpHash<Type>>(Node::op(node));
                check!(Type::can_be_asserted(&raw const type_), c"type.CanBeAsserted()");
                let allocated_type: V<TurbofanType> = {
                    rt::scoped!(OptionalUnparkedScope, unparked_scope = OptionalUnparkedScope::new());
                    if LocalHeap::is_parked(LocalHeap::current()) {
                        OptionalUnparkedScope::emplace::<LocalIsolate>(
                            &raw mut unparked_scope,
                            &mut Isolate::main_thread_local_isolate((*this).isolate),
                        );
                    }
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::heap_constant::<
                        TurbofanType,
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Type::allocate_on_heap(&raw mut type_, Isolate::factory((*this).isolate)),
                    )
                };
                AssemblerOpInterfaceSimplifiedOptimizationReducer::call_builtin_context_check_turbofan_type(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::no_context_constant(rt::base_after::<
                        AssemblerData,
                        _,
                        _,
                    >(
                        Self::asm(this)
                    )),
                    &CheckTurbofanTypeArguments {
                        value: V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                        expected_type: allocated_type,
                        node_id: AssemblerOpInterfaceSimplifiedOptimizationReducer::tag_smi::<
                            SimplifiedOptimizationReducer<
                                VariableReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                    >,
                                >,
                            >,
                            ExplicitTruncationReducer,
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            ConstOrV::<Word32, u32>::new(Node::id(node)),
                        ),
                    },
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::FindOrderedHashMapEntry) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::find_ordered_hash_map_entry(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Smi>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::FindOrderedHashSetEntry) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::find_ordered_hash_set_entry(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Smi>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::FindOrderedHashMapEntryForInt32Key) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::find_ordered_hash_map_entry_for_int32_key(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::WeakCollectionGet) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::weak_collection_get::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<JSWeakCollection>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                )
                .base
            }
            Some(IrOpcodeValue::BeginRegion) => {
                (*this).inside_region = true;
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::FinishRegion) => {
                (*this).inside_region = false;
                Self::map(this, Node::input_at(node, 0))
            }
            Some(IrOpcodeValue::TypeGuard) => Self::map(this, Node::input_at(node, 0)),
            Some(IrOpcodeValue::AbortCSADcheck) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::abort_csa_dcheck(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<String>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::DebugBreak) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::debug_break::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)));
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Comment) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::comment(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    *op_parameter::<*const i8, OpEqualTo<*const i8>, OpHash<*const i8>>(Node::op(node)),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::Assert) => {
                assert_parameters_of(Node::op(node));
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::BitcastTaggedToWordForTagAndSmiBits) => {
                // Currently this is only used by the CSA pipeline.
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bitcast_tagged_to_word_ptr_for_tag_and_smi_bits(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::BitcastWordToTaggedSigned) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::bitcast_word_ptr_to_smi_2::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                )
                .base
            }
            Some(IrOpcodeValue::Word32AtomicLoad | IrOpcodeValue::Word64AtomicLoad) => {
                let mut base = Self::map(this, Node::input_at(node, 0));
                let mut offset = Self::map(this, Node::input_at(node, 1));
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
                    result_rep = if matches!(Node::opcode(node), IrOpcodeValue::Word32AtomicLoad) {
                        RegisterRepresentation::word32()
                    } else {
                        RegisterRepresentation::word64()
                    };
                    return AssemblerOpInterfaceSimplifiedOptimizationReducer::tagged_bitcast::<SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>, ExplicitTruncationReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), AssemblerOpInterfaceSimplifiedOptimizationReducer::load_optional_op_index_register_representation_i32_2::<SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>, ExplicitTruncationReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), base, OptionalOpIndex::from_op_index(offset), kind, MemoryRepresentation::from_register_representation(result_rep, true), result_rep, 0, 0), result_rep, RegisterRepresentation::tagged(), TaggedBitcastOpKind::Any);
                }
                AssemblerOpInterfaceSimplifiedOptimizationReducer::load_optional_op_index_register_representation_i32_2::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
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
                let mut base = Self::map(this, Node::input_at(node, 0));
                let mut offset = Self::map(this, Node::input_at(node, 1));
                let mut value = Self::map(this, Node::input_at(node, 2));
                let p = atomic_store_parameters_of(Node::op(node));
                let mut kind: LoadOpKind = match (*p).kind() {
                    MemoryAccessKind::Normal => LoadOpKind::raw_aligned().atomic(),
                    MemoryAccessKind::Unaligned => unreachable!(),
                    MemoryAccessKind::Trapping => LoadOpKind::trapping(),
                };
                AssemblerOpInterfaceSimplifiedOptimizationReducer::store_optional_op_index_atomic_memory_order_write_barrier_kind_2::<SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>>, ExplicitTruncationReducer, (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), base, OptionalOpIndex::from_op_index(offset), value, kind, MemoryRepresentation::from_machine_representation((*p).representation()), (*p).write_barrier_kind(), optional::<u8>::from_v((*p).order()), 0, 0, true, TRUSTED_POINTER_NULL_TAG);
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
                let mut base = Self::map(this, Node::input_at(node, input_index));
                input_index = input_index.wrapping_add(1);
                let mut offset = Self::map(this, Node::input_at(node, input_index));
                input_index = input_index.wrapping_add(1);
                let mut expected = OpIndex::new();
                if matches!(Node::opcode(node), IrOpcodeValue::Word32AtomicCompareExchange)
                    || matches!(Node::opcode(node), IrOpcodeValue::Word64AtomicCompareExchange)
                {
                    expected = Self::map(this, Node::input_at(node, input_index));
                    input_index = input_index.wrapping_add(1);
                }
                let mut value = Self::map(this, Node::input_at(node, input_index));
                input_index = input_index.wrapping_add(1);
                let p = atomic_op_parameters_of(Node::op(node));
                match Node::opcode(node) {
                    IrOpcodeValue::Word32AtomicAdd => AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_rmw::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Any>::from_op_index(base),
                        V::<Word64>::from_op_index(offset),
                        value,
                        AtomicRMWOpBinOp::Add,
                        RegisterRepresentation::word32(),
                        MemoryRepresentation::from_machine_type(p.type_()),
                        p.kind(),
                        RegisterRepresentation::word_ptr(),
                    ),
                    IrOpcodeValue::Word32AtomicSub => AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_rmw::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Any>::from_op_index(base),
                        V::<Word64>::from_op_index(offset),
                        value,
                        AtomicRMWOpBinOp::Sub,
                        RegisterRepresentation::word32(),
                        MemoryRepresentation::from_machine_type(p.type_()),
                        p.kind(),
                        RegisterRepresentation::word_ptr(),
                    ),
                    IrOpcodeValue::Word32AtomicAnd => AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_rmw::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Any>::from_op_index(base),
                        V::<Word64>::from_op_index(offset),
                        value,
                        AtomicRMWOpBinOp::And,
                        RegisterRepresentation::word32(),
                        MemoryRepresentation::from_machine_type(p.type_()),
                        p.kind(),
                        RegisterRepresentation::word_ptr(),
                    ),
                    IrOpcodeValue::Word32AtomicOr => AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_rmw::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Any>::from_op_index(base),
                        V::<Word64>::from_op_index(offset),
                        value,
                        AtomicRMWOpBinOp::Or,
                        RegisterRepresentation::word32(),
                        MemoryRepresentation::from_machine_type(p.type_()),
                        p.kind(),
                        RegisterRepresentation::word_ptr(),
                    ),
                    IrOpcodeValue::Word32AtomicXor => AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_rmw::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Any>::from_op_index(base),
                        V::<Word64>::from_op_index(offset),
                        value,
                        AtomicRMWOpBinOp::Xor,
                        RegisterRepresentation::word32(),
                        MemoryRepresentation::from_machine_type(p.type_()),
                        p.kind(),
                        RegisterRepresentation::word_ptr(),
                    ),
                    IrOpcodeValue::Word32AtomicExchange => {
                        AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_rmw::<
                            SimplifiedOptimizationReducer<
                                VariableReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                    >,
                                >,
                            >,
                            ExplicitTruncationReducer,
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Any>::from_op_index(base),
                            V::<Word64>::from_op_index(offset),
                            value,
                            AtomicRMWOpBinOp::Exchange,
                            RegisterRepresentation::word32(),
                            MemoryRepresentation::from_machine_type(p.type_()),
                            p.kind(),
                            RegisterRepresentation::word_ptr(),
                        )
                    }
                    IrOpcodeValue::Word64AtomicAdd => AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_rmw::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Any>::from_op_index(base),
                        V::<Word64>::from_op_index(offset),
                        value,
                        AtomicRMWOpBinOp::Add,
                        RegisterRepresentation::word64(),
                        MemoryRepresentation::from_machine_type(p.type_()),
                        p.kind(),
                        RegisterRepresentation::word_ptr(),
                    ),
                    IrOpcodeValue::Word64AtomicSub => AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_rmw::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Any>::from_op_index(base),
                        V::<Word64>::from_op_index(offset),
                        value,
                        AtomicRMWOpBinOp::Sub,
                        RegisterRepresentation::word64(),
                        MemoryRepresentation::from_machine_type(p.type_()),
                        p.kind(),
                        RegisterRepresentation::word_ptr(),
                    ),
                    IrOpcodeValue::Word64AtomicAnd => AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_rmw::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Any>::from_op_index(base),
                        V::<Word64>::from_op_index(offset),
                        value,
                        AtomicRMWOpBinOp::And,
                        RegisterRepresentation::word64(),
                        MemoryRepresentation::from_machine_type(p.type_()),
                        p.kind(),
                        RegisterRepresentation::word_ptr(),
                    ),
                    IrOpcodeValue::Word64AtomicOr => AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_rmw::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Any>::from_op_index(base),
                        V::<Word64>::from_op_index(offset),
                        value,
                        AtomicRMWOpBinOp::Or,
                        RegisterRepresentation::word64(),
                        MemoryRepresentation::from_machine_type(p.type_()),
                        p.kind(),
                        RegisterRepresentation::word_ptr(),
                    ),
                    IrOpcodeValue::Word64AtomicXor => AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_rmw::<
                        SimplifiedOptimizationReducer<
                            VariableReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                >,
                            >,
                        >,
                        ExplicitTruncationReducer,
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        V::<Any>::from_op_index(base),
                        V::<Word64>::from_op_index(offset),
                        value,
                        AtomicRMWOpBinOp::Xor,
                        RegisterRepresentation::word64(),
                        MemoryRepresentation::from_machine_type(p.type_()),
                        p.kind(),
                        RegisterRepresentation::word_ptr(),
                    ),
                    IrOpcodeValue::Word64AtomicExchange => {
                        AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_rmw::<
                            SimplifiedOptimizationReducer<
                                VariableReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                    >,
                                >,
                            >,
                            ExplicitTruncationReducer,
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Any>::from_op_index(base),
                            V::<Word64>::from_op_index(offset),
                            value,
                            AtomicRMWOpBinOp::Exchange,
                            RegisterRepresentation::word64(),
                            MemoryRepresentation::from_machine_type(p.type_()),
                            p.kind(),
                            RegisterRepresentation::word_ptr(),
                        )
                    }
                    IrOpcodeValue::Word32AtomicCompareExchange => {
                        AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_compare_exchange::<
                            SimplifiedOptimizationReducer<
                                VariableReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                    >,
                                >,
                            >,
                            ExplicitTruncationReducer,
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Any>::from_op_index(base),
                            V::<Word64>::from_op_index(offset),
                            expected,
                            value,
                            RegisterRepresentation::word32(),
                            MemoryRepresentation::from_machine_type(p.type_()),
                            p.kind(),
                            RegisterRepresentation::word_ptr(),
                        )
                    }
                    IrOpcodeValue::Word64AtomicCompareExchange => {
                        AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_compare_exchange::<
                            SimplifiedOptimizationReducer<
                                VariableReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                    >,
                                >,
                            >,
                            ExplicitTruncationReducer,
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                            V::<Any>::from_op_index(base),
                            V::<Word64>::from_op_index(offset),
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
                AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_word32_pair_load(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    OptionalV::<Word64>::from_index_op_index(Self::map(this, Node::input_at(node, 1))),
                    0,
                )
            }
            Some(IrOpcodeValue::Word32AtomicPairStore) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_word32_pair_store(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    OptionalV::<Word64>::from_index_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 3))),
                    0,
                )
            }
            Some(IrOpcodeValue::Word32AtomicPairAdd) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_word32_pair_binop(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    OptionalV::<Word64>::from_index_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 3))),
                    AtomicRMWOpBinOp::Add,
                    0,
                )
            }
            Some(IrOpcodeValue::Word32AtomicPairSub) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_word32_pair_binop(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    OptionalV::<Word64>::from_index_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 3))),
                    AtomicRMWOpBinOp::Sub,
                    0,
                )
            }
            Some(IrOpcodeValue::Word32AtomicPairAnd) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_word32_pair_binop(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    OptionalV::<Word64>::from_index_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 3))),
                    AtomicRMWOpBinOp::And,
                    0,
                )
            }
            Some(IrOpcodeValue::Word32AtomicPairOr) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_word32_pair_binop(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    OptionalV::<Word64>::from_index_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 3))),
                    AtomicRMWOpBinOp::Or,
                    0,
                )
            }
            Some(IrOpcodeValue::Word32AtomicPairXor) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_word32_pair_binop(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    OptionalV::<Word64>::from_index_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 3))),
                    AtomicRMWOpBinOp::Xor,
                    0,
                )
            }
            Some(IrOpcodeValue::Word32AtomicPairExchange) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_word32_pair_binop(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    OptionalV::<Word64>::from_index_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 3))),
                    AtomicRMWOpBinOp::Exchange,
                    0,
                )
            }
            Some(IrOpcodeValue::Word32AtomicPairCompareExchange) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::atomic_word32_pair_compare_exchange(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    OptionalV::<Word64>::from_index_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 4))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 5))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 3))),
                    0,
                )
            }
            Some(IrOpcodeValue::MemoryBarrier) => AssemblerOpInterfaceSimplifiedOptimizationReducer::memory_barrier::<
                SimplifiedOptimizationReducer<
                    VariableReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
                    >,
                >,
                ExplicitTruncationReducer,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                *op_parameter::<AtomicMemoryOrder, OpEqualTo<AtomicMemoryOrder>, OpHash<AtomicMemoryOrder>>(Node::op(
                    node,
                )),
            ),
            Some(IrOpcodeValue::I8x16Eq) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I8x16Eq,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16Ne) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I8x16Ne,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16GtS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I8x16GtS,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16GtU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I8x16GtU,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16GeS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I8x16GeS,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16GeU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I8x16GeU,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8Eq) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8Eq,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8Ne) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8Ne,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8GtS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8GtS,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8GtU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8GtU,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8GeS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8GeS,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8GeU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8GeU,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4Eq) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I32x4Eq,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4Ne) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I32x4Ne,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4GtS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I32x4GtS,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4GtU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I32x4GtU,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4GeS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I32x4GeS,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4GeU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I32x4GeU,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Eq) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F32x4Eq,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Ne) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F32x4Ne,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Lt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F32x4Lt,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Le) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F32x4Le,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Eq) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F64x2Eq,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Ne) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F64x2Ne,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Lt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F64x2Lt,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Le) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F64x2Le,
                )
                .base
            }
            Some(IrOpcodeValue::S128And) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::S128And,
                )
                .base
            }
            Some(IrOpcodeValue::S128AndNot) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::S128AndNot,
                )
                .base
            }
            Some(IrOpcodeValue::S128Or) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::S128Or,
                )
                .base
            }
            Some(IrOpcodeValue::S128Xor) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::S128Xor,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16SConvertI16x8) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I8x16SConvertI16x8,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16UConvertI16x8) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I8x16UConvertI16x8,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16Add) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I8x16Add,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16AddSatS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I8x16AddSatS,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16AddSatU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I8x16AddSatU,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16Sub) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I8x16Sub,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16SubSatS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I8x16SubSatS,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16SubSatU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I8x16SubSatU,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16MinS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I8x16MinS,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16MinU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I8x16MinU,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16MaxS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I8x16MaxS,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16MaxU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I8x16MaxU,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16RoundingAverageU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I8x16RoundingAverageU,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8Q15MulRSatS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8Q15MulRSatS,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8SConvertI32x4) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8SConvertI32x4,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8UConvertI32x4) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8UConvertI32x4,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8Add) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8Add,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8AddSatS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8AddSatS,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8AddSatU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8AddSatU,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8Sub) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8Sub,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8SubSatS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8SubSatS,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8SubSatU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8SubSatU,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8Mul) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8Mul,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8MinS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8MinS,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8MinU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8MinU,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8MaxS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8MaxS,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8MaxU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8MaxU,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8RoundingAverageU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8RoundingAverageU,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4Add) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I32x4Add,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4Sub) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I32x4Sub,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4Mul) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I32x4Mul,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4MinS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I32x4MinS,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4MinU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I32x4MinU,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4MaxS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I32x4MaxS,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4MaxU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I32x4MaxU,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4DotI16x8S) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I32x4DotI16x8S,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2Add) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I64x2Add,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2Sub) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I64x2Sub,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2Mul) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I64x2Mul,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2Eq) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I64x2Eq,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2Ne) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I64x2Ne,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2GtS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I64x2GtS,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2GeS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I64x2GeS,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Add) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F32x4Add,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Sub) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F32x4Sub,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Mul) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F32x4Mul,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Div) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F32x4Div,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Min) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F32x4Min,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Max) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F32x4Max,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Pmin) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F32x4Pmin,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Pmax) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F32x4Pmax,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Add) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F64x2Add,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Sub) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F64x2Sub,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Mul) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F64x2Mul,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Div) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F64x2Div,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Min) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F64x2Min,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Max) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F64x2Max,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Pmin) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F64x2Pmin,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Pmax) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F64x2Pmax,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4RelaxedMin) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F32x4RelaxedMin,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4RelaxedMax) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F32x4RelaxedMax,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2RelaxedMin) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F64x2RelaxedMin,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2RelaxedMax) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::F64x2RelaxedMax,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8RelaxedQ15MulRS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8RelaxedQ15MulRS,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8DotI8x16I7x16S) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8DotI8x16I7x16S,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8ExtMulLowI8x16S) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8ExtMulLowI8x16S,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8ExtMulHighI8x16S) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8ExtMulHighI8x16S,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8ExtMulLowI8x16U) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8ExtMulLowI8x16U,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8ExtMulHighI8x16U) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I16x8ExtMulHighI8x16U,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4ExtMulLowI16x8S) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I32x4ExtMulLowI16x8S,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4ExtMulHighI16x8S) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I32x4ExtMulHighI16x8S,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4ExtMulLowI16x8U) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I32x4ExtMulLowI16x8U,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4ExtMulHighI16x8U) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I32x4ExtMulHighI16x8U,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2ExtMulLowI32x4S) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I64x2ExtMulLowI32x4S,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2ExtMulHighI32x4S) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I64x2ExtMulHighI32x4S,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2ExtMulLowI32x4U) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I64x2ExtMulLowI32x4U,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2ExtMulHighI32x4U) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    Simd128BinopOpKind::I64x2ExtMulHighI32x4U,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16Swizzle) => {
                let relaxed = *op_parameter::<bool, OpEqualTo<bool>, OpHash<bool>>(Node::op(node));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_binop_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    if relaxed { Simd128BinopOpKind::I8x16RelaxedSwizzle } else { Simd128BinopOpKind::I8x16Swizzle },
                )
                .base
            }
            Some(IrOpcodeValue::S128Not) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::S128Not,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4DemoteF64x2Zero) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F32x4DemoteF64x2Zero,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2PromoteLowF32x4) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F64x2PromoteLowF32x4,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16Abs) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I8x16Abs,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16Neg) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I8x16Neg,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16Popcnt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I8x16Popcnt,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8ExtAddPairwiseI8x16S) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I16x8ExtAddPairwiseI8x16S,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8ExtAddPairwiseI8x16U) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I16x8ExtAddPairwiseI8x16U,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4ExtAddPairwiseI16x8S) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I32x4ExtAddPairwiseI16x8S,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4ExtAddPairwiseI16x8U) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I32x4ExtAddPairwiseI16x8U,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8Abs) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I16x8Abs,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8Neg) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I16x8Neg,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4Abs) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I32x4Abs,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4Neg) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I32x4Neg,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2Abs) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I64x2Abs,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2Neg) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I64x2Neg,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Abs) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F32x4Abs,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Neg) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F32x4Neg,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Sqrt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F32x4Sqrt,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Abs) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F64x2Abs,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Neg) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F64x2Neg,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Sqrt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F64x2Sqrt,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4SConvertF32x4) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I32x4SConvertF32x4,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4UConvertF32x4) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I32x4UConvertF32x4,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4SConvertI32x4) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F32x4SConvertI32x4,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4UConvertI32x4) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F32x4UConvertI32x4,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4TruncSatF64x2SZero) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I32x4TruncSatF64x2SZero,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4TruncSatF64x2UZero) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I32x4TruncSatF64x2UZero,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2ConvertLowI32x4S) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F64x2ConvertLowI32x4S,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2ConvertLowI32x4U) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F64x2ConvertLowI32x4U,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4RelaxedTruncF32x4S) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I32x4RelaxedTruncF32x4S,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4RelaxedTruncF32x4U) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I32x4RelaxedTruncF32x4U,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4RelaxedTruncF64x2SZero) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I32x4RelaxedTruncF64x2SZero,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4RelaxedTruncF64x2UZero) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I32x4RelaxedTruncF64x2UZero,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8SConvertI8x16Low) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I16x8SConvertI8x16Low,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8SConvertI8x16High) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I16x8SConvertI8x16High,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8UConvertI8x16Low) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I16x8UConvertI8x16Low,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8UConvertI8x16High) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I16x8UConvertI8x16High,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4SConvertI16x8Low) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I32x4SConvertI16x8Low,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4SConvertI16x8High) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I32x4SConvertI16x8High,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4UConvertI16x8Low) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I32x4UConvertI16x8Low,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4UConvertI16x8High) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I32x4UConvertI16x8High,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2SConvertI32x4Low) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I64x2SConvertI32x4Low,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2SConvertI32x4High) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I64x2SConvertI32x4High,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2UConvertI32x4Low) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I64x2UConvertI32x4Low,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2UConvertI32x4High) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I64x2UConvertI32x4High,
                )
                .base
            }
            Some(IrOpcodeValue::F16x8Abs) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F16x8Abs,
                )
                .base
            }
            Some(IrOpcodeValue::F16x8Neg) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F16x8Neg,
                )
                .base
            }
            Some(IrOpcodeValue::F16x8Sqrt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F16x8Sqrt,
                )
                .base
            }
            Some(IrOpcodeValue::F16x8Ceil) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F16x8Ceil,
                )
                .base
            }
            Some(IrOpcodeValue::F16x8Floor) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F16x8Floor,
                )
                .base
            }
            Some(IrOpcodeValue::F16x8Trunc) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F16x8Trunc,
                )
                .base
            }
            Some(IrOpcodeValue::F16x8NearestInt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F16x8NearestInt,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8SConvertF16x8) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I16x8SConvertF16x8,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8UConvertF16x8) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::I16x8UConvertF16x8,
                )
                .base
            }
            Some(IrOpcodeValue::F16x8SConvertI16x8) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F16x8SConvertI16x8,
                )
                .base
            }
            Some(IrOpcodeValue::F16x8UConvertI16x8) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F16x8UConvertI16x8,
                )
                .base
            }
            Some(IrOpcodeValue::F16x8DemoteF32x4Zero) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F16x8DemoteF32x4Zero,
                )
                .base
            }
            Some(IrOpcodeValue::F16x8DemoteF64x2Zero) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F16x8DemoteF64x2Zero,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4PromoteLowF16x8) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F32x4PromoteLowF16x8,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Ceil) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F32x4Ceil,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Floor) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F32x4Floor,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Trunc) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F32x4Trunc,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4NearestInt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F32x4NearestInt,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Ceil) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F64x2Ceil,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Floor) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F64x2Floor,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Trunc) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F64x2Trunc,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2NearestInt) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::F64x2NearestInt,
                )
                .base
            }
            Some(IrOpcodeValue::Simd128ReverseBytes) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_unary_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128UnaryOpKind::Simd128ReverseBytes,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16Shl) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_shift_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Self::map_as::<Word32>(this, Node::input_at(node, 1)),
                    Simd128ShiftOpKind::I8x16Shl,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16ShrS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_shift_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Self::map_as::<Word32>(this, Node::input_at(node, 1)),
                    Simd128ShiftOpKind::I8x16ShrS,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16ShrU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_shift_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Self::map_as::<Word32>(this, Node::input_at(node, 1)),
                    Simd128ShiftOpKind::I8x16ShrU,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8Shl) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_shift_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Self::map_as::<Word32>(this, Node::input_at(node, 1)),
                    Simd128ShiftOpKind::I16x8Shl,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8ShrS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_shift_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Self::map_as::<Word32>(this, Node::input_at(node, 1)),
                    Simd128ShiftOpKind::I16x8ShrS,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8ShrU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_shift_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Self::map_as::<Word32>(this, Node::input_at(node, 1)),
                    Simd128ShiftOpKind::I16x8ShrU,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4Shl) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_shift_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Self::map_as::<Word32>(this, Node::input_at(node, 1)),
                    Simd128ShiftOpKind::I32x4Shl,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4ShrS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_shift_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Self::map_as::<Word32>(this, Node::input_at(node, 1)),
                    Simd128ShiftOpKind::I32x4ShrS,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4ShrU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_shift_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Self::map_as::<Word32>(this, Node::input_at(node, 1)),
                    Simd128ShiftOpKind::I32x4ShrU,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2Shl) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_shift_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Self::map_as::<Word32>(this, Node::input_at(node, 1)),
                    Simd128ShiftOpKind::I64x2Shl,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2ShrS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_shift_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Self::map_as::<Word32>(this, Node::input_at(node, 1)),
                    Simd128ShiftOpKind::I64x2ShrS,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2ShrU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_shift_explicit_truncation_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Self::map_as::<Word32>(this, Node::input_at(node, 1)),
                    Simd128ShiftOpKind::I64x2ShrU,
                )
                .base
            }
            Some(IrOpcodeValue::V128AnyTrue) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_test::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128TestOpKind::V128AnyTrue,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16AllTrue) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_test::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128TestOpKind::I8x16AllTrue,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16BitMask) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_test::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128TestOpKind::I8x16BitMask,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8AllTrue) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_test::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128TestOpKind::I16x8AllTrue,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8BitMask) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_test::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128TestOpKind::I16x8BitMask,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4AllTrue) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_test::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128TestOpKind::I32x4AllTrue,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4BitMask) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_test::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128TestOpKind::I32x4BitMask,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2AllTrue) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_test::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128TestOpKind::I64x2AllTrue,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2BitMask) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_test::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128TestOpKind::I64x2BitMask,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16Splat) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_splat_2::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Any>(this, Node::input_at(node, 0)),
                    Simd128SplatOpKind::I8x16,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8Splat) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_splat_2::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Any>(this, Node::input_at(node, 0)),
                    Simd128SplatOpKind::I16x8,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4Splat) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_splat_2::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Any>(this, Node::input_at(node, 0)),
                    Simd128SplatOpKind::I32x4,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2Splat) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_splat_2::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Any>(this, Node::input_at(node, 0)),
                    Simd128SplatOpKind::I64x2,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Splat) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_splat_2::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Any>(this, Node::input_at(node, 0)),
                    Simd128SplatOpKind::F32x4,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Splat) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_splat_2::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Any>(this, Node::input_at(node, 0)),
                    Simd128SplatOpKind::F64x2,
                )
                .base
            }
            Some(IrOpcodeValue::F16x8Splat) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_splat_2::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Any>(this, Node::input_at(node, 0)),
                    Simd128SplatOpKind::F16x8,
                )
                .base
            }
            Some(IrOpcodeValue::S128Select) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_ternary(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    Simd128TernaryOpKind::S128Select,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16RelaxedLaneSelect) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_ternary(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    Simd128TernaryOpKind::I8x16RelaxedLaneSelect,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8RelaxedLaneSelect) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_ternary(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    Simd128TernaryOpKind::I16x8RelaxedLaneSelect,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4RelaxedLaneSelect) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_ternary(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    Simd128TernaryOpKind::I32x4RelaxedLaneSelect,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2RelaxedLaneSelect) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_ternary(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    Simd128TernaryOpKind::I64x2RelaxedLaneSelect,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Qfma) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_ternary(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    Simd128TernaryOpKind::F32x4Qfma,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4Qfms) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_ternary(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    Simd128TernaryOpKind::F32x4Qfms,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Qfma) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_ternary(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    Simd128TernaryOpKind::F64x2Qfma,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2Qfms) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_ternary(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    Simd128TernaryOpKind::F64x2Qfms,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4DotI8x16I7x16AddS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_ternary(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    Simd128TernaryOpKind::I32x4DotI8x16I7x16AddS,
                )
                .base
            }
            Some(IrOpcodeValue::F16x8Qfma) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_ternary(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    Simd128TernaryOpKind::F16x8Qfma,
                )
                .base
            }
            Some(IrOpcodeValue::F16x8Qfms) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_ternary(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 1))),
                    V::<Simd128>::from_op_index(Self::map(this, Node::input_at(node, 2))),
                    Simd128TernaryOpKind::F16x8Qfms,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16ExtractLaneS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_extract_lane(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128ExtractLaneOpKind::I8x16S,
                    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16ExtractLaneU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_extract_lane(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128ExtractLaneOpKind::I8x16U,
                    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8ExtractLaneS) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_extract_lane(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128ExtractLaneOpKind::I16x8S,
                    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8ExtractLaneU) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_extract_lane(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128ExtractLaneOpKind::I16x8U,
                    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4ExtractLane) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_extract_lane(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128ExtractLaneOpKind::I32x4,
                    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2ExtractLane) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_extract_lane(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128ExtractLaneOpKind::I64x2,
                    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4ExtractLane) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_extract_lane(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128ExtractLaneOpKind::F32x4,
                    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2ExtractLane) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_extract_lane(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Simd128ExtractLaneOpKind::F64x2,
                    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8,
                )
                .base
            }
            Some(IrOpcodeValue::I8x16ReplaceLane) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_replace_lane::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Self::map_as::<Any>(this, Node::input_at(node, 1)),
                    Simd128ReplaceLaneOpKind::I8x16,
                    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8,
                )
                .base
            }
            Some(IrOpcodeValue::I16x8ReplaceLane) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_replace_lane::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Self::map_as::<Any>(this, Node::input_at(node, 1)),
                    Simd128ReplaceLaneOpKind::I16x8,
                    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8,
                )
                .base
            }
            Some(IrOpcodeValue::I32x4ReplaceLane) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_replace_lane::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Self::map_as::<Any>(this, Node::input_at(node, 1)),
                    Simd128ReplaceLaneOpKind::I32x4,
                    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8,
                )
                .base
            }
            Some(IrOpcodeValue::I64x2ReplaceLane) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_replace_lane::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Self::map_as::<Any>(this, Node::input_at(node, 1)),
                    Simd128ReplaceLaneOpKind::I64x2,
                    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8,
                )
                .base
            }
            Some(IrOpcodeValue::F32x4ReplaceLane) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_replace_lane::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Self::map_as::<Any>(this, Node::input_at(node, 1)),
                    Simd128ReplaceLaneOpKind::F32x4,
                    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8,
                )
                .base
            }
            Some(IrOpcodeValue::F64x2ReplaceLane) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::simd128_replace_lane::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    Self::map_as::<Simd128>(this, Node::input_at(node, 0)),
                    Self::map_as::<Any>(this, Node::input_at(node, 1)),
                    Simd128ReplaceLaneOpKind::F64x2,
                    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u8,
                )
                .base
            }
            Some(IrOpcodeValue::LoadStackPointer) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::load_stack_pointer::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)))
            }
            Some(IrOpcodeValue::SetStackPointer) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::set_stack_pointer::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Word64>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                );
                OpIndex::invalid()
            }
            Some(IrOpcodeValue::JSStackCheck) => {
                let mut kind = JSStackCheckOpKind::FunctionEntry;
                match *op_parameter::<StackCheckKind, OpEqualTo<StackCheckKind>, OpHash<StackCheckKind>>(Node::op(node))
                {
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
                let context = V::<Context>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                let frame_state = Self::map_as::<LazyFrameState>(this, Node::input_at(node, 1));
                AssemblerOpInterfaceSimplifiedOptimizationReducer::js_stack_check(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    context,
                    OptionalV::<LazyFrameState>::from_v(frame_state),
                    kind,
                );
                if NodeProperties::is_exceptional_call(node, std::ptr::null_mut::<*mut Node>()) {
                    // js_stack_check in Turbofan have control projections (even though they
                    // can't throw, but I think that this is just to have uniform handling
                    // with other JS nodes).
                    AssemblerOpInterfaceSimplifiedOptimizationReducer::goto_variable_reducer(
                        rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                        Self::map_basic_block(this, BasicBlock::successor_at(block, 0)),
                    );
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
                let left_low = V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 0)));
                let left_high = V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 1)));
                let right_low = V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 2)));
                let right_high = V::<Word32>::from_op_index(Self::map(this, Node::input_at(node, 3)));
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
                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_pair_binop(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    left_low,
                    left_high,
                    right_low,
                    right_high,
                    kind,
                )
                .base
            }
            Some(IrOpcodeValue::GetContinuationPreservedEmbedderData) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::get_continuation_preserved_embedder_data::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(rt::base_after::<AssemblerData, _, _>(Self::asm(this)))
                .base
            }
            Some(IrOpcodeValue::SetContinuationPreservedEmbedderData) => {
                AssemblerOpInterfaceSimplifiedOptimizationReducer::set_continuation_preserved_embedder_data::<
                    SimplifiedOptimizationReducer<
                        VariableReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                            >,
                        >,
                    >,
                    ExplicitTruncationReducer,
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    V::<Object>::from_op_index(Self::map(this, Node::input_at(node, 0))),
                );
                OpIndex::invalid()
            }
            _ => {
                print_str(
                    print_operator(print_str(cerr.p(), c"unsupported node type: ".as_ptr()), Node::op(node)),
                    c"\n".as_ptr(),
                );
                Node::print_with_os(node, cerr.p(), 1);
                unimplemented!()
            }
        }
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

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/graph_builder.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
