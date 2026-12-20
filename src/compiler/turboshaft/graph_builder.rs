// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/graph-builder.cc

use crate::copies::lib::__ostream::basic_ostream::op_shl_char_traits_i8_i8_ptr;
use crate::imports::cerr;
use crate::include::v8_fast_api_calls::{
    CFunctionInfo, CFunctionInfo_Int64Representation, CTypeInfo_Type, c_function_info_int64_representation,
    c_type_info_type,
};
use crate::include::v8_internal::{Is64, kBoundedSizeShift, kHeapObjectTag};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::sort_i32_ptr_Lambda;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__numeric::iota::iota_i32_ptr_i32;
use crate::lib::__optional::comparison::__Cr_op_eq_T_nullopt_t_129_142c9;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_UnparkedScope_0, optional_d7a1,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::tuple_OpIndex_3aca;
use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::container_utils::all_equal_Uses_Node_ptr;
use crate::src::base::flags::{base_op_and_T_T_26ac5, base_op_and_T_T_da37f};
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::{
    FatalNoSecurityImpact, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_b1995,
    kUnimplementedCodeMessage,
};
use crate::src::base::numerics::safe_conversions::IsValueInRangeForNumericType_i32_isize;
use crate::src::base::small_vector::{
    SmallVector_Case_16, SmallVector_OpIndex_16, SmallVector_OpIndex_4, SmallVector_i32_16, base_kInlineSize_b0ac7,
    base_kInlineSize_d7631,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{VectorOf_265, base_VectorOf_T_256_5c07f};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::{abort_reason, bailout_reason};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::{allocation_type, branch_hint, kAdditiveSafeIntegerFeedbackShift, kTaggedAligned};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{
    ArgumentsStateTypeOf, AssertParametersOf, BranchHintOf, CallDescriptorOf, DeoptimizeParametersOf, FrameState,
    HeapConstantOf, IfValueParametersOf, LoadTrustedPointerParameters, ObjectIdOf, OsrValueIndexOf, ParameterIndexOf,
    ParameterInfoOf, PhiRepresentationOf, ProjectionIndexOf, RelocatablePtrConstantInfo, SelectParametersOf,
    StaticAssertSourceOf, TrapIdOf, TypedObjectStateInfo,
};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{StackCheckKind, check_for_minus_zero_mode, memory_access_kind, stack_check_kind};
use crate::src::compiler::heap_refs::{MapRef, ObjectRef, StringRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_operator::{
    AtomicLoadParametersOf, AtomicOpParametersOf, AtomicStoreParametersOf, LoadRepresentationOf, ShiftKindOf,
    StackCheckKindOf, StackSlotRepresentationOf, StoreRepresentation, StoreRepresentationOf, TruncateKind,
    UnalignedStoreRepresentationOf, shift_kind, truncate_kind,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::NodeAuxData;
use crate::src::compiler::node_matchers::{HeapObjectMatcher, ValueMatcher_Handle_HeapObject_25};
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::{
    OpEqualTo_f32, OpEqualTo_f64, OpHash_f32, OpHash_f64, OpParameter, Operator, compiler_OpEqualTo_686cf,
    compiler_OpHash_b52b5, op_shl,
};
use crate::src::compiler::schedule::{BasicBlock, Schedule};
use crate::src::compiler::simplified_operator::{
    AbortReasonOf, AllocateParametersOf, AllocationTypeOf, CheckBoundsParameters, CheckBoundsParametersOf,
    CheckFloat64HoleParameters, CheckFloat64HoleParametersOf, CheckHomomorphicParameters, CheckHomomorphicParametersOf,
    CheckIfParameters, CheckIfParametersOf, CheckMapsParameters, CheckMapsParametersOf, CheckMinusZeroModeOf,
    CheckMinusZeroParameters, CheckMinusZeroParametersOf, CheckParameters, CheckParametersOf,
    CheckTaggedInputParameters, CheckTaggedInputParametersOf, CompareMapsParametersOf, ConvertReceiverModeOf,
    DoubleMapParameterOf, ElementAccessOf, ElementsTransitionOf, ElementsTransitionWithMultipleSourcesOf,
    ExternalArrayTypeOf, FastApiCallNode, FastApiCallParameters, FastMapParameterOf, FeedbackCellOf, FieldAccessOf,
    FormalParameterCountOf, GrowFastElementsParameters, GrowFastElementsParametersOf, LoadDictionaryFieldParameters,
    LoadDictionaryFieldParametersOf, NewArgumentsElementsParametersOf, ObjectAccessOf, ValueTypeParameterOf,
    check_bounds_flag, check_tagged_input_mode,
};
use crate::src::compiler::state_values_utils::{StateValuesAccess, StateValuesAccess_iterator};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, AssemblerOpInterface_ControlFlowHelper_IfState, Assembler_ee4f, ConditionWithHint,
    EmitProjectionReducer, GraphEmitter_12ff, ReducerBase,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    builtin_CheckTurbofanType_Arguments, builtin_Typeof_Arguments,
};
use crate::src::compiler::turboshaft::call_descriptors_util::CallDescriptorBuilder_NoArguments;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData_Builder;
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OpIndexIterator};
use crate::src::compiler::turboshaft::index::{
    Any, CallTarget, ConstOrV_Float32_f32, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize,
    EagerFrameState, Float, FloatWithBits, LazyFrameState, None_, OpIndex, OptionalOpIndex, OptionalV,
    Tuple_Word32_Any, UntaggedUnion, V, V_AnyFrameState, V_Number, V_Untagged, Word, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    ConstantOp, ConvertJSPrimitiveToUntaggedOp, ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind, FastApiCallOp,
    JSStackCheckOp_Kind, LoadOp, LoadOp_Kind, OpEffects, OpMaskT_ConstantOp_cba1, Operation, OperationT,
    PendingLoopPhiOp, ShiftOp_Kind, SwitchOp_Case, TSCallDescriptor, TransitionAndStoreArrayElementOp_Kind,
    TryChangeOp, VariableData, Word32PairBinopOp_Kind, atomic_rmw_op_bin_op, big_int_binop_op_kind,
    change_or_deopt_op_kind, convert_js_primitive_to_untagged_op_input_assumptions,
    convert_js_primitive_to_untagged_op_untagged_kind, convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind,
    convert_js_primitive_to_untagged_or_deopt_op_untagged_kind, convert_op_kind,
    convert_untagged_to_js_primitive_op_input_interpretation, convert_untagged_to_js_primitive_op_js_primitive_kind,
    convert_word_to_smi_or_deopt_op_input_interpretation, double_array_min_max_op_kind, js_stack_check_op_kind,
    new_array_op_kind, numeric_kind, object_is_op_input_assumptions, object_is_op_kind, same_value_op_mode,
    select_op_implementation, shift_op_kind, simd128_binop_op_kind, simd128_extract_lane_op_kind,
    simd128_replace_lane_op_kind, simd128_shift_op_kind, simd128_splat_op_kind, simd128_ternary_op_kind,
    simd128_test_op_kind, simd128_unary_op_kind, string_comparison_op_kind, tagged_bitcast_op_kind,
    transition_and_store_array_element_op_kind, truncate_js_primitive_to_untagged_op_input_assumptions,
    truncate_js_primitive_to_untagged_op_untagged_kind, turboshaft_mask_dc9b0, turboshaft_value_bf85a,
    word32_pair_binop_op_kind,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind, turboshaft_pipeline_kind};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, MemoryRepresentation_Enum, RegisterRepresentation, WordRepresentation,
    memory_representation_enum, op_eq, op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::GrowingOpIndexSidetable;
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducer_52fc;
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTableKey, turboshaft_SnapshotTableEntry_13633};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::{op_eq_Enum_Enum_Enum, turboshaft_any_of_2aecf};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_ed69;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::write_barrier_kind::{WriteBarrierKind, kNoWriteBarrier};
use crate::src::copies::base::logging::CmpEQImpl_7eb8;
use crate::src::copies::lib::tuple::{__tuple_impl_fa08, get_0_OpIndex_496e, get_1_OpIndex_86d0, get_2_OpIndex_92a7};
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason;
use crate::src::execution::isolate::Isolate;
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
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, False, True, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_Object, Tagged_Smi};
use crate::src::objects::turbofan_types::TurbofanType;
use crate::src::objects::union::{JSPrimitive, MaybeObject, Union_Smi_HeapNumber_667a, internal_Union_e13b5};
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

pub unsafe fn IsValidSmi(c: isize) -> bool {
    let as_obj = Tagged_Object::new_usize(c as usize);
    if !IsSmi_Tagged_Object(as_obj) {
        return false;
    }
    Smi::FromInt(Smi::ToInt(as_obj)).base.ptr() == c as usize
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
    pub assembler: Assembler_ee4f,
    pub source_positions: *mut SourcePositionTable,
    pub origins: *mut NodeOriginTable,
    pub pipeline_kind: TurboshaftPipelineKind,
    pub op_mapping: NodeAuxData<OpIndex>,
    pub block_mapping: ZoneVector<GraphBuilder_BlockData>,
    pub inside_region: bool,
}

impl rt::Destroy for GraphBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphBuilder) { GraphBuilder::dtor(this) }
}

impl GraphBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Assembler_ee4f::dtor(&raw mut (*this).assembler); }

    #[inline]
    pub unsafe fn ctor(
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
        (*this).graph_zone = ZoneWithName::to_Zone_ptr(PipelineData::graph_zone(data));
        Assembler_ee4f::ctor(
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
        (*this).block_mapping = ZoneVector::<GraphBuilder_BlockData>::internal_new_usize_Zone_ptr_112be(
            Schedule::RpoBlockCount((*this).schedule),
            (*this).phase_zone,
        );
        (*this).inside_region = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuilder_BlockData {
    pub block: *mut Block,
    pub final_frame_state: V<EagerFrameState>,
    /// True once this scheduled block has emitted control-flow edges to its
    /// successors. False if the block was unreachable, terminated early (e.g.
    /// via `Unreachable` or `DeadValue`), or ended with a non-branching
    /// terminator (`Return`, `Deoptimize`, `Throw`, `TailCall`).
    pub has_emitted_control: bool,
}

impl GraphBuilder_BlockData {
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
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_ee4f { &raw mut (*this).assembler }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuilder_ThrowingScope {
    pub builder: *mut GraphBuilder,
    pub block: *mut BasicBlock,
    pub is_final_control: bool,
    pub catch_scope: optional_d7a1,
}

impl rt::Destroy for GraphBuilder_ThrowingScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphBuilder_ThrowingScope) { GraphBuilder_ThrowingScope::dtor(this) }
}

impl GraphBuilder_ThrowingScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, builder: *mut GraphBuilder, block: *mut BasicBlock, is_final_control: bool) {
        (*this).builder = builder;
        (*this).block = block;
        (*this).is_final_control = is_final_control;
        (*this).catch_scope = optional_d7a1::__Cr_new_5e35f();
        if is_final_control {
            let mut catch_block = GraphBuilder::Map_BasicBlock_ptr(builder, BasicBlock::SuccessorAt(block, 1));
            optional_d7a1::emplace_5310(
                &raw mut (*this).catch_scope,
                &raw mut (*builder).assembler,
                &raw mut catch_block,
            );
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).is_final_control {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Goto_Block_ptr_40b5f(
                &raw mut (*(*this).builder)
                    .assembler
                    .base_ExplicitTruncationReducer_14fc
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                GraphBuilder::Map_BasicBlock_ptr((*this).builder, BasicBlock::SuccessorAt((*this).block, 0)),
            );
        }
        optional_d7a1::__Cr_dtor_b7693(&raw mut (*this).catch_scope);
    }
}

impl GraphBuilder {
    #[inline]
    pub unsafe fn Map_135<T: Copy>(this: *mut Self, old_node: *mut Node) -> V<T> {
        let result = V::<T>::Cast(NodeAuxData::<OpIndex>::compiler_Get_Node_ptr_const_d539b(
            &raw const (*this).op_mapping,
            old_node,
        ));
        result
    }

    #[inline]
    pub unsafe fn Map(this: *mut Self, old_node: *mut Node) -> OpIndex {
        let result = NodeAuxData::<OpIndex>::compiler_Get_Node_ptr_const_d539b(&raw const (*this).op_mapping, old_node);
        result
    }

    #[inline]
    pub unsafe fn Map_BasicBlock_ptr(this: *mut Self, block: *mut BasicBlock) -> *mut Block {
        let result = (*ZoneVector::<GraphBuilder_BlockData>::op_index(
            &raw mut (*this).block_mapping,
            BasicBlock::rpo_number(block) as usize,
        ))
        .block;
        result
    }

    #[inline]
    pub unsafe fn FixLoopPhis(this: *mut Self, loop_: *mut BasicBlock) {
        let range_1 = BasicBlock::nodes(loop_);
        for node in rt::values(ZoneVector::<*mut Node>::begin(range_1), ZoneVector::<*mut Node>::end(range_1)) {
            if Node::opcode(node) != IrOpcode::kPhi {
                continue;
            }
            let phi_index = Self::Map(this, node);
            let pending_phi = Operation::Cast::<PendingLoopPhiOp>(Graph::Get(
                Assembler_ee4f::output_graph(Self::Asm(this)),
                phi_index,
            ));
            Graph::Replace_PhiOp_9800(
                Assembler_ee4f::output_graph(Self::Asm(this)),
                phi_index,
                VectorOf_265::<OpIndex>(initializer_list::<OpIndex> {
                    __begin_: &[PendingLoopPhiOp::first(pending_phi), Self::Map(this, Node::InputAt(node, 1))]
                        as *const [OpIndex; 2] as *const OpIndex,
                    __size_: 2,
                }),
                (*pending_phi).rep,
            );
        }
    }

    #[inline]
    pub unsafe fn ProcessDeoptInput(
        this: *mut Self,
        builder: *mut FrameStateData_Builder,
        input: *mut Node,
        type_: MachineType,
    ) {
        if Node::opcode(input) == IrOpcode::kObjectId {
            FrameStateData_Builder::AddDematerializedObjectReference(builder, ObjectIdOf(Node::op(input)));
        } else if Node::opcode(input) == IrOpcode::kTypedObjectState {
            let info = OpParameter::<
                TypedObjectStateInfo,
                compiler_OpEqualTo_686cf<TypedObjectStateInfo>,
                compiler_OpHash_b52b5<TypedObjectStateInfo>,
            >(Node::op(input));
            let field_count = Operator::ValueInputCount(Node::op(input));
            FrameStateData_Builder::AddDematerializedObject(builder, (*info).object_id(), field_count as u32);
            for i in 0..field_count {
                Self::ProcessDeoptInput(
                    this,
                    builder,
                    Node::InputAt(input, i),
                    *ZoneVector::<MachineType>::op_index_const((*info).machine_types(), i as usize),
                );
            }
        } else if Node::opcode(input) == IrOpcode::kArgumentsElementsState {
            FrameStateData_Builder::AddArgumentsElements(builder, ArgumentsStateTypeOf(Node::op(input)));
        } else if Node::opcode(input) == IrOpcode::kArgumentsLengthState {
            FrameStateData_Builder::AddArgumentsLength(builder);
        } else {
            FrameStateData_Builder::AddInput(builder, type_, Self::Map(this, input));
        }
    }

    #[inline]
    pub unsafe fn ProcessStateValues(this: *mut Self, builder: *mut FrameStateData_Builder, state_values: *mut Node) {
        let mut it = StateValuesAccess::new(state_values).begin();
        while !StateValuesAccess_iterator::done(&raw const it) {
            let node = StateValuesAccess_iterator::node(&raw mut it);
            if !node.is_null() {
                Self::ProcessDeoptInput(this, builder, node, StateValuesAccess_iterator::op_deref(&raw mut it).type_);
            } else {
                FrameStateData_Builder::AddUnusedRegister(builder);
            }
            StateValuesAccess_iterator::op_inc(&raw mut it);
        }
    }

    #[inline]
    pub unsafe fn BuildFrameStateData(this: *mut Self, builder: *mut FrameStateData_Builder, frame_state: FrameState) {
        if Node::opcode(frame_state.outer_frame_state()) != IrOpcode::kStart {
            FrameStateData_Builder::AddParentFrameState(
                builder,
                V_AnyFrameState::new_OpIndex(Self::Map(this, frame_state.outer_frame_state())),
            );
        }
        Self::ProcessDeoptInput(this, builder, frame_state.function(), MachineType::AnyTagged());
        Self::ProcessStateValues(this, builder, frame_state.parameters());
        Self::ProcessDeoptInput(this, builder, frame_state.context(), MachineType::AnyTagged());
        Self::ProcessStateValues(this, builder, frame_state.locals());
        let stack = frame_state.stack();
        Self::ProcessStateValues(this, builder, stack);
    }

    #[inline]
    pub unsafe fn GetLoopFeedback(this: *mut Self, loop_header_block: *mut BasicBlock) -> FeedbackSource {
        let loop_node = *BasicBlock::front(loop_header_block);
        *OpParameter::<FeedbackSource, compiler_OpEqualTo_686cf<FeedbackSource>, compiler_OpHash_b52b5<FeedbackSource>>(
            Node::op(loop_node),
        )
    }

    pub unsafe fn Run(this: *mut Self) -> __Cr_optional_15d95<u8> {
        let range_1 = Schedule::rpo_order((*this).schedule);
        for block in
            rt::values(ZoneVector::<*mut BasicBlock>::begin(range_1), ZoneVector::<*mut BasicBlock>::end(range_1))
        {
            (*ZoneVector::<GraphBuilder_BlockData>::op_index(
                &raw mut (*this).block_mapping,
                BasicBlock::rpo_number(block) as usize,
            ))
            .block = if BasicBlock::IsLoopHeader(block) {
                Assembler_ee4f::NewLoopHeader(Self::Asm(this))
            } else {
                Assembler_ee4f::NewBlock(Self::Asm(this))
            };
        }
        let range_2 = Schedule::rpo_order((*this).schedule);
        for block in
            rt::values(ZoneVector::<*mut BasicBlock>::begin(range_2), ZoneVector::<*mut BasicBlock>::end(range_2))
        {
            let target_block = Self::Map_BasicBlock_ptr(this, block);
            if !Assembler_ee4f::Bind(Self::Asm(this), target_block, SourceLocation::CurrentIfDebug()) {
                // If this used to be a backedge, we need to turn the loop header into a
                // regular block.
                if BasicBlock::control(block) == BasicBlock::kGoto {
                    let target = Self::Map_BasicBlock_ptr(this, BasicBlock::SuccessorAt(block, 0));
                    if Block::IsLoop(target) && Block::IsBound(target) {
                        Assembler_ee4f::FinalizeLoop(Self::Asm(this), target);
                    }
                }
                continue;
            }
            // Since we visit blocks in rpo-order, the new block predecessors are sorted
            // in rpo order too. However, the input schedule does not order
            // predecessors, so we have to apply a corresponding permutation to phi
            // inputs.
            let predecessors = BasicBlock::predecessors(block) as *const ZoneVector<*mut BasicBlock>;
            rt::local!(predecessor_permutation, SmallVector_i32_16);
            SmallVector_i32_16::ctor_usize_T::<{ base_kInlineSize_d7631 }>(
                predecessor_permutation,
                ZoneVector::<*mut BasicBlock>::size(predecessors),
                rt::zeroed!(allocator<i32>),
            );
            let _predecessor_permutation = rt::guard(predecessor_permutation);
            iota_i32_ptr_i32(
                SmallVector_i32_16::begin(predecessor_permutation),
                SmallVector_i32_16::end(predecessor_permutation),
                0,
            );
            sort_i32_ptr_Lambda(
                SmallVector_i32_16::begin(predecessor_permutation),
                SmallVector_i32_16::end(predecessor_permutation),
                GraphBuilder_Run_Lambda { predecessors },
            );
            // Skip loop back-edge predecessors (their final_frame_state hasn't been
            // computed yet at header-visit time) and predecessors that did not emit
            // control edges (unreachable or terminated early).
            let mut dominating_frame_state = V::<EagerFrameState>::Invalid();
            let mut first_fs = true;
            for pred in rt::values(
                ZoneVector::<*mut BasicBlock>::begin_const(predecessors),
                ZoneVector::<*mut BasicBlock>::end_const(predecessors),
            ) {
                if BasicBlock::rpo_number(pred) >= BasicBlock::rpo_number(block) {
                    // Skipping loop backedge.
                    continue;
                }
                let pred_data = ZoneVector::<GraphBuilder_BlockData>::op_index(
                    &raw mut (*this).block_mapping,
                    BasicBlock::rpo_number(pred) as usize,
                ) as *const GraphBuilder_BlockData;
                if !(*pred_data).has_emitted_control {
                    continue;
                }
                let pred_fs = (*pred_data).final_frame_state;
                if first_fs {
                    dominating_frame_state = pred_fs;
                    first_fs = false;
                } else if pred_fs.base.op_ne(dominating_frame_state.base) {
                    dominating_frame_state = V::<EagerFrameState>::Invalid();
                    break;
                }
            }
            let mut bailout = __Cr_optional_15d95::<u8>::__Cr_new_nullopt_t_f03a1(nullopt);
            let range_4 = BasicBlock::nodes(block);
            for node in rt::values(ZoneVector::<*mut Node>::begin(range_4), ZoneVector::<*mut Node>::end(range_4)) {
                if Node::InputCount(node) >= u16::MAX as i32 {
                    return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(bailout_reason::kTooManyArguments);
                }
                let i = Self::Process(
                    this,
                    node,
                    block,
                    predecessor_permutation,
                    &raw mut dominating_frame_state,
                    &raw mut bailout,
                    false,
                );
                if bailout.__Cr_to_bool_const_b2e93() {
                    return bailout;
                }
                if Assembler_ee4f::current_block(Self::Asm(this)).is_null() {
                    break;
                }
                NodeAuxData::<OpIndex>::Set_Node_ptr_OpIndex_ref(&raw mut (*this).op_mapping, node, &raw const i);
            }
            // We have terminated this block with `Unreachable`, so we stop generation
            // here and continue with the next block.
            if Assembler_ee4f::current_block(Self::Asm(this)).is_null() {
                continue;
            }
            let node = BasicBlock::control_input(block);
            if !node.is_null() {
                if Node::InputCount(node) >= u16::MAX as i32 {
                    return __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(bailout_reason::kTooManyArguments);
                }
                let i = Self::Process(
                    this,
                    node,
                    block,
                    predecessor_permutation,
                    &raw mut dominating_frame_state,
                    &raw mut bailout,
                    true,
                );
                if bailout.__Cr_to_bool_const_b2e93() {
                    return bailout;
                }
                NodeAuxData::<OpIndex>::Set_Node_ptr_OpIndex_ref(&raw mut (*this).op_mapping, node, &raw const i);
            }
            match BasicBlock::control(block) {
                BasicBlock::kGoto => {
                    let successor_block = BasicBlock::SuccessorAt(block, 0);
                    let destination = Self::Map_BasicBlock_ptr(this, successor_block);
                    if Block::IsLoop(destination)
                        && Block::index(destination).op_gt(Block::index(target_block))
                        && dominating_frame_state.base.valid()
                    {
                        let feedback = Self::GetLoopFeedback(this, successor_block);
                        if feedback.IsValid() {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::PrepareForLoop(
                                &raw mut (*Self::Asm(this))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                dominating_frame_state,
                                feedback,
                            );
                        }
                    }
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Goto_Block_ptr_40b5f(
                        &raw mut (*Self::Asm(this))
                            .base_ExplicitTruncationReducer_14fc
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        destination,
                    );
                    if Block::IsBound(destination) {
                        Self::FixLoopPhis(this, BasicBlock::SuccessorAt(block, 0));
                    }
                    (*ZoneVector::<GraphBuilder_BlockData>::op_index(
                        &raw mut (*this).block_mapping,
                        BasicBlock::rpo_number(block) as usize,
                    ))
                    .has_emitted_control = true;
                }
                BasicBlock::kBranch | BasicBlock::kSwitch | BasicBlock::kCall => {
                    (*ZoneVector::<GraphBuilder_BlockData>::op_index(
                        &raw mut (*this).block_mapping,
                        BasicBlock::rpo_number(block) as usize,
                    ))
                    .has_emitted_control = true;
                }
                BasicBlock::kReturn | BasicBlock::kDeoptimize | BasicBlock::kThrow | BasicBlock::kTailCall => {}
                BasicBlock::kNone => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
            (*ZoneVector::<GraphBuilder_BlockData>::op_index(
                &raw mut (*this).block_mapping,
                BasicBlock::rpo_number(block) as usize,
            ))
            .final_frame_state = dominating_frame_state;
        }
        if !(*this).source_positions.is_null() && SourcePositionTable::IsEnabled((*this).source_positions) {
            let range_5 = Graph::AllOperationIndices(Assembler_ee4f::output_graph(Self::Asm(this)));
            let mut begin_5 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_5);
            let end_5 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_5);
            while begin_5.op_ne(end_5) {
                let index = begin_5.op_deref();
                let origin = (*GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
                    Graph::operation_origins(Assembler_ee4f::output_graph(Self::Asm(this))),
                    index,
                ))
                .DecodeExternalId();
                *GrowingOpIndexSidetable::<SourcePosition>::turboshaft_op_index_OpIndex_1f0bc(
                    Graph::source_positions(Assembler_ee4f::output_graph(Self::Asm(this))),
                    index,
                ) = SourcePositionTable::GetSourcePosition((*this).source_positions, origin);
                Graph_OpIndexIterator::op_inc(&raw mut begin_5);
            }
        }
        if !(*this).origins.is_null() {
            let range_6 = Graph::AllOperationIndices(Assembler_ee4f::output_graph(Self::Asm(this)));
            let mut begin_6 = iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const range_6);
            let end_6 = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const range_6);
            while begin_6.op_ne(end_6) {
                let index = begin_6.op_deref();
                let origin = *GrowingOpIndexSidetable::<OpIndex>::turboshaft_op_index_OpIndex_579d8(
                    Graph::operation_origins(Assembler_ee4f::output_graph(Self::Asm(this))),
                    index,
                );
                NodeOriginTable::SetNodeOrigin_i8_ptr(
                    (*this).origins,
                    index.id(),
                    origin.DecodeExternalId(),
                    NodeOriginTable::previous_phase_name((*this).origins),
                );
                Graph_OpIndexIterator::op_inc(&raw mut begin_6);
            }
        }
        __Cr_optional_15d95::<u8>::__Cr_new_nullopt_t_f03a1(nullopt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuilder_Run_Lambda {
    pub predecessors: *const ZoneVector<*mut BasicBlock>,
}

impl GraphBuilder_Run_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, i: usize, j: usize) -> bool {
        BasicBlock::rpo_number(*ZoneVector::<*mut BasicBlock>::op_index_const((*this).predecessors, i))
            < BasicBlock::rpo_number(*ZoneVector::<*mut BasicBlock>::op_index_const((*this).predecessors, j))
    }
}

impl GraphBuilder {
    pub unsafe fn TurnTaggedSignedInputIntoSmi(
        this: *mut Self,
        mut value: OpIndex,
        mut rep: MemoryRepresentation,
        mut write_barrier: WriteBarrierKind,
    ) -> tuple_OpIndex_3aca {
        if op_eq_Enum_Enum_Enum(
            rep.value(),
            turboshaft_any_of_2aecf::<MemoryRepresentation_Enum, __tuple_impl_fa08>::new(
                &memory_representation_enum::kAnyTagged,
                &memory_representation_enum::kTaggedSigned,
            ),
        ) {
            let value_cst = Operation::turboshaft_TryCast_const_1024_ea395::<
                ConstantOp,
                { turboshaft_mask_dc9b0 },
                { turboshaft_value_bf85a },
            >(Assembler_ee4f::Get(Self::Asm(this), value));
            if !value_cst.is_null() {
                // This is storing a Smi as a raw Word64. Instead, we'll convert the
                // raw Word64 to a proper Smi.
                if IsValidSmi(ConstantOp::signed_integral(value_cst)) {
                    value = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_SmiConstant_Tagged_Smi_622cf(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Tagged_Smi::new_usize(ConstantOp::signed_integral(value_cst) as usize)).base;
                    rep = MemoryRepresentation::TaggedSigned();
                    write_barrier = kNoWriteBarrier;
                }
            }
        }
        tuple_OpIndex_3aca::new_OpIndex_ref_784c(value, rep, write_barrier)
    }

    pub unsafe fn Process(
        this: *mut Self,
        node: *mut Node,
        block: *mut BasicBlock,
        predecessor_permutation: *const SmallVector_i32_16,
        dominating_frame_state: *mut V<EagerFrameState>,
        bailout: *mut __Cr_optional_15d95<u8>,
        is_final_control: bool,
    ) -> OpIndex {
        if Assembler_ee4f::current_block(Self::Asm(this)).is_null() {
            return OpIndex::Invalid();
        }
        Assembler_ee4f::SetCurrentOrigin(Self::Asm(this), OpIndex::EncodeExternalId(Node::id(node)));
        let op = Node::op(node);
        let opcode = Operator::opcode(op);
        let mut input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind = 0;
        match opcode as IrOpcode_Value {
            IrOpcode::kStart | IrOpcode::kMerge | IrOpcode::kLoop | IrOpcode::kIfTrue | IrOpcode::kIfFalse | IrOpcode::kIfDefault | IrOpcode::kIfValue | IrOpcode::kStateValues | IrOpcode::kTypedStateValues | IrOpcode::kObjectId | IrOpcode::kTypedObjectState | IrOpcode::kArgumentsElementsState | IrOpcode::kArgumentsLengthState | IrOpcode::kEffectPhi | IrOpcode::kTerminate => OpIndex::Invalid(),
            IrOpcode::kCheckpoint => {
                // Preserve the frame state from this checkpoint for following nodes.
                *dominating_frame_state = Self::Map_135::<EagerFrameState>(this, NodeProperties::GetFrameStateInput(node));
                OpIndex::Invalid()
            }
            IrOpcode::kIfException => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_CatchBlockBegin_2f948(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base).base,
            IrOpcode::kIfSuccess => OpIndex::Invalid(),
            IrOpcode::kParameter => {
                let info = ParameterInfoOf(op);
                let mut rep = RegisterRepresentation::FromMachineRepresentation(Linkage::GetParameterType((*this).linkage, ParameterIndexOf(Node::op(node))).representation());
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_2acdd(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, (*info).index(), rep, (*info).debug_name())
            }
            IrOpcode::kOsrValue => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_OsrValue_i32_02787(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, OsrValueIndexOf(op)).base,
            IrOpcode::kPhi => {
                let input_count = Operator::ValueInputCount(op);
                let mut rep = RegisterRepresentation::FromMachineRepresentation(PhiRepresentationOf(op));
                if Block::IsLoop(Assembler_ee4f::current_block(Self::Asm(this))) { AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_PendingLoopPhi_OpIndex_RegisterRepresentation_181a5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map(this, Node::InputAt(node, 0)), rep) } else {
                    rt::local!(inputs, SmallVector_OpIndex_16);
                    SmallVector_OpIndex_16::ctor::<{ base_kInlineSize_d7631 }>(inputs);
                    let _inputs = rt::guard(inputs);
                    for i in 0..input_count {
                        // If this predecessor was unreachable or terminated early (even
                        // after being split into multiple Turboshaft blocks), it never
                        // emitted an edge to this merge block, so skip its Phi input.
                        let pred = BasicBlock::PredecessorAt(block, *SmallVector_i32_16::op_index_const(predecessor_permutation, i as usize) as usize);
                        if !(*ZoneVector::<GraphBuilder_BlockData>::op_index(&raw mut (*this).block_mapping, BasicBlock::rpo_number(pred) as usize)).has_emitted_control {
                            continue;
                        }
                        SmallVector_OpIndex_16::push_back(inputs, Self::Map(this, Node::InputAt(node, *SmallVector_i32_16::op_index_const(predecessor_permutation, i as usize))));
                    }
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Phi_Vector_const_OpIndex_RegisterRepresentation_39c30(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, base_VectorOf_T_256_5c07f::<OpIndex, 16, 64>(inputs).to_Vector_const_OpIndex_OpIndex(), rep)
                }
            }
            IrOpcode::kInt64Constant => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64Constant_usize_38333(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, *OpParameter::<isize, compiler_OpEqualTo_686cf<isize>, compiler_OpHash_b52b5<isize>>(op) as usize).base,
            IrOpcode::kInt32Constant => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32Constant_u32_69891(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(op) as u32).base,
            IrOpcode::kFloat64Constant => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Constant_Float64_72d68(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, *OpParameter::<Float64, compiler_OpEqualTo_686cf<Float64>, compiler_OpHash_b52b5<Float64>>(op)).base,
            IrOpcode::kFloat32Constant => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float32Constant_f32_098bd(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, *OpParameter::<f32, OpEqualTo_f32, OpHash_f32>(op)).base,
            IrOpcode::kNumberConstant => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_NumberConstant_f64_507c8(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, *OpParameter::<f64, OpEqualTo_f64, OpHash_f64>(op)).base,
            IrOpcode::kTaggedIndexConstant => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TaggedIndexConstant_i32_7ffe8(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(op)),
            IrOpcode::kHeapConstant => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_HeapConstant_HeapObject_Handle_HeapObject_2471_636c0(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, HeapConstantOf(op)).base,
            IrOpcode::kCompressedHeapConstant => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::CompressedHeapConstant(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, HeapConstantOf(op)),
            IrOpcode::kTrustedHeapConstant => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TrustedHeapConstant_Handle_HeapObject_eacb2(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, HeapConstantOf(op)),
            IrOpcode::kExternalConstant => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ExternalConstant_ExternalReference_b8099(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, *OpParameter::<ExternalReference, compiler_OpEqualTo_686cf<ExternalReference>, compiler_OpHash_b52b5<ExternalReference>>(op)),
            IrOpcode::kRelocatableInt64Constant => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_RelocatableConstant_isize_Mode_bc492(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, (*OpParameter::<RelocatablePtrConstantInfo, compiler_OpEqualTo_686cf<RelocatablePtrConstantInfo>, compiler_OpHash_b52b5<RelocatablePtrConstantInfo>>(op)).value(), (*OpParameter::<RelocatablePtrConstantInfo, compiler_OpEqualTo_686cf<RelocatablePtrConstantInfo>, compiler_OpHash_b52b5<RelocatablePtrConstantInfo>>(op)).rmode()).base,
            IrOpcode::kInt32Add => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_f31c3(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt64Add => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64Add_ConstOrV_Word64_usize_ConstOrV_Word64_usize_df160(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt32Mul => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32Mul_ConstOrV_Word32_u32_ConstOrV_Word32_u32_56fda(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt64Mul => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64Mul_ConstOrV_Word64_usize_ConstOrV_Word64_usize_cc4ac(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kWord32And => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_027e1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kWord64And => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64BitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_22eb6(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kWord32Or => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_fd2c5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kWord64Or => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64BitwiseOr_ConstOrV_Word64_usize_ConstOrV_Word64_usize_20e31(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kWord32Xor => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32BitwiseXor_ConstOrV_Word32_u32_ConstOrV_Word32_u32_e5554(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kWord64Xor => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64BitwiseXor_ConstOrV_Word64_usize_ConstOrV_Word64_usize_769bd(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt32Sub => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_43ee1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt64Sub => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64Sub_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a8dbf(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt32Div => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Int32Div_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2ca22(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kUint32Div => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Uint32Div_ConstOrV_Word32_u32_ConstOrV_Word32_u32_df2fb(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt64Div => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Int64Div_ConstOrV_Word64_usize_ConstOrV_Word64_usize_03d54(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kUint64Div => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Uint64Div_ConstOrV_Word64_usize_ConstOrV_Word64_usize_ffb6b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt32Mod => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Int32Mod_ConstOrV_Word32_u32_ConstOrV_Word32_u32_05543(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kUint32Mod => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Uint32Mod_ConstOrV_Word32_u32_ConstOrV_Word32_u32_773ed(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt64Mod => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Int64Mod_ConstOrV_Word64_usize_ConstOrV_Word64_usize_8cdb6(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kUint64Mod => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Uint64Mod_ConstOrV_Word64_usize_ConstOrV_Word64_usize_5187c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt32MulHigh => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Int32MulOverflownBits_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c6eda(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt64MulHigh => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Int64MulOverflownBits_ConstOrV_Word64_usize_ConstOrV_Word64_usize_aa156(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kUint32MulHigh => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Uint32MulOverflownBits_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c60d5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kUint64MulHigh => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Uint64MulOverflownBits_ConstOrV_Word64_usize_ConstOrV_Word64_usize_eb874(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat32Add => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float32Add_ConstOrV_Float32_f32_ConstOrV_Float32_f32_3f715(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat64Add => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_7af80(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat32Sub => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float32Sub_ConstOrV_Float32_f32_ConstOrV_Float32_f32_391d1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat64Sub => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_a01b5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat64Mul => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Mul_ConstOrV_Float64_f64_ConstOrV_Float64_f64_1dff0(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat32Mul => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float32Mul_ConstOrV_Float32_f32_ConstOrV_Float32_f32_c3cc5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat32Div => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float32Div_ConstOrV_Float32_f32_ConstOrV_Float32_f32_bc5b0(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat64Div => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Div_ConstOrV_Float64_f64_ConstOrV_Float64_f64_54755(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat32Min => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float32Min_ConstOrV_Float32_f32_ConstOrV_Float32_f32_ba2b0(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat64Min => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Min_ConstOrV_Float64_f64_ConstOrV_Float64_f64_3b965(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat32Max => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float32Max_ConstOrV_Float32_f32_ConstOrV_Float32_f32_f6e41(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat64Max => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Max_ConstOrV_Float64_f64_ConstOrV_Float64_f64_8bbde(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat64Mod => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Mod_ConstOrV_Float64_f64_ConstOrV_Float64_f64_aa6e9(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat64Pow => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Power_ConstOrV_Float64_f64_ConstOrV_Float64_f64_2213b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat64Atan2 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Atan2_ConstOrV_Float64_f64_ConstOrV_Float64_f64_9930e(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kWord32Shr => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32ShiftRightLogical_ConstOrV_Word32_u32_ConstOrV_Word32_u32_06d62(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kWord64Shr => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64ShiftRightLogical_ConstOrV_Word64_usize_ConstOrV_Word32_u32_de7a4(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kWord32Shl => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32ShiftLeft_ConstOrV_Word32_u32_ConstOrV_Word32_u32_fcef4(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kWord64Shl => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64ShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_f9703(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kWord32Rol => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32RotateLeft_ConstOrV_Word32_u32_ConstOrV_Word32_u32_feb82(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kWord64Rol => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64RotateLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_9ff2f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kWord32Ror => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32RotateRight_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c5ddb(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kWord64Ror => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64RotateRight_ConstOrV_Word64_usize_ConstOrV_Word32_u32_d1f54(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat32Equal => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float32Equal_ConstOrV_Float32_f32_ConstOrV_Float32_f32_4ab56(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat64Equal => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_6003c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt32LessThan => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2e51c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt64LessThan => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Int64LessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_09344(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kUint32LessThan => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2e4e6(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kUint64LessThan => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Uint64LessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_9745b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat32LessThan => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float32LessThan_ConstOrV_Float32_f32_ConstOrV_Float32_f32_810d3(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat64LessThan => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_0d153(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt32LessThanOrEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_6f1e2(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt64LessThanOrEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Int64LessThanOrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_4a46f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kUint32LessThanOrEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b6528(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kUint64LessThanOrEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Uint64LessThanOrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_3b86c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat32LessThanOrEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float32LessThanOrEqual_ConstOrV_Float32_f32_ConstOrV_Float32_f32_75b31(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFloat64LessThanOrEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_d64a8(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt32AddWithOverflow => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Int32AddCheckOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_47ec1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt64AddWithOverflow => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Int64AddCheckOverflow_ConstOrV_Word64_usize_ConstOrV_Word64_usize_71b72(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt32MulWithOverflow => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Int32MulCheckOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_3d19d(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt64MulWithOverflow => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Int64MulCheckOverflow_ConstOrV_Word64_usize_ConstOrV_Word64_usize_80c98(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt32SubWithOverflow => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Int32SubCheckOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_25c46(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kInt64SubWithOverflow => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Int64SubCheckOverflow_ConstOrV_Word64_usize_ConstOrV_Word64_usize_d2ba0(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kWord32Equal => {
                let left = Self::Map(this, Node::InputAt(node, 0));
                let right = Self::Map(this, Node::InputAt(node, 1));
                // Unfortunately, CSA produces Word32Equal for tagged comparison.
                if (*this).pipeline_kind == turboshaft_pipeline_kind::kCSA {
                    // We need to detect these cases and construct a consistent graph.
                    let left_is_tagged = op_eq_MaybeRegisterRepresentation((*Operation::outputs_rep(Graph::Get(Assembler_ee4f::output_graph(Self::Asm(this)), left)).at(0)).base, RegisterRepresentation::Tagged().base);
                    let right_is_tagged = op_eq_MaybeRegisterRepresentation((*Operation::outputs_rep(Graph::Get(Assembler_ee4f::output_graph(Self::Asm(this)), right)).at(0)).base, RegisterRepresentation::Tagged().base);
                    if left_is_tagged && right_is_tagged {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_0d550(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(V::<Object>::Cast(left)), V::<MaybeObject>::new_T::<Object>(V::<Object>::Cast(right))).base;
                    } else if left_is_tagged {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_a2c3e(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_b0cdc(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BitcastTaggedToWordPtr_V_Object_b2adf(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::Cast(left))))), ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Cast(right))).base;
                    } else if right_is_tagged {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_a2c3e(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Cast(left)), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_b0cdc(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BitcastTaggedToWordPtr_V_Object_b2adf(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::Cast(right)))))).base;
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_a2c3e(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Cast(left)), ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Cast(right))).base
            }
            IrOpcode::kWord64Equal => {
                let left = Self::Map(this, Node::InputAt(node, 0));
                let right = Self::Map(this, Node::InputAt(node, 1));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_e28e0(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(V::<WordWithBits<64>>::Cast(left)), ConstOrV_Word64_usize::new_Word64(V::<WordWithBits<64>>::Cast(right))).base
            }
            IrOpcode::kWord64Sar | IrOpcode::kWord32Sar => {
                let mut rep: WordRepresentation = if opcode as i32 == IrOpcode::kWord64Sar as i32 { WordRepresentation::Word64() } else { WordRepresentation::Word32() };
                let mut kind: ShiftOp_Kind = 0;
                match ShiftKindOf(op) {
                    shift_kind::kShiftOutZeros => {
                        kind = shift_op_kind::kShiftRightArithmeticShiftOutZeros;
                    }
                    shift_kind::kNormal => {
                        kind = shift_op_kind::kShiftRightArithmetic;
                    }
                    _ => {}
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Shift_V_Word_ConstOrV_Word32_u32_Kind_WordRepresentat_1d31d(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Word>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1))), kind, rep).base
            }
            IrOpcode::kWord32ReverseBytes => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32ReverseBytes_ConstOrV_Word32_u32_f0809(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kWord64ReverseBytes => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64ReverseBytes_ConstOrV_Word64_usize_a8bd0(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kWord32Clz => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32CountLeadingZeros_ConstOrV_Word32_u32_606d6(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kWord64Clz => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64CountLeadingZeros_ConstOrV_Word64_usize_a6bdb(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kWord32Ctz => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32CountTrailingZeros_ConstOrV_Word32_u32_52856(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kWord64Ctz => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64CountTrailingZeros_ConstOrV_Word64_usize_bcb24(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kWord32Popcnt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32PopCount_ConstOrV_Word32_u32_56794(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kWord64Popcnt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64PopCount_ConstOrV_Word64_usize_0cc8c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kSignExtendWord8ToInt32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32SignExtend8_ConstOrV_Word32_u32_bd43f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kSignExtendWord16ToInt32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32SignExtend16_ConstOrV_Word32_u32_0efd9(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kSignExtendWord8ToInt64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64SignExtend8_ConstOrV_Word64_usize_ca774(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kSignExtendWord16ToInt64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64SignExtend16_ConstOrV_Word64_usize_6cf59(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kInt32AbsWithOverflow => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Int32AbsCheckOverflow(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kInt64AbsWithOverflow => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Int64AbsCheckOverflow(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat32Abs => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float32Abs_ConstOrV_Float32_f32_2ad18(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Abs => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Abs_ConstOrV_Float64_f64_b3e32(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat32Neg => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float32Negate_ConstOrV_Float32_f32_fc226(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Neg => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Negate_ConstOrV_Float64_f64_e6fe6(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64SilenceNaN => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64SilenceNaN_ConstOrV_Float64_f64_c5bc1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat32RoundDown => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float32RoundDown_ConstOrV_Float32_f32_665ea(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64RoundDown => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64RoundDown_ConstOrV_Float64_f64_2b204(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat32RoundUp => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float32RoundUp_ConstOrV_Float32_f32_985a4(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64RoundUp => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64RoundUp_ConstOrV_Float64_f64_ff01d(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat32RoundTruncate => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float32RoundToZero_ConstOrV_Float32_f32_b3964(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64RoundTruncate => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64RoundToZero_ConstOrV_Float64_f64_6785f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat32RoundTiesEven => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float32RoundTiesEven_ConstOrV_Float32_f32_f19d3(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64RoundTiesEven => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64RoundTiesEven_ConstOrV_Float64_f64_11a67(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Log => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Log_ConstOrV_Float64_f64_3cf69(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat32Sqrt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float32Sqrt_ConstOrV_Float32_f32_e0964(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Sqrt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Sqrt_ConstOrV_Float64_f64_423f6(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Exp => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Exp_ConstOrV_Float64_f64_5e0b8(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Expm1 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Float64Expm1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Sin => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Sin_ConstOrV_Float64_f64_8ba8a(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Cos => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Cos_ConstOrV_Float64_f64_4dc41(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Sinh => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Float64Sinh(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Cosh => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Float64Cosh(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Asin => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Asin_ConstOrV_Float64_f64_19d38(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Acos => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Acos_ConstOrV_Float64_f64_dd551(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Asinh => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Float64Asinh(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Acosh => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Float64Acosh(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Tan => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Tan_ConstOrV_Float64_f64_56e45(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Tanh => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Float64Tanh(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Log2 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Float64Log2(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Log10 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Float64Log10(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Log1p => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Float64Log1p(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Atan => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Atan_ConstOrV_Float64_f64_9f5bf(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Atanh => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Float64Atanh(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64Cbrt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Float64Cbrt(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kBitcastFloat32ToInt32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BitcastFloat32ToWord32_ConstOrV_Float32_f32_6dce1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kBitcastInt32ToFloat32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BitcastWord32ToFloat32_ConstOrV_Word32_u32_c32a9(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kBitcastFloat64ToInt64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BitcastFloat64ToWord64_ConstOrV_Float64_f64_d023a(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kBitcastInt64ToFloat64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BitcastWord64ToFloat64_ConstOrV_Word64_usize_c37f1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kChangeUint32ToUint64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeUint32ToUint64_ConstOrV_Word32_u32_0af63(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kChangeInt32ToInt64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeInt32ToInt64_ConstOrV_Word32_u32_6290e(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kSignExtendWord32ToInt64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeInt32ToInt64_ConstOrV_Word32_u32_6290e(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kChangeFloat32ToFloat64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeFloat32ToFloat64_ConstOrV_Float32_f32_948c2(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kChangeFloat64ToInt32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ReversibleFloat64ToInt32_ConstOrV_Float64_f64_32b5b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kChangeFloat64ToInt64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ReversibleFloat64ToInt64_ConstOrV_Float64_f64_359aa(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kChangeFloat64ToUint32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ReversibleFloat64ToUint32_ConstOrV_Float64_f64_ded1c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kChangeFloat64ToUint64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ReversibleFloat64ToUint64_ConstOrV_Float64_f64_ee158(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kChangeInt32ToFloat64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_b950c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kChangeInt64ToFloat64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ReversibleInt64ToFloat64_ConstOrV_Word64_usize_b9680(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kChangeUint32ToFloat64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeUint32ToFloat64_ConstOrV_Word32_u32_9a2ec(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kRoundFloat64ToInt32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateFloat64ToInt32OverflowUndefined_ConstOrV_Float64_f64_164d8(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kRoundInt32ToFloat32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeInt32ToFloat32_ConstOrV_Word32_u32_aaa02(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kRoundInt64ToFloat32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeInt64ToFloat32_ConstOrV_Word64_usize_48f81(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kRoundInt64ToFloat64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeInt64ToFloat64_ConstOrV_Word64_usize_8cded(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kRoundUint32ToFloat32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeUint32ToFloat32_ConstOrV_Word32_u32_70e44(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kRoundUint64ToFloat32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeUint64ToFloat32_ConstOrV_Word64_usize_4b11e(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kRoundUint64ToFloat64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeUint64ToFloat64_ConstOrV_Word64_usize_0d788(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kTruncateFloat64ToFloat32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateFloat64ToFloat32_ConstOrV_Float64_f64_4a8c2(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kTruncateFloat64ToUint32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateFloat64ToUint32OverflowUndefined_ConstOrV_Float64_f64_3c107(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kTruncateFloat64ToWord32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_JSTruncateFloat64ToWord32_ConstOrV_Float64_f64_4c6d6(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kTryTruncateFloat32ToInt64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TryTruncateFloat32ToInt64_V_Float32_e4104(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<FloatWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kTryTruncateFloat32ToUint64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TryTruncateFloat32ToUint64_V_Float32_db695(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<FloatWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kTryTruncateFloat64ToInt32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TryTruncateFloat64ToInt32_V_Float64_93151(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kTryTruncateFloat64ToInt64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TryTruncateFloat64ToInt64_V_Float64_25e00(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kTryTruncateFloat64ToUint32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TryTruncateFloat64ToUint32_V_Float64_81eb6(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kTryTruncateFloat64ToUint64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TryTruncateFloat64ToUint64_V_Float64_749eb(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64ExtractLowWord32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64ExtractLowWord32_ConstOrV_Float64_f64_b9de9(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kFloat64ExtractHighWord32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_0ab37(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kTruncateFloat64ToFloat16RawBits => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::TruncateFloat64ToFloat16RawBits(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kChangeFloat16RawBitsToFloat64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::ChangeFloat16RawBitsToFloat64(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kNumberSilenceNaN => {
                let input = V::<FloatWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let input_op = Graph::Get(Assembler_ee4f::output_graph(Self::Asm(this)), input.base);
                // TODO(nicohartmann): Could do this earlier (e.g.
                // SimplifiedOperatorReducer).
                let constant = Operation::turboshaft_TryCast_1029_8d7fb::<ConstantOp, { OpMaskT_ConstantOp_cba1::turboshaft_value_4f43d }>(input_op) as *const ConstantOp;
                if !constant.is_null() {
                    if Float64::is_nan(&ConstantOp::float64(constant)) && !ConstantOp::float64(constant).is_undefined_nan() {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Constant_f64_1d91f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, f64::NAN).base;
                    }
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Constant_Float64_72d68(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstantOp::float64(constant)).base;
                }
                let convert_op = Operation::turboshaft_TryCast_1029_2b969::<ConvertJSPrimitiveToUntaggedOp, { OperationT::<ConvertJSPrimitiveToUntaggedOp>::turboshaft_opcode_f85d6 }>(input_op);
                rt::check!(!convert_op.is_null(), V8_Fatal, c"(convert_op) != nullptr");
                let _cmp = base_CmpEQImpl_T_T_424_b1995((*convert_op).kind, convert_js_primitive_to_untagged_op_untagged_kind::kHoleyFloat64);
                rt::check!(_cmp, V8_Fatal, c"convert_op->kind == ConvertJSPrimitiveToUntaggedOp::UntaggedKind::kHoleyFloat64");
                let _cmp = base_CmpEQImpl_T_T_424_b1995((*convert_op).input_assumptions, convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball);
                rt::check!(_cmp, V8_Fatal, c"convert_op->input_assumptions == ConvertJSPrimitiveToUntaggedOp::InputAssumptions::kNumberOrOddball");
                input.base
            }
            IrOpcode::kTruncateInt64ToInt32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_b6608(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kTruncateFloat32ToInt32 | IrOpcode::kTruncateFloat32ToUint32 | IrOpcode::kTruncateFloat64ToInt64 | IrOpcode::kFloat64InsertLowWord32 => {
                'case: {
                    'case2: {
                        'case3: {
                            match opcode as IrOpcode_Value {
                                IrOpcode::kTruncateFloat32ToInt32 => {}
                                IrOpcode::kTruncateFloat32ToUint32 => break 'case3,
                                IrOpcode::kTruncateFloat64ToInt64 => break 'case2,
                                _ => break 'case,
                            }
                            match *OpParameter::<TruncateKind, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) {
                                truncate_kind::kArchitectureDefault => return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateFloat32ToInt32OverflowUndefined_ConstOrV_Float32_f32_ed1b5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0)))).base,
                                truncate_kind::kSetOverflowToMin => return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateFloat32ToInt32OverflowToMin_ConstOrV_Float32_f32_0e313(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0)))).base,
                                _ => {}
                            }
                        }
                        match *OpParameter::<TruncateKind, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) {
                            truncate_kind::kArchitectureDefault => return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateFloat32ToUint32OverflowUndefined_ConstOrV_Float32_f32_c948f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0)))).base,
                            truncate_kind::kSetOverflowToMin => return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateFloat32ToUint32OverflowToMin_ConstOrV_Float32_f32_df9c5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(Self::Map(this, Node::InputAt(node, 0)))).base,
                            _ => {}
                        }
                    }
                    match *OpParameter::<TruncateKind, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) {
                        truncate_kind::kArchitectureDefault => return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateFloat64ToInt64OverflowUndefined_ConstOrV_Float64_f64_7a720(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
                        truncate_kind::kSetOverflowToMin => return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateFloat64ToInt64OverflowToMin_ConstOrV_Float64_f64_2b519(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0)))).base,
                        _ => {}
                    }
                }
                let low = Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(node, 1));
                let high: V<WordWithBits<32>> = if Node::opcode(Node::InputAt(node, 0)) == IrOpcode::kFloat64InsertHighWord32 {
                    // We can turn this into a single operation.
                    Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(Node::InputAt(node, 0), 1))
                } else {
                    // We need to extract the high word to combine it.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_0ab37(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0))))
                };
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::BitcastWord32PairToFloat64(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(high), ConstOrV_Word32_u32::new_Word32(low)).base
            }
            IrOpcode::kFloat64InsertHighWord32 => {
                let high = Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(node, 1));
                let low: V<WordWithBits<32>> = if Node::opcode(Node::InputAt(node, 0)) == IrOpcode::kFloat64InsertLowWord32 {
                    // We can turn this into a single operation.
                    Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(Node::InputAt(node, 0), 1))
                } else {
                    // We need to extract the low word to combine it.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64ExtractLowWord32_ConstOrV_Float64_f64_b9de9(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(Self::Map_135::<FloatWithBits<64>>(this, Node::InputAt(node, 0))))
                };
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::BitcastWord32PairToFloat64(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(high), ConstOrV_Word32_u32::new_Word32(low)).base
            }
            IrOpcode::kBitcastTaggedToWord => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BitcastTaggedToWordPtr_V_Object_b2adf(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kBitcastWordToTagged => {
                let input = V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                if (*this).pipeline_kind == turboshaft_pipeline_kind::kCSA {
                    // TODO(nicohartmann@): This is currently required to properly compile
                    // builtins. We should fix them and remove this.
                    let load = Operation::turboshaft_TryCast_1029_2b969::<LoadOp, { OperationT::<LoadOp>::turboshaft_opcode_52898 }>(Graph::Get(Assembler_ee4f::output_graph(Self::Asm(this)), input.base));
                    if !load.is_null() {
                        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, Node::UseCount(Node::InputAt(node, 0)));
                        rt::check!(_cmp, V8_Fatal, c"2 == node->InputAt(0)->UseCount()");
                        rt::check!(all_equal_Uses_Node_ptr(Node::uses(Node::InputAt(node, 0)), &raw const node), V8_Fatal, c"base::all_equal(node->InputAt(0)->uses(), node)");
                        // CSA produces the pattern
                        //   BitcastWordToTagged(Load<RawPtr>(...))
                        // which is not safe to translate to Turboshaft, because
                        // LateLoadElimination can potentially merge this with an identical
                        // untagged load that would be unsound in presence of a GC.
                        rt::check!(op_eq((*load).loaded_rep, MemoryRepresentation::UintPtr()) || op_eq((*load).loaded_rep, if Is64() { MemoryRepresentation::Int64() } else { MemoryRepresentation::Int32() }), V8_Fatal, c"load->loaded_rep == MemoryRepresentation::UintPtr() || load->loaded_rep == (Is64() ? MemoryRepresentation::Int64() : MemoryRepresentation::Int32())");
                        let _cmp = CmpEQImpl_7eb8((*load).result_rep, RegisterRepresentation::WordPtr());
                        rt::check!(_cmp, V8_Fatal, c"load->result_rep == RegisterRepresentation::WordPtr()");
                        // In this case we turn the load into a tagged load directly...
                        (*load).loaded_rep = MemoryRepresentation::UncompressedTaggedPointer();
                        (*load).result_rep = RegisterRepresentation::Tagged();
                        // ... and skip the bitcast.
                        return input.base;
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BitcastWordPtrToTagged_Object_ConstOrV_Word64_usize_2126_94327(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0)))).base
            }
            IrOpcode::kNumberIsFinite => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Is_V_Float64_NumericKind_2ad1b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), numeric_kind::kFinite).base,
            IrOpcode::kNumberIsInteger => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Is_V_Float64_NumericKind_2ad1b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), numeric_kind::kInteger).base,
            IrOpcode::kNumberIsSafeInteger => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Is_V_Float64_NumericKind_2ad1b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), numeric_kind::kSafeInteger).base,
            IrOpcode::kNumberIsFloat64Hole => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Is_V_Float64_NumericKind_2ad1b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), numeric_kind::kFloat64Hole).base,
            IrOpcode::kNumberIsMinusZero => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Is_V_Float64_NumericKind_2ad1b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), numeric_kind::kMinusZero).base,
            IrOpcode::kNumberIsNaN => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64Is_V_Float64_NumericKind_2ad1b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), numeric_kind::kNaN).base,
            IrOpcode::kObjectIsMinusZero => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::ObjectIsNumericValue(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), numeric_kind::kMinusZero, FloatRepresentation::Float64()).base,
            IrOpcode::kObjectIsNaN => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::ObjectIsNumericValue(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), numeric_kind::kNaN, FloatRepresentation::Float64()).base,
            IrOpcode::kObjectIsFiniteNumber => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::ObjectIsNumericValue(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), numeric_kind::kFinite, FloatRepresentation::Float64()).base,
            IrOpcode::kObjectIsInteger => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::ObjectIsNumericValue(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), numeric_kind::kInteger, FloatRepresentation::Float64()).base,
            IrOpcode::kObjectIsSafeInteger => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::ObjectIsNumericValue(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), numeric_kind::kSafeInteger, FloatRepresentation::Float64()).base,
            IrOpcode::kObjectIsArrayBufferView => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), object_is_op_kind::kArrayBufferView, object_is_op_input_assumptions::kNone).base,
            IrOpcode::kObjectIsBigInt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), object_is_op_kind::kBigInt, object_is_op_input_assumptions::kNone).base,
            IrOpcode::kObjectIsCallable => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), object_is_op_kind::kCallable, object_is_op_input_assumptions::kNone).base,
            IrOpcode::kObjectIsConstructor => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), object_is_op_kind::kConstructor, object_is_op_input_assumptions::kNone).base,
            IrOpcode::kObjectIsDetectableCallable => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), object_is_op_kind::kDetectableCallable, object_is_op_input_assumptions::kNone).base,
            IrOpcode::kObjectIsNonCallable => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), object_is_op_kind::kNonCallable, object_is_op_input_assumptions::kNone).base,
            IrOpcode::kObjectIsNumber => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), object_is_op_kind::kNumber, object_is_op_input_assumptions::kNone).base,
            IrOpcode::kObjectIsReceiver => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), object_is_op_kind::kReceiver, object_is_op_input_assumptions::kNone).base,
            IrOpcode::kObjectIsSmi => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), object_is_op_kind::kSmi, object_is_op_input_assumptions::kNone).base,
            IrOpcode::kObjectIsString => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), object_is_op_kind::kString, object_is_op_input_assumptions::kNone).base,
            IrOpcode::kObjectIsSymbol => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), object_is_op_kind::kSymbol, object_is_op_input_assumptions::kNone).base,
            IrOpcode::kObjectIsUndetectable => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), object_is_op_kind::kUndetectable, object_is_op_input_assumptions::kNone).base,
            IrOpcode::kCheckInternalizedString => {
                let input = V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, input, object_is_op_kind::kInternalizedString, object_is_op_input_assumptions::kHeapObject);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_5fb4c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, check, *dominating_frame_state, deoptimize_reason::kWrongInstanceType, &FeedbackSource::new());
                input.base
            }
            IrOpcode::kCheckNumber => {
                let input = V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, input, object_is_op_kind::kNumber, object_is_op_input_assumptions::kNone);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_5fb4c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, check, *dominating_frame_state, deoptimize_reason::kNotANumber, CheckParameters::feedback(CheckParametersOf(op)));
                input.base
            }
            IrOpcode::kCheckNumberOrUndefined => {
                let input = V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, input, object_is_op_kind::kNumberOrUndefined, object_is_op_input_assumptions::kNone);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_5fb4c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, check, *dominating_frame_state, deoptimize_reason::kNotANumber, CheckParameters::feedback(CheckParametersOf(op)));
                input.base
            }
            IrOpcode::kCheckNumberFitsInt32 => {
                let input = V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, input, object_is_op_kind::kNumberFitsInt32, object_is_op_input_assumptions::kNone);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_5fb4c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, check, *dominating_frame_state, deoptimize_reason::kNotInt32, CheckParameters::feedback(CheckParametersOf(op)));
                input.base
            }
            IrOpcode::kCheckReceiver => {
                let input = V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, input, object_is_op_kind::kReceiver, object_is_op_input_assumptions::kHeapObject);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_5fb4c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, check, *dominating_frame_state, deoptimize_reason::kNotAJavaScriptObject, &FeedbackSource::new());
                input.base
            }
            IrOpcode::kCheckReceiverOrNullOrUndefined => {
                let input = V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, input, object_is_op_kind::kReceiverOrNullOrUndefined, object_is_op_input_assumptions::kHeapObject);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_5fb4c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, check, *dominating_frame_state, deoptimize_reason::kNotAJavaScriptObjectOrNullOrUndefined, &FeedbackSource::new());
                input.base
            }
            IrOpcode::kCheckString => {
                let input = V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, input, object_is_op_kind::kString, object_is_op_input_assumptions::kHeapObject);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_5fb4c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, check, *dominating_frame_state, deoptimize_reason::kNotAString, CheckParameters::feedback(CheckParametersOf(op)));
                input.base
            }
            IrOpcode::kCheckStringOrStringWrapper => {
                let input = V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, input, object_is_op_kind::kStringOrStringWrapper, object_is_op_input_assumptions::kHeapObject);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_5fb4c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, check, *dominating_frame_state, deoptimize_reason::kNotAStringOrStringWrapper, CheckParameters::feedback(CheckParametersOf(op)));
                input.base
            }
            IrOpcode::kCheckStringOrOddball => {
                let input = V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, input, object_is_op_kind::kStringOrOddball, object_is_op_input_assumptions::kHeapObject);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_5fb4c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, check, *dominating_frame_state, deoptimize_reason::kNotAStringOrOddball, CheckParameters::feedback(CheckParametersOf(op)));
                input.base
            }
            IrOpcode::kCheckSymbol => {
                let input = V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, input, object_is_op_kind::kSymbol, object_is_op_input_assumptions::kHeapObject);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_5fb4c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, check, *dominating_frame_state, deoptimize_reason::kNotASymbol, &FeedbackSource::new());
                input.base
            }
            IrOpcode::kCheckBigInt => {
                let input = V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, input, object_is_op_kind::kBigInt, object_is_op_input_assumptions::kNone);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_5fb4c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, check, *dominating_frame_state, deoptimize_reason::kNotABigInt, CheckParameters::feedback(CheckParametersOf(op)));
                input.base
            }
            IrOpcode::kCheckedBigIntToBigInt64 => {
                let input = V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIs_V_Object_Kind_InputAssumptions_8e09b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, input, object_is_op_kind::kBigInt64, object_is_op_input_assumptions::kBigInt);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_5fb4c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, check, *dominating_frame_state, deoptimize_reason::kNotABigInt64, CheckParameters::feedback(CheckParametersOf(op)));
                input.base
            }
            IrOpcode::kPlainPrimitiveToNumber => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertPlainPrimitiveToNumber_V_91dc_2ed35(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Union_Smi_HeapNumber_667a>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kPlainPrimitiveToWord32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_66f18(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_js_primitive_to_untagged_op_untagged_kind::kInt32, convert_js_primitive_to_untagged_op_input_assumptions::kPlainPrimitive).base,
            IrOpcode::kPlainPrimitiveToFloat64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_66f18(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_js_primitive_to_untagged_op_untagged_kind::kFloat64, convert_js_primitive_to_untagged_op_input_assumptions::kPlainPrimitive).base,
            IrOpcode::kConvertTaggedHoleToUndefined => {
                let input = V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let is_the_hole = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_0d550(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(input), V::<MaybeObject>::new_T::<TheHole>(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_HeapConstant_T_2471_5a121::<TheHole>(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_the_hole_value_53af7(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>))));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Conditional_Undefined_Object(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(is_the_hole), AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_HeapConstant_T_2471_5a121::<Undefined>(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_undefined_value_cd139(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>)), input, branch_hint::kFalse).base
            }
            IrOpcode::kConvertReceiver => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::ConvertJSPrimitiveToObject(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<Context>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<JSGlobalProxy>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), ConvertReceiverModeOf(Node::op(node))).base,
            IrOpcode::kToBoolean => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::ConvertToBoolean(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kNumberToString => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::ConvertNumberToString(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Number::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kStringToNumber => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::ConvertStringToNumber(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kChangeTaggedToTaggedSigned => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Convert_V_Object_Kind_Kind_b4de6(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_op_kind::kNumberOrOddball, convert_op_kind::kSmi).base,
            IrOpcode::kChangeTaggedToTaggedPointer => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::ConvertToHeapObject(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kCheckedTaggedToTaggedSigned => {
                let input = V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_5fb4c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIsSmi_V_Object_6dfa3(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, input), *dominating_frame_state, deoptimize_reason::kNotASmi, CheckParameters::feedback(CheckParametersOf(Node::op(node))));
                input.base
            }
            IrOpcode::kCheckedTaggedToTaggedPointer => {
                let input = V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_4ee05(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIsSmi_V_Object_6dfa3(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, input), *dominating_frame_state, deoptimize_reason::kSmi, CheckParameters::feedback(CheckParametersOf(Node::op(node))));
                input.base
            }
            IrOpcode::kChangeInt32ToTagged => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_b8dfc(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber, V::<WordWithBits<32>>::turboshaft_rep_cb902.base, convert_untagged_to_js_primitive_op_input_interpretation::kSigned, check_for_minus_zero_mode::kDontCheckForMinusZero).base,
            IrOpcode::kChangeUint32ToTagged => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_b8dfc(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber, V::<WordWithBits<32>>::turboshaft_rep_cb902.base, convert_untagged_to_js_primitive_op_input_interpretation::kUnsigned, check_for_minus_zero_mode::kDontCheckForMinusZero).base,
            IrOpcode::kChangeInt64ToTagged => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_b8dfc(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber, V::<WordWithBits<64>>::turboshaft_rep_5a7ad.base, convert_untagged_to_js_primitive_op_input_interpretation::kSigned, check_for_minus_zero_mode::kDontCheckForMinusZero).base,
            IrOpcode::kChangeUint64ToTagged => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_b8dfc(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber, V::<WordWithBits<64>>::turboshaft_rep_5a7ad.base, convert_untagged_to_js_primitive_op_input_interpretation::kUnsigned, check_for_minus_zero_mode::kDontCheckForMinusZero).base,
            IrOpcode::kChangeFloat64ToTaggedPointer => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_b8dfc(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumber, V::<FloatWithBits<64>>::turboshaft_rep_81058.base, convert_untagged_to_js_primitive_op_input_interpretation::kDouble, check_for_minus_zero_mode::kDontCheckForMinusZero).base,
            IrOpcode::kChangeInt64ToBigInt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_b8dfc(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_untagged_to_js_primitive_op_js_primitive_kind::kBigInt, V::<WordWithBits<64>>::turboshaft_rep_5a7ad.base, convert_untagged_to_js_primitive_op_input_interpretation::kSigned, check_for_minus_zero_mode::kDontCheckForMinusZero).base,
            IrOpcode::kChangeUint64ToBigInt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_b8dfc(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_untagged_to_js_primitive_op_js_primitive_kind::kBigInt, V::<WordWithBits<64>>::turboshaft_rep_5a7ad.base, convert_untagged_to_js_primitive_op_input_interpretation::kUnsigned, check_for_minus_zero_mode::kDontCheckForMinusZero).base,
            IrOpcode::kChangeInt31ToTaggedSigned => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_b8dfc(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi, V::<WordWithBits<32>>::turboshaft_rep_cb902.base, convert_untagged_to_js_primitive_op_input_interpretation::kSigned, check_for_minus_zero_mode::kDontCheckForMinusZero).base,
            IrOpcode::kChangeBitToTagged => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_b8dfc(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_untagged_to_js_primitive_op_js_primitive_kind::kBoolean, V::<WordWithBits<32>>::turboshaft_rep_cb902.base, convert_untagged_to_js_primitive_op_input_interpretation::kSigned, check_for_minus_zero_mode::kDontCheckForMinusZero).base,
            IrOpcode::kStringFromSingleCharCode => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_b8dfc(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_untagged_to_js_primitive_op_js_primitive_kind::kString, V::<WordWithBits<32>>::turboshaft_rep_cb902.base, convert_untagged_to_js_primitive_op_input_interpretation::kCharCode, check_for_minus_zero_mode::kDontCheckForMinusZero).base,
            IrOpcode::kStringFromSingleCodePoint => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_b8dfc(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_untagged_to_js_primitive_op_js_primitive_kind::kString, V::<WordWithBits<32>>::turboshaft_rep_cb902.base, convert_untagged_to_js_primitive_op_input_interpretation::kCodePoint, check_for_minus_zero_mode::kDontCheckForMinusZero).base,
            IrOpcode::kChangeFloat64HoleToTagged => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_b8dfc(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumberOrUndefined, V::<FloatWithBits<64>>::turboshaft_rep_81058.base, convert_untagged_to_js_primitive_op_input_interpretation::kDoubleOrHole, check_for_minus_zero_mode::kDontCheckForMinusZero).base,
            IrOpcode::kChangeFloat64OrUndefinedOrHoleToTagged => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_b8dfc(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumberOrUndefined, V::<FloatWithBits<64>>::turboshaft_rep_81058.base, convert_untagged_to_js_primitive_op_input_interpretation::kDoubleOrUndefinedOrHole, check_for_minus_zero_mode::kDontCheckForMinusZero).base,
            IrOpcode::kChangeFloat64ToTagged => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_b8dfc(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber, RegisterRepresentation::Float64(), convert_untagged_to_js_primitive_op_input_interpretation::kDouble, CheckMinusZeroModeOf(Node::op(node))).base,
            IrOpcode::kChangeFloat64OrUndefinedToTagged => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertUntaggedToJSPrimitive_V_Untagged_JSPrimitiveKind_RegisterRepresentati_b8dfc(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumberOrUndefined, RegisterRepresentation::Float64(), convert_untagged_to_js_primitive_op_input_interpretation::kDoubleOrUndefined, CheckMinusZeroModeOf(Node::op(node))).base,
            IrOpcode::kCheckedInt32ToTaggedSigned => {
                let params = CheckParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertWordToSmiOrDeopt_V_Word_V_EagerFrameState_RegisterRepresentation_ed5cb(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Word>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, V::<WordWithBits<32>>::turboshaft_rep_cb902.base, convert_word_to_smi_or_deopt_op_input_interpretation::kSigned, *CheckParameters::feedback(params)).base
            }
            IrOpcode::kCheckedUint32ToTaggedSigned => {
                let params = CheckParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertWordToSmiOrDeopt_V_Word_V_EagerFrameState_RegisterRepresentation_ed5cb(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Word>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, V::<WordWithBits<32>>::turboshaft_rep_cb902.base, convert_word_to_smi_or_deopt_op_input_interpretation::kUnsigned, *CheckParameters::feedback(params)).base
            }
            IrOpcode::kCheckedInt64ToTaggedSigned => {
                let params = CheckParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertWordToSmiOrDeopt_V_Word_V_EagerFrameState_RegisterRepresentation_ed5cb(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Word>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, V::<WordWithBits<64>>::turboshaft_rep_5a7ad.base, convert_word_to_smi_or_deopt_op_input_interpretation::kSigned, *CheckParameters::feedback(params)).base
            }
            IrOpcode::kCheckedUint64ToTaggedSigned => {
                let params = CheckParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertWordToSmiOrDeopt_V_Word_V_EagerFrameState_RegisterRepresentation_ed5cb(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Word>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, V::<WordWithBits<64>>::turboshaft_rep_5a7ad.base, convert_word_to_smi_or_deopt_op_input_interpretation::kUnsigned, *CheckParameters::feedback(params)).base
            }
            IrOpcode::kChangeTaggedSignedToInt32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_66f18(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_js_primitive_to_untagged_op_untagged_kind::kInt32, convert_js_primitive_to_untagged_op_input_assumptions::kSmi).base,
            IrOpcode::kChangeTaggedSignedToInt64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_66f18(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_js_primitive_to_untagged_op_untagged_kind::kInt64, convert_js_primitive_to_untagged_op_input_assumptions::kSmi).base,
            IrOpcode::kChangeTaggedToBit => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_66f18(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_js_primitive_to_untagged_op_untagged_kind::kBit, convert_js_primitive_to_untagged_op_input_assumptions::kBoolean).base,
            IrOpcode::kChangeSmiOrHoleToFloat64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_66f18(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_js_primitive_to_untagged_op_untagged_kind::kFloat64, convert_js_primitive_to_untagged_op_input_assumptions::kSmiOrHole).base,
            IrOpcode::kChangeNumberOrHoleToFloat64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_66f18(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_js_primitive_to_untagged_op_untagged_kind::kFloat64, convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrHole).base,
            IrOpcode::kChangeTaggedToInt32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_66f18(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_js_primitive_to_untagged_op_untagged_kind::kInt32, convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball).base,
            IrOpcode::kChangeTaggedToUint32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_66f18(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_js_primitive_to_untagged_op_untagged_kind::kUint32, convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball).base,
            IrOpcode::kChangeTaggedToInt64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_66f18(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_js_primitive_to_untagged_op_untagged_kind::kInt64, convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball).base,
            IrOpcode::kChangeTaggedToFloat64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_66f18(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_js_primitive_to_untagged_op_untagged_kind::kFloat64, convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball).base,
            IrOpcode::kTruncateTaggedToFloat64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_66f18(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_js_primitive_to_untagged_op_untagged_kind::kFloat64, convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball).base,
            IrOpcode::kTruncateTaggedToFloat64PreserveUndefined => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_66f18(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), convert_js_primitive_to_untagged_op_untagged_kind::kHoleyFloat64, convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball).base,
            IrOpcode::kTruncateNumberOrOddballToWord32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_be1d3(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), truncate_js_primitive_to_untagged_op_untagged_kind::kInt32, truncate_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball).base,
            IrOpcode::kTruncateBigIntToWord64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_be1d3(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), truncate_js_primitive_to_untagged_op_untagged_kind::kInt64, truncate_js_primitive_to_untagged_op_input_assumptions::kBigInt).base,
            IrOpcode::kTruncateTaggedToBit => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_be1d3(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), truncate_js_primitive_to_untagged_op_untagged_kind::kBit, truncate_js_primitive_to_untagged_op_input_assumptions::kObject).base,
            IrOpcode::kTruncateTaggedPointerToBit => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_be1d3(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), truncate_js_primitive_to_untagged_op_untagged_kind::kBit, truncate_js_primitive_to_untagged_op_input_assumptions::kHeapObject).base,
            IrOpcode::kTruncateSmiOrHoleToWord32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_be1d3(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), truncate_js_primitive_to_untagged_op_untagged_kind::kInt32, truncate_js_primitive_to_untagged_op_input_assumptions::kSmiOrHole).base,
            IrOpcode::kTruncateNumberOrOddballOrHoleToWord32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_be1d3(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), truncate_js_primitive_to_untagged_op_untagged_kind::kInt32, truncate_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddballOrHole).base,
            IrOpcode::kCheckedTruncateTaggedToWord32 => {
                match CheckTaggedInputParameters::mode(CheckTaggedInputParametersOf(Node::op(node))) {
                    check_tagged_input_mode::kAdditiveSafeInteger => {
                        input_requirement = convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kAdditiveSafeInteger;
                    }
                    check_tagged_input_mode::kNumber => {
                        input_requirement = convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumber;
                    }
                    check_tagged_input_mode::kNumberOrBoolean => {
                        input_requirement = convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumberOrBoolean;
                    }
                    check_tagged_input_mode::kNumberOrOddball => {
                        input_requirement = convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumberOrOddball;
                    }
                    _ => {}
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateJSPrimitiveToWord32OrDeopt_V_JSPrimitive_V_EagerFrameState_JSPrimitiveKind_674a5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, input_requirement, *CheckTaggedInputParameters::feedback(CheckTaggedInputParametersOf(Node::op(node)))).base
            }
            IrOpcode::kCheckedUint32ToInt32 => {
                let params = CheckParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeOrDeopt_V_Untagged_V_EagerFrameState_Kind_CheckForMinus_223e5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, change_or_deopt_op_kind::kUint32ToInt32, check_for_minus_zero_mode::kDontCheckForMinusZero, *CheckParameters::feedback(params)).base
            }
            IrOpcode::kCheckedInt64ToInt32 => {
                let params = CheckParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeOrDeopt_V_Untagged_V_EagerFrameState_Kind_CheckForMinus_223e5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, change_or_deopt_op_kind::kInt64ToInt32, check_for_minus_zero_mode::kDontCheckForMinusZero, *CheckParameters::feedback(params)).base
            }
            IrOpcode::kCheckedUint64ToInt32 => {
                let params = CheckParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeOrDeopt_V_Untagged_V_EagerFrameState_Kind_CheckForMinus_223e5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, change_or_deopt_op_kind::kUint64ToInt32, check_for_minus_zero_mode::kDontCheckForMinusZero, *CheckParameters::feedback(params)).base
            }
            IrOpcode::kCheckedUint64ToInt64 => {
                let params = CheckParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeOrDeopt_V_Untagged_V_EagerFrameState_Kind_CheckForMinus_223e5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, change_or_deopt_op_kind::kUint64ToInt64, check_for_minus_zero_mode::kDontCheckForMinusZero, *CheckParameters::feedback(params)).base
            }
            IrOpcode::kCheckedFloat64ToInt32 => {
                let params = CheckMinusZeroParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeOrDeopt_V_Untagged_V_EagerFrameState_Kind_CheckForMinus_223e5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, change_or_deopt_op_kind::kFloat64ToInt32, CheckMinusZeroParameters::mode(params), *CheckMinusZeroParameters::feedback(params)).base
            }
            IrOpcode::kCheckedInt64ToAdditiveSafeInteger => {
                let params = CheckParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeOrDeopt_V_Untagged_V_EagerFrameState_Kind_CheckForMinus_223e5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, change_or_deopt_op_kind::kInt64ToAdditiveSafeInteger, check_for_minus_zero_mode::kDontCheckForMinusZero, *CheckParameters::feedback(params)).base
            }
            IrOpcode::kCheckedFloat64ToAdditiveSafeInteger => {
                let params = CheckMinusZeroParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeOrDeopt_V_Untagged_V_EagerFrameState_Kind_CheckForMinus_223e5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, change_or_deopt_op_kind::kFloat64ToAdditiveSafeInteger, CheckMinusZeroParameters::mode(params), *CheckMinusZeroParameters::feedback(params)).base
            }
            IrOpcode::kCheckedFloat64ToInt64 => {
                let params = CheckMinusZeroParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeOrDeopt_V_Untagged_V_EagerFrameState_Kind_CheckForMinus_223e5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, change_or_deopt_op_kind::kFloat64ToInt64, CheckMinusZeroParameters::mode(params), *CheckMinusZeroParameters::feedback(params)).base
            }
            IrOpcode::kCheckedFloat64ToUint64 => {
                let params = CheckMinusZeroParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeOrDeopt_V_Untagged_V_EagerFrameState_Kind_CheckForMinus_223e5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, change_or_deopt_op_kind::kFloat64ToUint64, CheckMinusZeroParameters::mode(params), *CheckMinusZeroParameters::feedback(params)).base
            }
            IrOpcode::kCheckedInt32ToUint64 => {
                let params = CheckParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeOrDeopt_V_Untagged_V_EagerFrameState_Kind_CheckForMinus_223e5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, change_or_deopt_op_kind::kInt32ToUint64, check_for_minus_zero_mode::kDontCheckForMinusZero, *CheckParameters::feedback(params)).base
            }
            IrOpcode::kCheckedInt64ToUint64 => {
                let params = CheckParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeOrDeopt_V_Untagged_V_EagerFrameState_Kind_CheckForMinus_223e5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, change_or_deopt_op_kind::kInt64ToUint64, check_for_minus_zero_mode::kDontCheckForMinusZero, *CheckParameters::feedback(params)).base
            }
            IrOpcode::kCheckedTaggedToInt32 => {
                let params = CheckMinusZeroParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntaggedOrDeopt_V_Object_V_EagerFrameState_JSPrimitiveKind_Unta_3c84b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumber, convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kInt32, CheckMinusZeroParameters::mode(params), *CheckMinusZeroParameters::feedback(params)).base
            }
            IrOpcode::kCheckedTaggedToAdditiveSafeInteger => {
                let params = CheckMinusZeroParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntaggedOrDeopt_V_Object_V_EagerFrameState_JSPrimitiveKind_Unta_3c84b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumber, convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kAdditiveSafeInteger, CheckMinusZeroParameters::mode(params), *CheckMinusZeroParameters::feedback(params)).base
            }
            IrOpcode::kCheckedTaggedToInt64 => {
                let params = CheckMinusZeroParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntaggedOrDeopt_V_Object_V_EagerFrameState_JSPrimitiveKind_Unta_3c84b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumber, convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kInt64, CheckMinusZeroParameters::mode(params), *CheckMinusZeroParameters::feedback(params)).base
            }
            IrOpcode::kCheckedTaggedToUint64 => {
                let params = CheckMinusZeroParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntaggedOrDeopt_V_Object_V_EagerFrameState_JSPrimitiveKind_Unta_3c84b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumber, convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kUint64, CheckMinusZeroParameters::mode(params), *CheckMinusZeroParameters::feedback(params)).base
            }
            IrOpcode::kCheckedTaggedToFloat64 => {
                let params = CheckTaggedInputParametersOf(Node::op(node));
                let mut from_kind: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind = 0;
                match CheckTaggedInputParameters::mode(params) {
                    check_tagged_input_mode::kAdditiveSafeInteger => {
                        from_kind = convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kAdditiveSafeInteger;
                    }
                    check_tagged_input_mode::kNumber => {
                        from_kind = convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumber;
                    }
                    check_tagged_input_mode::kNumberOrBoolean => {
                        from_kind = convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumberOrBoolean;
                    }
                    check_tagged_input_mode::kNumberOrOddball => {
                        from_kind = convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumberOrOddball;
                    }
                    _ => {}
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntaggedOrDeopt_V_Object_V_EagerFrameState_JSPrimitiveKind_Unta_3c84b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, from_kind, convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kFloat64, check_for_minus_zero_mode::kDontCheckForMinusZero, *CheckTaggedInputParameters::feedback(params)).base
            }
            IrOpcode::kCheckedTaggedToArrayIndex => {
                let params = CheckParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntaggedOrDeopt_V_Object_V_EagerFrameState_JSPrimitiveKind_Unta_3c84b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumberOrString, convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kArrayIndex, check_for_minus_zero_mode::kCheckForMinusZero, *CheckParameters::feedback(params)).base
            }
            IrOpcode::kCheckedTaggedSignedToInt32 => {
                let params = CheckParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntaggedOrDeopt_V_Object_V_EagerFrameState_JSPrimitiveKind_Unta_3c84b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kSmi, convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kInt32, check_for_minus_zero_mode::kDontCheckForMinusZero, *CheckParameters::feedback(params)).base
            }
            IrOpcode::kSelect => {
                let cond = V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let vtrue = V::<Any>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)));
                let vfalse = V::<Any>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2)));
                let params = SelectParametersOf(op);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Select_Any_Any_ConstOrV_Word32_u32_V_Any_V_Any_RegisterReprese_2223c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(cond), vtrue, vfalse, RegisterRepresentation::FromMachineRepresentation((*params).representation()), (*params).hint(), select_op_implementation::kAny).base
            }
            IrOpcode::kWord32Select => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Select_ConstOrV_Word32_u32_T_T_RegisterRepresentation__f4a79::<WordWithBits<32>, WordWithBits<32>>(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(node, 0))), Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(node, 1)), Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(node, 2)), RegisterRepresentation::Word32(), branch_hint::kNone, select_op_implementation::kForceCMove).base,
            IrOpcode::kWord64Select => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Select_ConstOrV_Word32_u32_T_T_RegisterRepresentation__f4a79::<WordWithBits<64>, WordWithBits<64>>(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(node, 0))), Self::Map_135::<WordWithBits<64>>(this, Node::InputAt(node, 1)), Self::Map_135::<WordWithBits<64>>(this, Node::InputAt(node, 2)), RegisterRepresentation::Word64(), branch_hint::kNone, select_op_implementation::kForceCMove).base,
            IrOpcode::kFloat32Select => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Select_ConstOrV_Word32_u32_T_T_RegisterRepresentation__f4a79::<FloatWithBits<32>, FloatWithBits<32>>(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(node, 0))), Self::Map_135::<FloatWithBits<32>>(this, Node::InputAt(node, 1)), Self::Map_135::<FloatWithBits<32>>(this, Node::InputAt(node, 2)), RegisterRepresentation::Float32(), branch_hint::kNone, select_op_implementation::kForceCMove).base,
            IrOpcode::kLoad | IrOpcode::kLoadImmutable | IrOpcode::kUnalignedLoad => {
                let loaded_rep = MemoryRepresentation::FromMachineType(LoadRepresentationOf(op));
                let mut base = Node::InputAt(node, 0);
                let index = Node::InputAt(node, 1);
                let mut kind: LoadOp_Kind = if opcode as i32 == IrOpcode::kUnalignedLoad as i32 { LoadOp_Kind::RawUnaligned() } else { LoadOp_Kind::RawAligned() };
                if op_eq_MaybeRegisterRepresentation((*Operation::outputs_rep(Graph::Get(Assembler_ee4f::output_graph(Self::Asm(this)), Self::Map(this, base))).at(0)).base, RegisterRepresentation::Tagged().base) {
                    kind = LoadOp_Kind::TaggedBase();
                }
                if opcode as i32 == IrOpcode::kLoadImmutable as i32 {
                    kind = kind.Immutable();
                }
                if Node::opcode(index) == IrOpcode::kInt32Constant {
                    let mut offset = *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(index));
                    if kind.tagged_base() {
                        offset = offset.wrapping_add(kHeapObjectTag);
                    }
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_78291(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map(this, base), kind, loaded_rep, offset);
                }
                if Node::opcode(index) == IrOpcode::kInt64Constant {
                    let mut offset = *OpParameter::<isize, compiler_OpEqualTo_686cf<isize>, compiler_OpHash_b52b5<isize>>(Node::op(index));
                    if kind.tagged_base() {
                        offset = offset.wrapping_add(kHeapObjectTag as isize);
                    }
                    if IsValueInRangeForNumericType_i32_isize(offset) {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_78291(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map(this, base), kind, loaded_rep, offset as i32);
                    }
                }
                let mut offset: i32 = if kind.tagged_base() { kHeapObjectTag } else { 0 };
                let element_size_log2: u8 = 0;
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_32049(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map(this, base), OptionalOpIndex::new_OpIndex(Self::Map(this, index)), kind, loaded_rep, offset, element_size_log2)
            }
            IrOpcode::kTrappingLoad => {
                let loaded_rep = MemoryRepresentation::FromMachineType(LoadRepresentationOf(op));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_32049(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map(this, Node::InputAt(node, 0)), OptionalOpIndex::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), LoadOp_Kind::Trapping(), loaded_rep, 0, 0)
            }
            IrOpcode::kLoadTrustedPointer => {
                let params = *OpParameter::<LoadTrustedPointerParameters, compiler_OpEqualTo_686cf<LoadTrustedPointerParameters>, compiler_OpHash_b52b5<LoadTrustedPointerParameters>>(op);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_LoadTrustedPointer_V_HeapObject_Kind_TrustedPointerTagRange_i32_7cc6e(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<HeapObject>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), LoadOp_Kind::TaggedBase(), params.tag, params.offset.wrapping_add(kHeapObjectTag)).base
            }
            IrOpcode::kStore | IrOpcode::kUnalignedStore => {
                let mut base = Self::Map(this, Node::InputAt(node, 0));
                if (*this).pipeline_kind == turboshaft_pipeline_kind::kCSA {
                    // TODO(nicohartmann@): This is currently required to properly compile
                    // builtins. We should fix them and remove this.
                    if op_eq_MaybeRegisterRepresentation((*Operation::outputs_rep(Graph::Get(Assembler_ee4f::output_graph(Self::Asm(this)), base)).op_index(0)).base, RegisterRepresentation::Tagged().base) {
                        base = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BitcastTaggedToWordPtr_V_Object_b2adf(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(base)).base;
                    }
                }
                let aligned = opcode as i32 != IrOpcode::kUnalignedStore as i32;
                let store_rep: StoreRepresentation = if aligned { *StoreRepresentationOf(op) } else { StoreRepresentation::new(*UnalignedStoreRepresentationOf(op), kNoWriteBarrier) };
                let mut kind: LoadOp_Kind = if opcode as i32 == IrOpcode::kStore as i32 { LoadOp_Kind::RawAligned() } else { LoadOp_Kind::RawUnaligned() };
                let mut initializing_transitioning = (*this).inside_region;
                let index = Node::InputAt(node, 1);
                let mut value = Node::InputAt(node, 2);
                if Node::opcode(index) == IrOpcode::kInt32Constant {
                    let mut offset = *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(index));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_ccd57(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, base, Self::Map(this, value), kind, MemoryRepresentation::FromMachineRepresentation(store_rep.representation()), store_rep.write_barrier_kind(), offset, initializing_transitioning, kTrustedPointerNullTag);
                    return OpIndex::Invalid();
                }
                if Node::opcode(index) == IrOpcode::kInt64Constant {
                    let mut offset = *OpParameter::<isize, compiler_OpEqualTo_686cf<isize>, compiler_OpHash_b52b5<isize>>(Node::op(index));
                    if IsValueInRangeForNumericType_i32_isize(offset) {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_ccd57(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, base, Self::Map(this, value), kind, MemoryRepresentation::FromMachineRepresentation(store_rep.representation()), store_rep.write_barrier_kind(), offset as i32, initializing_transitioning, kTrustedPointerNullTag);
                        return OpIndex::Invalid();
                    }
                }
                let mut offset: i32 = 0;
                let element_size_log2: u8 = 0;
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_d095e(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, base, OptionalOpIndex::new_OpIndex(Self::Map(this, index)), Self::Map(this, value), kind, MemoryRepresentation::FromMachineRepresentation(store_rep.representation()), store_rep.write_barrier_kind(), offset, element_size_log2, initializing_transitioning, kTrustedPointerNullTag);
                OpIndex::Invalid()
            }
            IrOpcode::kTrappingStore => {
                // We don't mark TrappingStores as initializing even when inside regions,
                // since we don't store-store eliminate them because they have a raw base.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_d095e(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map(this, Node::InputAt(node, 0)), OptionalOpIndex::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), Self::Map(this, Node::InputAt(node, 2)), LoadOp_Kind::Trapping(), MemoryRepresentation::FromMachineRepresentation(*OpParameter::<MachineRepresentation, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>>(Node::op(node))), kNoWriteBarrier, 0, 0, false, kTrustedPointerNullTag);
                OpIndex::Invalid()
            }
            IrOpcode::kRetain => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Retain_V_Object_fca7c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))));
                OpIndex::Invalid()
            }
            IrOpcode::kStackPointerGreaterThan => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_StackPointerGreaterThan_V_Word64_StackCheckKind_9aad1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<64>>(this, Node::InputAt(node, 0)), StackCheckKindOf(op)).base,
            IrOpcode::kLoadStackCheckOffset => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_StackCheckOffset_eb394(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base).base,
            IrOpcode::kLoadFramePointer => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_FramePointer_69444(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base).base,
            IrOpcode::kLoadParentFramePointer => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ParentFramePointer_a68b4(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base).base,
            IrOpcode::kStackSlot => {
                let mut rep = *StackSlotRepresentationOf(op);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_StackSlot_i32_i32_bool_c0e91(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, rep.size(), rep.alignment(), rep.is_tagged()).base
            }
            IrOpcode::kBranch => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_c17d5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), Self::Map_BasicBlock_ptr(this, BasicBlock::SuccessorAt(block, 0)), Self::Map_BasicBlock_ptr(this, BasicBlock::SuccessorAt(block, 1)), BranchHintOf(Node::op(node)));
                OpIndex::Invalid()
            }
            IrOpcode::kSwitch => {
                let default_branch = *ZoneVector::<*mut BasicBlock>::back(BasicBlock::successors(block));
                let case_count = BasicBlock::SuccessorCount(block).wrapping_sub(1);
                rt::local!(cases, SmallVector_Case_16);
                SmallVector_Case_16::ctor::<{ base_kInlineSize_d7631 }>(cases);
                let _cases = rt::guard(cases);
                for i in 0..case_count {
                    let branch = BasicBlock::SuccessorAt(block, i);
                    let p = IfValueParametersOf(Node::op(*BasicBlock::front(branch)));
                    SmallVector_Case_16::emplace_back_i32_ref_Block_ptr_ref_BranchHint_ref_219(cases, &mut (*p).value(), &mut Self::Map_BasicBlock_ptr(this, branch), &mut (*p).hint());
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Switch_V_Word32_Vector_Case_Block_ptr_BranchHint_79260(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), Zone::internal_CloneVector_T_149_dd0fb::<SwitchOp_Case>((*this).graph_zone, base_VectorOf_T_256_5c07f::<SwitchOp_Case, 16, 256>(cases)), Self::Map_BasicBlock_ptr(this, default_branch), BranchHintOf(Node::op(*BasicBlock::front(default_branch))));
                OpIndex::Invalid()
            }
            IrOpcode::kCall => {
                let call_descriptor = CallDescriptorOf(op);
                let can_throw: StrongAlias<CanThrowTag, bool> = if Operator::HasProperty(op, Operator::kNoThrow) { StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false) } else { StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true) };
                let ts_descriptor = TSCallDescriptor::Create(call_descriptor, can_throw, StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false), (*this).graph_zone, std::ptr::null::<JSWasmCallParameters>());
                rt::local!(arguments, SmallVector_OpIndex_16);
                SmallVector_OpIndex_16::ctor::<{ base_kInlineSize_d7631 }>(arguments);
                let _arguments = rt::guard(arguments);
                // The input `0` is the callee, the following value inputs are the
                // arguments. `CallDescriptor::InputCount()` counts the callee and
                // arguments, but excludes a possible `FrameState` input.
                let callee = Self::Map(this, Node::InputAt(node, 0));
                let mut i: i32 = 1;
                while i < CallDescriptor::InputCount(call_descriptor) as i32 {
                    SmallVector_OpIndex_16::base_emplace_back_T_219_b70d1(arguments, &mut Self::Map(this, Node::InputAt(node, i)));
                    i = i.wrapping_add(1);
                }
                let mut frame_state_idx = OptionalV::<LazyFrameState>::Nullopt();
                if CallDescriptor::NeedsFrameState(call_descriptor) {
                    let frame_state = FrameState::new(Node::InputAt(node, CallDescriptor::InputCount(call_descriptor) as i32));
                    frame_state_idx = OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(Self::Map_135::<LazyFrameState>(this, frame_state.base.base.to_Node_ptr()));
                }
                let mut effects = OpEffects::new().CanDependOnChecks().CanChangeControlFlow().CanDeopt();
                if base_op_and_T_T_26ac5(CallDescriptor::flags(call_descriptor), CallDescriptor::kNoAllocate).to_u32() == 0 {
                    effects = effects.CanAllocate();
                }
                if !Operator::HasProperty(op, Operator::kNoWrite) {
                    effects = effects.CanWriteMemory();
                }
                if !Operator::HasProperty(op, Operator::kNoRead) {
                    effects = effects.CanReadMemory();
                }
                rt::local!(throwing_scope, GraphBuilder_ThrowingScope);
                GraphBuilder_ThrowingScope::ctor(throwing_scope, this, block, is_final_control);
                let _throwing_scope = rt::guard(throwing_scope);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Call_AnyOrNone_V_CallTarget_OptionalV_LazyFrameState_Vector_co_70be1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(callee), frame_state_idx, base_VectorOf_T_256_5c07f::<OpIndex, 16, 64>(arguments).to_Vector_const_OpIndex_OpIndex(), ts_descriptor, effects).base
            }
            IrOpcode::kTailCall => {
                let call_descriptor = CallDescriptorOf(op);
                rt::local!(arguments, SmallVector_OpIndex_16);
                SmallVector_OpIndex_16::ctor::<{ base_kInlineSize_d7631 }>(arguments);
                let _arguments_2 = rt::guard(arguments);
                // The input `0` is the callee, the following value inputs are the
                // arguments. `CallDescriptor::InputCount()` counts the callee and
                // arguments.
                let callee = Self::Map(this, Node::InputAt(node, 0));
                let mut i: i32 = 1;
                while i < CallDescriptor::InputCount(call_descriptor) as i32 {
                    SmallVector_OpIndex_16::base_emplace_back_T_219_b70d1(arguments, &mut Self::Map(this, Node::InputAt(node, i)));
                    i = i.wrapping_add(1);
                }
                let can_throw: StrongAlias<CanThrowTag, bool> = if Operator::HasProperty(op, Operator::kNoThrow) { StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false) } else { StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true) };
                let ts_descriptor = TSCallDescriptor::Create(call_descriptor, can_throw, StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false), (*this).graph_zone, std::ptr::null::<JSWasmCallParameters>());
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TailCall_V_CallTarget_Vector_const_OpIndex_TSCallDescrip_e0954(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(callee), base_VectorOf_T_256_5c07f::<OpIndex, 16, 64>(arguments).to_Vector_const_OpIndex_OpIndex(), ts_descriptor);
                OpIndex::Invalid()
            }
            IrOpcode::kFrameState => {
                let frame_state = FrameState::new(node);
                rt::local!(builder, FrameStateData_Builder);
                FrameStateData_Builder::ctor(builder);
                let _builder = rt::guard(builder);
                Self::BuildFrameStateData(this, builder, frame_state);
                if FrameStateData_Builder::Inputs(builder).size() > (u16::MAX as i32 - 1) as usize {
                    *bailout = __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd(bailout_reason::kTooManyArguments);
                    return OpIndex::Invalid();
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_FrameState_AnyFrameState_Vector_const_OpIndex_bool_FrameStateData_ptr_42_a0b8d(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, FrameStateData_Builder::Inputs(builder), FrameStateData_Builder::inlined(builder), FrameStateData_Builder::AllocateFrameStateData(builder, frame_state.frame_state_info(), (*this).graph_zone)).base
            }
            IrOpcode::kDeoptimizeIf => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeParameters_c7aae(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<EagerFrameState>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), DeoptimizeParametersOf(op));
                OpIndex::Invalid()
            }
            IrOpcode::kDeoptimizeUnless => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeParameters_5b2d8(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<EagerFrameState>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), DeoptimizeParametersOf(op));
                OpIndex::Invalid()
            }
            IrOpcode::kTrapIf => {
                // For wasm the dominating_frame_state is invalid and will not be used.
                // For traps inlined into JS the dominating_frame_state is valid and is
                // needed for the trap.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TrapIf_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_51e75(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), OptionalV::<EagerFrameState>::new_T::<EagerFrameState>(*dominating_frame_state), TrapIdOf(op));
                OpIndex::Invalid()
            }
            IrOpcode::kTrapUnless => {
                // For wasm the dominating_frame_state is invalid and will not be used.
                // For traps inlined into JS the dominating_frame_state is valid and is
                // needed for the trap.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TrapIfNot_ConstOrV_Word32_u32_OptionalV_EagerFrameState_T_76830(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), OptionalV::<EagerFrameState>::new_T::<EagerFrameState>(*dominating_frame_state), TrapIdOf(op));
                OpIndex::Invalid()
            }
            IrOpcode::kDeoptimize => {
                let frame_state = Self::Map_135::<EagerFrameState>(this, Node::InputAt(node, 0));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Deoptimize_V_EagerFrameState_DeoptimizeParameters_ptr_8aa3b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, frame_state, DeoptimizeParametersOf(op));
                OpIndex::Invalid()
            }
            IrOpcode::kReturn => {
                let pop_count = Node::InputAt(node, 0);
                rt::local!(return_values, SmallVector_OpIndex_4);
                SmallVector_OpIndex_4::ctor::<{ base_kInlineSize_b0ac7 }>(return_values);
                let _return_values = rt::guard(return_values);
                let mut i: i32 = 1;
                while i < Operator::ValueInputCount(Node::op(node)) {
                    SmallVector_OpIndex_4::push_back(return_values, Self::Map(this, Node::InputAt(node, i)));
                    i = i.wrapping_add(1);
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Return_V_Word32_Vector_const_OpIndex_5e1e0(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, pop_count)), base_VectorOf_T_256_5c07f::<OpIndex, 4, 16>(return_values).to_Vector_const_OpIndex_OpIndex());
                OpIndex::Invalid()
            }
            IrOpcode::kUnreachable | IrOpcode::kThrow => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Unreachable_7caeb(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base);
                OpIndex::Invalid()
            }
            IrOpcode::kDeadValue => {
                // Typically, DeadValue nodes have Unreachable as their input. In this
                // case, we would not get here because Unreachable already terminated the
                // block and we stopped generating additional operations.
                // If we find a DeadValue without an Unreachable input, we just generate
                // one here and stop.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Unreachable_7caeb(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base);
                OpIndex::Invalid()
            }
            IrOpcode::kProjection => {
                let input = Node::InputAt(node, 0);
                let index = ProjectionIndexOf(op);
                let mut rep = RegisterRepresentation::FromMachineRepresentation(NodeProperties::GetProjectionType(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_e876b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Any>::new_OpIndex(Self::Map(this, input)), index as u16, rep).base
            }
            IrOpcode::kMajorGCForCompilerTesting => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_MajorGCForCompilerTesting_0cb5c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base);
                OpIndex::Invalid()
            }
            IrOpcode::kStaticAssert => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_StaticAssert_V_Word32_i8_ptr_5811f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), StaticAssertSourceOf(Node::op(node)));
                OpIndex::Invalid()
            }
            IrOpcode::kAllocate => {
                let allocation = AllocationTypeOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::FinishInitialization::<HeapObject>(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &mut AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Allocate_HeapObject_ConstOrV_Word64_usize_AllocationType_Allocation_80e77(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), allocation, kTaggedAligned)).base
            }
            // TODO(nicohartmann@): We might not see AllocateRaw here anymore.
            IrOpcode::kAllocateRaw => {
                let size = Node::InputAt(node, 0);
                let params = AllocateParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::FinishInitialization::<HeapObject>(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &mut AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Allocate_HeapObject_ConstOrV_Word64_usize_AllocationType_Allocation_80e77(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, size)), (*params).allocation_type(), kTaggedAligned)).base
            }
            IrOpcode::kStoreToObject => {
                let object = Node::InputAt(node, 0);
                let mut offset = Node::InputAt(node, 1);
                let mut value = Node::InputAt(node, 2);
                let access = ObjectAccessOf(Node::op(node));
                let mut initializing_transitioning = (*this).inside_region;
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_d095e(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map(this, object), OptionalOpIndex::new_OpIndex(Self::Map(this, offset)), Self::Map(this, value), LoadOp_Kind::TaggedBase(), MemoryRepresentation::FromMachineType((*access).machine_type), (*access).write_barrier_kind, kHeapObjectTag, initializing_transitioning as u8, false, kTrustedPointerNullTag);
                OpIndex::Invalid()
            }
            IrOpcode::kStoreElement => {
                let object = Self::Map(this, Node::InputAt(node, 0));
                let index = Self::Map(this, Node::InputAt(node, 1));
                let mut value = Self::Map(this, Node::InputAt(node, 2));
                let access = ElementAccessOf(Node::op(node));
                let mut kind = LoadOp_Kind::Aligned((*access).base_is_tagged);
                let mut rep = MemoryRepresentation::FromMachineType((*access).machine_type);
                let mut initializing_transitioning = (*this).inside_region;
                let mut parts = Self::TurnTaggedSignedInputIntoSmi(this, value, rep, (*access).write_barrier_kind);
                let final_value = get_0_OpIndex_496e(&raw mut parts);
                let final_rep = get_1_OpIndex_86d0(&raw mut parts);
                let final_write_barrier = get_2_OpIndex_92a7(&raw mut parts);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_d095e(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, object, OptionalOpIndex::new_OpIndex(index), *final_value, kind, *final_rep, *final_write_barrier, (*access).header_size, (*final_rep).SizeInBytesLog2(), initializing_transitioning, kTrustedPointerNullTag);
                OpIndex::Invalid()
            }
            IrOpcode::kStoreField => {
                let object = Self::Map(this, Node::InputAt(node, 0));
                let mut value = Self::Map(this, Node::InputAt(node, 1));
                let access = FieldAccessOf(Node::op(node));
                // External pointer must never be stored by optimized code.
                // SandboxedPointers are not currently stored by optimized code.
                if (*access).is_bounded_size_access {
                    value = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_f511b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(value), ConstOrV_Word32_u32::new(kBoundedSizeShift as u32)).base;
                }
                let mut kind = LoadOp_Kind::Aligned((*access).base_is_tagged);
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
                let mut rep = MemoryRepresentation::FromMachineType(machine_type);
                let mut parts_2 = Self::TurnTaggedSignedInputIntoSmi(this, value, rep, (*access).write_barrier_kind);
                let final_value = get_0_OpIndex_496e(&raw mut parts_2);
                let final_rep = get_1_OpIndex_86d0(&raw mut parts_2);
                let final_write_barrier = get_2_OpIndex_92a7(&raw mut parts_2);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_ccd57(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, object, *final_value, kind, *final_rep, *final_write_barrier, (*access).offset, initializing_transitioning, (*access).trusted_pointer_tag);
                OpIndex::Invalid()
            }
            IrOpcode::kLoadFromObject | IrOpcode::kLoadImmutableFromObject => {
                let object = Node::InputAt(node, 0);
                let mut offset = Node::InputAt(node, 1);
                let access = ObjectAccessOf(Node::op(node));
                let mut rep = MemoryRepresentation::FromMachineType((*access).machine_type);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_32049(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map(this, object), OptionalOpIndex::new_OpIndex(Self::Map(this, offset)), LoadOp_Kind::TaggedBase(), rep, kHeapObjectTag, 0)
            }
            IrOpcode::kLoadField => {
                let object = Node::InputAt(node, 0);
                let access = FieldAccessOf(Node::op(node));
                let mut kind = LoadOp_Kind::Aligned((*access).base_is_tagged);
                let mut machine_type = (*access).machine_type;
                if machine_type.IsMapWord() {
                    machine_type = MachineType::TaggedPointer();
                }
                let mut rep = MemoryRepresentation::FromMachineType(machine_type);
                let is_external_pointer_handle = Type::Is(&raw const (*access).type_, Type::ExternalPointer());
                if is_external_pointer_handle {
                    // Fields in the external pointer table contain a 32-bit handle, not a
                    // 64-bit raw pointer.
                    rep = MemoryRepresentation::Uint32();
                }
                let mut value = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_78291(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map(this, object), kind, rep, (*access).offset);
                if is_external_pointer_handle {
                    value = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_LoadExternalPointer_V_Word32_ExternalPointerTag_6916c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<32>>::new_OpIndex(value), (*access).external_pointer_tag).base;
                }
                if (*access).is_bounded_size_access {
                    value = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_WordPtrShiftRightLogical_ConstOrV_Word64_usize_ConstOrV_Word32_u32_24216(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(value), ConstOrV_Word32_u32::new(kBoundedSizeShift as u32)).base;
                }
                value
            }
            IrOpcode::kLoadElement => {
                let object = Node::InputAt(node, 0);
                let index = Node::InputAt(node, 1);
                let access = ElementAccessOf(Node::op(node));
                let mut kind = LoadOp_Kind::Aligned((*access).base_is_tagged);
                let mut rep = MemoryRepresentation::FromMachineType((*access).machine_type);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_32049(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map(this, object), OptionalOpIndex::new_OpIndex(Self::Map(this, index)), kind, rep, (*access).header_size, rep.SizeInBytesLog2())
            }
            IrOpcode::kCheckTurboshaftTypeOf => {
                let input = Node::InputAt(node, 0);
                let type_description = Node::InputAt(node, 1);
                let m = HeapObjectMatcher::new(type_description);
                rt::check!(ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base) && ObjectRef::IsString(&HeapObjectMatcher::Ref(&raw const m, (*this).broker).base) && StringRef::IsContentAccessible(&ObjectRef::AsString(&HeapObjectMatcher::Ref(&raw const m, (*this).broker).base)), V8_Fatal, c"m.HasResolvedValue() && m.Ref(broker).IsString() && m.Ref(broker).AsString().IsContentAccessible()");
                let mut type_string = ObjectRef::AsString(&HeapObjectMatcher::Ref(&raw const m, (*this).broker).base);
                let pattern_string = DirectHandle::<String_>::internal_new_T_674_f08ef(*__Cr_optional_15d95::<Handle<String_>>::__Cr_op_deref_cb595(&mut StringRef::ObjectIfContentAccessible(&raw mut type_string, (*this).broker)));
                let mut pattern = String_::ToCString(pattern_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(), std::ptr::null_mut::<usize>());
                let _pattern = rt::guard(&raw mut pattern);
                let mut type_opt = crate::src::compiler::turboshaft::types::Type::ParseFromString(&basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(pattern.get()), (*this).graph_zone);
                if __Cr_op_eq_T_nullopt_t_129_142c9::<crate::src::compiler::turboshaft::types::Type>(&raw const type_opt, nullopt) {
                    V8_Fatal(c"String '%s' (of %d:CheckTurboshaftTypeOf) is not a valid type description!".as_ptr(), rt::va!(pattern.get(), Node::id(node)));
                }
                let mut input_index = Self::Map(this, input);
                let mut rep = *Operation::outputs_rep(Graph::Get(Assembler_ee4f::output_graph(Self::Asm(this)), input_index)).op_index(0);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::CheckTurboshaftTypeOf(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, input_index, rep, *__Cr_optional_15d95::<crate::src::compiler::turboshaft::types::Type>::__Cr_op_deref_c7901(&raw mut type_opt), false)
            }
            IrOpcode::kNewConsString => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_NewConsString_V_Word32_V_String__V_String__c3ece(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2)))).base,
            IrOpcode::kNewDoubleElements => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_NewArray_V_Word64_Kind_AllocationType_119e0(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), new_array_op_kind::kDouble, allocation_type::kYoung).base,
            IrOpcode::kNewSmiOrObjectElements => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_NewArray_V_Word64_Kind_AllocationType_119e0(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), new_array_op_kind::kObject, allocation_type::kYoung).base,
            IrOpcode::kDoubleArrayMin => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::DoubleArrayMinMax(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSArray>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), double_array_min_max_op_kind::kMin).base,
            IrOpcode::kDoubleArrayMax => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::DoubleArrayMinMax(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSArray>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), double_array_min_max_op_kind::kMax).base,
            IrOpcode::kLoadFieldByIndex => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_LoadFieldByIndex_V_Object_V_Word32_1184e(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kLoadDictionaryField => {
                rt::local!(throwing_scope, GraphBuilder_ThrowingScope);
                GraphBuilder_ThrowingScope::ctor(throwing_scope, this, block, is_final_control);
                let _throwing_scope_2 = rt::guard(throwing_scope);
                let p = LoadDictionaryFieldParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_LoadDictionaryField_V_JSReceiver_V_Object_V_Context_V_LazyFrameStat_b57e6(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSReceiver>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<Context>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), V::<LazyFrameState>::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))), LoadDictionaryFieldParameters::dictionary_index(p).raw_value(), LoadDictionaryFieldParameters::name(p), *LoadDictionaryFieldParameters::feedback(p), LoadDictionaryFieldParameters::is_super(p), StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false)).base
            }
            IrOpcode::kCheckedAdditiveSafeIntegerAdd => {
                let shifted_lhs = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64ShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_f9703(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::new(kAdditiveSafeIntegerFeedbackShift as u32));
                let shifted_rhs = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64ShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_f9703(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1))), ConstOrV_Word32_u32::new(kAdditiveSafeIntegerFeedbackShift as u32));
                let shifted_result = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Word64SignedAddDeoptOnOverflow(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(shifted_lhs), ConstOrV_Word64_usize::new_Word64(shifted_rhs), *dominating_frame_state, FeedbackSource::new(), check_for_minus_zero_mode::kDontCheckForMinusZero);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64ShiftRightArithmetic_ConstOrV_Word64_usize_ConstOrV_Word32_u32_49e3a(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(shifted_result), ConstOrV_Word32_u32::new(kAdditiveSafeIntegerFeedbackShift as u32)).base
            }
            IrOpcode::kCheckedAdditiveSafeIntegerSub => {
                let shifted_lhs = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64ShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_f9703(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::new(kAdditiveSafeIntegerFeedbackShift as u32));
                let shifted_rhs = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64ShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_f9703(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1))), ConstOrV_Word32_u32::new(kAdditiveSafeIntegerFeedbackShift as u32));
                let shifted_result = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Word64SignedSubDeoptOnOverflow(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(shifted_lhs), ConstOrV_Word64_usize::new_Word64(shifted_rhs), *dominating_frame_state, FeedbackSource::new(), check_for_minus_zero_mode::kDontCheckForMinusZero);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word64ShiftRightArithmetic_ConstOrV_Word64_usize_ConstOrV_Word32_u32_49e3a(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(shifted_result), ConstOrV_Word32_u32::new(kAdditiveSafeIntegerFeedbackShift as u32)).base
            }
            IrOpcode::kCheckedInt64Add => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Word64SignedAddDeoptOnOverflow(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, FeedbackSource::new(), check_for_minus_zero_mode::kDontCheckForMinusZero),
            IrOpcode::kCheckedInt64Sub => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Word64SignedSubDeoptOnOverflow(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, FeedbackSource::new(), check_for_minus_zero_mode::kDontCheckForMinusZero),
            IrOpcode::kCheckedInt32Add => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32SignedAddDeoptOnOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_V_Eager_3dad7(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, FeedbackSource::new(), check_for_minus_zero_mode::kDontCheckForMinusZero),
            IrOpcode::kCheckedInt32Sub => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32SignedSubDeoptOnOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_V_Eager_c85d4(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, FeedbackSource::new(), check_for_minus_zero_mode::kDontCheckForMinusZero),
            IrOpcode::kCheckedInt32Mul => {
                let mode = CheckMinusZeroModeOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32SignedMulDeoptOnOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_V_Eager_00fda(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, FeedbackSource::new(), mode)
            }
            IrOpcode::kCheckedInt64Mul => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Word64SignedMulDeoptOnOverflow(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, FeedbackSource::new(), check_for_minus_zero_mode::kDontCheckForMinusZero),
            IrOpcode::kCheckedInt32Div => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32SignedDivDeoptOnOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_V_Eager_bdc52(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, FeedbackSource::new(), check_for_minus_zero_mode::kDontCheckForMinusZero),
            IrOpcode::kCheckedInt64Div => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Word64SignedDivDeoptOnOverflow(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, FeedbackSource::new(), check_for_minus_zero_mode::kDontCheckForMinusZero),
            IrOpcode::kCheckedUint32Div => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Word32UnsignedDivDeoptOnOverflow(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, FeedbackSource::new(), check_for_minus_zero_mode::kDontCheckForMinusZero),
            IrOpcode::kCheckedInt32Mod => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32SignedModDeoptOnOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_V_Eager_5ad87(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, FeedbackSource::new(), check_for_minus_zero_mode::kDontCheckForMinusZero),
            IrOpcode::kCheckedInt64Mod => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Word64SignedModDeoptOnOverflow(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, FeedbackSource::new(), check_for_minus_zero_mode::kDontCheckForMinusZero),
            IrOpcode::kCheckedUint32Mod => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Word32UnsignedModDeoptOnOverflow(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, FeedbackSource::new(), check_for_minus_zero_mode::kDontCheckForMinusZero),
            IrOpcode::kBigIntAdd => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BigIntBinop_V_BigInt_V_BigInt_V_EagerFrameState_Kind_f04a5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, big_int_binop_op_kind::kAdd).base,
            IrOpcode::kBigIntSubtract => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BigIntBinop_V_BigInt_V_BigInt_V_EagerFrameState_Kind_f04a5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, big_int_binop_op_kind::kSub).base,
            IrOpcode::kBigIntMultiply => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BigIntBinop_V_BigInt_V_BigInt_V_EagerFrameState_Kind_f04a5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, big_int_binop_op_kind::kMul).base,
            IrOpcode::kBigIntDivide => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BigIntBinop_V_BigInt_V_BigInt_V_EagerFrameState_Kind_f04a5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, big_int_binop_op_kind::kDiv).base,
            IrOpcode::kBigIntModulus => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BigIntBinop_V_BigInt_V_BigInt_V_EagerFrameState_Kind_f04a5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, big_int_binop_op_kind::kMod).base,
            IrOpcode::kBigIntBitwiseAnd => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BigIntBinop_V_BigInt_V_BigInt_V_EagerFrameState_Kind_f04a5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, big_int_binop_op_kind::kBitwiseAnd).base,
            IrOpcode::kBigIntBitwiseOr => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BigIntBinop_V_BigInt_V_BigInt_V_EagerFrameState_Kind_f04a5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, big_int_binop_op_kind::kBitwiseOr).base,
            IrOpcode::kBigIntBitwiseXor => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BigIntBinop_V_BigInt_V_BigInt_V_EagerFrameState_Kind_f04a5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, big_int_binop_op_kind::kBitwiseXor).base,
            IrOpcode::kBigIntShiftLeft => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BigIntBinop_V_BigInt_V_BigInt_V_EagerFrameState_Kind_f04a5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, big_int_binop_op_kind::kShiftLeft).base,
            IrOpcode::kBigIntShiftRight => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BigIntBinop_V_BigInt_V_BigInt_V_EagerFrameState_Kind_f04a5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state, big_int_binop_op_kind::kShiftRightArithmetic).base,
            IrOpcode::kBigIntEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BigIntEqual_V_BigInt_V_BigInt_e0b32(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kBigIntLessThan => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::BigIntLessThan(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kBigIntLessThanOrEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::BigIntLessThanOrEqual(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<BigInt>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kBigIntNegate => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BigIntNegate_V_BigInt_53b94(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<BigInt>(this, Node::InputAt(node, 0))).base,
            IrOpcode::kLoadRootRegister => {
                // Inlined usage of wasm root register operation in JS.
                UniformReducerAdapter::<SimplifiedOptimizationReducer_52fc>::turboshaft_ReduceLoadRootRegister_147_c37f7(&raw mut (*this).assembler.base_ExplicitTruncationReducer_14fc.base)
            }
            IrOpcode::kStringCharCodeAt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_StringCharCodeAt_V_String__V_Word64_4d529(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kStringCodePointAt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_StringCodePointAt_V_String__V_Word64_47759(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kStringToLowerCaseIntl => {
                rt::local!(throwing_scope, GraphBuilder_ThrowingScope);
                GraphBuilder_ThrowingScope::ctor(throwing_scope, this, block, is_final_control);
                let _throwing_scope_3 = rt::guard(throwing_scope);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::StringToLowerCaseIntl(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<LazyFrameState>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<Context>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2)))).base
            }
            IrOpcode::kStringToUpperCaseIntl => {
                rt::local!(throwing_scope, GraphBuilder_ThrowingScope);
                GraphBuilder_ThrowingScope::ctor(throwing_scope, this, block, is_final_control);
                let _throwing_scope_4 = rt::guard(throwing_scope);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::StringToUpperCaseIntl(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<LazyFrameState>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<Context>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2)))).base
            }
            IrOpcode::kStringLocaleCompareIntl => {
                let locale_compare_fn = Self::Map_135::<JSFunction>(this, Node::InputAt(node, 0));
                let left = Self::Map_135::<Object>(this, Node::InputAt(node, 1));
                let right = Self::Map_135::<Object>(this, Node::InputAt(node, 2));
                let locales = Self::Map_135::<internal_Union_e13b5<String_, Undefined>>(this, Node::InputAt(node, 3));
                let context = Self::Map_135::<Context>(this, Node::InputAt(node, 4));
                let frame_state = Self::Map_135::<LazyFrameState>(this, Node::InputAt(node, 5));
                rt::local!(throwing_scope, GraphBuilder_ThrowingScope);
                GraphBuilder_ThrowingScope::ctor(throwing_scope, this, block, is_final_control);
                let _throwing_scope_5 = rt::guard(throwing_scope);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_StringLocaleCompareIntl_V_JSFunction_V_Object_V_Object_V_Union_String___5db00(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, locale_compare_fn, left, right, locales, frame_state, context, StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false)).base
            }
            IrOpcode::kStringLength => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_StringLength_V_String__1d996(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kStringWrapperLength => {
                let str_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_fb8b9::<String_>(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_T::<JSPrimitiveWrapper>(Self::Map_135::<JSPrimitiveWrapper>(this, Node::InputAt(node, 0))), &AccessBuilder::ForJSPrimitiveWrapperValue());
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_StringLength_V_String__1d996(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, str_).base
            }
            IrOpcode::kTypedArrayLength => {
                let elements_kind = *OpParameter::<ElementsKind, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>>(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::TypedArrayLength(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSTypedArray>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), elements_kind).base
            }
            IrOpcode::kStringIndexOf => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_StringIndexOf_V_String__V_String__V_Smi_b81d0(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<Smi>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2)))).base,
            IrOpcode::kStringFromCodePointAt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::StringFromCodePointAt(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kStringSubstring => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_StringSubstring_V_String__V_Word32_V_Word32_f0f99(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2)))).base,
            IrOpcode::kStringConcat => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_StringConcat_V_Smi_V_String__V_String__26269(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Smi>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2)))).base,
            IrOpcode::kStringEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_StringEqual_V_String__V_String__Kind_ebbf2(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), string_comparison_op_kind::kEqual).base,
            IrOpcode::kStringLessThan => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::StringLessThan(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kStringLessThanOrEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::StringLessThanOrEqual(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kStringOrOddballStrictEqual => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_StringOrOddballStrictEqual_V_String__V_String__b75d3(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kArgumentsLength => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ArgumentsLength_ea6d2(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base).base,
            IrOpcode::kRestLength => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_RestLength_i32_f6398(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, FormalParameterCountOf(Node::op(node))).base,
            IrOpcode::kNewArgumentsElements => {
                let p = NewArgumentsElementsParametersOf(Node::op(node));
                // EffectControlLinearizer used to use `node->op()->properties()` to
                // construct the builtin call descriptor for this operation. However, this
                // always seemed to be `kEliminatable` so the Turboshaft
                // BuiltinCallDescriptor's for those builtins have this
                // property hard-coded.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_NewArgumentsElements_V_Smi_CreateArgumentsType_i32_252ce(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Smi>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), (*p).arguments_type(), (*p).formal_parameter_count()).base
            }
            IrOpcode::kLoadTypedElement => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_LoadTypedElement_OpIndex_V_Object_V_Word64_V_Word64_ExternalArra_e4f7c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map(this, Node::InputAt(node, 0)), V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))), ExternalArrayTypeOf(Node::op(node))),
            IrOpcode::kLoadDataViewElement => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_LoadDataViewElement_V_Object_V_Word64_V_Word64_V_Word32_ExternalArr_9fc96(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))), ExternalArrayTypeOf(Node::op(node))),
            IrOpcode::kLoadStackArgument => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::LoadStackArgument(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kStoreTypedElement => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_StoreTypedElement_OpIndex_V_Object_V_Word64_V_Word64_OpIndex_Exte_f6e5f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map(this, Node::InputAt(node, 0)), V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))), Self::Map(this, Node::InputAt(node, 4)), ExternalArrayTypeOf(Node::op(node)));
                OpIndex::Invalid()
            }
            IrOpcode::kStoreDataViewElement => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_StoreDataViewElement_V_Object_V_Word64_V_Word64_OpIndex_ConstOrV_Wor_41999(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), Self::Map(this, Node::InputAt(node, 3)), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::Map(this, Node::InputAt(node, 4))), ExternalArrayTypeOf(Node::op(node)));
                OpIndex::Invalid()
            }
            IrOpcode::kTransitionAndStoreElement => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TransitionAndStoreArrayElement_V_JSArray_V_Word64_V_Any_Kind_MaybeHandle_Map_M_8028c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSArray>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<Any>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), transition_and_store_array_element_op_kind::kElement, MaybeHandle::<Map>::new_T_39::<Map>(MapRef::object(&FastMapParameterOf(Node::op(node)))), MaybeHandle::<Map>::new_T_39::<Map>(MapRef::object(&DoubleMapParameterOf(Node::op(node)))));
                OpIndex::Invalid()
            }
            IrOpcode::kTransitionAndStoreNumberElement => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TransitionAndStoreArrayElement_V_JSArray_V_Word64_V_Any_Kind_MaybeHandle_Map_M_8028c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSArray>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<Any>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), transition_and_store_array_element_op_kind::kNumberElement, MaybeHandle::<Map>::new(), MaybeHandle::<Map>::new_T_39::<Map>(MapRef::object(&DoubleMapParameterOf(Node::op(node)))));
                OpIndex::Invalid()
            }
            IrOpcode::kTransitionAndStoreNonNumberElement => {
                let mut kind: TransitionAndStoreArrayElementOp_Kind = if Type::Is(&ValueTypeParameterOf(Node::op(node)), Type::BooleanOrNullOrUndefined()) { transition_and_store_array_element_op_kind::kOddballElement } else { transition_and_store_array_element_op_kind::kNonNumberElement };
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TransitionAndStoreArrayElement_V_JSArray_V_Word64_V_Any_Kind_MaybeHandle_Map_M_8028c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSArray>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<Any>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), kind, MaybeHandle::<Map>::new_T_39::<Map>(MapRef::object(&FastMapParameterOf(Node::op(node)))), MaybeHandle::<Map>::new());
                OpIndex::Invalid()
            }
            IrOpcode::kStoreSignedSmallElement => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::StoreSignedSmallElement(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSArray>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))));
                OpIndex::Invalid()
            }
            IrOpcode::kCompareMaps => {
                let maps = CompareMapsParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_CompareMaps_V_HeapObject_OptionalV_Map_ZoneCompactSet_MapRe_de826(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<HeapObject>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), OptionalV::<Map>::new(), *maps).base
            }
            IrOpcode::kCheckMaps => {
                let p = CheckMapsParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_CheckMaps_V_HeapObject_V_EagerFrameState_OptionalV_Map_Zo_7a1e4(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<HeapObject>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, OptionalV::<Map>::new(), *CheckMapsParameters::maps(p), CheckMapsParameters::flags(p), *CheckMapsParameters::feedback(p));
                OpIndex::new()
            }
            IrOpcode::kCheckHomomorphic => {
                let p = CheckHomomorphicParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_CheckHomomorphic_V_HeapObject_V_EagerFrameState_NameRef_WeakHomo_a2dc3(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<HeapObject>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, CheckHomomorphicParameters::name(p), CheckHomomorphicParameters::homomorphic_array(p), CheckHomomorphicParameters::handler_value(p), CheckHomomorphicParameters::check_heap_object(p), *CheckHomomorphicParameters::feedback(p));
                OpIndex::new()
            }
            IrOpcode::kCheckedUint32Bounds | IrOpcode::kCheckedUint64Bounds => {
                let mut rep: WordRepresentation = if Node::opcode(node) == IrOpcode::kCheckedUint32Bounds { WordRepresentation::Word32() } else { WordRepresentation::Word64() };
                let params = CheckBoundsParametersOf(Node::op(node));
                let index = Self::Map(this, Node::InputAt(node, 0));
                let limit = Self::Map(this, Node::InputAt(node, 1));
                let check = V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::UintLessThan(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, index, limit, rep.base));
                if base_op_and_T_T_da37f(CheckBoundsParameters::flags(params), check_bounds_flag::kAbortOnOutOfBounds).base_to_u8_const_a53a3() != 0 {
                    {
                        let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_12ff>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_3a1b3(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_ff405(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConditionWithHint::new(check, branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Unreachable_7caeb(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_2acbb(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_5fb4c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, check, *dominating_frame_state, deoptimize_reason::kOutOfBounds, CheckParameters::feedback(CheckBoundsParameters::check_parameters(params)));
                }
                index
            }
            IrOpcode::kCheckIf => {
                let params = CheckIfParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_5fb4c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, CheckIfParameters::reason(params), CheckIfParameters::feedback(params));
                OpIndex::Invalid()
            }
            IrOpcode::kCheckClosure => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::CheckedClosure(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), *dominating_frame_state, FeedbackCellOf(Node::op(node))).base,
            IrOpcode::kCheckEqualsSymbol => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_5fb4c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_0d550(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<MaybeObject>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)))), *dominating_frame_state, deoptimize_reason::kWrongName, &FeedbackSource::new());
                OpIndex::Invalid()
            }
            IrOpcode::kCheckEqualsInternalizedString => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::CheckEqualsInternalizedString(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), *dominating_frame_state);
                OpIndex::Invalid()
            }
            IrOpcode::kCheckFloat64Hole => {
                let mut value = V::<FloatWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                // TODO(tebbi): If we did partial block cloning, we could emit a
                // `DeoptimizeIf` operation here. Alternatively, we could use a branch and
                // a separate block with an unconditional `Deoptimize`.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeOrDeopt_V_Untagged_V_EagerFrameState_Kind_CheckForMinus_223e5(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V_Untagged::new_T::<FloatWithBits<64>>(value), *dominating_frame_state, change_or_deopt_op_kind::kFloat64NotHole, check_for_minus_zero_mode::kDontCheckForMinusZero, *CheckFloat64HoleParameters::feedback(CheckFloat64HoleParametersOf(Node::op(node)))).base
            }
            IrOpcode::kCheckNotTaggedHole => {
                let mut value = V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DeoptimizeIf_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_4ee05(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_0d550(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(value), V::<MaybeObject>::new_T::<TheHole>(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_HeapConstant_T_2471_5a121::<TheHole>(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, FactoryBase::<Factory>::internal_the_hole_value_53af7(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>)))), *dominating_frame_state, deoptimize_reason::kHole, &FeedbackSource::new());
                value.base
            }
            IrOpcode::kLoadMessage => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_LoadMessage_V_Word64_082b0(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kStoreMessage => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_StoreMessage_V_Word64_V_Object_d5841(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))));
                OpIndex::Invalid()
            }
            IrOpcode::kSameValue => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::SameValue(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), same_value_op_mode::kSameValue).base,
            IrOpcode::kSameValueNumbersOnly => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::SameValue(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), same_value_op_mode::kSameValueNumbersOnly).base,
            IrOpcode::kNumberSameValue => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Float64SameValue_ConstOrV_Float64_f64_ConstOrV_Float64_f64_3e07a(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 0))), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kTypeOf => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::CallBuiltin_Typeof(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &builtin_Typeof_Arguments { object: V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))) }).base,
            IrOpcode::kFastApiCall => {
                let n = FastApiCallNode::new(node);
                let params = n.Parameters();
                let c_function = FastApiCallParameters::c_function(params);
                let c_arg_count = FastApiCallParameters::argument_count(params) as i32;
                rt::local!(slow_call_arguments, SmallVector_OpIndex_16);
                SmallVector_OpIndex_16::ctor::<{ base_kInlineSize_d7631 }>(slow_call_arguments);
                let _slow_call_arguments = rt::guard(slow_call_arguments);
                let slow_call_callee = Self::Map(this, n.SlowCallArgument(0).to_Node_ptr());
                for i in 1..n.SlowCallArgumentCount() {
                    SmallVector_OpIndex_16::push_back(slow_call_arguments, Self::Map(this, n.SlowCallArgument(i).to_Node_ptr()));
                }
                let frame_state = V::<LazyFrameState>::Cast(*SmallVector_OpIndex_16::back(slow_call_arguments));
                let convert_fallback_return = GraphBuilder_Process_Lambda { this_: this };
                // Prepare FastCallApiOp parameters.
                rt::local!(arguments, SmallVector_OpIndex_16);
                SmallVector_OpIndex_16::ctor::<{ base_kInlineSize_d7631 }>(arguments);
                let _arguments_3 = rt::guard(arguments);
                for i in 0..c_arg_count {
                    SmallVector_OpIndex_16::push_back(arguments, Self::Map(this, NodeProperties::GetValueInput(node, i)));
                }
                let data_argument = V::<Object>::new_OpIndex(Self::Map(this, n.CallbackData().to_Node_ptr()));
                let context = V::<Context>::new_OpIndex(Self::Map(this, n.Context().to_Node_ptr()));
                let parameters = crate::src::compiler::turboshaft::operations::FastApiCallParameters::Create(c_function, Assembler_ee4f::graph_zone(Self::Asm(this)));
                // There is one return in addition to the return value of the C function,
                // which indicates if a fast API call actually happened.
                let return_type = *CFunctionInfo::ReturnInfo((*parameters).c_signature());
                let return_count: i32 = 2;
                // Allocate the out_reps vector in the zone, so that it lives through the
                // whole compilation.
                let out_reps = Zone::AllocateVector::<RegisterRepresentation>((*this).graph_zone, return_count as usize);
                *out_reps.op_index(0) = RegisterRepresentation::Word32();
                *out_reps.op_index(1) = RegisterRepresentation::FromCTypeInfo(return_type, (*(*parameters).c_signature()).GetInt64Representation());
                rt::local!(throwing_scope, GraphBuilder_ThrowingScope);
                GraphBuilder_ThrowingScope::ctor(throwing_scope, this, block, is_final_control);
                let _throwing_scope_6 = rt::guard(throwing_scope);
                let fast_call_result = V::<Tuple_Word32_Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_FastApiCall_V_LazyFrameState_V_Object_V_Context_Vector_cons_8d46f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, frame_state, data_argument, context, base_VectorOf_T_256_5c07f::<OpIndex, 16, 64>(arguments).to_Vector_const_OpIndex_OpIndex(), parameters, out_reps.to_Vector_const_RegisterRepresentation_RegisterRepresentation()));
                let result_state = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Projection_T_4349_a86eb::<32, Any, 0>(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, fast_call_result);
                let result_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Projection_1_Word32_Any_V_Tuple_Word32_Any_RegisterRepresentation_4358_58028(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, fast_call_result, *out_reps.op_index(1));
                let result = VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::NewVariable(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base, (*out_reps.op_index(1)).base);
                VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::turboshaft_SetVariable_Variable_OpIndex_dd901(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base, result, result_value.base);
                {
                    let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_12ff>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_3a1b3(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_6605d(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_a2c3e(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(result_state), ConstOrV_Word32_u32::new(FastApiCallOp::kFailureValue)), branch_hint::kFalse), &raw mut state) as i32;
                            bound
                        } != 0 {
                            // We need to generate a fallback (both fast and slow call) in case
                            // the generated code might fail, in case e.g. a Smi was passed where
                            // a JSObject was expected and an error must be thrown.
                            // None of this usually holds true for Wasm functions with
                            // primitive types only, so we avoid generating an extra branch here.

                            let fallback_result = V::<Object>::Cast_T::<UntaggedUnion<Any, None_>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Call_AnyOrNone_V_CallTarget_OptionalV_LazyFrameState_Vector_co_70be1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(slow_call_callee), OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state), base_VectorOf_T_256_5c07f::<OpIndex, 16, 64>(slow_call_arguments).to_Vector_const_OpIndex_OpIndex(), TSCallDescriptor::Create(FastApiCallParameters::descriptor(params), StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true), StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false), Assembler_ee4f::graph_zone(Self::Asm(this)), std::ptr::null::<JSWasmCallParameters>()), OpEffects::new().CanCallAnything()));
                            GraphBuilder_Process_Lambda::call(&raw const convert_fallback_return, result, (*(*parameters).c_signature()).GetInt64Representation(), return_type.GetType(), fallback_result);
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_2acbb(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                let mut value = V::<Any>::new_OpIndex(VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::GetVariable(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base, result));
                value.base
            }
            IrOpcode::kRuntimeAbort => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_RuntimeAbort_AbortReason_025d1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, AbortReasonOf(Node::op(node)));
                OpIndex::Invalid()
            }
            IrOpcode::kDateNow => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::CallRuntime_DateCurrentTime(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_NoContextConstant_c920c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base), &CallDescriptorBuilder_NoArguments { _empty: 0 }).base,
            IrOpcode::kEnsureWritableFastElements => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_EnsureWritableFastElements_V_Object_V_Object_f67e8(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kMaybeGrowFastElements => {
                let params = GrowFastElementsParametersOf(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_MaybeGrowFastElements_V_Object_V_Object_V_Word32_V_Word32_V_EagerFram_5272a(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))), *dominating_frame_state, GrowFastElementsParameters::mode(params), *GrowFastElementsParameters::feedback(params)).base
            }
            IrOpcode::kTransitionElementsKind => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::TransitionElementsKind(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<HeapObject>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), ElementsTransitionOf(Node::op(node)));
                OpIndex::Invalid()
            }
            IrOpcode::kTransitionElementsKindOrCheckMap => {
                let receiver = V::<HeapObject>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_LoadMapField_V_Object_SharedFlag_9924b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(receiver), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TransitionElementsKindOrCheckMap_V_HeapObject_V_Map_V_EagerFrameState_ElementsTr_9ef34(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, receiver, map, *dominating_frame_state, ElementsTransitionWithMultipleSourcesOf(Node::op(node)));
                OpIndex::Invalid()
            }
            IrOpcode::kAssertType => {
                let mut type_ = *OpParameter::<Type, compiler_OpEqualTo_686cf<Type>, compiler_OpHash_b52b5<Type>>(Node::op(node));
                rt::check!(Type::CanBeAsserted(&raw const type_), V8_Fatal, c"type.CanBeAsserted()");
                let allocated_type: V<TurbofanType> = {
                    let mut unparked_scope = __Cr_optional_695cf::<UnparkedScope, __optional_move_base_UnparkedScope_0>::__Cr_new_5e35f();
                    let _unparked_scope = rt::guard(&raw mut unparked_scope);
                    if LocalHeap::IsParked(LocalHeap::Current()) {
                        __Cr_optional_695cf::<UnparkedScope, __optional_move_base_UnparkedScope_0>::emplace_LocalIsolate_ptr_0(&raw mut unparked_scope, &mut Isolate::main_thread_local_isolate((*this).isolate));
                    }
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_HeapConstant_T_2471_5a121::<TurbofanType>(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Type::AllocateOnHeap(&raw mut type_, Isolate::factory((*this).isolate)))
                };
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::CallBuiltin_CheckTurbofanType(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_NoContextConstant_c920c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base), &builtin_CheckTurbofanType_Arguments { value: V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), expected_type: allocated_type, node_id: AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TagSmi_ConstOrV_Word32_u32_56a41(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(Node::id(node))) });
                OpIndex::Invalid()
            }
            IrOpcode::kFindOrderedHashMapEntry => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_FindOrderedHashMapEntry_V_Object_V_Smi_e627a(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<Smi>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFindOrderedHashSetEntry => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_FindOrderedHashSetEntry_V_Object_V_Smi_582da(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<Smi>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kFindOrderedHashMapEntryForInt32Key => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_FindOrderedHashMapEntryForInt32Key_V_Object_V_Word32_83cef(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kWeakCollectionGet => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_WeakCollectionGet_V_JSWeakCollection_V_Object_c7878(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSWeakCollection>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)))).base,
            IrOpcode::kBeginRegion => {
                (*this).inside_region = true;
                OpIndex::Invalid()
            }
            IrOpcode::kFinishRegion => {
                (*this).inside_region = false;
                Self::Map(this, Node::InputAt(node, 0))
            }
            IrOpcode::kTypeGuard => Self::Map(this, Node::InputAt(node, 0)),
            IrOpcode::kAbortCSADcheck => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::AbortCSADcheck(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<String_>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))));
                OpIndex::Invalid()
            }
            IrOpcode::kDebugBreak => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_DebugBreak_c9ea2(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base);
                OpIndex::Invalid()
            }
            IrOpcode::kComment => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Comment_i8_ptr_91663(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, *OpParameter::<*const i8, compiler_OpEqualTo_686cf<*const i8>, compiler_OpHash_b52b5<*const i8>>(Node::op(node)));
                OpIndex::Invalid()
            }
            IrOpcode::kAssert => {
                AssertParametersOf(Node::op(node));
                OpIndex::Invalid()
            }
            IrOpcode::kBitcastTaggedToWordForTagAndSmiBits => {
                // Currently this is only used by the CSA pipeline.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BitcastTaggedToWordPtrForTagAndSmiBits_V_Object_65bfe(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)))).base
            }
            IrOpcode::kBitcastWordToTaggedSigned => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_BitcastWordPtrToSmi_V_Word64_fa5ae(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)))).base,
            IrOpcode::kWord32AtomicLoad | IrOpcode::kWord64AtomicLoad => {
                let mut base = Self::Map(this, Node::InputAt(node, 0));
                let mut offset = Self::Map(this, Node::InputAt(node, 1));
                let p = AtomicLoadParametersOf(Node::op(node));
                let mut kind = rt::room!(LoadOp_Kind);
                match p.kind() {
                    memory_access_kind::kNormal => {
                        kind = LoadOp_Kind::RawAligned().Atomic();
                    }
                    memory_access_kind::kUnaligned => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    memory_access_kind::kTrapping => {
                        kind = LoadOp_Kind::Trapping();
                    }
                    _ => {}
                }
                let mut result_rep = RegisterRepresentation::FromMachineType(p.representation());
                if op_eq_MaybeRegisterRepresentation(result_rep.base, RegisterRepresentation::Tagged().base) {
                    // TODO(nicohartmann): Tagged loads are currently not supported by the
                    // instruction selectors, but are emitted by some tests.. We work around
                    // this using bitcasts, which is safe because atomic loads are not
                    // load-eliminated. We still should try to properly support tagged
                    // atomic loads eventually and remove this workaround.
                    result_rep = if Node::opcode(node) == IrOpcode::kWord32AtomicLoad { RegisterRepresentation::Word32() } else { RegisterRepresentation::Word64() };
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TaggedBitcast_OpIndex_RegisterRepresentation_RegisterRepresen_edb57(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_2a990(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, base, OptionalOpIndex::new_OpIndex(offset), kind, MemoryRepresentation::FromRegisterRepresentation(result_rep, true), result_rep, 0, 0), result_rep, RegisterRepresentation::Tagged(), tagged_bitcast_op_kind::kAny);
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_2a990(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, base, OptionalOpIndex::new_OpIndex(offset), kind, MemoryRepresentation::FromMachineType(p.representation()), result_rep, 0, 0)
            }
            IrOpcode::kWord32AtomicStore | IrOpcode::kWord64AtomicStore => {
                let mut base = Self::Map(this, Node::InputAt(node, 0));
                let mut offset = Self::Map(this, Node::InputAt(node, 1));
                let mut value = Self::Map(this, Node::InputAt(node, 2));
                let p = AtomicStoreParametersOf(Node::op(node));
                let mut kind = rt::room!(LoadOp_Kind);
                match (*p).kind() {
                    memory_access_kind::kNormal => {
                        kind = LoadOp_Kind::RawAligned().Atomic();
                    }
                    memory_access_kind::kUnaligned => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    memory_access_kind::kTrapping => {
                        kind = LoadOp_Kind::Trapping();
                    }
                    _ => {}
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_89a39(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, base, OptionalOpIndex::new_OpIndex(offset), value, kind, MemoryRepresentation::FromMachineRepresentation((*p).representation()), (*p).write_barrier_kind(), __Cr_optional_15d95::<u8>::__Cr_new_T_389_124fd((*p).order()), 0, 0, true, kTrustedPointerNullTag);
                OpIndex::Invalid()
            }
            IrOpcode::kWord32AtomicAdd | IrOpcode::kWord32AtomicSub | IrOpcode::kWord32AtomicAnd | IrOpcode::kWord32AtomicOr | IrOpcode::kWord32AtomicXor | IrOpcode::kWord32AtomicExchange | IrOpcode::kWord32AtomicCompareExchange | IrOpcode::kWord64AtomicAdd | IrOpcode::kWord64AtomicSub | IrOpcode::kWord64AtomicAnd | IrOpcode::kWord64AtomicOr | IrOpcode::kWord64AtomicXor | IrOpcode::kWord64AtomicExchange | IrOpcode::kWord64AtomicCompareExchange => {
                let mut input_index: i32 = 0;
                let mut base = Self::Map(this, Node::InputAt(node, input_index));
                input_index = input_index.wrapping_add(1);
                let mut offset = Self::Map(this, Node::InputAt(node, input_index));
                input_index = input_index.wrapping_add(1);
                let mut expected = OpIndex::new();
                if Node::opcode(node) == IrOpcode::kWord32AtomicCompareExchange || Node::opcode(node) == IrOpcode::kWord64AtomicCompareExchange {
                    expected = Self::Map(this, Node::InputAt(node, input_index));
                    input_index = input_index.wrapping_add(1);
                }
                let mut value = Self::Map(this, Node::InputAt(node, input_index));
                input_index = input_index.wrapping_add(1);
                let p = AtomicOpParametersOf(Node::op(node));
                match Node::opcode(node) {
                    IrOpcode::kWord32AtomicAdd => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_AtomicRMW_V_Any_V_Word64_OpIndex_BinOp_RegisterRepresenta_9b78a(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Any>::new_OpIndex(base), V::<WordWithBits<64>>::new_OpIndex(offset), value, atomic_rmw_op_bin_op::kAdd, RegisterRepresentation::Word32(), MemoryRepresentation::FromMachineType(p.type_()), p.kind(), RegisterRepresentation::WordPtr()),
                    IrOpcode::kWord32AtomicSub => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_AtomicRMW_V_Any_V_Word64_OpIndex_BinOp_RegisterRepresenta_9b78a(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Any>::new_OpIndex(base), V::<WordWithBits<64>>::new_OpIndex(offset), value, atomic_rmw_op_bin_op::kSub, RegisterRepresentation::Word32(), MemoryRepresentation::FromMachineType(p.type_()), p.kind(), RegisterRepresentation::WordPtr()),
                    IrOpcode::kWord32AtomicAnd => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_AtomicRMW_V_Any_V_Word64_OpIndex_BinOp_RegisterRepresenta_9b78a(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Any>::new_OpIndex(base), V::<WordWithBits<64>>::new_OpIndex(offset), value, atomic_rmw_op_bin_op::kAnd, RegisterRepresentation::Word32(), MemoryRepresentation::FromMachineType(p.type_()), p.kind(), RegisterRepresentation::WordPtr()),
                    IrOpcode::kWord32AtomicOr => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_AtomicRMW_V_Any_V_Word64_OpIndex_BinOp_RegisterRepresenta_9b78a(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Any>::new_OpIndex(base), V::<WordWithBits<64>>::new_OpIndex(offset), value, atomic_rmw_op_bin_op::kOr, RegisterRepresentation::Word32(), MemoryRepresentation::FromMachineType(p.type_()), p.kind(), RegisterRepresentation::WordPtr()),
                    IrOpcode::kWord32AtomicXor => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_AtomicRMW_V_Any_V_Word64_OpIndex_BinOp_RegisterRepresenta_9b78a(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Any>::new_OpIndex(base), V::<WordWithBits<64>>::new_OpIndex(offset), value, atomic_rmw_op_bin_op::kXor, RegisterRepresentation::Word32(), MemoryRepresentation::FromMachineType(p.type_()), p.kind(), RegisterRepresentation::WordPtr()),
                    IrOpcode::kWord32AtomicExchange => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_AtomicRMW_V_Any_V_Word64_OpIndex_BinOp_RegisterRepresenta_9b78a(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Any>::new_OpIndex(base), V::<WordWithBits<64>>::new_OpIndex(offset), value, atomic_rmw_op_bin_op::kExchange, RegisterRepresentation::Word32(), MemoryRepresentation::FromMachineType(p.type_()), p.kind(), RegisterRepresentation::WordPtr()),
                    IrOpcode::kWord64AtomicAdd => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_AtomicRMW_V_Any_V_Word64_OpIndex_BinOp_RegisterRepresenta_9b78a(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Any>::new_OpIndex(base), V::<WordWithBits<64>>::new_OpIndex(offset), value, atomic_rmw_op_bin_op::kAdd, RegisterRepresentation::Word64(), MemoryRepresentation::FromMachineType(p.type_()), p.kind(), RegisterRepresentation::WordPtr()),
                    IrOpcode::kWord64AtomicSub => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_AtomicRMW_V_Any_V_Word64_OpIndex_BinOp_RegisterRepresenta_9b78a(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Any>::new_OpIndex(base), V::<WordWithBits<64>>::new_OpIndex(offset), value, atomic_rmw_op_bin_op::kSub, RegisterRepresentation::Word64(), MemoryRepresentation::FromMachineType(p.type_()), p.kind(), RegisterRepresentation::WordPtr()),
                    IrOpcode::kWord64AtomicAnd => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_AtomicRMW_V_Any_V_Word64_OpIndex_BinOp_RegisterRepresenta_9b78a(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Any>::new_OpIndex(base), V::<WordWithBits<64>>::new_OpIndex(offset), value, atomic_rmw_op_bin_op::kAnd, RegisterRepresentation::Word64(), MemoryRepresentation::FromMachineType(p.type_()), p.kind(), RegisterRepresentation::WordPtr()),
                    IrOpcode::kWord64AtomicOr => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_AtomicRMW_V_Any_V_Word64_OpIndex_BinOp_RegisterRepresenta_9b78a(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Any>::new_OpIndex(base), V::<WordWithBits<64>>::new_OpIndex(offset), value, atomic_rmw_op_bin_op::kOr, RegisterRepresentation::Word64(), MemoryRepresentation::FromMachineType(p.type_()), p.kind(), RegisterRepresentation::WordPtr()),
                    IrOpcode::kWord64AtomicXor => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_AtomicRMW_V_Any_V_Word64_OpIndex_BinOp_RegisterRepresenta_9b78a(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Any>::new_OpIndex(base), V::<WordWithBits<64>>::new_OpIndex(offset), value, atomic_rmw_op_bin_op::kXor, RegisterRepresentation::Word64(), MemoryRepresentation::FromMachineType(p.type_()), p.kind(), RegisterRepresentation::WordPtr()),
                    IrOpcode::kWord64AtomicExchange => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_AtomicRMW_V_Any_V_Word64_OpIndex_BinOp_RegisterRepresenta_9b78a(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Any>::new_OpIndex(base), V::<WordWithBits<64>>::new_OpIndex(offset), value, atomic_rmw_op_bin_op::kExchange, RegisterRepresentation::Word64(), MemoryRepresentation::FromMachineType(p.type_()), p.kind(), RegisterRepresentation::WordPtr()),
                    IrOpcode::kWord32AtomicCompareExchange => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_AtomicCompareExchange_V_Any_V_Word64_OpIndex_OpIndex_RegisterRepresen_a6bde(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Any>::new_OpIndex(base), V::<WordWithBits<64>>::new_OpIndex(offset), expected, value, RegisterRepresentation::Word32(), MemoryRepresentation::FromMachineType(p.type_()), p.kind(), RegisterRepresentation::WordPtr()),
                    IrOpcode::kWord64AtomicCompareExchange => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_AtomicCompareExchange_V_Any_V_Word64_OpIndex_OpIndex_RegisterRepresen_a6bde(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Any>::new_OpIndex(base), V::<WordWithBits<64>>::new_OpIndex(offset), expected, value, RegisterRepresentation::Word64(), MemoryRepresentation::FromMachineType(p.type_()), p.kind(), RegisterRepresentation::WordPtr()),
                    _ => rt::fatal!(V8_Fatal, c"unreachable code"),
                }
            }
            IrOpcode::kWord32AtomicPairLoad => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::AtomicWord32PairLoad(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), OptionalV::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), 0),
            IrOpcode::kWord32AtomicPairStore => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::AtomicWord32PairStore(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), OptionalV::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))), 0),
            IrOpcode::kWord32AtomicPairAdd => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::AtomicWord32PairBinop(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), OptionalV::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))), atomic_rmw_op_bin_op::kAdd, 0),
            IrOpcode::kWord32AtomicPairSub => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::AtomicWord32PairBinop(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), OptionalV::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))), atomic_rmw_op_bin_op::kSub, 0),
            IrOpcode::kWord32AtomicPairAnd => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::AtomicWord32PairBinop(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), OptionalV::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))), atomic_rmw_op_bin_op::kAnd, 0),
            IrOpcode::kWord32AtomicPairOr => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::AtomicWord32PairBinop(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), OptionalV::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))), atomic_rmw_op_bin_op::kOr, 0),
            IrOpcode::kWord32AtomicPairXor => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::AtomicWord32PairBinop(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), OptionalV::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))), atomic_rmw_op_bin_op::kXor, 0),
            IrOpcode::kWord32AtomicPairExchange => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::AtomicWord32PairBinop(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), OptionalV::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))), atomic_rmw_op_bin_op::kExchange, 0),
            IrOpcode::kWord32AtomicPairCompareExchange => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::AtomicWord32PairCompareExchange(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), OptionalV::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 4))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 5))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))), 0),
            IrOpcode::kMemoryBarrier => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_MemoryBarrier_AtomicMemoryOrder_f0777(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, *OpParameter::<AtomicMemoryOrder, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>>(Node::op(node))),
            IrOpcode::kI8x16Eq => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI8x16Eq).base,
            IrOpcode::kI8x16Ne => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI8x16Ne).base,
            IrOpcode::kI8x16GtS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI8x16GtS).base,
            IrOpcode::kI8x16GtU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI8x16GtU).base,
            IrOpcode::kI8x16GeS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI8x16GeS).base,
            IrOpcode::kI8x16GeU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI8x16GeU).base,
            IrOpcode::kI16x8Eq => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8Eq).base,
            IrOpcode::kI16x8Ne => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8Ne).base,
            IrOpcode::kI16x8GtS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8GtS).base,
            IrOpcode::kI16x8GtU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8GtU).base,
            IrOpcode::kI16x8GeS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8GeS).base,
            IrOpcode::kI16x8GeU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8GeU).base,
            IrOpcode::kI32x4Eq => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI32x4Eq).base,
            IrOpcode::kI32x4Ne => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI32x4Ne).base,
            IrOpcode::kI32x4GtS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI32x4GtS).base,
            IrOpcode::kI32x4GtU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI32x4GtU).base,
            IrOpcode::kI32x4GeS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI32x4GeS).base,
            IrOpcode::kI32x4GeU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI32x4GeU).base,
            IrOpcode::kF32x4Eq => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF32x4Eq).base,
            IrOpcode::kF32x4Ne => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF32x4Ne).base,
            IrOpcode::kF32x4Lt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF32x4Lt).base,
            IrOpcode::kF32x4Le => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF32x4Le).base,
            IrOpcode::kF64x2Eq => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF64x2Eq).base,
            IrOpcode::kF64x2Ne => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF64x2Ne).base,
            IrOpcode::kF64x2Lt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF64x2Lt).base,
            IrOpcode::kF64x2Le => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF64x2Le).base,
            IrOpcode::kS128And => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kS128And).base,
            IrOpcode::kS128AndNot => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kS128AndNot).base,
            IrOpcode::kS128Or => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kS128Or).base,
            IrOpcode::kS128Xor => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kS128Xor).base,
            IrOpcode::kI8x16SConvertI16x8 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI8x16SConvertI16x8).base,
            IrOpcode::kI8x16UConvertI16x8 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI8x16UConvertI16x8).base,
            IrOpcode::kI8x16Add => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI8x16Add).base,
            IrOpcode::kI8x16AddSatS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI8x16AddSatS).base,
            IrOpcode::kI8x16AddSatU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI8x16AddSatU).base,
            IrOpcode::kI8x16Sub => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI8x16Sub).base,
            IrOpcode::kI8x16SubSatS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI8x16SubSatS).base,
            IrOpcode::kI8x16SubSatU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI8x16SubSatU).base,
            IrOpcode::kI8x16MinS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI8x16MinS).base,
            IrOpcode::kI8x16MinU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI8x16MinU).base,
            IrOpcode::kI8x16MaxS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI8x16MaxS).base,
            IrOpcode::kI8x16MaxU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI8x16MaxU).base,
            IrOpcode::kI8x16RoundingAverageU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI8x16RoundingAverageU).base,
            IrOpcode::kI16x8Q15MulRSatS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8Q15MulRSatS).base,
            IrOpcode::kI16x8SConvertI32x4 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8SConvertI32x4).base,
            IrOpcode::kI16x8UConvertI32x4 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8UConvertI32x4).base,
            IrOpcode::kI16x8Add => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8Add).base,
            IrOpcode::kI16x8AddSatS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8AddSatS).base,
            IrOpcode::kI16x8AddSatU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8AddSatU).base,
            IrOpcode::kI16x8Sub => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8Sub).base,
            IrOpcode::kI16x8SubSatS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8SubSatS).base,
            IrOpcode::kI16x8SubSatU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8SubSatU).base,
            IrOpcode::kI16x8Mul => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8Mul).base,
            IrOpcode::kI16x8MinS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8MinS).base,
            IrOpcode::kI16x8MinU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8MinU).base,
            IrOpcode::kI16x8MaxS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8MaxS).base,
            IrOpcode::kI16x8MaxU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8MaxU).base,
            IrOpcode::kI16x8RoundingAverageU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8RoundingAverageU).base,
            IrOpcode::kI32x4Add => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI32x4Add).base,
            IrOpcode::kI32x4Sub => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI32x4Sub).base,
            IrOpcode::kI32x4Mul => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI32x4Mul).base,
            IrOpcode::kI32x4MinS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI32x4MinS).base,
            IrOpcode::kI32x4MinU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI32x4MinU).base,
            IrOpcode::kI32x4MaxS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI32x4MaxS).base,
            IrOpcode::kI32x4MaxU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI32x4MaxU).base,
            IrOpcode::kI32x4DotI16x8S => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI32x4DotI16x8S).base,
            IrOpcode::kI64x2Add => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI64x2Add).base,
            IrOpcode::kI64x2Sub => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI64x2Sub).base,
            IrOpcode::kI64x2Mul => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI64x2Mul).base,
            IrOpcode::kI64x2Eq => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI64x2Eq).base,
            IrOpcode::kI64x2Ne => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI64x2Ne).base,
            IrOpcode::kI64x2GtS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI64x2GtS).base,
            IrOpcode::kI64x2GeS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI64x2GeS).base,
            IrOpcode::kF32x4Add => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF32x4Add).base,
            IrOpcode::kF32x4Sub => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF32x4Sub).base,
            IrOpcode::kF32x4Mul => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF32x4Mul).base,
            IrOpcode::kF32x4Div => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF32x4Div).base,
            IrOpcode::kF32x4Min => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF32x4Min).base,
            IrOpcode::kF32x4Max => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF32x4Max).base,
            IrOpcode::kF32x4Pmin => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF32x4Pmin).base,
            IrOpcode::kF32x4Pmax => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF32x4Pmax).base,
            IrOpcode::kF64x2Add => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF64x2Add).base,
            IrOpcode::kF64x2Sub => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF64x2Sub).base,
            IrOpcode::kF64x2Mul => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF64x2Mul).base,
            IrOpcode::kF64x2Div => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF64x2Div).base,
            IrOpcode::kF64x2Min => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF64x2Min).base,
            IrOpcode::kF64x2Max => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF64x2Max).base,
            IrOpcode::kF64x2Pmin => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF64x2Pmin).base,
            IrOpcode::kF64x2Pmax => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF64x2Pmax).base,
            IrOpcode::kF32x4RelaxedMin => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF32x4RelaxedMin).base,
            IrOpcode::kF32x4RelaxedMax => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF32x4RelaxedMax).base,
            IrOpcode::kF64x2RelaxedMin => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF64x2RelaxedMin).base,
            IrOpcode::kF64x2RelaxedMax => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kF64x2RelaxedMax).base,
            IrOpcode::kI16x8RelaxedQ15MulRS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8RelaxedQ15MulRS).base,
            IrOpcode::kI16x8DotI8x16I7x16S => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8DotI8x16I7x16S).base,
            IrOpcode::kI16x8ExtMulLowI8x16S => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8ExtMulLowI8x16S).base,
            IrOpcode::kI16x8ExtMulHighI8x16S => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8ExtMulHighI8x16S).base,
            IrOpcode::kI16x8ExtMulLowI8x16U => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8ExtMulLowI8x16U).base,
            IrOpcode::kI16x8ExtMulHighI8x16U => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI16x8ExtMulHighI8x16U).base,
            IrOpcode::kI32x4ExtMulLowI16x8S => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI32x4ExtMulLowI16x8S).base,
            IrOpcode::kI32x4ExtMulHighI16x8S => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI32x4ExtMulHighI16x8S).base,
            IrOpcode::kI32x4ExtMulLowI16x8U => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI32x4ExtMulLowI16x8U).base,
            IrOpcode::kI32x4ExtMulHighI16x8U => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI32x4ExtMulHighI16x8U).base,
            IrOpcode::kI64x2ExtMulLowI32x4S => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI64x2ExtMulLowI32x4S).base,
            IrOpcode::kI64x2ExtMulHighI32x4S => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI64x2ExtMulHighI32x4S).base,
            IrOpcode::kI64x2ExtMulLowI32x4U => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI64x2ExtMulLowI32x4U).base,
            IrOpcode::kI64x2ExtMulHighI32x4U => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), simd128_binop_op_kind::kI64x2ExtMulHighI32x4U).base,
            IrOpcode::kI8x16Swizzle => {
                let relaxed = *OpParameter::<bool, compiler_OpEqualTo_686cf<bool>, compiler_OpHash_b52b5<bool>>(Node::op(node));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_7a381(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), if relaxed { simd128_binop_op_kind::kI8x16RelaxedSwizzle } else { simd128_binop_op_kind::kI8x16Swizzle }).base
            }
            IrOpcode::kS128Not => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kS128Not).base,
            IrOpcode::kF32x4DemoteF64x2Zero => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF32x4DemoteF64x2Zero).base,
            IrOpcode::kF64x2PromoteLowF32x4 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF64x2PromoteLowF32x4).base,
            IrOpcode::kI8x16Abs => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI8x16Abs).base,
            IrOpcode::kI8x16Neg => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI8x16Neg).base,
            IrOpcode::kI8x16Popcnt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI8x16Popcnt).base,
            IrOpcode::kI16x8ExtAddPairwiseI8x16S => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI16x8ExtAddPairwiseI8x16S).base,
            IrOpcode::kI16x8ExtAddPairwiseI8x16U => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI16x8ExtAddPairwiseI8x16U).base,
            IrOpcode::kI32x4ExtAddPairwiseI16x8S => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI32x4ExtAddPairwiseI16x8S).base,
            IrOpcode::kI32x4ExtAddPairwiseI16x8U => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI32x4ExtAddPairwiseI16x8U).base,
            IrOpcode::kI16x8Abs => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI16x8Abs).base,
            IrOpcode::kI16x8Neg => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI16x8Neg).base,
            IrOpcode::kI32x4Abs => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI32x4Abs).base,
            IrOpcode::kI32x4Neg => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI32x4Neg).base,
            IrOpcode::kI64x2Abs => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI64x2Abs).base,
            IrOpcode::kI64x2Neg => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI64x2Neg).base,
            IrOpcode::kF32x4Abs => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF32x4Abs).base,
            IrOpcode::kF32x4Neg => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF32x4Neg).base,
            IrOpcode::kF32x4Sqrt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF32x4Sqrt).base,
            IrOpcode::kF64x2Abs => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF64x2Abs).base,
            IrOpcode::kF64x2Neg => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF64x2Neg).base,
            IrOpcode::kF64x2Sqrt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF64x2Sqrt).base,
            IrOpcode::kI32x4SConvertF32x4 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI32x4SConvertF32x4).base,
            IrOpcode::kI32x4UConvertF32x4 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI32x4UConvertF32x4).base,
            IrOpcode::kF32x4SConvertI32x4 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF32x4SConvertI32x4).base,
            IrOpcode::kF32x4UConvertI32x4 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF32x4UConvertI32x4).base,
            IrOpcode::kI32x4TruncSatF64x2SZero => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI32x4TruncSatF64x2SZero).base,
            IrOpcode::kI32x4TruncSatF64x2UZero => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI32x4TruncSatF64x2UZero).base,
            IrOpcode::kF64x2ConvertLowI32x4S => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF64x2ConvertLowI32x4S).base,
            IrOpcode::kF64x2ConvertLowI32x4U => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF64x2ConvertLowI32x4U).base,
            IrOpcode::kI32x4RelaxedTruncF32x4S => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI32x4RelaxedTruncF32x4S).base,
            IrOpcode::kI32x4RelaxedTruncF32x4U => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI32x4RelaxedTruncF32x4U).base,
            IrOpcode::kI32x4RelaxedTruncF64x2SZero => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI32x4RelaxedTruncF64x2SZero).base,
            IrOpcode::kI32x4RelaxedTruncF64x2UZero => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI32x4RelaxedTruncF64x2UZero).base,
            IrOpcode::kI16x8SConvertI8x16Low => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI16x8SConvertI8x16Low).base,
            IrOpcode::kI16x8SConvertI8x16High => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI16x8SConvertI8x16High).base,
            IrOpcode::kI16x8UConvertI8x16Low => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI16x8UConvertI8x16Low).base,
            IrOpcode::kI16x8UConvertI8x16High => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI16x8UConvertI8x16High).base,
            IrOpcode::kI32x4SConvertI16x8Low => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI32x4SConvertI16x8Low).base,
            IrOpcode::kI32x4SConvertI16x8High => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI32x4SConvertI16x8High).base,
            IrOpcode::kI32x4UConvertI16x8Low => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI32x4UConvertI16x8Low).base,
            IrOpcode::kI32x4UConvertI16x8High => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI32x4UConvertI16x8High).base,
            IrOpcode::kI64x2SConvertI32x4Low => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI64x2SConvertI32x4Low).base,
            IrOpcode::kI64x2SConvertI32x4High => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI64x2SConvertI32x4High).base,
            IrOpcode::kI64x2UConvertI32x4Low => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI64x2UConvertI32x4Low).base,
            IrOpcode::kI64x2UConvertI32x4High => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI64x2UConvertI32x4High).base,
            IrOpcode::kF16x8Abs => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF16x8Abs).base,
            IrOpcode::kF16x8Neg => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF16x8Neg).base,
            IrOpcode::kF16x8Sqrt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF16x8Sqrt).base,
            IrOpcode::kF16x8Ceil => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF16x8Ceil).base,
            IrOpcode::kF16x8Floor => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF16x8Floor).base,
            IrOpcode::kF16x8Trunc => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF16x8Trunc).base,
            IrOpcode::kF16x8NearestInt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF16x8NearestInt).base,
            IrOpcode::kI16x8SConvertF16x8 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI16x8SConvertF16x8).base,
            IrOpcode::kI16x8UConvertF16x8 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kI16x8UConvertF16x8).base,
            IrOpcode::kF16x8SConvertI16x8 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF16x8SConvertI16x8).base,
            IrOpcode::kF16x8UConvertI16x8 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF16x8UConvertI16x8).base,
            IrOpcode::kF16x8DemoteF32x4Zero => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF16x8DemoteF32x4Zero).base,
            IrOpcode::kF16x8DemoteF64x2Zero => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF16x8DemoteF64x2Zero).base,
            IrOpcode::kF32x4PromoteLowF16x8 => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF32x4PromoteLowF16x8).base,
            IrOpcode::kF32x4Ceil => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF32x4Ceil).base,
            IrOpcode::kF32x4Floor => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF32x4Floor).base,
            IrOpcode::kF32x4Trunc => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF32x4Trunc).base,
            IrOpcode::kF32x4NearestInt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF32x4NearestInt).base,
            IrOpcode::kF64x2Ceil => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF64x2Ceil).base,
            IrOpcode::kF64x2Floor => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF64x2Floor).base,
            IrOpcode::kF64x2Trunc => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF64x2Trunc).base,
            IrOpcode::kF64x2NearestInt => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kF64x2NearestInt).base,
            IrOpcode::kSimd128ReverseBytes => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Unary_V_Simd128_Kind_8922c(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_unary_op_kind::kSimd128ReverseBytes).base,
            IrOpcode::kI8x16Shl => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_a4c4f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(node, 1)), simd128_shift_op_kind::kI8x16Shl).base,
            IrOpcode::kI8x16ShrS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_a4c4f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(node, 1)), simd128_shift_op_kind::kI8x16ShrS).base,
            IrOpcode::kI8x16ShrU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_a4c4f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(node, 1)), simd128_shift_op_kind::kI8x16ShrU).base,
            IrOpcode::kI16x8Shl => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_a4c4f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(node, 1)), simd128_shift_op_kind::kI16x8Shl).base,
            IrOpcode::kI16x8ShrS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_a4c4f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(node, 1)), simd128_shift_op_kind::kI16x8ShrS).base,
            IrOpcode::kI16x8ShrU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_a4c4f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(node, 1)), simd128_shift_op_kind::kI16x8ShrU).base,
            IrOpcode::kI32x4Shl => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_a4c4f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(node, 1)), simd128_shift_op_kind::kI32x4Shl).base,
            IrOpcode::kI32x4ShrS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_a4c4f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(node, 1)), simd128_shift_op_kind::kI32x4ShrS).base,
            IrOpcode::kI32x4ShrU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_a4c4f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(node, 1)), simd128_shift_op_kind::kI32x4ShrU).base,
            IrOpcode::kI64x2Shl => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_a4c4f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(node, 1)), simd128_shift_op_kind::kI64x2Shl).base,
            IrOpcode::kI64x2ShrS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_a4c4f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(node, 1)), simd128_shift_op_kind::kI64x2ShrS).base,
            IrOpcode::kI64x2ShrU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_a4c4f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), Self::Map_135::<WordWithBits<32>>(this, Node::InputAt(node, 1)), simd128_shift_op_kind::kI64x2ShrU).base,
            IrOpcode::kV128AnyTrue => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Test_V_Simd128_Kind_07acf(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_test_op_kind::kV128AnyTrue).base,
            IrOpcode::kI8x16AllTrue => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Test_V_Simd128_Kind_07acf(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_test_op_kind::kI8x16AllTrue).base,
            IrOpcode::kI8x16BitMask => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Test_V_Simd128_Kind_07acf(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_test_op_kind::kI8x16BitMask).base,
            IrOpcode::kI16x8AllTrue => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Test_V_Simd128_Kind_07acf(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_test_op_kind::kI16x8AllTrue).base,
            IrOpcode::kI16x8BitMask => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Test_V_Simd128_Kind_07acf(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_test_op_kind::kI16x8BitMask).base,
            IrOpcode::kI32x4AllTrue => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Test_V_Simd128_Kind_07acf(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_test_op_kind::kI32x4AllTrue).base,
            IrOpcode::kI32x4BitMask => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Test_V_Simd128_Kind_07acf(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_test_op_kind::kI32x4BitMask).base,
            IrOpcode::kI64x2AllTrue => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Test_V_Simd128_Kind_07acf(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_test_op_kind::kI64x2AllTrue).base,
            IrOpcode::kI64x2BitMask => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Test_V_Simd128_Kind_07acf(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_test_op_kind::kI64x2BitMask).base,
            IrOpcode::kI8x16Splat => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Splat_V_Any_Kind_af96b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<Any>(this, Node::InputAt(node, 0)), simd128_splat_op_kind::kI8x16).base,
            IrOpcode::kI16x8Splat => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Splat_V_Any_Kind_af96b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<Any>(this, Node::InputAt(node, 0)), simd128_splat_op_kind::kI16x8).base,
            IrOpcode::kI32x4Splat => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Splat_V_Any_Kind_af96b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<Any>(this, Node::InputAt(node, 0)), simd128_splat_op_kind::kI32x4).base,
            IrOpcode::kI64x2Splat => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Splat_V_Any_Kind_af96b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<Any>(this, Node::InputAt(node, 0)), simd128_splat_op_kind::kI64x2).base,
            IrOpcode::kF32x4Splat => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Splat_V_Any_Kind_af96b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<Any>(this, Node::InputAt(node, 0)), simd128_splat_op_kind::kF32x4).base,
            IrOpcode::kF64x2Splat => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Splat_V_Any_Kind_af96b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<Any>(this, Node::InputAt(node, 0)), simd128_splat_op_kind::kF64x2).base,
            IrOpcode::kF16x8Splat => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Splat_V_Any_Kind_af96b(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<Any>(this, Node::InputAt(node, 0)), simd128_splat_op_kind::kF16x8).base,
            IrOpcode::kS128Select => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Ternary_V_Simd128_V_Simd128_V_Simd128_Kind_c16c1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), simd128_ternary_op_kind::kS128Select).base,
            IrOpcode::kI8x16RelaxedLaneSelect => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Ternary_V_Simd128_V_Simd128_V_Simd128_Kind_c16c1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), simd128_ternary_op_kind::kI8x16RelaxedLaneSelect).base,
            IrOpcode::kI16x8RelaxedLaneSelect => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Ternary_V_Simd128_V_Simd128_V_Simd128_Kind_c16c1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), simd128_ternary_op_kind::kI16x8RelaxedLaneSelect).base,
            IrOpcode::kI32x4RelaxedLaneSelect => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Ternary_V_Simd128_V_Simd128_V_Simd128_Kind_c16c1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), simd128_ternary_op_kind::kI32x4RelaxedLaneSelect).base,
            IrOpcode::kI64x2RelaxedLaneSelect => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Ternary_V_Simd128_V_Simd128_V_Simd128_Kind_c16c1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), simd128_ternary_op_kind::kI64x2RelaxedLaneSelect).base,
            IrOpcode::kF32x4Qfma => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Ternary_V_Simd128_V_Simd128_V_Simd128_Kind_c16c1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), simd128_ternary_op_kind::kF32x4Qfma).base,
            IrOpcode::kF32x4Qfms => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Ternary_V_Simd128_V_Simd128_V_Simd128_Kind_c16c1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), simd128_ternary_op_kind::kF32x4Qfms).base,
            IrOpcode::kF64x2Qfma => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Ternary_V_Simd128_V_Simd128_V_Simd128_Kind_c16c1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), simd128_ternary_op_kind::kF64x2Qfma).base,
            IrOpcode::kF64x2Qfms => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Ternary_V_Simd128_V_Simd128_V_Simd128_Kind_c16c1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), simd128_ternary_op_kind::kF64x2Qfms).base,
            IrOpcode::kI32x4DotI8x16I7x16AddS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Ternary_V_Simd128_V_Simd128_V_Simd128_Kind_c16c1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), simd128_ternary_op_kind::kI32x4DotI8x16I7x16AddS).base,
            IrOpcode::kF16x8Qfma => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Ternary_V_Simd128_V_Simd128_V_Simd128_Kind_c16c1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), simd128_ternary_op_kind::kF16x8Qfma).base,
            IrOpcode::kF16x8Qfms => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128Ternary_V_Simd128_V_Simd128_V_Simd128_Kind_c16c1(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))), V::<WordWithBits<128>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))), simd128_ternary_op_kind::kF16x8Qfms).base,
            IrOpcode::kI8x16ExtractLaneS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_12d84(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_extract_lane_op_kind::kI8x16S, *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) as u8).base,
            IrOpcode::kI8x16ExtractLaneU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_12d84(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_extract_lane_op_kind::kI8x16U, *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) as u8).base,
            IrOpcode::kI16x8ExtractLaneS => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_12d84(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_extract_lane_op_kind::kI16x8S, *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) as u8).base,
            IrOpcode::kI16x8ExtractLaneU => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_12d84(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_extract_lane_op_kind::kI16x8U, *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) as u8).base,
            IrOpcode::kI32x4ExtractLane => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_12d84(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_extract_lane_op_kind::kI32x4, *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) as u8).base,
            IrOpcode::kI64x2ExtractLane => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_12d84(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_extract_lane_op_kind::kI64x2, *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) as u8).base,
            IrOpcode::kF32x4ExtractLane => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_12d84(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_extract_lane_op_kind::kF32x4, *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) as u8).base,
            IrOpcode::kF64x2ExtractLane => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128ExtractLane_V_Simd128_Kind_u8_12d84(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), simd128_extract_lane_op_kind::kF64x2, *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) as u8).base,
            IrOpcode::kI8x16ReplaceLane => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128ReplaceLane_V_Simd128_V_Any_Kind_u8_25799(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), Self::Map_135::<Any>(this, Node::InputAt(node, 1)), simd128_replace_lane_op_kind::kI8x16, *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) as u8).base,
            IrOpcode::kI16x8ReplaceLane => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128ReplaceLane_V_Simd128_V_Any_Kind_u8_25799(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), Self::Map_135::<Any>(this, Node::InputAt(node, 1)), simd128_replace_lane_op_kind::kI16x8, *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) as u8).base,
            IrOpcode::kI32x4ReplaceLane => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128ReplaceLane_V_Simd128_V_Any_Kind_u8_25799(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), Self::Map_135::<Any>(this, Node::InputAt(node, 1)), simd128_replace_lane_op_kind::kI32x4, *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) as u8).base,
            IrOpcode::kI64x2ReplaceLane => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128ReplaceLane_V_Simd128_V_Any_Kind_u8_25799(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), Self::Map_135::<Any>(this, Node::InputAt(node, 1)), simd128_replace_lane_op_kind::kI64x2, *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) as u8).base,
            IrOpcode::kF32x4ReplaceLane => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128ReplaceLane_V_Simd128_V_Any_Kind_u8_25799(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), Self::Map_135::<Any>(this, Node::InputAt(node, 1)), simd128_replace_lane_op_kind::kF32x4, *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) as u8).base,
            IrOpcode::kF64x2ReplaceLane => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Simd128ReplaceLane_V_Simd128_V_Any_Kind_u8_25799(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_135::<WordWithBits<128>>(this, Node::InputAt(node, 0)), Self::Map_135::<Any>(this, Node::InputAt(node, 1)), simd128_replace_lane_op_kind::kF64x2, *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) as u8).base,
            IrOpcode::kLoadStackPointer => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_LoadStackPointer_3d8f3(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base),
            IrOpcode::kSetStackPointer => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_SetStackPointer_V_Word64_1494e(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<WordWithBits<64>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))));
                OpIndex::Invalid()
            }
            IrOpcode::kJSStackCheck => {
                let mut kind: JSStackCheckOp_Kind = 0;
                match *OpParameter::<StackCheckKind, compiler_OpEqualTo_686cf<u8>, compiler_OpHash_b52b5<u8>>(Node::op(node)) {
                    stack_check_kind::kJSFunctionEntry => {
                        kind = js_stack_check_op_kind::kFunctionEntry;
                    }
                    stack_check_kind::kJSIterationBody => {
                        kind = js_stack_check_op_kind::kLoop;
                    }
                    stack_check_kind::kCodeStubAssembler => {
                        kind = js_stack_check_op_kind::kBuiltinEntry;
                    }
                    stack_check_kind::kWasm => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    _ => {}
                }
                let context = V::<Context>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let frame_state = Self::Map_135::<LazyFrameState>(this, Node::InputAt(node, 1));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_JSStackCheck_V_Context_OptionalV_LazyFrameState_Kind_c55f4(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, context, OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state), kind);
                if NodeProperties::IsExceptionalCall(node, std::ptr::null_mut::<*mut Node>()) {
                    // JSStackCheck in Turbofan have control projections (even though they
                    // can't throw, but I think that this is just to have uniform handling
                    // with other JS nodes).
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Goto_Block_ptr_40b5f(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, Self::Map_BasicBlock_ptr(this, BasicBlock::SuccessorAt(block, 0)));
                }
                OpIndex::Invalid()
            }
            IrOpcode::kInt32PairAdd | IrOpcode::kInt32PairSub | IrOpcode::kInt32PairMul | IrOpcode::kWord32PairShl | IrOpcode::kWord32PairSar | IrOpcode::kWord32PairShr => {
                let left_low = V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let left_high = V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)));
                let right_low = V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 2)));
                let right_high = V::<WordWithBits<32>>::new_OpIndex(Self::Map(this, Node::InputAt(node, 3)));
                let mut kind: Word32PairBinopOp_Kind = match Node::opcode(node) {
                    IrOpcode::kInt32PairAdd => word32_pair_binop_op_kind::kAdd,
                    IrOpcode::kInt32PairSub => word32_pair_binop_op_kind::kSub,
                    IrOpcode::kInt32PairMul => word32_pair_binop_op_kind::kMul,
                    IrOpcode::kWord32PairShl => word32_pair_binop_op_kind::kShiftLeft,
                    IrOpcode::kWord32PairSar => word32_pair_binop_op_kind::kShiftRightArithmetic,
                    IrOpcode::kWord32PairShr => word32_pair_binop_op_kind::kShiftRightLogical,
                    _ => rt::fatal!(V8_Fatal, c"unreachable code"),
                };
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::Word32PairBinop(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, left_low, left_high, right_low, right_high, kind).base
            }
            IrOpcode::kGetContinuationPreservedEmbedderData => AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_GetContinuationPreservedEmbedderData_68521(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base).base,
            IrOpcode::kSetContinuationPreservedEmbedderData => {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_SetContinuationPreservedEmbedderData_V_Object_0cdb4(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))));
                OpIndex::Invalid()
            }
            _ => {
                op_shl_char_traits_i8_i8_ptr(op_shl(op_shl_char_traits_i8_i8_ptr(cerr.p(), c"unsupported node type: ".as_ptr()), Node::op(node)), c"\n".as_ptr());
                Node::Print_ostream_ref(node, cerr.p(), 1);
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuilder_Process_Lambda {
    pub this_: *mut GraphBuilder,
}

impl GraphBuilder_Process_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        value: SnapshotTableKey<OpIndex, VariableData, turboshaft_SnapshotTableEntry_13633<OpIndex, VariableData>>,
        int64_rep: CFunctionInfo_Int64Representation,
        return_type: CTypeInfo_Type,
        result: V<Object>,
    ) {
        match return_type {
            c_type_info_type::kVoid => {
                VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::turboshaft_SetVariable_Variable_OpIndex_dd901(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base, value, AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_UndefinedConstant_68478(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base).base);
                return;
            }
            c_type_info_type::kBool => {
                // Check that the return value is actually a boolean.
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_12ff>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_3a1b3(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_6605d(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_fd2c5(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_0d550(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(result), V::<MaybeObject>::new_T::<True>(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::TrueConstant(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base)))), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_0d550(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(result), V::<MaybeObject>::new_T::<False>(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::FalseConstant(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base))))), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::turboshaft_SetVariable_Variable_OpIndex_dd901(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base, value, AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_66f18(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_T::<Boolean>(V::<Boolean>::Cast_T::<Object>(result)), convert_js_primitive_to_untagged_op_untagged_kind::kBit, convert_js_primitive_to_untagged_op_input_assumptions::kBoolean).base);
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_1e956(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_RuntimeAbort_AbortReason_025d1(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, abort_reason::kFastCallFallbackInvalid);
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_2acbb(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                return;
            }
            c_type_info_type::kInt32 => {
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_12ff>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_3a1b3(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_6605d(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIsNumber_V_Object_cf4da(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, result), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::turboshaft_SetVariable_Variable_OpIndex_dd901(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base, value, AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_66f18(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(V_Number::Cast_T::<Object>(result)), convert_js_primitive_to_untagged_op_untagged_kind::kInt32, convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball).base);
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_1e956(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_RuntimeAbort_AbortReason_025d1(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, abort_reason::kFastCallFallbackInvalid);
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_2acbb(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                return;
            }
            c_type_info_type::kUint32 => {
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_12ff>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_3a1b3(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_6605d(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIsNumber_V_Object_cf4da(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, result), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::turboshaft_SetVariable_Variable_OpIndex_dd901(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base, value, AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_66f18(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(V_Number::Cast_T::<Object>(result)), convert_js_primitive_to_untagged_op_untagged_kind::kUint32, convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball).base);
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_1e956(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_RuntimeAbort_AbortReason_025d1(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, abort_reason::kFastCallFallbackInvalid);
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_2acbb(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                return;
            }
            c_type_info_type::kInt64 => {
                if int64_rep == c_function_info_int64_representation::kBigInt {
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_12ff>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_3a1b3(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_6605d(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIsBigInt_V_Object_5077a(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, result), branch_hint::kTrue), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::turboshaft_SetVariable_Variable_OpIndex_dd901(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base, value, AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_be1d3(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_T::<BigInt>(V::<BigInt>::Cast_T::<Object>(result)), truncate_js_primitive_to_untagged_op_untagged_kind::kInt64, truncate_js_primitive_to_untagged_op_input_assumptions::kBigInt).base);
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_1e956(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_RuntimeAbort_AbortReason_025d1(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, abort_reason::kFastCallFallbackInvalid);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_2acbb(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                } else {
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_12ff>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_3a1b3(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_6605d(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIsNumber_V_Object_cf4da(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, result), branch_hint::kTrue), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                let tuple = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TryTruncateFloat64ToInt64_V_Float64_25e00(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_66f18(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(V_Number::Cast_T::<Object>(result)), convert_js_primitive_to_untagged_op_untagged_kind::kFloat64, convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball)));
                                {
                                    let mut state = rt::room!(
                                        AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_12ff>>
                                    );
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_3a1b3(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                                        } else if iteration == 0
                                            && {
                                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_6605d(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_a2c3e(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Projection_T_4349_a86eb::<64, WordWithBits<32>, 1>(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, tuple)), ConstOrV_Word32_u32::new(TryChangeOp::kSuccessValue)), branch_hint::kNone), &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::turboshaft_SetVariable_Variable_OpIndex_dd901(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base, value, AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeInt64ToFloat64_ConstOrV_Word64_usize_8cded(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Projection_0_Word64_Word32_V_Tuple_Word64_Word32_4349_97839(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, tuple))).base);
                                        } else if iteration == 1
                                            && {
                                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_1e956(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_RuntimeAbort_AbortReason_025d1(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, abort_reason::kFastCallFallbackInvalid);
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_2acbb(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                                        }
                                        bound = false as i32;
                                        iteration = iteration.wrapping_add(1);
                                    }
                                }
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_1e956(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_RuntimeAbort_AbortReason_025d1(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, abort_reason::kFastCallFallbackInvalid);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_2acbb(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                }
                return;
            }
            c_type_info_type::kUint64 => {
                if int64_rep == c_function_info_int64_representation::kBigInt {
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_12ff>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_3a1b3(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_6605d(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIsBigInt_V_Object_5077a(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, result), branch_hint::kTrue), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                // Truncation from BigInt to int64 and uint64 is the
                                // same.
                                VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::turboshaft_SetVariable_Variable_OpIndex_dd901(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base, value, AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_be1d3(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_T::<BigInt>(V::<BigInt>::Cast_T::<Object>(result)), truncate_js_primitive_to_untagged_op_untagged_kind::kInt64, truncate_js_primitive_to_untagged_op_input_assumptions::kBigInt).base);
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_1e956(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_RuntimeAbort_AbortReason_025d1(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, abort_reason::kFastCallFallbackInvalid);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_2acbb(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                } else {
                    {
                        let mut state =
                            rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_12ff>>);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_3a1b3(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_6605d(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIsNumber_V_Object_cf4da(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, result), branch_hint::kTrue), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                let tuple = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TryTruncateFloat64ToUint64_V_Float64_749eb(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_66f18(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(V_Number::Cast_T::<Object>(result)), convert_js_primitive_to_untagged_op_untagged_kind::kFloat64, convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball)));
                                {
                                    let mut state = rt::room!(
                                        AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_12ff>>
                                    );
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_3a1b3(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                                        } else if iteration == 0
                                            && {
                                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_6605d(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_a2c3e(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Projection_T_4349_a86eb::<64, WordWithBits<32>, 1>(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, tuple)), ConstOrV_Word32_u32::new(TryChangeOp::kSuccessValue)), branch_hint::kNone), &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::turboshaft_SetVariable_Variable_OpIndex_dd901(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base, value, AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ChangeUint64ToFloat64_ConstOrV_Word64_usize_0d788(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Projection_0_Word64_Word32_V_Tuple_Word64_Word32_4349_97839(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, tuple))).base);
                                        } else if iteration == 1
                                            && {
                                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_1e956(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                                bound
                                            } != 0
                                        {
                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_RuntimeAbort_AbortReason_025d1(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, abort_reason::kFastCallFallbackInvalid);
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_2acbb(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                                        }
                                        bound = false as i32;
                                        iteration = iteration.wrapping_add(1);
                                    }
                                }
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_1e956(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_RuntimeAbort_AbortReason_025d1(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, abort_reason::kFastCallFallbackInvalid);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_2acbb(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                }
                return;
            }
            c_type_info_type::kFloat32 | c_type_info_type::kFloat64 => {
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_12ff>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_3a1b3(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_6605d(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ObjectIsNumber_V_Object_cf4da(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, result), branch_hint::kTrue), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            let f = V::<FloatWithBits<64>>::Cast_T::<UntaggedUnion<Word, Float>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_66f18(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<JSPrimitive>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(V_Number::Cast_T::<Object>(result)), convert_js_primitive_to_untagged_op_untagged_kind::kFloat64, convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball));
                            if return_type == c_type_info_type::kFloat32 {
                                VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::turboshaft_SetVariable_Variable_OpIndex_dd901(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base, value, AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_TruncateFloat64ToFloat32_ConstOrV_Float64_f64_4a8c2(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(f)).base);
                            } else {
                                VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::turboshaft_SetVariable_Variable_OpIndex_dd901(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base, value, f.base);
                            }
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_1e956(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_RuntimeAbort_AbortReason_025d1(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, abort_reason::kFastCallFallbackInvalid);
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_2acbb(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                return;
            }
            c_type_info_type::kPointer => {
                VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::turboshaft_SetVariable_Variable_OpIndex_dd901(&raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base, value, result.base);
                return;
            }
            c_type_info_type::kAny
            | c_type_info_type::kSeqOneByteString
            | c_type_info_type::kV8Value
            | c_type_info_type::kApiObject
            | c_type_info_type::kUint8 => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn BuildGraph(
    data: *mut PipelineData,
    schedule: *mut Schedule,
    phase_zone: *mut Zone,
    linkage: *mut Linkage,
) -> __Cr_optional_15d95<u8> {
    rt::local!(builder, GraphBuilder);
    GraphBuilder::ctor(builder, data, phase_zone, schedule, linkage);
    let _builder = rt::guard(builder);
    GraphBuilder::Run(builder)
}
