// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/graph-builder.cc

use crate::imports::cerr;
use crate::include::v8_fast_api_calls::{
    CFunctionInfo, CFunctionInfo_Int64Representation, CTypeInfo_Type, c_function_info_int64_representation,
    c_type_info_type,
};
use crate::include::v8_internal::{Is64, kBoundedSizeShift, kHeapObjectTag};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::sort_i32_ptr_Lambda;
use crate::lib::__numeric::iota::iota_i32_ptr_i32;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__ostream::basic_ostream::op_shl_char_traits_i8_i8_ptr;
use crate::lib::string_view::string_view;
use crate::src::base::container_utils::all_equal_Uses_Node_ptr;
use crate::src::base::logging::{CmpEQImpl_i32_i32, FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::numerics::safe_conversions::IsValueInRangeForNumericType_i32_isize;
use crate::src::base::small_vector::{
    SmallVector_Case_16, SmallVector_OpIndex_16, SmallVector_OpIndex_4, SmallVector_i32_16,
};
use crate::src::base::strong_alias::{CanThrow, LazyDeoptOnThrow, SharedFlag};
use crate::src::base::vector::{
    VectorOf_OpIndex, VectorOf_SmallVector_Case_16_ref, VectorOf_SmallVector_OpIndex_16_ref,
    VectorOf_SmallVector_OpIndex_4_ref,
};
use crate::src::codegen::bailout_reason::{abort_reason, bailout_reason};
use crate::src::codegen::machine_type::MachineType;
use crate::src::common::globals::{allocation_type, branch_hint, kAdditiveSafeIntegerFeedbackShift, kTaggedAligned};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{
    ArgumentsStateTypeOf, AssertParameters, AssertParametersOf, BranchHintOf, CallDescriptorOf, DeoptimizeParametersOf,
    FrameState, HeapConstantOf, IfValueParameters, IfValueParametersOf, ObjectIdOf, OsrValueIndexOf, ParameterIndexOf,
    ParameterInfo, ParameterInfoOf, PhiRepresentationOf, ProjectionIndexOf, SelectParameters, SelectParametersOf,
    StaticAssertSourceOf, TrapIdOf, TypedObjectStateInfo,
};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{check_for_minus_zero_mode, memory_access_kind, stack_check_kind};
use crate::src::compiler::heap_refs::{MapRef, ObjectRef, StringRef};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_operator::{
    AtomicLoadParametersOf, AtomicOpParametersOf, AtomicStoreParameters, AtomicStoreParametersOf, LoadRepresentationOf,
    ShiftKindOf, StackCheckKindOf, StackSlotRepresentationOf, StoreRepresentation, StoreRepresentationOf,
    UnalignedStoreRepresentationOf, shift_kind, truncate_kind,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::NodeAuxData_OpIndex_DefaultConstruct_OpIndex;
use crate::src::compiler::node_matchers::{HeapObjectMatcher, ValueMatcher_Handle_HeapObject_25};
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::{
    OpParameter_AtomicMemoryOrder, OpParameter_ElementsKind, OpParameter_ExternalReference, OpParameter_FeedbackSource,
    OpParameter_Float64, OpParameter_LoadTrustedPointerParameters, OpParameter_MachineRepresentation,
    OpParameter_RelocatablePtrConstantInfo, OpParameter_StackCheckKind, OpParameter_TruncateKind, OpParameter_Type,
    OpParameter_TypedObjectStateInfo, OpParameter_bool, OpParameter_const_i8_ptr, OpParameter_f32, OpParameter_f64,
    OpParameter_i32, OpParameter_isize, Operator, op_shl,
};
use crate::src::compiler::schedule::{BasicBlock, Schedule};
use crate::src::compiler::simplified_operator::{
    AbortReasonOf, AllocateParameters, AllocateParametersOf, AllocationTypeOf, CheckBoundsParameters,
    CheckBoundsParametersOf, CheckFloat64HoleParameters, CheckFloat64HoleParametersOf, CheckHomomorphicParameters,
    CheckHomomorphicParametersOf, CheckIfParameters, CheckIfParametersOf, CheckMapsParameters, CheckMapsParametersOf,
    CheckMinusZeroModeOf, CheckMinusZeroParameters, CheckMinusZeroParametersOf, CheckParameters, CheckParametersOf,
    CheckTaggedInputParameters, CheckTaggedInputParametersOf, CompareMapsParametersOf, ConvertReceiverModeOf,
    DoubleMapParameterOf, ElementAccess, ElementAccessOf, ElementsTransitionOf,
    ElementsTransitionWithMultipleSourcesOf, ExternalArrayTypeOf, FastApiCallNode, FastApiCallParameters,
    FastMapParameterOf, FeedbackCellOf, FieldAccess, FieldAccessOf, FormalParameterCountOf, GrowFastElementsParameters,
    GrowFastElementsParametersOf, LoadDictionaryFieldParameters, LoadDictionaryFieldParametersOf,
    NewArgumentsElementsParameters, NewArgumentsElementsParametersOf, ObjectAccess, ObjectAccessOf,
    ValueTypeParameterOf, check_bounds_flag, check_tagged_input_mode,
};
use crate::src::compiler::state_values_utils::{StateValuesAccess, StateValuesAccess_iterator};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_9451, AssemblerOpInterface_9451_ControlFlowHelper_IfState, Assembler_ee4f, ConditionWithHint,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    builtin_CheckTurbofanType_Arguments, builtin_Typeof_Arguments,
};
use crate::src::compiler::turboshaft::call_descriptors_util::CallDescriptorBuilder_NoArguments;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData_Builder;
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OpIndexIterator};
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Float32_f32, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, OptionalOpIndex,
    OptionalV_EagerFrameState, OptionalV_LazyFrameState, OptionalV_Map, OptionalV_Word64, V_91dc, V_Any,
    V_AnyFrameState, V_BigInt, V_Boolean, V_CallTarget, V_Context, V_EagerFrameState, V_Float32, V_Float64,
    V_HeapObject, V_JSArray, V_JSFunction, V_JSGlobalProxy, V_JSPrimitive, V_JSPrimitiveWrapper, V_JSReceiver,
    V_JSTypedArray, V_JSWeakCollection, V_LazyFrameState, V_MaybeObject, V_Number, V_Object, V_Simd128, V_Smi,
    V_String_, V_Tuple_Word32_Any, V_TurbofanType, V_Union_String__Undefined, V_Untagged, V_Word, V_Word32, V_Word64,
};
use crate::src::compiler::turboshaft::operations::{
    ConstantOp, ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind, FastApiCallOp, JSStackCheckOp_Kind, LoadOp_Kind,
    OpEffects, Operation, PendingLoopPhiOp, ShiftOp_Kind, TSCallDescriptor, TransitionAndStoreArrayElementOp_Kind,
    TryChangeOp, Word32PairBinopOp_Kind, atomic_rmw_op_bin_op, big_int_binop_op_kind, change_or_deopt_op_kind,
    convert_js_primitive_to_untagged_op_input_assumptions, convert_js_primitive_to_untagged_op_untagged_kind,
    convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind,
    convert_js_primitive_to_untagged_or_deopt_op_untagged_kind, convert_op_kind,
    convert_untagged_to_js_primitive_op_input_interpretation, convert_untagged_to_js_primitive_op_js_primitive_kind,
    convert_word_to_smi_or_deopt_op_input_interpretation, double_array_min_max_op_kind, js_stack_check_op_kind,
    new_array_op_kind, numeric_kind, object_is_op_input_assumptions, object_is_op_kind, same_value_op_mode,
    select_op_implementation, shift_op_kind, simd128_binop_op_kind, simd128_extract_lane_op_kind,
    simd128_replace_lane_op_kind, simd128_shift_op_kind, simd128_splat_op_kind, simd128_ternary_op_kind,
    simd128_test_op_kind, simd128_unary_op_kind, string_comparison_op_kind, tagged_bitcast_op_kind,
    transition_and_store_array_element_op_kind, truncate_js_primitive_to_untagged_op_input_assumptions,
    truncate_js_primitive_to_untagged_op_untagged_kind, word32_pair_binop_op_kind,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind, turboshaft_pipeline_kind};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation, memory_representation_enum,
    op_eq, op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::{GrowingOpIndexSidetable_OpIndex, GrowingOpIndexSidetable_SourcePosition};
use crate::src::compiler::turboshaft::snapshot_table::Variable;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_9d63;
use crate::src::compiler::turboshaft::utils::{any_of_Enum_Enum, op_eq_Enum_Enum_Enum};
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer_fdf2;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName_graph_zone;
use crate::src::compiler::write_barrier_kind::{WriteBarrierKind, kNoWriteBarrier};
use crate::src::copies::base::flags::{
    base_op_and_Flags_Flag_u32_ref_Flag_5cbf9, op_and_CheckBoundsFlags_ref_CheckBoundsFlag,
};
use crate::src::copies::base::iterator::iterator_range_OpIndexIterator;
use crate::src::copies::base::logging::{
    CmpEQImpl_7eb8, CmpEQImpl_InputAssumptions_903b, CmpEQImpl_UntaggedKind_UntaggedKind,
};
use crate::src::copies::lib::__memory::allocator::allocator_i32;
use crate::src::copies::lib::__optional::comparison::op_eq_Type;
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_Type_50ef7, optional_AtomicMemoryOrder, optional_BailoutReason, optional_Handle_String_,
    optional_UnparkedScope, optional_d7a1,
};
use crate::src::copies::lib::initializer_list::initializer_list_OpIndex;
use crate::src::copies::lib::tuple::{get_0_OpIndex_496e, get_1_OpIndex_86d0, get_2_OpIndex_92a7, tuple_OpIndex_3aca};
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle_String_;
use crate::src::handles::maybe_handles::MaybeHandle_Map;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_Object, Tagged_Smi};
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef;
use crate::src::zone::zone_containers::{
    ZoneVector_MachineType, internal_ZoneVector_BasicBlock_ptr_6b328, internal_ZoneVector_BlockData_8a0eb,
    internal_ZoneVector_Node_ptr_45226,
};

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
    pub op_mapping: NodeAuxData_OpIndex_DefaultConstruct_OpIndex,
    pub block_mapping: internal_ZoneVector_BlockData_8a0eb,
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
        (*this).graph_zone = ZoneWithName_graph_zone::to_Zone_ptr(PipelineData::graph_zone(data));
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
        (*this).op_mapping = NodeAuxData_OpIndex_DefaultConstruct_OpIndex::new((*this).phase_zone);
        (*this).block_mapping =
            internal_ZoneVector_BlockData_8a0eb::new(Schedule::RpoBlockCount((*this).schedule), (*this).phase_zone);
        (*this).inside_region = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuilder_BlockData {
    pub block: *mut Block,
    pub final_frame_state: V_EagerFrameState,
    // True once this scheduled block has emitted control-flow edges to its
    // successors. False if the block was unreachable, terminated early (e.g.
    // via `Unreachable` or `DeadValue`), or ended with a non-branching
    // terminator (`Return`, `Deoptimize`, `Throw`, `TailCall`).
    pub has_emitted_control: bool,
}

impl GraphBuilder_BlockData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            block: std::ptr::null_mut::<Block>(),
            final_frame_state: V_EagerFrameState::new(),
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
        (*this).catch_scope = optional_d7a1::new();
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
            AssemblerOpInterface_9451::Goto(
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
        optional_d7a1::dtor(&raw mut (*this).catch_scope);
    }
}

impl GraphBuilder {
    #[inline]
    pub unsafe fn Map_BigInt(this: *mut Self, old_node: *mut Node) -> V_BigInt {
        let result = V_BigInt::Cast(NodeAuxData_OpIndex_DefaultConstruct_OpIndex::Get_Node_ptr(
            &raw const (*this).op_mapping,
            old_node,
        ));
        result
    }

    #[inline]
    pub unsafe fn Map_Context(this: *mut Self, old_node: *mut Node) -> V_Context {
        let result = V_Context::Cast(NodeAuxData_OpIndex_DefaultConstruct_OpIndex::Get_Node_ptr(
            &raw const (*this).op_mapping,
            old_node,
        ));
        result
    }

    #[inline]
    pub unsafe fn Map_JSFunction(this: *mut Self, old_node: *mut Node) -> V_JSFunction {
        let result = V_JSFunction::Cast(NodeAuxData_OpIndex_DefaultConstruct_OpIndex::Get_Node_ptr(
            &raw const (*this).op_mapping,
            old_node,
        ));
        result
    }

    #[inline]
    pub unsafe fn Map_JSPrimitiveWrapper(this: *mut Self, old_node: *mut Node) -> V_JSPrimitiveWrapper {
        let result = V_JSPrimitiveWrapper::Cast(NodeAuxData_OpIndex_DefaultConstruct_OpIndex::Get_Node_ptr(
            &raw const (*this).op_mapping,
            old_node,
        ));
        result
    }

    #[inline]
    pub unsafe fn Map_Object(this: *mut Self, old_node: *mut Node) -> V_Object {
        let result = V_Object::Cast(NodeAuxData_OpIndex_DefaultConstruct_OpIndex::Get_Node_ptr(
            &raw const (*this).op_mapping,
            old_node,
        ));
        result
    }

    #[inline]
    pub unsafe fn Map_Union_String__Undefined(this: *mut Self, old_node: *mut Node) -> V_Union_String__Undefined {
        let result = V_Union_String__Undefined::Cast(NodeAuxData_OpIndex_DefaultConstruct_OpIndex::Get_Node_ptr(
            &raw const (*this).op_mapping,
            old_node,
        ));
        result
    }

    #[inline]
    pub unsafe fn Map_Any(this: *mut Self, old_node: *mut Node) -> V_Any {
        let result = V_Any::Cast(NodeAuxData_OpIndex_DefaultConstruct_OpIndex::Get_Node_ptr(
            &raw const (*this).op_mapping,
            old_node,
        ));
        result
    }

    #[inline]
    pub unsafe fn Map_EagerFrameState(this: *mut Self, old_node: *mut Node) -> V_EagerFrameState {
        let result = V_EagerFrameState::Cast(NodeAuxData_OpIndex_DefaultConstruct_OpIndex::Get_Node_ptr(
            &raw const (*this).op_mapping,
            old_node,
        ));
        result
    }

    #[inline]
    pub unsafe fn Map_Float32(this: *mut Self, old_node: *mut Node) -> V_Float32 {
        let result = V_Float32::Cast(NodeAuxData_OpIndex_DefaultConstruct_OpIndex::Get_Node_ptr(
            &raw const (*this).op_mapping,
            old_node,
        ));
        result
    }

    #[inline]
    pub unsafe fn Map_Float64(this: *mut Self, old_node: *mut Node) -> V_Float64 {
        let result = V_Float64::Cast(NodeAuxData_OpIndex_DefaultConstruct_OpIndex::Get_Node_ptr(
            &raw const (*this).op_mapping,
            old_node,
        ));
        result
    }

    #[inline]
    pub unsafe fn Map_LazyFrameState(this: *mut Self, old_node: *mut Node) -> V_LazyFrameState {
        let result = V_LazyFrameState::Cast(NodeAuxData_OpIndex_DefaultConstruct_OpIndex::Get_Node_ptr(
            &raw const (*this).op_mapping,
            old_node,
        ));
        result
    }

    #[inline]
    pub unsafe fn Map_Simd128(this: *mut Self, old_node: *mut Node) -> V_Simd128 {
        let result = V_Simd128::Cast(NodeAuxData_OpIndex_DefaultConstruct_OpIndex::Get_Node_ptr(
            &raw const (*this).op_mapping,
            old_node,
        ));
        result
    }

    #[inline]
    pub unsafe fn Map_Word32(this: *mut Self, old_node: *mut Node) -> V_Word32 {
        let result = V_Word32::Cast(NodeAuxData_OpIndex_DefaultConstruct_OpIndex::Get_Node_ptr(
            &raw const (*this).op_mapping,
            old_node,
        ));
        result
    }

    #[inline]
    pub unsafe fn Map_Word64(this: *mut Self, old_node: *mut Node) -> V_Word64 {
        let result = V_Word64::Cast(NodeAuxData_OpIndex_DefaultConstruct_OpIndex::Get_Node_ptr(
            &raw const (*this).op_mapping,
            old_node,
        ));
        result
    }

    #[inline]
    pub unsafe fn Map(this: *mut Self, old_node: *mut Node) -> OpIndex {
        let result =
            NodeAuxData_OpIndex_DefaultConstruct_OpIndex::Get_Node_ptr(&raw const (*this).op_mapping, old_node);
        result
    }

    #[inline]
    pub unsafe fn Map_BasicBlock_ptr(this: *mut Self, block: *mut BasicBlock) -> *mut Block {
        let result = (*internal_ZoneVector_BlockData_8a0eb::op_index(
            &raw mut (*this).block_mapping,
            BasicBlock::rpo_number(block) as usize,
        ))
        .block;
        result
    }

    #[inline]
    pub unsafe fn FixLoopPhis(this: *mut Self, loop_: *mut BasicBlock) {
        let range_1: *mut internal_ZoneVector_Node_ptr_45226 = BasicBlock::nodes(loop_);
        for node in rt::values(
            internal_ZoneVector_Node_ptr_45226::begin(range_1),
            internal_ZoneVector_Node_ptr_45226::end(range_1),
        ) {
            if Node::opcode(node) != IrOpcode::kPhi {
                continue;
            }
            let phi_index = Self::Map(this, node);
            let pending_phi: *mut PendingLoopPhiOp =
                Operation::Cast_PendingLoopPhiOp(Graph::Get(Assembler_ee4f::output_graph(Self::Asm(this)), phi_index));
            Graph::Replace_PhiOp_9800(
                Assembler_ee4f::output_graph(Self::Asm(this)),
                phi_index,
                VectorOf_OpIndex(initializer_list_OpIndex {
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
            let info: *const TypedObjectStateInfo = OpParameter_TypedObjectStateInfo(Node::op(input));
            let field_count = Operator::ValueInputCount(Node::op(input));
            FrameStateData_Builder::AddDematerializedObject(builder, (*info).object_id(), field_count as u32);
            for i in 0..field_count {
                Self::ProcessDeoptInput(
                    this,
                    builder,
                    Node::InputAt(input, i),
                    *ZoneVector_MachineType::op_index_const((*info).machine_types(), i as usize),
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
        let mut it: StateValuesAccess_iterator = StateValuesAccess::new(state_values).begin();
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
        let stack: *mut Node = frame_state.stack();
        Self::ProcessStateValues(this, builder, stack);
    }

    #[inline]
    pub unsafe fn GetLoopFeedback(this: *mut Self, loop_header_block: *mut BasicBlock) -> FeedbackSource {
        let loop_node = *BasicBlock::front(loop_header_block);
        *OpParameter_FeedbackSource(Node::op(loop_node))
    }

    pub unsafe fn Run(this: *mut Self) -> optional_BailoutReason {
        let range_1: *mut internal_ZoneVector_BasicBlock_ptr_6b328 = Schedule::rpo_order((*this).schedule);
        for block in rt::values(
            internal_ZoneVector_BasicBlock_ptr_6b328::begin(range_1),
            internal_ZoneVector_BasicBlock_ptr_6b328::end(range_1),
        ) {
            (*internal_ZoneVector_BlockData_8a0eb::op_index(
                &raw mut (*this).block_mapping,
                BasicBlock::rpo_number(block) as usize,
            ))
            .block = if BasicBlock::IsLoopHeader(block) {
                Assembler_ee4f::NewLoopHeader(Self::Asm(this))
            } else {
                Assembler_ee4f::NewBlock(Self::Asm(this))
            };
        }
        let range_2: *mut internal_ZoneVector_BasicBlock_ptr_6b328 = Schedule::rpo_order((*this).schedule);
        for block in rt::values(
            internal_ZoneVector_BasicBlock_ptr_6b328::begin(range_2),
            internal_ZoneVector_BasicBlock_ptr_6b328::end(range_2),
        ) {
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
            let predecessors: *const internal_ZoneVector_BasicBlock_ptr_6b328 = BasicBlock::predecessors(block);
            rt::local!(predecessor_permutation, SmallVector_i32_16);
            SmallVector_i32_16::ctor_usize(
                predecessor_permutation,
                internal_ZoneVector_BasicBlock_ptr_6b328::size(predecessors),
                rt::zeroed!(allocator_i32),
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
            let mut dominating_frame_state = V_EagerFrameState::Invalid();
            let mut first_fs: bool = true;
            for pred in rt::values(
                internal_ZoneVector_BasicBlock_ptr_6b328::begin_const(predecessors),
                internal_ZoneVector_BasicBlock_ptr_6b328::end_const(predecessors),
            ) {
                if BasicBlock::rpo_number(pred) >= BasicBlock::rpo_number(block) {
                    continue;
                }
                let pred_data: *const GraphBuilder_BlockData = internal_ZoneVector_BlockData_8a0eb::op_index(
                    &raw mut (*this).block_mapping,
                    BasicBlock::rpo_number(pred) as usize,
                );
                if !(*pred_data).has_emitted_control {
                    continue;
                }
                let pred_fs = (*pred_data).final_frame_state;
                if first_fs {
                    dominating_frame_state = pred_fs;
                    first_fs = false;
                } else if pred_fs.base.op_ne(dominating_frame_state.base) {
                    dominating_frame_state = V_EagerFrameState::Invalid();
                    break;
                }
            }
            let mut bailout = optional_BailoutReason::new_nullopt_t(nullopt);
            let range_4: *mut internal_ZoneVector_Node_ptr_45226 = BasicBlock::nodes(block);
            for node in rt::values(
                internal_ZoneVector_Node_ptr_45226::begin(range_4),
                internal_ZoneVector_Node_ptr_45226::end(range_4),
            ) {
                if Node::InputCount(node) >= u16::MAX as i32 {
                    return optional_BailoutReason::new_BailoutReason_0(bailout_reason::kTooManyArguments);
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
                if bailout.to_bool() {
                    return bailout;
                }
                if Assembler_ee4f::current_block(Self::Asm(this)).is_null() {
                    break;
                }
                NodeAuxData_OpIndex_DefaultConstruct_OpIndex::Set_Node_ptr(
                    &raw mut (*this).op_mapping,
                    node,
                    &raw const i,
                );
            }
            // We have terminated this block with `Unreachable`, so we stop generation
            // here and continue with the next block.
            if Assembler_ee4f::current_block(Self::Asm(this)).is_null() {
                continue;
            }
            let node = BasicBlock::control_input(block);
            if !node.is_null() {
                if Node::InputCount(node) >= u16::MAX as i32 {
                    return optional_BailoutReason::new_BailoutReason_0(bailout_reason::kTooManyArguments);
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
                if bailout.to_bool() {
                    return bailout;
                }
                NodeAuxData_OpIndex_DefaultConstruct_OpIndex::Set_Node_ptr(
                    &raw mut (*this).op_mapping,
                    node,
                    &raw const i,
                );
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
                            AssemblerOpInterface_9451::PrepareForLoop(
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
                    AssemblerOpInterface_9451::Goto(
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
                    (*internal_ZoneVector_BlockData_8a0eb::op_index(
                        &raw mut (*this).block_mapping,
                        BasicBlock::rpo_number(block) as usize,
                    ))
                    .has_emitted_control = true;
                }
                BasicBlock::kBranch | BasicBlock::kSwitch | BasicBlock::kCall => {
                    (*internal_ZoneVector_BlockData_8a0eb::op_index(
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
            (*internal_ZoneVector_BlockData_8a0eb::op_index(
                &raw mut (*this).block_mapping,
                BasicBlock::rpo_number(block) as usize,
            ))
            .final_frame_state = dominating_frame_state;
        }
        if !(*this).source_positions.is_null() && SourcePositionTable::IsEnabled((*this).source_positions) {
            let range_5 = Graph::AllOperationIndices(Assembler_ee4f::output_graph(Self::Asm(this)));
            let mut begin_5 = iterator_range_OpIndexIterator::begin(&raw const range_5);
            let end_5 = iterator_range_OpIndexIterator::end(&raw const range_5);
            while begin_5.op_ne(end_5) {
                let index: OpIndex = begin_5.op_deref();
                let origin: u32 = (*GrowingOpIndexSidetable_OpIndex::op_index(
                    Graph::operation_origins(Assembler_ee4f::output_graph(Self::Asm(this))),
                    index,
                ))
                .DecodeExternalId();
                *GrowingOpIndexSidetable_SourcePosition::op_index(
                    Graph::source_positions(Assembler_ee4f::output_graph(Self::Asm(this))),
                    index,
                ) = SourcePositionTable::GetSourcePosition((*this).source_positions, origin);
                Graph_OpIndexIterator::op_inc(&raw mut begin_5);
            }
        }
        if !(*this).origins.is_null() {
            let range_6 = Graph::AllOperationIndices(Assembler_ee4f::output_graph(Self::Asm(this)));
            let mut begin_6 = iterator_range_OpIndexIterator::begin(&raw const range_6);
            let end_6 = iterator_range_OpIndexIterator::end(&raw const range_6);
            while begin_6.op_ne(end_6) {
                let index: OpIndex = begin_6.op_deref();
                let origin = *GrowingOpIndexSidetable_OpIndex::op_index(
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
        optional_BailoutReason::new_nullopt_t(nullopt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuilder_Run_Lambda {
    pub predecessors: *const internal_ZoneVector_BasicBlock_ptr_6b328,
}

impl GraphBuilder_Run_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, i: usize, j: usize) -> bool {
        BasicBlock::rpo_number(*internal_ZoneVector_BasicBlock_ptr_6b328::op_index_const((*this).predecessors, i))
            < BasicBlock::rpo_number(*internal_ZoneVector_BasicBlock_ptr_6b328::op_index_const((*this).predecessors, j))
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
            any_of_Enum_Enum::new(&memory_representation_enum::kAnyTagged, &memory_representation_enum::kTaggedSigned),
        ) {
            let value_cst = Operation::TryCast_b92a(Assembler_ee4f::Get(Self::Asm(this), value));
            if !value_cst.is_null() {
                // This is storing a Smi as a raw Word64. Instead, we'll convert the
                // raw Word64 to a proper Smi.
                if IsValidSmi(ConstantOp::signed_integral(value_cst)) {
                    value = AssemblerOpInterface_9451::SmiConstant(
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
                        Tagged_Smi::new_usize(ConstantOp::signed_integral(value_cst) as usize),
                    )
                    .base;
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
        dominating_frame_state: *mut V_EagerFrameState,
        bailout: *mut optional_BailoutReason,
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
            IrOpcode::kStart
            | IrOpcode::kMerge
            | IrOpcode::kLoop
            | IrOpcode::kIfTrue
            | IrOpcode::kIfFalse
            | IrOpcode::kIfDefault
            | IrOpcode::kIfValue
            | IrOpcode::kStateValues
            | IrOpcode::kTypedStateValues
            | IrOpcode::kObjectId
            | IrOpcode::kTypedObjectState
            | IrOpcode::kArgumentsElementsState
            | IrOpcode::kArgumentsLengthState
            | IrOpcode::kEffectPhi
            | IrOpcode::kTerminate => OpIndex::Invalid(),
            IrOpcode::kCheckpoint => {
                // Preserve the frame state from this checkpoint for following nodes.
                *dominating_frame_state = Self::Map_EagerFrameState(this, NodeProperties::GetFrameStateInput(node));
                OpIndex::Invalid()
            }
            IrOpcode::kIfException => {
                AssemblerOpInterface_9451::CatchBlockBegin(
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
                )
                .base
            }
            IrOpcode::kIfSuccess => OpIndex::Invalid(),
            IrOpcode::kParameter => {
                let info: *const ParameterInfo = ParameterInfoOf(op);
                let mut rep = RegisterRepresentation::FromMachineRepresentation(
                    Linkage::GetParameterType((*this).linkage, ParameterIndexOf(Node::op(node))).representation(),
                );
                AssemblerOpInterface_9451::Parameter(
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
                    (*info).index(),
                    rep,
                    (*info).debug_name(),
                )
            }
            IrOpcode::kOsrValue => {
                AssemblerOpInterface_9451::OsrValue(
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
                    OsrValueIndexOf(op),
                )
                .base
            }
            IrOpcode::kPhi => {
                let input_count = Operator::ValueInputCount(op);
                let mut rep = RegisterRepresentation::FromMachineRepresentation(PhiRepresentationOf(op));
                if Block::IsLoop(Assembler_ee4f::current_block(Self::Asm(this))) {
                    AssemblerOpInterface_9451::PendingLoopPhi(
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
                        Self::Map(this, Node::InputAt(node, 0)),
                        rep,
                    )
                } else {
                    rt::local!(inputs, SmallVector_OpIndex_16);
                    SmallVector_OpIndex_16::ctor(inputs);
                    let _inputs = rt::guard(inputs);
                    for i in 0..input_count {
                        // If this predecessor was unreachable or terminated early (even
                        // after being split into multiple Turboshaft blocks), it never
                        // emitted an edge to this merge block, so skip its Phi input.
                        let pred = BasicBlock::PredecessorAt(
                            block,
                            *SmallVector_i32_16::op_index_const(predecessor_permutation, i as usize) as usize,
                        );
                        if !(*internal_ZoneVector_BlockData_8a0eb::op_index(
                            &raw mut (*this).block_mapping,
                            BasicBlock::rpo_number(pred) as usize,
                        ))
                        .has_emitted_control
                        {
                            continue;
                        }
                        SmallVector_OpIndex_16::push_back(
                            inputs,
                            Self::Map(
                                this,
                                Node::InputAt(
                                    node,
                                    *SmallVector_i32_16::op_index_const(predecessor_permutation, i as usize),
                                ),
                            ),
                        );
                    }
                    AssemblerOpInterface_9451::Phi(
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
                        VectorOf_SmallVector_OpIndex_16_ref(inputs).to_Vector_const_OpIndex_OpIndex(),
                        rep,
                    )
                }
            }
            IrOpcode::kInt64Constant => {
                AssemblerOpInterface_9451::Word64Constant(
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
                    *OpParameter_isize(op) as usize,
                )
                .base
            }
            IrOpcode::kInt32Constant => {
                AssemblerOpInterface_9451::Word32Constant_u32(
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
                    *OpParameter_i32(op) as u32,
                )
                .base
            }
            IrOpcode::kFloat64Constant => {
                AssemblerOpInterface_9451::Float64Constant_Float64(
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
                    *OpParameter_Float64(op),
                )
                .base
            }
            IrOpcode::kFloat32Constant => {
                AssemblerOpInterface_9451::Float32Constant(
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
                    *OpParameter_f32(op),
                )
                .base
            }
            IrOpcode::kNumberConstant => {
                AssemblerOpInterface_9451::NumberConstant(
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
                    *OpParameter_f64(op),
                )
                .base
            }
            IrOpcode::kTaggedIndexConstant => AssemblerOpInterface_9451::TaggedIndexConstant(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                *OpParameter_i32(op),
            ),
            IrOpcode::kHeapConstant => {
                AssemblerOpInterface_9451::HeapConstant_HeapObject(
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
                    HeapConstantOf(op),
                )
                .base
            }
            IrOpcode::kCompressedHeapConstant => AssemblerOpInterface_9451::CompressedHeapConstant(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                HeapConstantOf(op),
            ),
            IrOpcode::kTrustedHeapConstant => AssemblerOpInterface_9451::TrustedHeapConstant(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                HeapConstantOf(op),
            ),
            IrOpcode::kExternalConstant => AssemblerOpInterface_9451::ExternalConstant(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                *OpParameter_ExternalReference(op),
            ),
            IrOpcode::kRelocatableInt64Constant => {
                AssemblerOpInterface_9451::RelocatableConstant(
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
                    (*OpParameter_RelocatablePtrConstantInfo(op)).value(),
                    (*OpParameter_RelocatablePtrConstantInfo(op)).rmode(),
                )
                .base
            }
            IrOpcode::kInt32Add => {
                AssemblerOpInterface_9451::Word32Add(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt64Add => {
                AssemblerOpInterface_9451::Word64Add(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt32Mul => {
                AssemblerOpInterface_9451::Word32Mul(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt64Mul => {
                AssemblerOpInterface_9451::Word64Mul(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kWord32And => {
                AssemblerOpInterface_9451::Word32BitwiseAnd(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kWord64And => {
                AssemblerOpInterface_9451::Word64BitwiseAnd(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kWord32Or => {
                AssemblerOpInterface_9451::Word32BitwiseOr(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kWord64Or => {
                AssemblerOpInterface_9451::Word64BitwiseOr(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kWord32Xor => {
                AssemblerOpInterface_9451::Word32BitwiseXor(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kWord64Xor => {
                AssemblerOpInterface_9451::Word64BitwiseXor(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt32Sub => {
                AssemblerOpInterface_9451::Word32Sub(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt64Sub => {
                AssemblerOpInterface_9451::Word64Sub(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt32Div => {
                AssemblerOpInterface_9451::Int32Div(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kUint32Div => {
                AssemblerOpInterface_9451::Uint32Div(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt64Div => {
                AssemblerOpInterface_9451::Int64Div(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kUint64Div => {
                AssemblerOpInterface_9451::Uint64Div(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt32Mod => {
                AssemblerOpInterface_9451::Int32Mod(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kUint32Mod => {
                AssemblerOpInterface_9451::Uint32Mod(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt64Mod => {
                AssemblerOpInterface_9451::Int64Mod(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kUint64Mod => {
                AssemblerOpInterface_9451::Uint64Mod(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt32MulHigh => {
                AssemblerOpInterface_9451::Int32MulOverflownBits(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt64MulHigh => {
                AssemblerOpInterface_9451::Int64MulOverflownBits(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kUint32MulHigh => {
                AssemblerOpInterface_9451::Uint32MulOverflownBits(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kUint64MulHigh => {
                AssemblerOpInterface_9451::Uint64MulOverflownBits(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat32Add => {
                AssemblerOpInterface_9451::Float32Add(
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
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat64Add => {
                AssemblerOpInterface_9451::Float64Add(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat32Sub => {
                AssemblerOpInterface_9451::Float32Sub(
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
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat64Sub => {
                AssemblerOpInterface_9451::Float64Sub(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat64Mul => {
                AssemblerOpInterface_9451::Float64Mul(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat32Mul => {
                AssemblerOpInterface_9451::Float32Mul(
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
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat32Div => {
                AssemblerOpInterface_9451::Float32Div(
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
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat64Div => {
                AssemblerOpInterface_9451::Float64Div(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat32Min => {
                AssemblerOpInterface_9451::Float32Min(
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
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat64Min => {
                AssemblerOpInterface_9451::Float64Min(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat32Max => {
                AssemblerOpInterface_9451::Float32Max(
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
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat64Max => {
                AssemblerOpInterface_9451::Float64Max(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat64Mod => {
                AssemblerOpInterface_9451::Float64Mod(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat64Pow => {
                AssemblerOpInterface_9451::Float64Power(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat64Atan2 => {
                AssemblerOpInterface_9451::Float64Atan2(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kWord32Shr => {
                AssemblerOpInterface_9451::Word32ShiftRightLogical(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kWord64Shr => {
                AssemblerOpInterface_9451::Word64ShiftRightLogical(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kWord32Shl => {
                AssemblerOpInterface_9451::Word32ShiftLeft(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kWord64Shl => {
                AssemblerOpInterface_9451::Word64ShiftLeft(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kWord32Rol => {
                AssemblerOpInterface_9451::Word32RotateLeft(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kWord64Rol => {
                AssemblerOpInterface_9451::Word64RotateLeft(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kWord32Ror => {
                AssemblerOpInterface_9451::Word32RotateRight(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kWord64Ror => {
                AssemblerOpInterface_9451::Word64RotateRight(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat32Equal => {
                AssemblerOpInterface_9451::Float32Equal(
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
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat64Equal => {
                AssemblerOpInterface_9451::Float64Equal(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt32LessThan => {
                AssemblerOpInterface_9451::Int32LessThan(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt64LessThan => {
                AssemblerOpInterface_9451::Int64LessThan(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kUint32LessThan => {
                AssemblerOpInterface_9451::Uint32LessThan(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kUint64LessThan => {
                AssemblerOpInterface_9451::Uint64LessThan(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat32LessThan => {
                AssemblerOpInterface_9451::Float32LessThan(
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
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat64LessThan => {
                AssemblerOpInterface_9451::Float64LessThan(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt32LessThanOrEqual => {
                AssemblerOpInterface_9451::Int32LessThanOrEqual(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt64LessThanOrEqual => {
                AssemblerOpInterface_9451::Int64LessThanOrEqual(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kUint32LessThanOrEqual => {
                AssemblerOpInterface_9451::Uint32LessThanOrEqual(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kUint64LessThanOrEqual => {
                AssemblerOpInterface_9451::Uint64LessThanOrEqual(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat32LessThanOrEqual => {
                AssemblerOpInterface_9451::Float32LessThanOrEqual(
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
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFloat64LessThanOrEqual => {
                AssemblerOpInterface_9451::Float64LessThanOrEqual(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt32AddWithOverflow => {
                AssemblerOpInterface_9451::Int32AddCheckOverflow(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt64AddWithOverflow => {
                AssemblerOpInterface_9451::Int64AddCheckOverflow(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt32MulWithOverflow => {
                AssemblerOpInterface_9451::Int32MulCheckOverflow(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt64MulWithOverflow => {
                AssemblerOpInterface_9451::Int64MulCheckOverflow(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt32SubWithOverflow => {
                AssemblerOpInterface_9451::Int32SubCheckOverflow(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kInt64SubWithOverflow => {
                AssemblerOpInterface_9451::Int64SubCheckOverflow(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kWord32Equal => {
                let left = Self::Map(this, Node::InputAt(node, 0));
                let right = Self::Map(this, Node::InputAt(node, 1));
                // Unfortunately, CSA produces Word32Equal for tagged comparison.
                if (*this).pipeline_kind == turboshaft_pipeline_kind::kCSA {
                    // We need to detect these cases and construct a consistent graph.
                    let left_is_tagged = op_eq_MaybeRegisterRepresentation(
                        (*Operation::outputs_rep(Graph::Get(Assembler_ee4f::output_graph(Self::Asm(this)), left))
                            .at(0))
                        .base,
                        RegisterRepresentation::Tagged().base,
                    );
                    let right_is_tagged = op_eq_MaybeRegisterRepresentation(
                        (*Operation::outputs_rep(Graph::Get(Assembler_ee4f::output_graph(Self::Asm(this)), right))
                            .at(0))
                        .base,
                        RegisterRepresentation::Tagged().base,
                    );
                    if left_is_tagged && right_is_tagged {
                        return AssemblerOpInterface_9451::TaggedEqual(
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
                            V_MaybeObject::new_Object(V_Object::Cast(left)),
                            V_MaybeObject::new_Object(V_Object::Cast(right)),
                        )
                        .base;
                    } else if left_is_tagged {
                        return AssemblerOpInterface_9451::Word32Equal(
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
                            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_9451::TruncateWordPtrToWord32(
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
                                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_9451::BitcastTaggedToWordPtr(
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
                                    V_Object::Cast(left),
                                )),
                            )),
                            ConstOrV_Word32_u32::new_Word32(V_Word32::Cast(right)),
                        )
                        .base;
                    } else if right_is_tagged {
                        return AssemblerOpInterface_9451::Word32Equal(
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
                            ConstOrV_Word32_u32::new_Word32(V_Word32::Cast(left)),
                            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_9451::TruncateWordPtrToWord32(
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
                                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_9451::BitcastTaggedToWordPtr(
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
                                    V_Object::Cast(right),
                                )),
                            )),
                        )
                        .base;
                    }
                }
                AssemblerOpInterface_9451::Word32Equal(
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
                    ConstOrV_Word32_u32::new_Word32(V_Word32::Cast(left)),
                    ConstOrV_Word32_u32::new_Word32(V_Word32::Cast(right)),
                )
                .base
            }
            IrOpcode::kWord64Equal => {
                let left = Self::Map(this, Node::InputAt(node, 0));
                let right = Self::Map(this, Node::InputAt(node, 1));
                AssemblerOpInterface_9451::Word64Equal(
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
                    ConstOrV_Word64_usize::new_Word64(V_Word64::Cast(left)),
                    ConstOrV_Word64_usize::new_Word64(V_Word64::Cast(right)),
                )
                .base
            }
            IrOpcode::kWord64Sar | IrOpcode::kWord32Sar => {
                let mut rep: WordRepresentation = if opcode as i32 == IrOpcode::kWord64Sar as i32 {
                    WordRepresentation::Word64()
                } else {
                    WordRepresentation::Word32()
                };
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
                AssemblerOpInterface_9451::Shift(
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
                    V_Word::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    kind,
                    rep,
                )
                .base
            }
            IrOpcode::kWord32ReverseBytes => {
                AssemblerOpInterface_9451::Word32ReverseBytes(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kWord64ReverseBytes => {
                AssemblerOpInterface_9451::Word64ReverseBytes(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kWord32Clz => {
                AssemblerOpInterface_9451::Word32CountLeadingZeros(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kWord64Clz => {
                AssemblerOpInterface_9451::Word64CountLeadingZeros(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kWord32Ctz => {
                AssemblerOpInterface_9451::Word32CountTrailingZeros(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kWord64Ctz => {
                AssemblerOpInterface_9451::Word64CountTrailingZeros(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kWord32Popcnt => {
                AssemblerOpInterface_9451::Word32PopCount(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kWord64Popcnt => {
                AssemblerOpInterface_9451::Word64PopCount(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kSignExtendWord8ToInt32 => {
                AssemblerOpInterface_9451::Word32SignExtend8(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kSignExtendWord16ToInt32 => {
                AssemblerOpInterface_9451::Word32SignExtend16(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kSignExtendWord8ToInt64 => {
                AssemblerOpInterface_9451::Word64SignExtend8(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kSignExtendWord16ToInt64 => {
                AssemblerOpInterface_9451::Word64SignExtend16(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kInt32AbsWithOverflow => {
                AssemblerOpInterface_9451::Int32AbsCheckOverflow(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kInt64AbsWithOverflow => {
                AssemblerOpInterface_9451::Int64AbsCheckOverflow(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat32Abs => {
                AssemblerOpInterface_9451::Float32Abs(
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
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Abs => {
                AssemblerOpInterface_9451::Float64Abs(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat32Neg => {
                AssemblerOpInterface_9451::Float32Negate(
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
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Neg => {
                AssemblerOpInterface_9451::Float64Negate(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64SilenceNaN => {
                AssemblerOpInterface_9451::Float64SilenceNaN(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat32RoundDown => {
                AssemblerOpInterface_9451::Float32RoundDown(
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
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64RoundDown => {
                AssemblerOpInterface_9451::Float64RoundDown(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat32RoundUp => {
                AssemblerOpInterface_9451::Float32RoundUp(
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
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64RoundUp => {
                AssemblerOpInterface_9451::Float64RoundUp(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat32RoundTruncate => {
                AssemblerOpInterface_9451::Float32RoundToZero(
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
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64RoundTruncate => {
                AssemblerOpInterface_9451::Float64RoundToZero(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat32RoundTiesEven => {
                AssemblerOpInterface_9451::Float32RoundTiesEven(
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
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64RoundTiesEven => {
                AssemblerOpInterface_9451::Float64RoundTiesEven(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Log => {
                AssemblerOpInterface_9451::Float64Log(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat32Sqrt => {
                AssemblerOpInterface_9451::Float32Sqrt(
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
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Sqrt => {
                AssemblerOpInterface_9451::Float64Sqrt(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Exp => {
                AssemblerOpInterface_9451::Float64Exp(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Expm1 => {
                AssemblerOpInterface_9451::Float64Expm1(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Sin => {
                AssemblerOpInterface_9451::Float64Sin(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Cos => {
                AssemblerOpInterface_9451::Float64Cos(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Sinh => {
                AssemblerOpInterface_9451::Float64Sinh(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Cosh => {
                AssemblerOpInterface_9451::Float64Cosh(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Asin => {
                AssemblerOpInterface_9451::Float64Asin(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Acos => {
                AssemblerOpInterface_9451::Float64Acos(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Asinh => {
                AssemblerOpInterface_9451::Float64Asinh(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Acosh => {
                AssemblerOpInterface_9451::Float64Acosh(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Tan => {
                AssemblerOpInterface_9451::Float64Tan(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Tanh => {
                AssemblerOpInterface_9451::Float64Tanh(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Log2 => {
                AssemblerOpInterface_9451::Float64Log2(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Log10 => {
                AssemblerOpInterface_9451::Float64Log10(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Log1p => {
                AssemblerOpInterface_9451::Float64Log1p(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Atan => {
                AssemblerOpInterface_9451::Float64Atan(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Atanh => {
                AssemblerOpInterface_9451::Float64Atanh(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64Cbrt => {
                AssemblerOpInterface_9451::Float64Cbrt(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kBitcastFloat32ToInt32 => {
                AssemblerOpInterface_9451::BitcastFloat32ToWord32(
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
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kBitcastInt32ToFloat32 => {
                AssemblerOpInterface_9451::BitcastWord32ToFloat32(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kBitcastFloat64ToInt64 => {
                AssemblerOpInterface_9451::BitcastFloat64ToWord64(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kBitcastInt64ToFloat64 => {
                AssemblerOpInterface_9451::BitcastWord64ToFloat64(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kChangeUint32ToUint64 => {
                AssemblerOpInterface_9451::ChangeUint32ToUint64(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kChangeInt32ToInt64 => {
                AssemblerOpInterface_9451::ChangeInt32ToInt64(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kSignExtendWord32ToInt64 => {
                AssemblerOpInterface_9451::ChangeInt32ToInt64(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kChangeFloat32ToFloat64 => {
                AssemblerOpInterface_9451::ChangeFloat32ToFloat64(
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
                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kChangeFloat64ToInt32 => {
                AssemblerOpInterface_9451::ReversibleFloat64ToInt32(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kChangeFloat64ToInt64 => {
                AssemblerOpInterface_9451::ReversibleFloat64ToInt64(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kChangeFloat64ToUint32 => {
                AssemblerOpInterface_9451::ReversibleFloat64ToUint32(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kChangeFloat64ToUint64 => {
                AssemblerOpInterface_9451::ReversibleFloat64ToUint64(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kChangeInt32ToFloat64 => {
                AssemblerOpInterface_9451::ChangeInt32ToFloat64(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kChangeInt64ToFloat64 => {
                AssemblerOpInterface_9451::ReversibleInt64ToFloat64(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kChangeUint32ToFloat64 => {
                AssemblerOpInterface_9451::ChangeUint32ToFloat64(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kRoundFloat64ToInt32 => {
                AssemblerOpInterface_9451::TruncateFloat64ToInt32OverflowUndefined(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kRoundInt32ToFloat32 => {
                AssemblerOpInterface_9451::ChangeInt32ToFloat32(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kRoundInt64ToFloat32 => {
                AssemblerOpInterface_9451::ChangeInt64ToFloat32(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kRoundInt64ToFloat64 => {
                AssemblerOpInterface_9451::ChangeInt64ToFloat64(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kRoundUint32ToFloat32 => {
                AssemblerOpInterface_9451::ChangeUint32ToFloat32(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kRoundUint64ToFloat32 => {
                AssemblerOpInterface_9451::ChangeUint64ToFloat32(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kRoundUint64ToFloat64 => {
                AssemblerOpInterface_9451::ChangeUint64ToFloat64(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kTruncateFloat64ToFloat32 => {
                AssemblerOpInterface_9451::TruncateFloat64ToFloat32(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kTruncateFloat64ToUint32 => {
                AssemblerOpInterface_9451::TruncateFloat64ToUint32OverflowUndefined(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kTruncateFloat64ToWord32 => {
                AssemblerOpInterface_9451::JSTruncateFloat64ToWord32(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kTryTruncateFloat32ToInt64 => {
                AssemblerOpInterface_9451::TryTruncateFloat32ToInt64(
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
                    V_Float32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kTryTruncateFloat32ToUint64 => {
                AssemblerOpInterface_9451::TryTruncateFloat32ToUint64(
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
                    V_Float32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kTryTruncateFloat64ToInt32 => {
                AssemblerOpInterface_9451::TryTruncateFloat64ToInt32(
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
                    V_Float64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kTryTruncateFloat64ToInt64 => {
                AssemblerOpInterface_9451::TryTruncateFloat64ToInt64(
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
                    V_Float64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kTryTruncateFloat64ToUint32 => {
                AssemblerOpInterface_9451::TryTruncateFloat64ToUint32(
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
                    V_Float64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kTryTruncateFloat64ToUint64 => {
                AssemblerOpInterface_9451::TryTruncateFloat64ToUint64(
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
                    V_Float64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64ExtractLowWord32 => {
                AssemblerOpInterface_9451::Float64ExtractLowWord32(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kFloat64ExtractHighWord32 => {
                AssemblerOpInterface_9451::Float64ExtractHighWord32(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kTruncateFloat64ToFloat16RawBits => {
                AssemblerOpInterface_9451::TruncateFloat64ToFloat16RawBits(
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
                    V_Float64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kChangeFloat16RawBitsToFloat64 => {
                AssemblerOpInterface_9451::ChangeFloat16RawBitsToFloat64(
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
                    V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kNumberSilenceNaN => {
                let input = V_Float64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let input_op: *mut Operation = Graph::Get(Assembler_ee4f::output_graph(Self::Asm(this)), input.base);
                // TODO(nicohartmann): Could do this earlier (e.g.
                // SimplifiedOperatorReducer).
                let constant = Operation::TryCast_bbc5(input_op) as *const ConstantOp;
                if !constant.is_null() {
                    if Float64::is_nan(&ConstantOp::float64(constant))
                        && !ConstantOp::float64(constant).is_undefined_nan()
                    {
                        return AssemblerOpInterface_9451::Float64Constant(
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
                            f64::NAN,
                        )
                        .base;
                    }
                    return AssemblerOpInterface_9451::Float64Constant_Float64(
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
                        ConstantOp::float64(constant),
                    )
                    .base;
                }
                let convert_op = Operation::TryCast_ConvertJSPrimitiveToUntaggedOp(input_op);
                rt::check!(!convert_op.is_null(), V8_Fatal, c"(convert_op) != nullptr");
                let _cmp = CmpEQImpl_UntaggedKind_UntaggedKind(
                    (*convert_op).kind,
                    convert_js_primitive_to_untagged_op_untagged_kind::kHoleyFloat64,
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"convert_op->kind == ConvertJSPrimitiveToUntaggedOp::UntaggedKind::kHoleyFloat64"
                );
                let _cmp = CmpEQImpl_InputAssumptions_903b(
                    (*convert_op).input_assumptions,
                    convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball,
                );
                rt::check!(_cmp, V8_Fatal, c"convert_op->input_assumptions == ConvertJSPrimitiveToUntaggedOp::InputAssumptions::kNumberOrOddball");
                input.base
            }
            IrOpcode::kTruncateInt64ToInt32 => {
                AssemblerOpInterface_9451::TruncateWord64ToWord32(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kTruncateFloat32ToInt32
            | IrOpcode::kTruncateFloat32ToUint32
            | IrOpcode::kTruncateFloat64ToInt64
            | IrOpcode::kFloat64InsertLowWord32 => {
                'case: {
                    'case2: {
                        'case3: {
                            match opcode as IrOpcode_Value {
                                IrOpcode::kTruncateFloat32ToInt32 => {}
                                IrOpcode::kTruncateFloat32ToUint32 => break 'case3,
                                IrOpcode::kTruncateFloat64ToInt64 => break 'case2,
                                _ => break 'case,
                            }
                            match *OpParameter_TruncateKind(Node::op(node)) {
                                truncate_kind::kArchitectureDefault => {
                                    return AssemblerOpInterface_9451::TruncateFloat32ToInt32OverflowUndefined(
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
                                        ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                                    )
                                    .base;
                                }
                                truncate_kind::kSetOverflowToMin => {
                                    return AssemblerOpInterface_9451::TruncateFloat32ToInt32OverflowToMin(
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
                                        ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                                    )
                                    .base;
                                }
                                _ => {}
                            }
                        }
                        match *OpParameter_TruncateKind(Node::op(node)) {
                            truncate_kind::kArchitectureDefault => {
                                return AssemblerOpInterface_9451::TruncateFloat32ToUint32OverflowUndefined(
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
                                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                                )
                                .base;
                            }
                            truncate_kind::kSetOverflowToMin => {
                                return AssemblerOpInterface_9451::TruncateFloat32ToUint32OverflowToMin(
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
                                    ConstOrV_Float32_f32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                                )
                                .base;
                            }
                            _ => {}
                        }
                    }
                    match *OpParameter_TruncateKind(Node::op(node)) {
                        truncate_kind::kArchitectureDefault => {
                            return AssemblerOpInterface_9451::TruncateFloat64ToInt64OverflowUndefined(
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
                                ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                            )
                            .base;
                        }
                        truncate_kind::kSetOverflowToMin => {
                            return AssemblerOpInterface_9451::TruncateFloat64ToInt64OverflowToMin(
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
                                ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                            )
                            .base;
                        }
                        _ => {}
                    }
                }
                let mut high = V_Word32::new();
                let mut low = Self::Map_Word32(this, Node::InputAt(node, 1));
                if Node::opcode(Node::InputAt(node, 0)) == IrOpcode::kFloat64InsertHighWord32 {
                    // We can turn this into a single operation.
                    high = Self::Map_Word32(this, Node::InputAt(Node::InputAt(node, 0), 1));
                } else {
                    // We need to extract the high word to combine it.
                    high = AssemblerOpInterface_9451::Float64ExtractHighWord32(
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
                        ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    );
                }
                AssemblerOpInterface_9451::BitcastWord32PairToFloat64(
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
                    ConstOrV_Word32_u32::new_Word32(high),
                    ConstOrV_Word32_u32::new_Word32(low),
                )
                .base
            }
            IrOpcode::kFloat64InsertHighWord32 => {
                let mut high = Self::Map_Word32(this, Node::InputAt(node, 1));
                let mut low = V_Word32::new();
                if Node::opcode(Node::InputAt(node, 0)) == IrOpcode::kFloat64InsertLowWord32 {
                    // We can turn this into a single operation.
                    low = Self::Map_Word32(this, Node::InputAt(Node::InputAt(node, 0), 1));
                } else {
                    // We need to extract the low word to combine it.
                    low = AssemblerOpInterface_9451::Float64ExtractLowWord32(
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
                        ConstOrV_Float64_f64::new_Float64(Self::Map_Float64(this, Node::InputAt(node, 0))),
                    );
                }
                AssemblerOpInterface_9451::BitcastWord32PairToFloat64(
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
                    ConstOrV_Word32_u32::new_Word32(high),
                    ConstOrV_Word32_u32::new_Word32(low),
                )
                .base
            }
            IrOpcode::kBitcastTaggedToWord => {
                AssemblerOpInterface_9451::BitcastTaggedToWordPtr(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kBitcastWordToTagged => {
                let input = V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                if (*this).pipeline_kind == turboshaft_pipeline_kind::kCSA {
                    // TODO(nicohartmann@): This is currently required to properly compile
                    // builtins. We should fix them and remove this.
                    let load = Operation::TryCast_LoadOp(Graph::Get(
                        Assembler_ee4f::output_graph(Self::Asm(this)),
                        input.base,
                    ));
                    if !load.is_null() {
                        let _cmp = CmpEQImpl_i32_i32(2, Node::UseCount(Node::InputAt(node, 0)));
                        rt::check!(_cmp, V8_Fatal, c"2 == node->InputAt(0)->UseCount()");
                        rt::check!(
                            all_equal_Uses_Node_ptr(Node::uses(Node::InputAt(node, 0)), &raw const node),
                            V8_Fatal,
                            c"base::all_equal(node->InputAt(0)->uses(), node)"
                        );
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
                AssemblerOpInterface_9451::BitcastWordPtrToTagged_Object(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kNumberIsFinite => {
                AssemblerOpInterface_9451::Float64Is(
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
                    V_Float64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    numeric_kind::kFinite,
                )
                .base
            }
            IrOpcode::kNumberIsInteger => {
                AssemblerOpInterface_9451::Float64Is(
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
                    V_Float64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    numeric_kind::kInteger,
                )
                .base
            }
            IrOpcode::kNumberIsSafeInteger => {
                AssemblerOpInterface_9451::Float64Is(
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
                    V_Float64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    numeric_kind::kSafeInteger,
                )
                .base
            }
            IrOpcode::kNumberIsFloat64Hole => {
                AssemblerOpInterface_9451::Float64Is(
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
                    V_Float64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    numeric_kind::kFloat64Hole,
                )
                .base
            }
            IrOpcode::kNumberIsMinusZero => {
                AssemblerOpInterface_9451::Float64Is(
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
                    V_Float64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    numeric_kind::kMinusZero,
                )
                .base
            }
            IrOpcode::kNumberIsNaN => {
                AssemblerOpInterface_9451::Float64Is(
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
                    V_Float64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    numeric_kind::kNaN,
                )
                .base
            }
            IrOpcode::kObjectIsMinusZero => {
                AssemblerOpInterface_9451::ObjectIsNumericValue(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    numeric_kind::kMinusZero,
                    FloatRepresentation::Float64(),
                )
                .base
            }
            IrOpcode::kObjectIsNaN => {
                AssemblerOpInterface_9451::ObjectIsNumericValue(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    numeric_kind::kNaN,
                    FloatRepresentation::Float64(),
                )
                .base
            }
            IrOpcode::kObjectIsFiniteNumber => {
                AssemblerOpInterface_9451::ObjectIsNumericValue(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    numeric_kind::kFinite,
                    FloatRepresentation::Float64(),
                )
                .base
            }
            IrOpcode::kObjectIsInteger => {
                AssemblerOpInterface_9451::ObjectIsNumericValue(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    numeric_kind::kInteger,
                    FloatRepresentation::Float64(),
                )
                .base
            }
            IrOpcode::kObjectIsSafeInteger => {
                AssemblerOpInterface_9451::ObjectIsNumericValue(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    numeric_kind::kSafeInteger,
                    FloatRepresentation::Float64(),
                )
                .base
            }
            IrOpcode::kObjectIsArrayBufferView => {
                AssemblerOpInterface_9451::ObjectIs(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    object_is_op_kind::kArrayBufferView,
                    object_is_op_input_assumptions::kNone,
                )
                .base
            }
            IrOpcode::kObjectIsBigInt => {
                AssemblerOpInterface_9451::ObjectIs(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    object_is_op_kind::kBigInt,
                    object_is_op_input_assumptions::kNone,
                )
                .base
            }
            IrOpcode::kObjectIsCallable => {
                AssemblerOpInterface_9451::ObjectIs(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    object_is_op_kind::kCallable,
                    object_is_op_input_assumptions::kNone,
                )
                .base
            }
            IrOpcode::kObjectIsConstructor => {
                AssemblerOpInterface_9451::ObjectIs(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    object_is_op_kind::kConstructor,
                    object_is_op_input_assumptions::kNone,
                )
                .base
            }
            IrOpcode::kObjectIsDetectableCallable => {
                AssemblerOpInterface_9451::ObjectIs(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    object_is_op_kind::kDetectableCallable,
                    object_is_op_input_assumptions::kNone,
                )
                .base
            }
            IrOpcode::kObjectIsNonCallable => {
                AssemblerOpInterface_9451::ObjectIs(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    object_is_op_kind::kNonCallable,
                    object_is_op_input_assumptions::kNone,
                )
                .base
            }
            IrOpcode::kObjectIsNumber => {
                AssemblerOpInterface_9451::ObjectIs(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    object_is_op_kind::kNumber,
                    object_is_op_input_assumptions::kNone,
                )
                .base
            }
            IrOpcode::kObjectIsReceiver => {
                AssemblerOpInterface_9451::ObjectIs(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    object_is_op_kind::kReceiver,
                    object_is_op_input_assumptions::kNone,
                )
                .base
            }
            IrOpcode::kObjectIsSmi => {
                AssemblerOpInterface_9451::ObjectIs(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    object_is_op_kind::kSmi,
                    object_is_op_input_assumptions::kNone,
                )
                .base
            }
            IrOpcode::kObjectIsString => {
                AssemblerOpInterface_9451::ObjectIs(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    object_is_op_kind::kString,
                    object_is_op_input_assumptions::kNone,
                )
                .base
            }
            IrOpcode::kObjectIsSymbol => {
                AssemblerOpInterface_9451::ObjectIs(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    object_is_op_kind::kSymbol,
                    object_is_op_input_assumptions::kNone,
                )
                .base
            }
            IrOpcode::kObjectIsUndetectable => {
                AssemblerOpInterface_9451::ObjectIs(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    object_is_op_kind::kUndetectable,
                    object_is_op_input_assumptions::kNone,
                )
                .base
            }
            IrOpcode::kCheckInternalizedString => {
                let input = V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface_9451::ObjectIs(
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
                    input,
                    object_is_op_kind::kInternalizedString,
                    object_is_op_input_assumptions::kHeapObject,
                );
                AssemblerOpInterface_9451::DeoptimizeIfNot_DeoptimizeReason(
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
                    check,
                    *dominating_frame_state,
                    deoptimize_reason::kWrongInstanceType,
                    &FeedbackSource::new(),
                );
                input.base
            }
            IrOpcode::kCheckNumber => {
                let input = V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface_9451::ObjectIs(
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
                    input,
                    object_is_op_kind::kNumber,
                    object_is_op_input_assumptions::kNone,
                );
                AssemblerOpInterface_9451::DeoptimizeIfNot_DeoptimizeReason(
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
                    check,
                    *dominating_frame_state,
                    deoptimize_reason::kNotANumber,
                    CheckParameters::feedback(CheckParametersOf(op)),
                );
                input.base
            }
            IrOpcode::kCheckNumberOrUndefined => {
                let input = V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface_9451::ObjectIs(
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
                    input,
                    object_is_op_kind::kNumberOrUndefined,
                    object_is_op_input_assumptions::kNone,
                );
                AssemblerOpInterface_9451::DeoptimizeIfNot_DeoptimizeReason(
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
                    check,
                    *dominating_frame_state,
                    deoptimize_reason::kNotANumber,
                    CheckParameters::feedback(CheckParametersOf(op)),
                );
                input.base
            }
            IrOpcode::kCheckNumberFitsInt32 => {
                let input = V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface_9451::ObjectIs(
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
                    input,
                    object_is_op_kind::kNumberFitsInt32,
                    object_is_op_input_assumptions::kNone,
                );
                AssemblerOpInterface_9451::DeoptimizeIfNot_DeoptimizeReason(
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
                    check,
                    *dominating_frame_state,
                    deoptimize_reason::kNotInt32,
                    CheckParameters::feedback(CheckParametersOf(op)),
                );
                input.base
            }
            IrOpcode::kCheckReceiver => {
                let input = V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface_9451::ObjectIs(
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
                    input,
                    object_is_op_kind::kReceiver,
                    object_is_op_input_assumptions::kHeapObject,
                );
                AssemblerOpInterface_9451::DeoptimizeIfNot_DeoptimizeReason(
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
                    check,
                    *dominating_frame_state,
                    deoptimize_reason::kNotAJavaScriptObject,
                    &FeedbackSource::new(),
                );
                input.base
            }
            IrOpcode::kCheckReceiverOrNullOrUndefined => {
                let input = V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface_9451::ObjectIs(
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
                    input,
                    object_is_op_kind::kReceiverOrNullOrUndefined,
                    object_is_op_input_assumptions::kHeapObject,
                );
                AssemblerOpInterface_9451::DeoptimizeIfNot_DeoptimizeReason(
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
                    check,
                    *dominating_frame_state,
                    deoptimize_reason::kNotAJavaScriptObjectOrNullOrUndefined,
                    &FeedbackSource::new(),
                );
                input.base
            }
            IrOpcode::kCheckString => {
                let input = V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface_9451::ObjectIs(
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
                    input,
                    object_is_op_kind::kString,
                    object_is_op_input_assumptions::kHeapObject,
                );
                AssemblerOpInterface_9451::DeoptimizeIfNot_DeoptimizeReason(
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
                    check,
                    *dominating_frame_state,
                    deoptimize_reason::kNotAString,
                    CheckParameters::feedback(CheckParametersOf(op)),
                );
                input.base
            }
            IrOpcode::kCheckStringOrStringWrapper => {
                let input = V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface_9451::ObjectIs(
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
                    input,
                    object_is_op_kind::kStringOrStringWrapper,
                    object_is_op_input_assumptions::kHeapObject,
                );
                AssemblerOpInterface_9451::DeoptimizeIfNot_DeoptimizeReason(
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
                    check,
                    *dominating_frame_state,
                    deoptimize_reason::kNotAStringOrStringWrapper,
                    CheckParameters::feedback(CheckParametersOf(op)),
                );
                input.base
            }
            IrOpcode::kCheckStringOrOddball => {
                let input = V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface_9451::ObjectIs(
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
                    input,
                    object_is_op_kind::kStringOrOddball,
                    object_is_op_input_assumptions::kHeapObject,
                );
                AssemblerOpInterface_9451::DeoptimizeIfNot_DeoptimizeReason(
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
                    check,
                    *dominating_frame_state,
                    deoptimize_reason::kNotAStringOrOddball,
                    CheckParameters::feedback(CheckParametersOf(op)),
                );
                input.base
            }
            IrOpcode::kCheckSymbol => {
                let input = V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface_9451::ObjectIs(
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
                    input,
                    object_is_op_kind::kSymbol,
                    object_is_op_input_assumptions::kHeapObject,
                );
                AssemblerOpInterface_9451::DeoptimizeIfNot_DeoptimizeReason(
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
                    check,
                    *dominating_frame_state,
                    deoptimize_reason::kNotASymbol,
                    &FeedbackSource::new(),
                );
                input.base
            }
            IrOpcode::kCheckBigInt => {
                let input = V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface_9451::ObjectIs(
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
                    input,
                    object_is_op_kind::kBigInt,
                    object_is_op_input_assumptions::kNone,
                );
                AssemblerOpInterface_9451::DeoptimizeIfNot_DeoptimizeReason(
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
                    check,
                    *dominating_frame_state,
                    deoptimize_reason::kNotABigInt,
                    CheckParameters::feedback(CheckParametersOf(op)),
                );
                input.base
            }
            IrOpcode::kCheckedBigIntToBigInt64 => {
                let input = V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let check = AssemblerOpInterface_9451::ObjectIs(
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
                    input,
                    object_is_op_kind::kBigInt64,
                    object_is_op_input_assumptions::kBigInt,
                );
                AssemblerOpInterface_9451::DeoptimizeIfNot_DeoptimizeReason(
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
                    check,
                    *dominating_frame_state,
                    deoptimize_reason::kNotABigInt64,
                    CheckParameters::feedback(CheckParametersOf(op)),
                );
                input.base
            }
            IrOpcode::kPlainPrimitiveToNumber => {
                AssemblerOpInterface_9451::ConvertPlainPrimitiveToNumber(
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
                    V_91dc::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kPlainPrimitiveToWord32 => {
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntagged(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_js_primitive_to_untagged_op_untagged_kind::kInt32,
                    convert_js_primitive_to_untagged_op_input_assumptions::kPlainPrimitive,
                )
                .base
            }
            IrOpcode::kPlainPrimitiveToFloat64 => {
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntagged(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_js_primitive_to_untagged_op_untagged_kind::kFloat64,
                    convert_js_primitive_to_untagged_op_input_assumptions::kPlainPrimitive,
                )
                .base
            }
            IrOpcode::kConvertTaggedHoleToUndefined => {
                let input = V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let is_the_hole = AssemblerOpInterface_9451::TaggedEqual(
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
                    V_MaybeObject::new_Object(input),
                    V_MaybeObject::new_TheHole(AssemblerOpInterface_9451::HeapConstant_TheHole(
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
                        FactoryBase_Factory::the_hole_value(
                            Isolate::factory((*this).isolate) as *mut FactoryBase_Factory
                        ),
                    )),
                );
                AssemblerOpInterface_9451::Conditional_Undefined_Object(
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
                    ConstOrV_Word32_u32::new_Word32(is_the_hole),
                    AssemblerOpInterface_9451::HeapConstant_Undefined(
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
                        FactoryBase_Factory::undefined_value(
                            Isolate::factory((*this).isolate) as *mut FactoryBase_Factory
                        ),
                    ),
                    input,
                    branch_hint::kFalse,
                )
                .base
            }
            IrOpcode::kConvertReceiver => {
                AssemblerOpInterface_9451::ConvertJSPrimitiveToObject(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Context::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_JSGlobalProxy::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    ConvertReceiverModeOf(Node::op(node)),
                )
                .base
            }
            IrOpcode::kToBoolean => {
                AssemblerOpInterface_9451::ConvertToBoolean(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kNumberToString => {
                AssemblerOpInterface_9451::ConvertNumberToString(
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
                    V_Number::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kStringToNumber => {
                AssemblerOpInterface_9451::ConvertStringToNumber(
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
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kChangeTaggedToTaggedSigned => {
                AssemblerOpInterface_9451::Convert(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_op_kind::kNumberOrOddball,
                    convert_op_kind::kSmi,
                )
                .base
            }
            IrOpcode::kChangeTaggedToTaggedPointer => {
                AssemblerOpInterface_9451::ConvertToHeapObject(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kCheckedTaggedToTaggedSigned => {
                let input = V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                AssemblerOpInterface_9451::DeoptimizeIfNot_DeoptimizeReason(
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
                    AssemblerOpInterface_9451::ObjectIsSmi(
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
                        input,
                    ),
                    *dominating_frame_state,
                    deoptimize_reason::kNotASmi,
                    CheckParameters::feedback(CheckParametersOf(Node::op(node))),
                );
                input.base
            }
            IrOpcode::kCheckedTaggedToTaggedPointer => {
                let input = V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                AssemblerOpInterface_9451::DeoptimizeIf_DeoptimizeReason(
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
                    AssemblerOpInterface_9451::ObjectIsSmi(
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
                        input,
                    ),
                    *dominating_frame_state,
                    deoptimize_reason::kSmi,
                    CheckParameters::feedback(CheckParametersOf(Node::op(node))),
                );
                input.base
            }
            IrOpcode::kChangeInt32ToTagged => {
                AssemblerOpInterface_9451::ConvertUntaggedToJSPrimitive(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber,
                    V_Word32::rep.base,
                    convert_untagged_to_js_primitive_op_input_interpretation::kSigned,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                )
                .base
            }
            IrOpcode::kChangeUint32ToTagged => {
                AssemblerOpInterface_9451::ConvertUntaggedToJSPrimitive(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber,
                    V_Word32::rep.base,
                    convert_untagged_to_js_primitive_op_input_interpretation::kUnsigned,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                )
                .base
            }
            IrOpcode::kChangeInt64ToTagged => {
                AssemblerOpInterface_9451::ConvertUntaggedToJSPrimitive(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber,
                    V_Word64::rep.base,
                    convert_untagged_to_js_primitive_op_input_interpretation::kSigned,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                )
                .base
            }
            IrOpcode::kChangeUint64ToTagged => {
                AssemblerOpInterface_9451::ConvertUntaggedToJSPrimitive(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber,
                    V_Word64::rep.base,
                    convert_untagged_to_js_primitive_op_input_interpretation::kUnsigned,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                )
                .base
            }
            IrOpcode::kChangeFloat64ToTaggedPointer => {
                AssemblerOpInterface_9451::ConvertUntaggedToJSPrimitive(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumber,
                    V_Float64::rep.base,
                    convert_untagged_to_js_primitive_op_input_interpretation::kDouble,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                )
                .base
            }
            IrOpcode::kChangeInt64ToBigInt => {
                AssemblerOpInterface_9451::ConvertUntaggedToJSPrimitive(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kBigInt,
                    V_Word64::rep.base,
                    convert_untagged_to_js_primitive_op_input_interpretation::kSigned,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                )
                .base
            }
            IrOpcode::kChangeUint64ToBigInt => {
                AssemblerOpInterface_9451::ConvertUntaggedToJSPrimitive(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kBigInt,
                    V_Word64::rep.base,
                    convert_untagged_to_js_primitive_op_input_interpretation::kUnsigned,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                )
                .base
            }
            IrOpcode::kChangeInt31ToTaggedSigned => {
                AssemblerOpInterface_9451::ConvertUntaggedToJSPrimitive(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi,
                    V_Word32::rep.base,
                    convert_untagged_to_js_primitive_op_input_interpretation::kSigned,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                )
                .base
            }
            IrOpcode::kChangeBitToTagged => {
                AssemblerOpInterface_9451::ConvertUntaggedToJSPrimitive(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kBoolean,
                    V_Word32::rep.base,
                    convert_untagged_to_js_primitive_op_input_interpretation::kSigned,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                )
                .base
            }
            IrOpcode::kStringFromSingleCharCode => {
                AssemblerOpInterface_9451::ConvertUntaggedToJSPrimitive(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kString,
                    V_Word32::rep.base,
                    convert_untagged_to_js_primitive_op_input_interpretation::kCharCode,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                )
                .base
            }
            IrOpcode::kStringFromSingleCodePoint => {
                AssemblerOpInterface_9451::ConvertUntaggedToJSPrimitive(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kString,
                    V_Word32::rep.base,
                    convert_untagged_to_js_primitive_op_input_interpretation::kCodePoint,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                )
                .base
            }
            IrOpcode::kChangeFloat64HoleToTagged => {
                AssemblerOpInterface_9451::ConvertUntaggedToJSPrimitive(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumberOrUndefined,
                    V_Float64::rep.base,
                    convert_untagged_to_js_primitive_op_input_interpretation::kDoubleOrHole,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                )
                .base
            }
            IrOpcode::kChangeFloat64OrUndefinedOrHoleToTagged => {
                AssemblerOpInterface_9451::ConvertUntaggedToJSPrimitive(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumberOrUndefined,
                    V_Float64::rep.base,
                    convert_untagged_to_js_primitive_op_input_interpretation::kDoubleOrUndefinedOrHole,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                )
                .base
            }
            IrOpcode::kChangeFloat64ToTagged => {
                AssemblerOpInterface_9451::ConvertUntaggedToJSPrimitive(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber,
                    RegisterRepresentation::Float64(),
                    convert_untagged_to_js_primitive_op_input_interpretation::kDouble,
                    CheckMinusZeroModeOf(Node::op(node)),
                )
                .base
            }
            IrOpcode::kChangeFloat64OrUndefinedToTagged => {
                AssemblerOpInterface_9451::ConvertUntaggedToJSPrimitive(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumberOrUndefined,
                    RegisterRepresentation::Float64(),
                    convert_untagged_to_js_primitive_op_input_interpretation::kDoubleOrUndefined,
                    CheckMinusZeroModeOf(Node::op(node)),
                )
                .base
            }
            IrOpcode::kCheckedInt32ToTaggedSigned => {
                let params: *const CheckParameters = CheckParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ConvertWordToSmiOrDeopt(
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
                    V_Word::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    V_Word32::rep.base,
                    convert_word_to_smi_or_deopt_op_input_interpretation::kSigned,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedUint32ToTaggedSigned => {
                let params: *const CheckParameters = CheckParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ConvertWordToSmiOrDeopt(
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
                    V_Word::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    V_Word32::rep.base,
                    convert_word_to_smi_or_deopt_op_input_interpretation::kUnsigned,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedInt64ToTaggedSigned => {
                let params: *const CheckParameters = CheckParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ConvertWordToSmiOrDeopt(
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
                    V_Word::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    V_Word64::rep.base,
                    convert_word_to_smi_or_deopt_op_input_interpretation::kSigned,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedUint64ToTaggedSigned => {
                let params: *const CheckParameters = CheckParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ConvertWordToSmiOrDeopt(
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
                    V_Word::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    V_Word64::rep.base,
                    convert_word_to_smi_or_deopt_op_input_interpretation::kUnsigned,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kChangeTaggedSignedToInt32 => {
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntagged(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_js_primitive_to_untagged_op_untagged_kind::kInt32,
                    convert_js_primitive_to_untagged_op_input_assumptions::kSmi,
                )
                .base
            }
            IrOpcode::kChangeTaggedSignedToInt64 => {
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntagged(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_js_primitive_to_untagged_op_untagged_kind::kInt64,
                    convert_js_primitive_to_untagged_op_input_assumptions::kSmi,
                )
                .base
            }
            IrOpcode::kChangeTaggedToBit => {
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntagged(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_js_primitive_to_untagged_op_untagged_kind::kBit,
                    convert_js_primitive_to_untagged_op_input_assumptions::kBoolean,
                )
                .base
            }
            IrOpcode::kChangeSmiOrHoleToFloat64 => {
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntagged(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_js_primitive_to_untagged_op_untagged_kind::kFloat64,
                    convert_js_primitive_to_untagged_op_input_assumptions::kSmiOrHole,
                )
                .base
            }
            IrOpcode::kChangeNumberOrHoleToFloat64 => {
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntagged(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_js_primitive_to_untagged_op_untagged_kind::kFloat64,
                    convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrHole,
                )
                .base
            }
            IrOpcode::kChangeTaggedToInt32 => {
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntagged(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_js_primitive_to_untagged_op_untagged_kind::kInt32,
                    convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball,
                )
                .base
            }
            IrOpcode::kChangeTaggedToUint32 => {
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntagged(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_js_primitive_to_untagged_op_untagged_kind::kUint32,
                    convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball,
                )
                .base
            }
            IrOpcode::kChangeTaggedToInt64 => {
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntagged(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_js_primitive_to_untagged_op_untagged_kind::kInt64,
                    convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball,
                )
                .base
            }
            IrOpcode::kChangeTaggedToFloat64 => {
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntagged(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_js_primitive_to_untagged_op_untagged_kind::kFloat64,
                    convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball,
                )
                .base
            }
            IrOpcode::kTruncateTaggedToFloat64 => {
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntagged(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_js_primitive_to_untagged_op_untagged_kind::kFloat64,
                    convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball,
                )
                .base
            }
            IrOpcode::kTruncateTaggedToFloat64PreserveUndefined => {
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntagged(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    convert_js_primitive_to_untagged_op_untagged_kind::kHoleyFloat64,
                    convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball,
                )
                .base
            }
            IrOpcode::kTruncateNumberOrOddballToWord32 => {
                AssemblerOpInterface_9451::TruncateJSPrimitiveToUntagged(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    truncate_js_primitive_to_untagged_op_untagged_kind::kInt32,
                    truncate_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball,
                )
                .base
            }
            IrOpcode::kTruncateBigIntToWord64 => {
                AssemblerOpInterface_9451::TruncateJSPrimitiveToUntagged(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    truncate_js_primitive_to_untagged_op_untagged_kind::kInt64,
                    truncate_js_primitive_to_untagged_op_input_assumptions::kBigInt,
                )
                .base
            }
            IrOpcode::kTruncateTaggedToBit => {
                AssemblerOpInterface_9451::TruncateJSPrimitiveToUntagged(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    truncate_js_primitive_to_untagged_op_untagged_kind::kBit,
                    truncate_js_primitive_to_untagged_op_input_assumptions::kObject,
                )
                .base
            }
            IrOpcode::kTruncateTaggedPointerToBit => {
                AssemblerOpInterface_9451::TruncateJSPrimitiveToUntagged(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    truncate_js_primitive_to_untagged_op_untagged_kind::kBit,
                    truncate_js_primitive_to_untagged_op_input_assumptions::kHeapObject,
                )
                .base
            }
            IrOpcode::kTruncateSmiOrHoleToWord32 => {
                AssemblerOpInterface_9451::TruncateJSPrimitiveToUntagged(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    truncate_js_primitive_to_untagged_op_untagged_kind::kInt32,
                    truncate_js_primitive_to_untagged_op_input_assumptions::kSmiOrHole,
                )
                .base
            }
            IrOpcode::kTruncateNumberOrOddballOrHoleToWord32 => {
                AssemblerOpInterface_9451::TruncateJSPrimitiveToUntagged(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    truncate_js_primitive_to_untagged_op_untagged_kind::kInt32,
                    truncate_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddballOrHole,
                )
                .base
            }
            IrOpcode::kCheckedTruncateTaggedToWord32 => {
                match CheckTaggedInputParameters::mode(CheckTaggedInputParametersOf(Node::op(node))) {
                    check_tagged_input_mode::kAdditiveSafeInteger => {
                        input_requirement =
                            convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kAdditiveSafeInteger;
                    }
                    check_tagged_input_mode::kNumber => {
                        input_requirement = convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumber;
                    }
                    check_tagged_input_mode::kNumberOrBoolean => {
                        input_requirement =
                            convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumberOrBoolean;
                    }
                    check_tagged_input_mode::kNumberOrOddball => {
                        input_requirement =
                            convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumberOrOddball;
                    }
                    _ => {}
                }
                AssemblerOpInterface_9451::TruncateJSPrimitiveToWord32OrDeopt(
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
                    V_JSPrimitive::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    input_requirement,
                    *CheckTaggedInputParameters::feedback(CheckTaggedInputParametersOf(Node::op(node))),
                )
                .base
            }
            IrOpcode::kCheckedUint32ToInt32 => {
                let params: *const CheckParameters = CheckParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ChangeOrDeopt(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    change_or_deopt_op_kind::kUint32ToInt32,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedInt64ToInt32 => {
                let params: *const CheckParameters = CheckParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ChangeOrDeopt(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    change_or_deopt_op_kind::kInt64ToInt32,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedUint64ToInt32 => {
                let params: *const CheckParameters = CheckParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ChangeOrDeopt(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    change_or_deopt_op_kind::kUint64ToInt32,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedUint64ToInt64 => {
                let params: *const CheckParameters = CheckParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ChangeOrDeopt(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    change_or_deopt_op_kind::kUint64ToInt64,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedFloat64ToInt32 => {
                let params: *const CheckMinusZeroParameters = CheckMinusZeroParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ChangeOrDeopt(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    change_or_deopt_op_kind::kFloat64ToInt32,
                    CheckMinusZeroParameters::mode(params),
                    *CheckMinusZeroParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedInt64ToAdditiveSafeInteger => {
                let params: *const CheckParameters = CheckParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ChangeOrDeopt(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    change_or_deopt_op_kind::kInt64ToAdditiveSafeInteger,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedFloat64ToAdditiveSafeInteger => {
                let params: *const CheckMinusZeroParameters = CheckMinusZeroParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ChangeOrDeopt(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    change_or_deopt_op_kind::kFloat64ToAdditiveSafeInteger,
                    CheckMinusZeroParameters::mode(params),
                    *CheckMinusZeroParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedFloat64ToInt64 => {
                let params: *const CheckMinusZeroParameters = CheckMinusZeroParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ChangeOrDeopt(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    change_or_deopt_op_kind::kFloat64ToInt64,
                    CheckMinusZeroParameters::mode(params),
                    *CheckMinusZeroParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedFloat64ToUint64 => {
                let params: *const CheckMinusZeroParameters = CheckMinusZeroParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ChangeOrDeopt(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    change_or_deopt_op_kind::kFloat64ToUint64,
                    CheckMinusZeroParameters::mode(params),
                    *CheckMinusZeroParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedInt32ToUint64 => {
                let params: *const CheckParameters = CheckParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ChangeOrDeopt(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    change_or_deopt_op_kind::kInt32ToUint64,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedInt64ToUint64 => {
                let params: *const CheckParameters = CheckParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ChangeOrDeopt(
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
                    V_Untagged::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    change_or_deopt_op_kind::kInt64ToUint64,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedTaggedToInt32 => {
                let params: *const CheckMinusZeroParameters = CheckMinusZeroParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntaggedOrDeopt(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumber,
                    convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kInt32,
                    CheckMinusZeroParameters::mode(params),
                    *CheckMinusZeroParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedTaggedToAdditiveSafeInteger => {
                let params: *const CheckMinusZeroParameters = CheckMinusZeroParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntaggedOrDeopt(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumber,
                    convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kAdditiveSafeInteger,
                    CheckMinusZeroParameters::mode(params),
                    *CheckMinusZeroParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedTaggedToInt64 => {
                let params: *const CheckMinusZeroParameters = CheckMinusZeroParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntaggedOrDeopt(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumber,
                    convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kInt64,
                    CheckMinusZeroParameters::mode(params),
                    *CheckMinusZeroParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedTaggedToUint64 => {
                let params: *const CheckMinusZeroParameters = CheckMinusZeroParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntaggedOrDeopt(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumber,
                    convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kUint64,
                    CheckMinusZeroParameters::mode(params),
                    *CheckMinusZeroParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedTaggedToFloat64 => {
                let params: *const CheckTaggedInputParameters = CheckTaggedInputParametersOf(Node::op(node));
                let mut from_kind: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind = 0;
                match CheckTaggedInputParameters::mode(params) {
                    check_tagged_input_mode::kAdditiveSafeInteger => {
                        from_kind =
                            convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kAdditiveSafeInteger;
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
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntaggedOrDeopt(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    from_kind,
                    convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kFloat64,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                    *CheckTaggedInputParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedTaggedToArrayIndex => {
                let params: *const CheckParameters = CheckParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntaggedOrDeopt(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumberOrString,
                    convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kArrayIndex,
                    check_for_minus_zero_mode::kCheckForMinusZero,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kCheckedTaggedSignedToInt32 => {
                let params: *const CheckParameters = CheckParametersOf(Node::op(node));
                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntaggedOrDeopt(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kSmi,
                    convert_js_primitive_to_untagged_or_deopt_op_untagged_kind::kInt32,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                    *CheckParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kSelect => {
                let cond = V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let vtrue = V_Any::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)));
                let vfalse = V_Any::new_OpIndex(Self::Map(this, Node::InputAt(node, 2)));
                let params: *const SelectParameters = SelectParametersOf(op);
                AssemblerOpInterface_9451::Select_Any_Any(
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
                    ConstOrV_Word32_u32::new_Word32(cond),
                    vtrue,
                    vfalse,
                    RegisterRepresentation::FromMachineRepresentation((*params).representation()),
                    (*params).hint(),
                    select_op_implementation::kAny,
                )
                .base
            }
            IrOpcode::kWord32Select => {
                AssemblerOpInterface_9451::Select_Word32_Word32(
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
                    ConstOrV_Word32_u32::new_Word32(Self::Map_Word32(this, Node::InputAt(node, 0))),
                    Self::Map_Word32(this, Node::InputAt(node, 1)),
                    Self::Map_Word32(this, Node::InputAt(node, 2)),
                    RegisterRepresentation::Word32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                )
                .base
            }
            IrOpcode::kWord64Select => {
                AssemblerOpInterface_9451::Select_Word64_Word64(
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
                    ConstOrV_Word32_u32::new_Word32(Self::Map_Word32(this, Node::InputAt(node, 0))),
                    Self::Map_Word64(this, Node::InputAt(node, 1)),
                    Self::Map_Word64(this, Node::InputAt(node, 2)),
                    RegisterRepresentation::Word64(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                )
                .base
            }
            IrOpcode::kFloat32Select => {
                AssemblerOpInterface_9451::Select_Float32_Float32(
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
                    ConstOrV_Word32_u32::new_Word32(Self::Map_Word32(this, Node::InputAt(node, 0))),
                    Self::Map_Float32(this, Node::InputAt(node, 1)),
                    Self::Map_Float32(this, Node::InputAt(node, 2)),
                    RegisterRepresentation::Float32(),
                    branch_hint::kNone,
                    select_op_implementation::kForceCMove,
                )
                .base
            }
            IrOpcode::kLoad | IrOpcode::kLoadImmutable | IrOpcode::kUnalignedLoad => {
                let loaded_rep = MemoryRepresentation::FromMachineType(LoadRepresentationOf(op));
                let mut base = Node::InputAt(node, 0);
                let index = Node::InputAt(node, 1);
                let mut kind: LoadOp_Kind = if opcode as i32 == IrOpcode::kUnalignedLoad as i32 {
                    LoadOp_Kind::RawUnaligned()
                } else {
                    LoadOp_Kind::RawAligned()
                };
                if op_eq_MaybeRegisterRepresentation(
                    (*Operation::outputs_rep(Graph::Get(
                        Assembler_ee4f::output_graph(Self::Asm(this)),
                        Self::Map(this, base),
                    ))
                    .at(0))
                    .base,
                    RegisterRepresentation::Tagged().base,
                ) {
                    kind = LoadOp_Kind::TaggedBase();
                }
                if opcode as i32 == IrOpcode::kLoadImmutable as i32 {
                    kind = kind.Immutable();
                }
                if Node::opcode(index) == IrOpcode::kInt32Constant {
                    let mut offset = *OpParameter_i32(Node::op(index));
                    if kind.tagged_base() {
                        offset = offset.wrapping_add(kHeapObjectTag);
                    }
                    return AssemblerOpInterface_9451::Load(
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
                        Self::Map(this, base),
                        kind,
                        loaded_rep,
                        offset,
                    );
                }
                if Node::opcode(index) == IrOpcode::kInt64Constant {
                    let mut offset = *OpParameter_isize(Node::op(index));
                    if kind.tagged_base() {
                        offset = offset.wrapping_add(kHeapObjectTag as isize);
                    }
                    if IsValueInRangeForNumericType_i32_isize(offset) {
                        return AssemblerOpInterface_9451::Load(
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
                            Self::Map(this, base),
                            kind,
                            loaded_rep,
                            offset as i32,
                        );
                    }
                }
                let mut offset: i32 = if kind.tagged_base() { kHeapObjectTag } else { 0 };
                let element_size_log2: u8 = 0;
                AssemblerOpInterface_9451::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_32049(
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
                    Self::Map(this, base),
                    OptionalOpIndex::new_OpIndex(Self::Map(this, index)),
                    kind,
                    loaded_rep,
                    offset,
                    element_size_log2,
                )
            }
            IrOpcode::kTrappingLoad => {
                let loaded_rep = MemoryRepresentation::FromMachineType(LoadRepresentationOf(op));
                AssemblerOpInterface_9451::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_32049(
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
                    Self::Map(this, Node::InputAt(node, 0)),
                    OptionalOpIndex::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    LoadOp_Kind::Trapping(),
                    loaded_rep,
                    0,
                    0,
                )
            }
            IrOpcode::kLoadTrustedPointer => {
                let params = *OpParameter_LoadTrustedPointerParameters(op);
                AssemblerOpInterface_9451::LoadTrustedPointer(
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
                    V_HeapObject::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    LoadOp_Kind::TaggedBase(),
                    params.tag,
                    params.offset.wrapping_add(kHeapObjectTag),
                )
                .base
            }
            IrOpcode::kStore | IrOpcode::kUnalignedStore => {
                let mut base = Self::Map(this, Node::InputAt(node, 0));
                if (*this).pipeline_kind == turboshaft_pipeline_kind::kCSA {
                    // TODO(nicohartmann@): This is currently required to properly compile
                    // builtins. We should fix them and remove this.
                    if op_eq_MaybeRegisterRepresentation(
                        (*Operation::outputs_rep(Graph::Get(Assembler_ee4f::output_graph(Self::Asm(this)), base))
                            .op_index(0))
                        .base,
                        RegisterRepresentation::Tagged().base,
                    ) {
                        base = AssemblerOpInterface_9451::BitcastTaggedToWordPtr(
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
                            V_Object::new_OpIndex(base),
                        )
                        .base;
                    }
                }
                let aligned: bool = opcode as i32 != IrOpcode::kUnalignedStore as i32;
                let store_rep: StoreRepresentation = if aligned {
                    *StoreRepresentationOf(op)
                } else {
                    StoreRepresentation::new(*UnalignedStoreRepresentationOf(op), kNoWriteBarrier)
                };
                let mut kind: LoadOp_Kind = if opcode as i32 == IrOpcode::kStore as i32 {
                    LoadOp_Kind::RawAligned()
                } else {
                    LoadOp_Kind::RawUnaligned()
                };
                let mut initializing_transitioning = (*this).inside_region;
                let index = Node::InputAt(node, 1);
                let mut value = Node::InputAt(node, 2);
                if Node::opcode(index) == IrOpcode::kInt32Constant {
                    let mut offset = *OpParameter_i32(Node::op(index));
                    AssemblerOpInterface_9451::Store(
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
                        base,
                        Self::Map(this, value),
                        kind,
                        MemoryRepresentation::FromMachineRepresentation(store_rep.representation()),
                        store_rep.write_barrier_kind(),
                        offset,
                        initializing_transitioning,
                        kTrustedPointerNullTag,
                    );
                    return OpIndex::Invalid();
                }
                if Node::opcode(index) == IrOpcode::kInt64Constant {
                    let mut offset = *OpParameter_isize(Node::op(index));
                    if IsValueInRangeForNumericType_i32_isize(offset) {
                        AssemblerOpInterface_9451::Store(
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
                            base,
                            Self::Map(this, value),
                            kind,
                            MemoryRepresentation::FromMachineRepresentation(store_rep.representation()),
                            store_rep.write_barrier_kind(),
                            offset as i32,
                            initializing_transitioning,
                            kTrustedPointerNullTag,
                        );
                        return OpIndex::Invalid();
                    }
                }
                let mut offset: i32 = 0;
                let element_size_log2: u8 = 0;
                AssemblerOpInterface_9451::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_d095e(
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
                    base,
                    OptionalOpIndex::new_OpIndex(Self::Map(this, index)),
                    Self::Map(this, value),
                    kind,
                    MemoryRepresentation::FromMachineRepresentation(store_rep.representation()),
                    store_rep.write_barrier_kind(),
                    offset,
                    element_size_log2,
                    initializing_transitioning,
                    kTrustedPointerNullTag,
                );
                OpIndex::Invalid()
            }
            IrOpcode::kTrappingStore => {
                AssemblerOpInterface_9451::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_d095e(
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
                    Self::Map(this, Node::InputAt(node, 0)),
                    OptionalOpIndex::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    Self::Map(this, Node::InputAt(node, 2)),
                    LoadOp_Kind::Trapping(),
                    MemoryRepresentation::FromMachineRepresentation(*OpParameter_MachineRepresentation(Node::op(node))),
                    kNoWriteBarrier,
                    0,
                    0,
                    false,
                    kTrustedPointerNullTag,
                );
                OpIndex::Invalid()
            }
            IrOpcode::kRetain => {
                AssemblerOpInterface_9451::Retain(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kStackPointerGreaterThan => {
                AssemblerOpInterface_9451::StackPointerGreaterThan(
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
                    Self::Map_Word64(this, Node::InputAt(node, 0)),
                    StackCheckKindOf(op),
                )
                .base
            }
            IrOpcode::kLoadStackCheckOffset => {
                AssemblerOpInterface_9451::StackCheckOffset(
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
                )
                .base
            }
            IrOpcode::kLoadFramePointer => {
                AssemblerOpInterface_9451::FramePointer(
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
                )
                .base
            }
            IrOpcode::kLoadParentFramePointer => {
                AssemblerOpInterface_9451::ParentFramePointer(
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
                )
                .base
            }
            IrOpcode::kStackSlot => {
                let mut rep = *StackSlotRepresentationOf(op);
                AssemblerOpInterface_9451::StackSlot(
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
                    rep.size(),
                    rep.alignment(),
                    rep.is_tagged(),
                )
                .base
            }
            IrOpcode::kBranch => {
                AssemblerOpInterface_9451::Branch_V_Word32(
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
                    V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    Self::Map_BasicBlock_ptr(this, BasicBlock::SuccessorAt(block, 0)),
                    Self::Map_BasicBlock_ptr(this, BasicBlock::SuccessorAt(block, 1)),
                    BranchHintOf(Node::op(node)),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kSwitch => {
                let default_branch = *internal_ZoneVector_BasicBlock_ptr_6b328::back(BasicBlock::successors(block));
                let case_count: usize = BasicBlock::SuccessorCount(block).wrapping_sub(1);
                rt::local!(cases, SmallVector_Case_16);
                SmallVector_Case_16::ctor(cases);
                let _cases = rt::guard(cases);
                for i in 0..case_count {
                    let branch = BasicBlock::SuccessorAt(block, i);
                    let p: *const IfValueParameters = IfValueParametersOf(Node::op(*BasicBlock::front(branch)));
                    SmallVector_Case_16::emplace_back_i32_Block_ptr_BranchHint(
                        cases,
                        &mut (*p).value(),
                        &mut Self::Map_BasicBlock_ptr(this, branch),
                        &mut (*p).hint(),
                    );
                }
                AssemblerOpInterface_9451::Switch(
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
                    V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    Zone::CloneVector_Case_Case_array((*this).graph_zone, VectorOf_SmallVector_Case_16_ref(cases)),
                    Self::Map_BasicBlock_ptr(this, default_branch),
                    BranchHintOf(Node::op(*BasicBlock::front(default_branch))),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kCall => {
                let call_descriptor = CallDescriptorOf(op);
                let can_throw: CanThrow = if Operator::HasProperty(op, Operator::kNoThrow) {
                    CanThrow::new(false)
                } else {
                    CanThrow::new(true)
                };
                let ts_descriptor = TSCallDescriptor::Create(
                    call_descriptor,
                    can_throw,
                    LazyDeoptOnThrow::new(false),
                    (*this).graph_zone,
                    std::ptr::null::<JSWasmCallParameters>(),
                );
                rt::local!(arguments, SmallVector_OpIndex_16);
                SmallVector_OpIndex_16::ctor(arguments);
                let _arguments = rt::guard(arguments);
                // The input `0` is the callee, the following value inputs are the
                // arguments. `CallDescriptor::InputCount()` counts the callee and
                // arguments, but excludes a possible `FrameState` input.
                let callee = Self::Map(this, Node::InputAt(node, 0));
                let mut i: i32 = 1;
                while i < CallDescriptor::InputCount(call_descriptor) as i32 {
                    SmallVector_OpIndex_16::emplace_back_OpIndex(
                        arguments,
                        &mut Self::Map(this, Node::InputAt(node, i)),
                    );
                    i = i.wrapping_add(1);
                }
                let mut frame_state_idx = OptionalV_LazyFrameState::Nullopt();
                if CallDescriptor::NeedsFrameState(call_descriptor) {
                    let frame_state =
                        FrameState::new(Node::InputAt(node, CallDescriptor::InputCount(call_descriptor) as i32));
                    frame_state_idx = OptionalV_LazyFrameState::new_LazyFrameState(Self::Map_LazyFrameState(
                        this,
                        frame_state.base.base.to_Node_ptr(),
                    ));
                }
                let mut effects: OpEffects = OpEffects::new().CanDependOnChecks().CanChangeControlFlow().CanDeopt();
                if base_op_and_Flags_Flag_u32_ref_Flag_5cbf9(
                    CallDescriptor::flags(call_descriptor),
                    CallDescriptor::kNoAllocate,
                )
                .to_u32()
                    == 0
                {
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
                AssemblerOpInterface_9451::Call_AnyOrNone(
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
                    V_CallTarget::new_OpIndex(callee),
                    frame_state_idx,
                    VectorOf_SmallVector_OpIndex_16_ref(arguments).to_Vector_const_OpIndex_OpIndex(),
                    ts_descriptor,
                    effects,
                )
                .base
            }
            IrOpcode::kTailCall => {
                let call_descriptor = CallDescriptorOf(op);
                rt::local!(arguments, SmallVector_OpIndex_16);
                SmallVector_OpIndex_16::ctor(arguments);
                let _arguments_2 = rt::guard(arguments);
                // The input `0` is the callee, the following value inputs are the
                // arguments. `CallDescriptor::InputCount()` counts the callee and
                // arguments.
                let callee = Self::Map(this, Node::InputAt(node, 0));
                let mut i: i32 = 1;
                while i < CallDescriptor::InputCount(call_descriptor) as i32 {
                    SmallVector_OpIndex_16::emplace_back_OpIndex(
                        arguments,
                        &mut Self::Map(this, Node::InputAt(node, i)),
                    );
                    i = i.wrapping_add(1);
                }
                let can_throw: CanThrow = if Operator::HasProperty(op, Operator::kNoThrow) {
                    CanThrow::new(false)
                } else {
                    CanThrow::new(true)
                };
                let ts_descriptor = TSCallDescriptor::Create(
                    call_descriptor,
                    can_throw,
                    LazyDeoptOnThrow::new(false),
                    (*this).graph_zone,
                    std::ptr::null::<JSWasmCallParameters>(),
                );
                AssemblerOpInterface_9451::TailCall(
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
                    V_CallTarget::new_OpIndex(callee),
                    VectorOf_SmallVector_OpIndex_16_ref(arguments).to_Vector_const_OpIndex_OpIndex(),
                    ts_descriptor,
                );
                OpIndex::Invalid()
            }
            IrOpcode::kFrameState => {
                let frame_state = FrameState::new(node);
                rt::local!(builder, FrameStateData_Builder);
                FrameStateData_Builder::ctor(builder);
                let _builder = rt::guard(builder);
                Self::BuildFrameStateData(this, builder, frame_state);
                if FrameStateData_Builder::Inputs(builder).size() > (u16::MAX as i32 - 1) as usize {
                    *bailout = optional_BailoutReason::new_BailoutReason_0(bailout_reason::kTooManyArguments);
                    return OpIndex::Invalid();
                }
                AssemblerOpInterface_9451::FrameState_AnyFrameState(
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
                    FrameStateData_Builder::Inputs(builder),
                    FrameStateData_Builder::inlined(builder),
                    FrameStateData_Builder::AllocateFrameStateData(
                        builder,
                        frame_state.frame_state_info(),
                        (*this).graph_zone,
                    ),
                )
                .base
            }
            IrOpcode::kDeoptimizeIf => {
                AssemblerOpInterface_9451::DeoptimizeIf(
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
                    V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_EagerFrameState::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    DeoptimizeParametersOf(op),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kDeoptimizeUnless => {
                AssemblerOpInterface_9451::DeoptimizeIfNot(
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
                    V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_EagerFrameState::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    DeoptimizeParametersOf(op),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kTrapIf => {
                AssemblerOpInterface_9451::TrapIf(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    OptionalV_EagerFrameState::new_EagerFrameState(*dominating_frame_state),
                    TrapIdOf(op),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kTrapUnless => {
                AssemblerOpInterface_9451::TrapIfNot(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    OptionalV_EagerFrameState::new_EagerFrameState(*dominating_frame_state),
                    TrapIdOf(op),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kDeoptimize => {
                let frame_state = Self::Map_EagerFrameState(this, Node::InputAt(node, 0));
                AssemblerOpInterface_9451::Deoptimize(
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
                    frame_state,
                    DeoptimizeParametersOf(op),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kReturn => {
                let pop_count = Node::InputAt(node, 0);
                rt::local!(return_values, SmallVector_OpIndex_4);
                SmallVector_OpIndex_4::ctor(return_values);
                let _return_values = rt::guard(return_values);
                let mut i: i32 = 1;
                while i < Operator::ValueInputCount(Node::op(node)) {
                    SmallVector_OpIndex_4::push_back(return_values, Self::Map(this, Node::InputAt(node, i)));
                    i = i.wrapping_add(1);
                }
                AssemblerOpInterface_9451::Return(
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
                    V_Word32::new_OpIndex(Self::Map(this, pop_count)),
                    VectorOf_SmallVector_OpIndex_4_ref(return_values).to_Vector_const_OpIndex_OpIndex(),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kUnreachable | IrOpcode::kThrow => {
                AssemblerOpInterface_9451::Unreachable(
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
                );
                OpIndex::Invalid()
            }
            IrOpcode::kDeadValue => {
                AssemblerOpInterface_9451::Unreachable(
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
                );
                OpIndex::Invalid()
            }
            IrOpcode::kProjection => {
                let input = Node::InputAt(node, 0);
                let index = ProjectionIndexOf(op);
                let mut rep =
                    RegisterRepresentation::FromMachineRepresentation(NodeProperties::GetProjectionType(node));
                AssemblerOpInterface_9451::Projection(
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
                    V_Any::new_OpIndex(Self::Map(this, input)),
                    index as u16,
                    rep,
                )
                .base
            }
            IrOpcode::kMajorGCForCompilerTesting => {
                AssemblerOpInterface_9451::MajorGCForCompilerTesting(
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
                );
                OpIndex::Invalid()
            }
            IrOpcode::kStaticAssert => {
                AssemblerOpInterface_9451::StaticAssert(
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
                    V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    StaticAssertSourceOf(Node::op(node)),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kAllocate => {
                let allocation = AllocationTypeOf(Node::op(node));
                AssemblerOpInterface_9451::FinishInitialization_HeapObject(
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
                    &mut AssemblerOpInterface_9451::Allocate_HeapObject(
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
                        ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                        allocation,
                        kTaggedAligned,
                    ),
                )
                .base
            }
            IrOpcode::kAllocateRaw => {
                let size = Node::InputAt(node, 0);
                let params: *const AllocateParameters = AllocateParametersOf(Node::op(node));
                AssemblerOpInterface_9451::FinishInitialization_HeapObject(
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
                    &mut AssemblerOpInterface_9451::Allocate_HeapObject(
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
                        ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, size)),
                        (*params).allocation_type(),
                        kTaggedAligned,
                    ),
                )
                .base
            }
            IrOpcode::kStoreToObject => {
                let object = Node::InputAt(node, 0);
                let mut offset = Node::InputAt(node, 1);
                let mut value = Node::InputAt(node, 2);
                let access: *const ObjectAccess = ObjectAccessOf(Node::op(node));
                let mut initializing_transitioning = (*this).inside_region;
                AssemblerOpInterface_9451::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_d095e(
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
                    Self::Map(this, object),
                    OptionalOpIndex::new_OpIndex(Self::Map(this, offset)),
                    Self::Map(this, value),
                    LoadOp_Kind::TaggedBase(),
                    MemoryRepresentation::FromMachineType((*access).machine_type),
                    (*access).write_barrier_kind,
                    kHeapObjectTag,
                    initializing_transitioning as u8,
                    false,
                    kTrustedPointerNullTag,
                );
                OpIndex::Invalid()
            }
            IrOpcode::kStoreElement => {
                let object = Self::Map(this, Node::InputAt(node, 0));
                let index = Self::Map(this, Node::InputAt(node, 1));
                let mut value = Self::Map(this, Node::InputAt(node, 2));
                let access: *const ElementAccess = ElementAccessOf(Node::op(node));
                let mut kind = LoadOp_Kind::Aligned((*access).base_is_tagged);
                let mut rep = MemoryRepresentation::FromMachineType((*access).machine_type);
                let mut initializing_transitioning = (*this).inside_region;
                let mut parts = Self::TurnTaggedSignedInputIntoSmi(this, value, rep, (*access).write_barrier_kind);
                let final_value: *mut OpIndex = get_0_OpIndex_496e(&raw mut parts);
                let final_rep: *mut MemoryRepresentation = get_1_OpIndex_86d0(&raw mut parts);
                let final_write_barrier: *mut WriteBarrierKind = get_2_OpIndex_92a7(&raw mut parts);
                AssemblerOpInterface_9451::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_d095e(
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
                    object,
                    OptionalOpIndex::new_OpIndex(index),
                    *final_value,
                    kind,
                    *final_rep,
                    *final_write_barrier,
                    (*access).header_size,
                    (*final_rep).SizeInBytesLog2(),
                    initializing_transitioning,
                    kTrustedPointerNullTag,
                );
                OpIndex::Invalid()
            }
            IrOpcode::kStoreField => {
                let object = Self::Map(this, Node::InputAt(node, 0));
                let mut value = Self::Map(this, Node::InputAt(node, 1));
                let access: *const FieldAccess = FieldAccessOf(Node::op(node));
                if (*access).is_bounded_size_access {
                    value = AssemblerOpInterface_9451::WordPtrShiftLeft(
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
                        ConstOrV_Word64_usize::new_OpIndex(value),
                        ConstOrV_Word32_u32::new(kBoundedSizeShift as u32),
                    )
                    .base;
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
                let final_value: *mut OpIndex = get_0_OpIndex_496e(&raw mut parts_2);
                let final_rep: *mut MemoryRepresentation = get_1_OpIndex_86d0(&raw mut parts_2);
                let final_write_barrier: *mut WriteBarrierKind = get_2_OpIndex_92a7(&raw mut parts_2);
                AssemblerOpInterface_9451::Store(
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
                    object,
                    *final_value,
                    kind,
                    *final_rep,
                    *final_write_barrier,
                    (*access).offset,
                    initializing_transitioning,
                    (*access).trusted_pointer_tag,
                );
                OpIndex::Invalid()
            }
            IrOpcode::kLoadFromObject | IrOpcode::kLoadImmutableFromObject => {
                let object = Node::InputAt(node, 0);
                let mut offset = Node::InputAt(node, 1);
                let access: *const ObjectAccess = ObjectAccessOf(Node::op(node));
                let mut rep = MemoryRepresentation::FromMachineType((*access).machine_type);
                AssemblerOpInterface_9451::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_32049(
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
                    Self::Map(this, object),
                    OptionalOpIndex::new_OpIndex(Self::Map(this, offset)),
                    LoadOp_Kind::TaggedBase(),
                    rep,
                    kHeapObjectTag,
                    0,
                )
            }
            IrOpcode::kLoadField => {
                let object = Node::InputAt(node, 0);
                let access: *const FieldAccess = FieldAccessOf(Node::op(node));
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
                let mut value = AssemblerOpInterface_9451::Load(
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
                    Self::Map(this, object),
                    kind,
                    rep,
                    (*access).offset,
                );
                if is_external_pointer_handle {
                    value = AssemblerOpInterface_9451::LoadExternalPointer(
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
                        V_Word32::new_OpIndex(value),
                        (*access).external_pointer_tag,
                    )
                    .base;
                }
                if (*access).is_bounded_size_access {
                    value = AssemblerOpInterface_9451::WordPtrShiftRightLogical(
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
                        ConstOrV_Word64_usize::new_OpIndex(value),
                        ConstOrV_Word32_u32::new(kBoundedSizeShift as u32),
                    )
                    .base;
                }
                value
            }
            IrOpcode::kLoadElement => {
                let object = Node::InputAt(node, 0);
                let index = Node::InputAt(node, 1);
                let access: *const ElementAccess = ElementAccessOf(Node::op(node));
                let mut kind = LoadOp_Kind::Aligned((*access).base_is_tagged);
                let mut rep = MemoryRepresentation::FromMachineType((*access).machine_type);
                AssemblerOpInterface_9451::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_32049(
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
                    Self::Map(this, object),
                    OptionalOpIndex::new_OpIndex(Self::Map(this, index)),
                    kind,
                    rep,
                    (*access).header_size,
                    rep.SizeInBytesLog2(),
                )
            }
            IrOpcode::kCheckTurboshaftTypeOf => {
                let input = Node::InputAt(node, 0);
                let type_description = Node::InputAt(node, 1);
                let m = HeapObjectMatcher::new(type_description);
                rt::check!(ValueMatcher_Handle_HeapObject_25::HasResolvedValue(&raw const m.base) && ObjectRef::IsString(&HeapObjectMatcher::Ref(&raw const m, (*this).broker).base) && StringRef::IsContentAccessible(&ObjectRef::AsString(&HeapObjectMatcher::Ref(&raw const m, (*this).broker).base)), V8_Fatal, c"m.HasResolvedValue() && m.Ref(broker).IsString() && m.Ref(broker).AsString().IsContentAccessible()");
                let mut type_string = ObjectRef::AsString(&HeapObjectMatcher::Ref(&raw const m, (*this).broker).base);
                let pattern_string = DirectHandle_String_::new_String_(*optional_Handle_String_::__Cr_op_deref_7dbce(
                    &mut StringRef::ObjectIfContentAccessible(&raw mut type_string, (*this).broker),
                ));
                let mut pattern =
                    String_::ToCString(pattern_string.op_arrow().op_arrow().op_arrow(), std::ptr::null_mut::<usize>());
                let _pattern = rt::guard(&raw mut pattern);
                let mut type_opt = crate::src::compiler::turboshaft::types::Type::ParseFromString(
                    &string_view::__Cr_new_i8_ptr_1bb49(pattern.get()),
                    (*this).graph_zone,
                );
                if op_eq_Type(&raw const type_opt, nullopt) {
                    V8_Fatal(
                        c"String '%s' (of %d:CheckTurboshaftTypeOf) is not a valid type description!".as_ptr(),
                        rt::va!(pattern.get(), Node::id(node)),
                    );
                }
                let mut input_index = Self::Map(this, input);
                let mut rep =
                    *Operation::outputs_rep(Graph::Get(Assembler_ee4f::output_graph(Self::Asm(this)), input_index))
                        .op_index(0);
                AssemblerOpInterface_9451::CheckTurboshaftTypeOf(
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
                    input_index,
                    rep,
                    *__Cr_optional_Type_50ef7::op_deref(&raw mut type_opt),
                    false,
                )
            }
            IrOpcode::kNewConsString => {
                AssemblerOpInterface_9451::NewConsString(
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
                    V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                )
                .base
            }
            IrOpcode::kNewDoubleElements => {
                AssemblerOpInterface_9451::NewArray(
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
                    V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    new_array_op_kind::kDouble,
                    allocation_type::kYoung,
                )
                .base
            }
            IrOpcode::kNewSmiOrObjectElements => {
                AssemblerOpInterface_9451::NewArray(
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
                    V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    new_array_op_kind::kObject,
                    allocation_type::kYoung,
                )
                .base
            }
            IrOpcode::kDoubleArrayMin => {
                AssemblerOpInterface_9451::DoubleArrayMinMax(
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
                    V_JSArray::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    double_array_min_max_op_kind::kMin,
                )
                .base
            }
            IrOpcode::kDoubleArrayMax => {
                AssemblerOpInterface_9451::DoubleArrayMinMax(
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
                    V_JSArray::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    double_array_min_max_op_kind::kMax,
                )
                .base
            }
            IrOpcode::kLoadFieldByIndex => {
                AssemblerOpInterface_9451::LoadFieldByIndex(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kLoadDictionaryField => {
                rt::local!(throwing_scope, GraphBuilder_ThrowingScope);
                GraphBuilder_ThrowingScope::ctor(throwing_scope, this, block, is_final_control);
                let _throwing_scope_2 = rt::guard(throwing_scope);
                let p: *const LoadDictionaryFieldParameters = LoadDictionaryFieldParametersOf(Node::op(node));
                AssemblerOpInterface_9451::LoadDictionaryField(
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
                    V_JSReceiver::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Context::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    V_LazyFrameState::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))),
                    LoadDictionaryFieldParameters::dictionary_index(p).raw_value(),
                    LoadDictionaryFieldParameters::name(p),
                    *LoadDictionaryFieldParameters::feedback(p),
                    LoadDictionaryFieldParameters::is_super(p),
                    LazyDeoptOnThrow::new(false),
                )
                .base
            }
            IrOpcode::kCheckedAdditiveSafeIntegerAdd => {
                let shifted_lhs = AssemblerOpInterface_9451::Word64ShiftLeft(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new(kAdditiveSafeIntegerFeedbackShift as u32),
                );
                let shifted_rhs = AssemblerOpInterface_9451::Word64ShiftLeft(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    ConstOrV_Word32_u32::new(kAdditiveSafeIntegerFeedbackShift as u32),
                );
                let shifted_result = AssemblerOpInterface_9451::Word64SignedAddDeoptOnOverflow(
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
                    ConstOrV_Word64_usize::new_Word64(shifted_lhs),
                    ConstOrV_Word64_usize::new_Word64(shifted_rhs),
                    *dominating_frame_state,
                    FeedbackSource::new(),
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                );
                AssemblerOpInterface_9451::Word64ShiftRightArithmetic(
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
                    ConstOrV_Word64_usize::new_OpIndex(shifted_result),
                    ConstOrV_Word32_u32::new(kAdditiveSafeIntegerFeedbackShift as u32),
                )
                .base
            }
            IrOpcode::kCheckedAdditiveSafeIntegerSub => {
                let shifted_lhs = AssemblerOpInterface_9451::Word64ShiftLeft(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new(kAdditiveSafeIntegerFeedbackShift as u32),
                );
                let shifted_rhs = AssemblerOpInterface_9451::Word64ShiftLeft(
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
                    ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    ConstOrV_Word32_u32::new(kAdditiveSafeIntegerFeedbackShift as u32),
                );
                let shifted_result = AssemblerOpInterface_9451::Word64SignedSubDeoptOnOverflow(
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
                    ConstOrV_Word64_usize::new_Word64(shifted_lhs),
                    ConstOrV_Word64_usize::new_Word64(shifted_rhs),
                    *dominating_frame_state,
                    FeedbackSource::new(),
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                );
                AssemblerOpInterface_9451::Word64ShiftRightArithmetic(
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
                    ConstOrV_Word64_usize::new_OpIndex(shifted_result),
                    ConstOrV_Word32_u32::new(kAdditiveSafeIntegerFeedbackShift as u32),
                )
                .base
            }
            IrOpcode::kCheckedInt64Add => AssemblerOpInterface_9451::Word64SignedAddDeoptOnOverflow(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                *dominating_frame_state,
                FeedbackSource::new(),
                check_for_minus_zero_mode::kDontCheckForMinusZero,
            ),
            IrOpcode::kCheckedInt64Sub => AssemblerOpInterface_9451::Word64SignedSubDeoptOnOverflow(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                *dominating_frame_state,
                FeedbackSource::new(),
                check_for_minus_zero_mode::kDontCheckForMinusZero,
            ),
            IrOpcode::kCheckedInt32Add => AssemblerOpInterface_9451::Word32SignedAddDeoptOnOverflow(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                *dominating_frame_state,
                FeedbackSource::new(),
                check_for_minus_zero_mode::kDontCheckForMinusZero,
            ),
            IrOpcode::kCheckedInt32Sub => AssemblerOpInterface_9451::Word32SignedSubDeoptOnOverflow(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                *dominating_frame_state,
                FeedbackSource::new(),
                check_for_minus_zero_mode::kDontCheckForMinusZero,
            ),
            IrOpcode::kCheckedInt32Mul => {
                let mode = CheckMinusZeroModeOf(Node::op(node));
                AssemblerOpInterface_9451::Word32SignedMulDeoptOnOverflow(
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
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    *dominating_frame_state,
                    FeedbackSource::new(),
                    mode,
                )
            }
            IrOpcode::kCheckedInt64Mul => AssemblerOpInterface_9451::Word64SignedMulDeoptOnOverflow(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                *dominating_frame_state,
                FeedbackSource::new(),
                check_for_minus_zero_mode::kDontCheckForMinusZero,
            ),
            IrOpcode::kCheckedInt32Div => AssemblerOpInterface_9451::Word32SignedDivDeoptOnOverflow(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                *dominating_frame_state,
                FeedbackSource::new(),
                check_for_minus_zero_mode::kDontCheckForMinusZero,
            ),
            IrOpcode::kCheckedInt64Div => AssemblerOpInterface_9451::Word64SignedDivDeoptOnOverflow(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                *dominating_frame_state,
                FeedbackSource::new(),
                check_for_minus_zero_mode::kDontCheckForMinusZero,
            ),
            IrOpcode::kCheckedUint32Div => AssemblerOpInterface_9451::Word32UnsignedDivDeoptOnOverflow(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                *dominating_frame_state,
                FeedbackSource::new(),
                check_for_minus_zero_mode::kDontCheckForMinusZero,
            ),
            IrOpcode::kCheckedInt32Mod => AssemblerOpInterface_9451::Word32SignedModDeoptOnOverflow(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                *dominating_frame_state,
                FeedbackSource::new(),
                check_for_minus_zero_mode::kDontCheckForMinusZero,
            ),
            IrOpcode::kCheckedInt64Mod => AssemblerOpInterface_9451::Word64SignedModDeoptOnOverflow(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                ConstOrV_Word64_usize::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                *dominating_frame_state,
                FeedbackSource::new(),
                check_for_minus_zero_mode::kDontCheckForMinusZero,
            ),
            IrOpcode::kCheckedUint32Mod => AssemblerOpInterface_9451::Word32UnsignedModDeoptOnOverflow(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                *dominating_frame_state,
                FeedbackSource::new(),
                check_for_minus_zero_mode::kDontCheckForMinusZero,
            ),
            IrOpcode::kBigIntAdd => {
                AssemblerOpInterface_9451::BigIntBinop(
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
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    *dominating_frame_state,
                    big_int_binop_op_kind::kAdd,
                )
                .base
            }
            IrOpcode::kBigIntSubtract => {
                AssemblerOpInterface_9451::BigIntBinop(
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
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    *dominating_frame_state,
                    big_int_binop_op_kind::kSub,
                )
                .base
            }
            IrOpcode::kBigIntMultiply => {
                AssemblerOpInterface_9451::BigIntBinop(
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
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    *dominating_frame_state,
                    big_int_binop_op_kind::kMul,
                )
                .base
            }
            IrOpcode::kBigIntDivide => {
                AssemblerOpInterface_9451::BigIntBinop(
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
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    *dominating_frame_state,
                    big_int_binop_op_kind::kDiv,
                )
                .base
            }
            IrOpcode::kBigIntModulus => {
                AssemblerOpInterface_9451::BigIntBinop(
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
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    *dominating_frame_state,
                    big_int_binop_op_kind::kMod,
                )
                .base
            }
            IrOpcode::kBigIntBitwiseAnd => {
                AssemblerOpInterface_9451::BigIntBinop(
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
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    *dominating_frame_state,
                    big_int_binop_op_kind::kBitwiseAnd,
                )
                .base
            }
            IrOpcode::kBigIntBitwiseOr => {
                AssemblerOpInterface_9451::BigIntBinop(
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
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    *dominating_frame_state,
                    big_int_binop_op_kind::kBitwiseOr,
                )
                .base
            }
            IrOpcode::kBigIntBitwiseXor => {
                AssemblerOpInterface_9451::BigIntBinop(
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
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    *dominating_frame_state,
                    big_int_binop_op_kind::kBitwiseXor,
                )
                .base
            }
            IrOpcode::kBigIntShiftLeft => {
                AssemblerOpInterface_9451::BigIntBinop(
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
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    *dominating_frame_state,
                    big_int_binop_op_kind::kShiftLeft,
                )
                .base
            }
            IrOpcode::kBigIntShiftRight => {
                AssemblerOpInterface_9451::BigIntBinop(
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
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    *dominating_frame_state,
                    big_int_binop_op_kind::kShiftRightArithmetic,
                )
                .base
            }
            IrOpcode::kBigIntEqual => {
                AssemblerOpInterface_9451::BigIntEqual(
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
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kBigIntLessThan => {
                AssemblerOpInterface_9451::BigIntLessThan(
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
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kBigIntLessThanOrEqual => {
                AssemblerOpInterface_9451::BigIntLessThanOrEqual(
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
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_BigInt::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kBigIntNegate => {
                AssemblerOpInterface_9451::BigIntNegate(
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
                    Self::Map_BigInt(this, Node::InputAt(node, 0)),
                )
                .base
            }
            IrOpcode::kLoadRootRegister => {
                // Inlined usage of wasm root register operation in JS.
                UniformReducerAdapter_9d63::ReduceLoadRootRegister(
                    &raw mut (*this).assembler.base_ExplicitTruncationReducer_14fc.base,
                )
            }
            IrOpcode::kStringCharCodeAt => {
                AssemblerOpInterface_9451::StringCharCodeAt(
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
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kStringCodePointAt => {
                AssemblerOpInterface_9451::StringCodePointAt(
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
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kStringToLowerCaseIntl => {
                rt::local!(throwing_scope, GraphBuilder_ThrowingScope);
                GraphBuilder_ThrowingScope::ctor(throwing_scope, this, block, is_final_control);
                let _throwing_scope_3 = rt::guard(throwing_scope);
                AssemblerOpInterface_9451::StringToLowerCaseIntl(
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
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_LazyFrameState::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Context::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                )
                .base
            }
            IrOpcode::kStringToUpperCaseIntl => {
                rt::local!(throwing_scope, GraphBuilder_ThrowingScope);
                GraphBuilder_ThrowingScope::ctor(throwing_scope, this, block, is_final_control);
                let _throwing_scope_4 = rt::guard(throwing_scope);
                AssemblerOpInterface_9451::StringToUpperCaseIntl(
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
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_LazyFrameState::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Context::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                )
                .base
            }
            IrOpcode::kStringLocaleCompareIntl => {
                let locale_compare_fn = Self::Map_JSFunction(this, Node::InputAt(node, 0));
                let left = Self::Map_Object(this, Node::InputAt(node, 1));
                let right = Self::Map_Object(this, Node::InputAt(node, 2));
                let locales = Self::Map_Union_String__Undefined(this, Node::InputAt(node, 3));
                let context = Self::Map_Context(this, Node::InputAt(node, 4));
                let frame_state = Self::Map_LazyFrameState(this, Node::InputAt(node, 5));
                rt::local!(throwing_scope, GraphBuilder_ThrowingScope);
                GraphBuilder_ThrowingScope::ctor(throwing_scope, this, block, is_final_control);
                let _throwing_scope_5 = rt::guard(throwing_scope);
                AssemblerOpInterface_9451::StringLocaleCompareIntl(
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
            IrOpcode::kStringLength => {
                AssemblerOpInterface_9451::StringLength(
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
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kStringWrapperLength => {
                let str_ = AssemblerOpInterface_9451::LoadField_String_(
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
                    V_Object::new_JSPrimitiveWrapper(Self::Map_JSPrimitiveWrapper(this, Node::InputAt(node, 0))),
                    &AccessBuilder::ForJSPrimitiveWrapperValue(),
                );
                AssemblerOpInterface_9451::StringLength(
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
                    str_,
                )
                .base
            }
            IrOpcode::kTypedArrayLength => {
                let elements_kind = *OpParameter_ElementsKind(Node::op(node));
                AssemblerOpInterface_9451::TypedArrayLength(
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
                    V_JSTypedArray::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    elements_kind,
                )
                .base
            }
            IrOpcode::kStringIndexOf => {
                AssemblerOpInterface_9451::StringIndexOf(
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
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Smi::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                )
                .base
            }
            IrOpcode::kStringFromCodePointAt => {
                AssemblerOpInterface_9451::StringFromCodePointAt(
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
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kStringSubstring => {
                AssemblerOpInterface_9451::StringSubstring(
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
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                )
                .base
            }
            IrOpcode::kStringConcat => {
                AssemblerOpInterface_9451::StringConcat(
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
                    V_Smi::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                )
                .base
            }
            IrOpcode::kStringEqual => {
                AssemblerOpInterface_9451::StringEqual(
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
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    string_comparison_op_kind::kEqual,
                )
                .base
            }
            IrOpcode::kStringLessThan => {
                AssemblerOpInterface_9451::StringLessThan(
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
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kStringLessThanOrEqual => {
                AssemblerOpInterface_9451::StringLessThanOrEqual(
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
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kStringOrOddballStrictEqual => {
                AssemblerOpInterface_9451::StringOrOddballStrictEqual(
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
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kArgumentsLength => {
                AssemblerOpInterface_9451::ArgumentsLength(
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
                )
                .base
            }
            IrOpcode::kRestLength => {
                AssemblerOpInterface_9451::RestLength(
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
                    FormalParameterCountOf(Node::op(node)),
                )
                .base
            }
            IrOpcode::kNewArgumentsElements => {
                let p: *const NewArgumentsElementsParameters = NewArgumentsElementsParametersOf(Node::op(node));
                AssemblerOpInterface_9451::NewArgumentsElements(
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
                    V_Smi::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    (*p).arguments_type(),
                    (*p).formal_parameter_count(),
                )
                .base
            }
            IrOpcode::kLoadTypedElement => AssemblerOpInterface_9451::LoadTypedElement(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                Self::Map(this, Node::InputAt(node, 0)),
                V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))),
                ExternalArrayTypeOf(Node::op(node)),
            ),
            IrOpcode::kLoadDataViewElement => AssemblerOpInterface_9451::LoadDataViewElement(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))),
                ExternalArrayTypeOf(Node::op(node)),
            ),
            IrOpcode::kLoadStackArgument => {
                AssemblerOpInterface_9451::LoadStackArgument(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kStoreTypedElement => {
                AssemblerOpInterface_9451::StoreTypedElement(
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
                    Self::Map(this, Node::InputAt(node, 0)),
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))),
                    Self::Map(this, Node::InputAt(node, 4)),
                    ExternalArrayTypeOf(Node::op(node)),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kStoreDataViewElement => {
                AssemblerOpInterface_9451::StoreDataViewElement(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    Self::Map(this, Node::InputAt(node, 3)),
                    ConstOrV_Word32_u32::new_OpIndex(Self::Map(this, Node::InputAt(node, 4))),
                    ExternalArrayTypeOf(Node::op(node)),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kTransitionAndStoreElement => {
                AssemblerOpInterface_9451::TransitionAndStoreArrayElement(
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
                    V_JSArray::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Any::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    transition_and_store_array_element_op_kind::kElement,
                    MaybeHandle_Map::new_Map(MapRef::object(&FastMapParameterOf(Node::op(node)))),
                    MaybeHandle_Map::new_Map(MapRef::object(&DoubleMapParameterOf(Node::op(node)))),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kTransitionAndStoreNumberElement => {
                AssemblerOpInterface_9451::TransitionAndStoreArrayElement(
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
                    V_JSArray::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Any::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    transition_and_store_array_element_op_kind::kNumberElement,
                    MaybeHandle_Map::new(),
                    MaybeHandle_Map::new_Map(MapRef::object(&DoubleMapParameterOf(Node::op(node)))),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kTransitionAndStoreNonNumberElement => {
                let mut kind: TransitionAndStoreArrayElementOp_Kind =
                    if Type::Is(&ValueTypeParameterOf(Node::op(node)), Type::BooleanOrNullOrUndefined()) {
                        transition_and_store_array_element_op_kind::kOddballElement
                    } else {
                        transition_and_store_array_element_op_kind::kNonNumberElement
                    };
                AssemblerOpInterface_9451::TransitionAndStoreArrayElement(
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
                    V_JSArray::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Any::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    kind,
                    MaybeHandle_Map::new_Map(MapRef::object(&FastMapParameterOf(Node::op(node)))),
                    MaybeHandle_Map::new(),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kStoreSignedSmallElement => {
                AssemblerOpInterface_9451::StoreSignedSmallElement(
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
                    V_JSArray::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kCompareMaps => {
                let maps: *const ZoneCompactSet_MapRef = CompareMapsParametersOf(Node::op(node));
                AssemblerOpInterface_9451::CompareMaps(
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
                    V_HeapObject::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    OptionalV_Map::new(),
                    *maps,
                )
                .base
            }
            IrOpcode::kCheckMaps => {
                let p: *const CheckMapsParameters = CheckMapsParametersOf(Node::op(node));
                AssemblerOpInterface_9451::CheckMaps(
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
                    V_HeapObject::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    OptionalV_Map::new(),
                    *CheckMapsParameters::maps(p),
                    CheckMapsParameters::flags(p),
                    *CheckMapsParameters::feedback(p),
                );
                OpIndex::new()
            }
            IrOpcode::kCheckHomomorphic => {
                let p: *const CheckHomomorphicParameters = CheckHomomorphicParametersOf(Node::op(node));
                AssemblerOpInterface_9451::CheckHomomorphic(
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
                    V_HeapObject::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    CheckHomomorphicParameters::name(p),
                    CheckHomomorphicParameters::homomorphic_array(p),
                    CheckHomomorphicParameters::handler_value(p),
                    CheckHomomorphicParameters::check_heap_object(p),
                    *CheckHomomorphicParameters::feedback(p),
                );
                OpIndex::new()
            }
            IrOpcode::kCheckedUint32Bounds | IrOpcode::kCheckedUint64Bounds => {
                let mut rep: WordRepresentation = if Node::opcode(node) == IrOpcode::kCheckedUint32Bounds {
                    WordRepresentation::Word32()
                } else {
                    WordRepresentation::Word64()
                };
                let params: *const CheckBoundsParameters = CheckBoundsParametersOf(Node::op(node));
                let index = Self::Map(this, Node::InputAt(node, 0));
                let limit = Self::Map(this, Node::InputAt(node, 1));
                let check = V_Word32::new_OpIndex(AssemblerOpInterface_9451::UintLessThan(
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
                    index,
                    limit,
                    rep.base,
                ));
                if op_and_CheckBoundsFlags_ref_CheckBoundsFlag(
                    CheckBoundsParameters::flags(params),
                    check_bounds_flag::kAbortOnOutOfBounds,
                )
                .to_u8()
                    != 0
                {
                    {
                        let mut state = rt::room!(AssemblerOpInterface_9451_ControlFlowHelper_IfState);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface_9451::ControlFlowHelper_EndIf(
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
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterface_9451::ControlFlowHelper_BindIfNot(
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
                                    ConditionWithHint::new(check, branch_hint::kTrue),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                AssemblerOpInterface_9451::Unreachable(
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
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterface_9451::ControlFlowHelper_FinishIfBlock(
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
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                } else {
                    AssemblerOpInterface_9451::DeoptimizeIfNot_DeoptimizeReason(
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
                        check,
                        *dominating_frame_state,
                        deoptimize_reason::kOutOfBounds,
                        CheckParameters::feedback(CheckBoundsParameters::check_parameters(params)),
                    );
                }
                index
            }
            IrOpcode::kCheckIf => {
                let params: *const CheckIfParameters = CheckIfParametersOf(Node::op(node));
                AssemblerOpInterface_9451::DeoptimizeIfNot_DeoptimizeReason(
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
                    V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    CheckIfParameters::reason(params),
                    CheckIfParameters::feedback(params),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kCheckClosure => {
                AssemblerOpInterface_9451::CheckedClosure(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    *dominating_frame_state,
                    FeedbackCellOf(Node::op(node)),
                )
                .base
            }
            IrOpcode::kCheckEqualsSymbol => {
                AssemblerOpInterface_9451::DeoptimizeIfNot_DeoptimizeReason(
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
                    AssemblerOpInterface_9451::TaggedEqual(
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
                        V_MaybeObject::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                        V_MaybeObject::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    ),
                    *dominating_frame_state,
                    deoptimize_reason::kWrongName,
                    &FeedbackSource::new(),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kCheckEqualsInternalizedString => {
                AssemblerOpInterface_9451::CheckEqualsInternalizedString(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    *dominating_frame_state,
                );
                OpIndex::Invalid()
            }
            IrOpcode::kCheckFloat64Hole => {
                let mut value = V_Float64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                // TODO(tebbi): If we did partial block cloning, we could emit a
                // `DeoptimizeIf` operation here. Alternatively, we could use a branch and
                // a separate block with an unconditional `Deoptimize`.
                AssemblerOpInterface_9451::ChangeOrDeopt(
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
                    V_Untagged::new_Float64(value),
                    *dominating_frame_state,
                    change_or_deopt_op_kind::kFloat64NotHole,
                    check_for_minus_zero_mode::kDontCheckForMinusZero,
                    *CheckFloat64HoleParameters::feedback(CheckFloat64HoleParametersOf(Node::op(node))),
                )
                .base
            }
            IrOpcode::kCheckNotTaggedHole => {
                let mut value = V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                AssemblerOpInterface_9451::DeoptimizeIf_DeoptimizeReason(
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
                    AssemblerOpInterface_9451::TaggedEqual(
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
                        V_MaybeObject::new_Object(value),
                        V_MaybeObject::new_TheHole(AssemblerOpInterface_9451::HeapConstant_TheHole(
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
                            FactoryBase_Factory::the_hole_value(
                                Isolate::factory((*this).isolate) as *mut FactoryBase_Factory
                            ),
                        )),
                    ),
                    *dominating_frame_state,
                    deoptimize_reason::kHole,
                    &FeedbackSource::new(),
                );
                value.base
            }
            IrOpcode::kLoadMessage => {
                AssemblerOpInterface_9451::LoadMessage(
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
                    V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kStoreMessage => {
                AssemblerOpInterface_9451::StoreMessage(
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
                    V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kSameValue => {
                AssemblerOpInterface_9451::SameValue(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    same_value_op_mode::kSameValue,
                )
                .base
            }
            IrOpcode::kSameValueNumbersOnly => {
                AssemblerOpInterface_9451::SameValue(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    same_value_op_mode::kSameValueNumbersOnly,
                )
                .base
            }
            IrOpcode::kNumberSameValue => {
                AssemblerOpInterface_9451::Float64SameValue(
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
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ConstOrV_Float64_f64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kTypeOf => {
                AssemblerOpInterface_9451::CallBuiltin_Typeof(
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
                    &builtin_Typeof_Arguments {
                        object: V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    },
                )
                .base
            }
            IrOpcode::kFastApiCall => {
                let n = FastApiCallNode::new(node);
                let params: *const FastApiCallParameters = n.Parameters();
                let c_function = FastApiCallParameters::c_function(params);
                let c_arg_count = FastApiCallParameters::argument_count(params) as i32;
                rt::local!(slow_call_arguments, SmallVector_OpIndex_16);
                SmallVector_OpIndex_16::ctor(slow_call_arguments);
                let _slow_call_arguments = rt::guard(slow_call_arguments);
                let slow_call_callee = Self::Map(this, n.SlowCallArgument(0).to_Node_ptr());
                for i in 1..n.SlowCallArgumentCount() {
                    SmallVector_OpIndex_16::push_back(
                        slow_call_arguments,
                        Self::Map(this, n.SlowCallArgument(i).to_Node_ptr()),
                    );
                }
                let frame_state = V_LazyFrameState::Cast(*SmallVector_OpIndex_16::back(slow_call_arguments));
                let convert_fallback_return = GraphBuilder_Process_Lambda { this_: this };
                // Prepare FastCallApiOp parameters.
                rt::local!(arguments, SmallVector_OpIndex_16);
                SmallVector_OpIndex_16::ctor(arguments);
                let _arguments_3 = rt::guard(arguments);
                for i in 0..c_arg_count {
                    SmallVector_OpIndex_16::push_back(
                        arguments,
                        Self::Map(this, NodeProperties::GetValueInput(node, i)),
                    );
                }
                let data_argument = V_Object::new_OpIndex(Self::Map(this, n.CallbackData().to_Node_ptr()));
                let context = V_Context::new_OpIndex(Self::Map(this, n.Context().to_Node_ptr()));
                let parameters = crate::src::compiler::turboshaft::operations::FastApiCallParameters::Create(
                    c_function,
                    Assembler_ee4f::graph_zone(Self::Asm(this)),
                );
                // There is one return in addition to the return value of the C function,
                // which indicates if a fast API call actually happened.
                let return_type = *CFunctionInfo::ReturnInfo((*parameters).c_signature());
                let return_count: i32 = 2;
                // Allocate the out_reps vector in the zone, so that it lives through the
                // whole compilation.
                let out_reps = Zone::AllocateVector_488e((*this).graph_zone, return_count as usize);
                *out_reps.op_index(0) = RegisterRepresentation::Word32();
                *out_reps.op_index(1) = RegisterRepresentation::FromCTypeInfo(
                    return_type,
                    (*(*parameters).c_signature()).GetInt64Representation(),
                );
                rt::local!(throwing_scope, GraphBuilder_ThrowingScope);
                GraphBuilder_ThrowingScope::ctor(throwing_scope, this, block, is_final_control);
                let _throwing_scope_6 = rt::guard(throwing_scope);
                let fast_call_result = V_Tuple_Word32_Any::new_OpIndex(AssemblerOpInterface_9451::FastApiCall(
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
                    frame_state,
                    data_argument,
                    context,
                    VectorOf_SmallVector_OpIndex_16_ref(arguments).to_Vector_const_OpIndex_OpIndex(),
                    parameters,
                    out_reps.to_Vector_const_RegisterRepresentation_RegisterRepresentation(),
                ));
                let result_state = AssemblerOpInterface_9451::Projection_0_Word32_Any(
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
                    fast_call_result,
                );
                let result_value = AssemblerOpInterface_9451::Projection_1_Word32_Any(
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
                    fast_call_result,
                    *out_reps.op_index(1),
                );
                let result = VariableReducer_fdf2::NewVariable(
                    &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base,
                    (*out_reps.op_index(1)).base,
                );
                VariableReducer_fdf2::SetVariable(
                    &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base,
                    result,
                    result_value.base,
                );
                {
                    let mut state = rt::room!(AssemblerOpInterface_9451_ControlFlowHelper_IfState);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface_9451::ControlFlowHelper_EndIf(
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
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface_9451::ControlFlowHelper_BindIf(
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
                                ConditionWithHint::new(
                                    AssemblerOpInterface_9451::Word32Equal(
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
                                        ConstOrV_Word32_u32::new_Word32(result_state),
                                        ConstOrV_Word32_u32::new(FastApiCallOp::kFailureValue),
                                    ),
                                    branch_hint::kFalse,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            let fallback_result = V_Object::Cast_AnyOrNone(AssemblerOpInterface_9451::Call_AnyOrNone(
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
                                V_CallTarget::new_OpIndex(slow_call_callee),
                                OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                                VectorOf_SmallVector_OpIndex_16_ref(slow_call_arguments)
                                    .to_Vector_const_OpIndex_OpIndex(),
                                TSCallDescriptor::Create(
                                    FastApiCallParameters::descriptor(params),
                                    CanThrow::new(true),
                                    LazyDeoptOnThrow::new(false),
                                    Assembler_ee4f::graph_zone(Self::Asm(this)),
                                    std::ptr::null::<JSWasmCallParameters>(),
                                ),
                                OpEffects::new().CanCallAnything(),
                            ));
                            GraphBuilder_Process_Lambda::call(
                                &raw const convert_fallback_return,
                                result,
                                (*(*parameters).c_signature()).GetInt64Representation(),
                                return_type.GetType(),
                                fallback_result,
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface_9451::ControlFlowHelper_FinishIfBlock(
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
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                let mut value = V_Any::new_OpIndex(VariableReducer_fdf2::GetVariable(
                    &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base,
                    result,
                ));
                value.base
            }
            IrOpcode::kRuntimeAbort => {
                AssemblerOpInterface_9451::RuntimeAbort(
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
                    AbortReasonOf(Node::op(node)),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kDateNow => {
                AssemblerOpInterface_9451::CallRuntime_DateCurrentTime(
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
                    AssemblerOpInterface_9451::NoContextConstant(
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
                    ),
                    &CallDescriptorBuilder_NoArguments { _empty: 0 },
                )
                .base
            }
            IrOpcode::kEnsureWritableFastElements => {
                AssemblerOpInterface_9451::EnsureWritableFastElements(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kMaybeGrowFastElements => {
                let params: *const GrowFastElementsParameters = GrowFastElementsParametersOf(Node::op(node));
                AssemblerOpInterface_9451::MaybeGrowFastElements(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))),
                    *dominating_frame_state,
                    GrowFastElementsParameters::mode(params),
                    *GrowFastElementsParameters::feedback(params),
                )
                .base
            }
            IrOpcode::kTransitionElementsKind => {
                AssemblerOpInterface_9451::TransitionElementsKind(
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
                    V_HeapObject::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    ElementsTransitionOf(Node::op(node)),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kTransitionElementsKindOrCheckMap => {
                let receiver = V_HeapObject::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let map = AssemblerOpInterface_9451::LoadMapField(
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
                    V_Object::new_HeapObject(receiver),
                    SharedFlag::base_new_bool_ref_758fd(false),
                );
                AssemblerOpInterface_9451::TransitionElementsKindOrCheckMap(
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
                    receiver,
                    map,
                    *dominating_frame_state,
                    ElementsTransitionWithMultipleSourcesOf(Node::op(node)),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kAssertType => {
                let mut type_ = *OpParameter_Type(Node::op(node));
                rt::check!(Type::CanBeAsserted(&raw const type_), V8_Fatal, c"type.CanBeAsserted()");
                let mut allocated_type = V_TurbofanType::new();
                {
                    let mut unparked_scope = optional_UnparkedScope::new();
                    let _unparked_scope = rt::guard(&raw mut unparked_scope);
                    if LocalHeap::IsParked(LocalHeap::Current()) {
                        optional_UnparkedScope::emplace_LocalIsolate_ptr_0(
                            &raw mut unparked_scope,
                            &mut Isolate::main_thread_local_isolate((*this).isolate),
                        );
                    }
                    allocated_type = AssemblerOpInterface_9451::HeapConstant_TurbofanType(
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
                        Type::AllocateOnHeap(&raw mut type_, Isolate::factory((*this).isolate)),
                    );
                }
                AssemblerOpInterface_9451::CallBuiltin_CheckTurbofanType(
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
                    AssemblerOpInterface_9451::NoContextConstant(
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
                    ),
                    &builtin_CheckTurbofanType_Arguments {
                        value: V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                        expected_type: allocated_type,
                        node_id: AssemblerOpInterface_9451::TagSmi(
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
                            ConstOrV_Word32_u32::new(Node::id(node)),
                        ),
                    },
                );
                OpIndex::Invalid()
            }
            IrOpcode::kFindOrderedHashMapEntry => {
                AssemblerOpInterface_9451::FindOrderedHashMapEntry(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Smi::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFindOrderedHashSetEntry => {
                AssemblerOpInterface_9451::FindOrderedHashSetEntry(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Smi::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kFindOrderedHashMapEntryForInt32Key => {
                AssemblerOpInterface_9451::FindOrderedHashMapEntryForInt32Key(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
            IrOpcode::kWeakCollectionGet => {
                AssemblerOpInterface_9451::WeakCollectionGet(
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
                    V_JSWeakCollection::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                )
                .base
            }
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
                AssemblerOpInterface_9451::AbortCSADcheck(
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
                    V_String_::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kDebugBreak => {
                AssemblerOpInterface_9451::DebugBreak(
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
                );
                OpIndex::Invalid()
            }
            IrOpcode::kComment => {
                AssemblerOpInterface_9451::Comment(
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
                    *OpParameter_const_i8_ptr(Node::op(node)),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kAssert => {
                let p: *const AssertParameters = AssertParametersOf(Node::op(node));
                OpIndex::Invalid()
            }
            IrOpcode::kBitcastTaggedToWordForTagAndSmiBits => {
                AssemblerOpInterface_9451::BitcastTaggedToWordPtrForTagAndSmiBits(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
            IrOpcode::kBitcastWordToTaggedSigned => {
                AssemblerOpInterface_9451::BitcastWordPtrToSmi(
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
                    V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                )
                .base
            }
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
                    result_rep = if Node::opcode(node) == IrOpcode::kWord32AtomicLoad {
                        RegisterRepresentation::Word32()
                    } else {
                        RegisterRepresentation::Word64()
                    };
                    return AssemblerOpInterface_9451::TaggedBitcast(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, AssemblerOpInterface_9451::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_2a990(&raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, base, OptionalOpIndex::new_OpIndex(offset), kind, MemoryRepresentation::FromRegisterRepresentation(result_rep, true), result_rep, 0, 0), result_rep, RegisterRepresentation::Tagged(), tagged_bitcast_op_kind::kAny);
                }
                AssemblerOpInterface_9451::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_2a990(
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
                    base,
                    OptionalOpIndex::new_OpIndex(offset),
                    kind,
                    MemoryRepresentation::FromMachineType(p.representation()),
                    result_rep,
                    0,
                    0,
                )
            }
            IrOpcode::kWord32AtomicStore | IrOpcode::kWord64AtomicStore => {
                let mut base = Self::Map(this, Node::InputAt(node, 0));
                let mut offset = Self::Map(this, Node::InputAt(node, 1));
                let mut value = Self::Map(this, Node::InputAt(node, 2));
                let p: *const AtomicStoreParameters = AtomicStoreParametersOf(Node::op(node));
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
                AssemblerOpInterface_9451::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_89a39(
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
                    base,
                    OptionalOpIndex::new_OpIndex(offset),
                    value,
                    kind,
                    MemoryRepresentation::FromMachineRepresentation((*p).representation()),
                    (*p).write_barrier_kind(),
                    optional_AtomicMemoryOrder::new_AtomicMemoryOrder_0((*p).order()),
                    0,
                    0,
                    true,
                    kTrustedPointerNullTag,
                );
                OpIndex::Invalid()
            }
            IrOpcode::kWord32AtomicAdd
            | IrOpcode::kWord32AtomicSub
            | IrOpcode::kWord32AtomicAnd
            | IrOpcode::kWord32AtomicOr
            | IrOpcode::kWord32AtomicXor
            | IrOpcode::kWord32AtomicExchange
            | IrOpcode::kWord32AtomicCompareExchange
            | IrOpcode::kWord64AtomicAdd
            | IrOpcode::kWord64AtomicSub
            | IrOpcode::kWord64AtomicAnd
            | IrOpcode::kWord64AtomicOr
            | IrOpcode::kWord64AtomicXor
            | IrOpcode::kWord64AtomicExchange
            | IrOpcode::kWord64AtomicCompareExchange => {
                let mut input_index: i32 = 0;
                let mut base = Self::Map(this, Node::InputAt(node, input_index));
                input_index = input_index.wrapping_add(1);
                let mut offset = Self::Map(this, Node::InputAt(node, input_index));
                input_index = input_index.wrapping_add(1);
                let mut expected = OpIndex::new();
                if Node::opcode(node) == IrOpcode::kWord32AtomicCompareExchange
                    || Node::opcode(node) == IrOpcode::kWord64AtomicCompareExchange
                {
                    expected = Self::Map(this, Node::InputAt(node, input_index));
                    input_index = input_index.wrapping_add(1);
                }
                let mut value = Self::Map(this, Node::InputAt(node, input_index));
                input_index = input_index.wrapping_add(1);
                let p = AtomicOpParametersOf(Node::op(node));
                match Node::opcode(node) {
                    IrOpcode::kWord32AtomicAdd => AssemblerOpInterface_9451::AtomicRMW(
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
                        V_Any::new_OpIndex(base),
                        V_Word64::new_OpIndex(offset),
                        value,
                        atomic_rmw_op_bin_op::kAdd,
                        RegisterRepresentation::Word32(),
                        MemoryRepresentation::FromMachineType(p.type_()),
                        p.kind(),
                        RegisterRepresentation::WordPtr(),
                    ),
                    IrOpcode::kWord32AtomicSub => AssemblerOpInterface_9451::AtomicRMW(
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
                        V_Any::new_OpIndex(base),
                        V_Word64::new_OpIndex(offset),
                        value,
                        atomic_rmw_op_bin_op::kSub,
                        RegisterRepresentation::Word32(),
                        MemoryRepresentation::FromMachineType(p.type_()),
                        p.kind(),
                        RegisterRepresentation::WordPtr(),
                    ),
                    IrOpcode::kWord32AtomicAnd => AssemblerOpInterface_9451::AtomicRMW(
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
                        V_Any::new_OpIndex(base),
                        V_Word64::new_OpIndex(offset),
                        value,
                        atomic_rmw_op_bin_op::kAnd,
                        RegisterRepresentation::Word32(),
                        MemoryRepresentation::FromMachineType(p.type_()),
                        p.kind(),
                        RegisterRepresentation::WordPtr(),
                    ),
                    IrOpcode::kWord32AtomicOr => AssemblerOpInterface_9451::AtomicRMW(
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
                        V_Any::new_OpIndex(base),
                        V_Word64::new_OpIndex(offset),
                        value,
                        atomic_rmw_op_bin_op::kOr,
                        RegisterRepresentation::Word32(),
                        MemoryRepresentation::FromMachineType(p.type_()),
                        p.kind(),
                        RegisterRepresentation::WordPtr(),
                    ),
                    IrOpcode::kWord32AtomicXor => AssemblerOpInterface_9451::AtomicRMW(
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
                        V_Any::new_OpIndex(base),
                        V_Word64::new_OpIndex(offset),
                        value,
                        atomic_rmw_op_bin_op::kXor,
                        RegisterRepresentation::Word32(),
                        MemoryRepresentation::FromMachineType(p.type_()),
                        p.kind(),
                        RegisterRepresentation::WordPtr(),
                    ),
                    IrOpcode::kWord32AtomicExchange => AssemblerOpInterface_9451::AtomicRMW(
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
                        V_Any::new_OpIndex(base),
                        V_Word64::new_OpIndex(offset),
                        value,
                        atomic_rmw_op_bin_op::kExchange,
                        RegisterRepresentation::Word32(),
                        MemoryRepresentation::FromMachineType(p.type_()),
                        p.kind(),
                        RegisterRepresentation::WordPtr(),
                    ),
                    IrOpcode::kWord64AtomicAdd => AssemblerOpInterface_9451::AtomicRMW(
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
                        V_Any::new_OpIndex(base),
                        V_Word64::new_OpIndex(offset),
                        value,
                        atomic_rmw_op_bin_op::kAdd,
                        RegisterRepresentation::Word64(),
                        MemoryRepresentation::FromMachineType(p.type_()),
                        p.kind(),
                        RegisterRepresentation::WordPtr(),
                    ),
                    IrOpcode::kWord64AtomicSub => AssemblerOpInterface_9451::AtomicRMW(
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
                        V_Any::new_OpIndex(base),
                        V_Word64::new_OpIndex(offset),
                        value,
                        atomic_rmw_op_bin_op::kSub,
                        RegisterRepresentation::Word64(),
                        MemoryRepresentation::FromMachineType(p.type_()),
                        p.kind(),
                        RegisterRepresentation::WordPtr(),
                    ),
                    IrOpcode::kWord64AtomicAnd => AssemblerOpInterface_9451::AtomicRMW(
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
                        V_Any::new_OpIndex(base),
                        V_Word64::new_OpIndex(offset),
                        value,
                        atomic_rmw_op_bin_op::kAnd,
                        RegisterRepresentation::Word64(),
                        MemoryRepresentation::FromMachineType(p.type_()),
                        p.kind(),
                        RegisterRepresentation::WordPtr(),
                    ),
                    IrOpcode::kWord64AtomicOr => AssemblerOpInterface_9451::AtomicRMW(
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
                        V_Any::new_OpIndex(base),
                        V_Word64::new_OpIndex(offset),
                        value,
                        atomic_rmw_op_bin_op::kOr,
                        RegisterRepresentation::Word64(),
                        MemoryRepresentation::FromMachineType(p.type_()),
                        p.kind(),
                        RegisterRepresentation::WordPtr(),
                    ),
                    IrOpcode::kWord64AtomicXor => AssemblerOpInterface_9451::AtomicRMW(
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
                        V_Any::new_OpIndex(base),
                        V_Word64::new_OpIndex(offset),
                        value,
                        atomic_rmw_op_bin_op::kXor,
                        RegisterRepresentation::Word64(),
                        MemoryRepresentation::FromMachineType(p.type_()),
                        p.kind(),
                        RegisterRepresentation::WordPtr(),
                    ),
                    IrOpcode::kWord64AtomicExchange => AssemblerOpInterface_9451::AtomicRMW(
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
                        V_Any::new_OpIndex(base),
                        V_Word64::new_OpIndex(offset),
                        value,
                        atomic_rmw_op_bin_op::kExchange,
                        RegisterRepresentation::Word64(),
                        MemoryRepresentation::FromMachineType(p.type_()),
                        p.kind(),
                        RegisterRepresentation::WordPtr(),
                    ),
                    IrOpcode::kWord32AtomicCompareExchange => AssemblerOpInterface_9451::AtomicCompareExchange(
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
                        V_Any::new_OpIndex(base),
                        V_Word64::new_OpIndex(offset),
                        expected,
                        value,
                        RegisterRepresentation::Word32(),
                        MemoryRepresentation::FromMachineType(p.type_()),
                        p.kind(),
                        RegisterRepresentation::WordPtr(),
                    ),
                    IrOpcode::kWord64AtomicCompareExchange => AssemblerOpInterface_9451::AtomicCompareExchange(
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
                        V_Any::new_OpIndex(base),
                        V_Word64::new_OpIndex(offset),
                        expected,
                        value,
                        RegisterRepresentation::Word64(),
                        MemoryRepresentation::FromMachineType(p.type_()),
                        p.kind(),
                        RegisterRepresentation::WordPtr(),
                    ),
                    _ => rt::fatal!(V8_Fatal, c"unreachable code"),
                }
            }
            IrOpcode::kWord32AtomicPairLoad => AssemblerOpInterface_9451::AtomicWord32PairLoad(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                OptionalV_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                0,
            ),
            IrOpcode::kWord32AtomicPairStore => AssemblerOpInterface_9451::AtomicWord32PairStore(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                OptionalV_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))),
                0,
            ),
            IrOpcode::kWord32AtomicPairAdd => AssemblerOpInterface_9451::AtomicWord32PairBinop(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                OptionalV_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))),
                atomic_rmw_op_bin_op::kAdd,
                0,
            ),
            IrOpcode::kWord32AtomicPairSub => AssemblerOpInterface_9451::AtomicWord32PairBinop(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                OptionalV_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))),
                atomic_rmw_op_bin_op::kSub,
                0,
            ),
            IrOpcode::kWord32AtomicPairAnd => AssemblerOpInterface_9451::AtomicWord32PairBinop(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                OptionalV_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))),
                atomic_rmw_op_bin_op::kAnd,
                0,
            ),
            IrOpcode::kWord32AtomicPairOr => AssemblerOpInterface_9451::AtomicWord32PairBinop(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                OptionalV_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))),
                atomic_rmw_op_bin_op::kOr,
                0,
            ),
            IrOpcode::kWord32AtomicPairXor => AssemblerOpInterface_9451::AtomicWord32PairBinop(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                OptionalV_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))),
                atomic_rmw_op_bin_op::kXor,
                0,
            ),
            IrOpcode::kWord32AtomicPairExchange => AssemblerOpInterface_9451::AtomicWord32PairBinop(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                OptionalV_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))),
                atomic_rmw_op_bin_op::kExchange,
                0,
            ),
            IrOpcode::kWord32AtomicPairCompareExchange => AssemblerOpInterface_9451::AtomicWord32PairCompareExchange(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                OptionalV_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 4))),
                V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 5))),
                V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 3))),
                0,
            ),
            IrOpcode::kMemoryBarrier => AssemblerOpInterface_9451::MemoryBarrier(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
                *OpParameter_AtomicMemoryOrder(Node::op(node)),
            ),
            IrOpcode::kI8x16Eq => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI8x16Eq,
                )
                .base
            }
            IrOpcode::kI8x16Ne => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI8x16Ne,
                )
                .base
            }
            IrOpcode::kI8x16GtS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI8x16GtS,
                )
                .base
            }
            IrOpcode::kI8x16GtU => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI8x16GtU,
                )
                .base
            }
            IrOpcode::kI8x16GeS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI8x16GeS,
                )
                .base
            }
            IrOpcode::kI8x16GeU => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI8x16GeU,
                )
                .base
            }
            IrOpcode::kI16x8Eq => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8Eq,
                )
                .base
            }
            IrOpcode::kI16x8Ne => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8Ne,
                )
                .base
            }
            IrOpcode::kI16x8GtS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8GtS,
                )
                .base
            }
            IrOpcode::kI16x8GtU => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8GtU,
                )
                .base
            }
            IrOpcode::kI16x8GeS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8GeS,
                )
                .base
            }
            IrOpcode::kI16x8GeU => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8GeU,
                )
                .base
            }
            IrOpcode::kI32x4Eq => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI32x4Eq,
                )
                .base
            }
            IrOpcode::kI32x4Ne => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI32x4Ne,
                )
                .base
            }
            IrOpcode::kI32x4GtS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI32x4GtS,
                )
                .base
            }
            IrOpcode::kI32x4GtU => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI32x4GtU,
                )
                .base
            }
            IrOpcode::kI32x4GeS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI32x4GeS,
                )
                .base
            }
            IrOpcode::kI32x4GeU => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI32x4GeU,
                )
                .base
            }
            IrOpcode::kF32x4Eq => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF32x4Eq,
                )
                .base
            }
            IrOpcode::kF32x4Ne => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF32x4Ne,
                )
                .base
            }
            IrOpcode::kF32x4Lt => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF32x4Lt,
                )
                .base
            }
            IrOpcode::kF32x4Le => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF32x4Le,
                )
                .base
            }
            IrOpcode::kF64x2Eq => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF64x2Eq,
                )
                .base
            }
            IrOpcode::kF64x2Ne => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF64x2Ne,
                )
                .base
            }
            IrOpcode::kF64x2Lt => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF64x2Lt,
                )
                .base
            }
            IrOpcode::kF64x2Le => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF64x2Le,
                )
                .base
            }
            IrOpcode::kS128And => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kS128And,
                )
                .base
            }
            IrOpcode::kS128AndNot => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kS128AndNot,
                )
                .base
            }
            IrOpcode::kS128Or => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kS128Or,
                )
                .base
            }
            IrOpcode::kS128Xor => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kS128Xor,
                )
                .base
            }
            IrOpcode::kI8x16SConvertI16x8 => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI8x16SConvertI16x8,
                )
                .base
            }
            IrOpcode::kI8x16UConvertI16x8 => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI8x16UConvertI16x8,
                )
                .base
            }
            IrOpcode::kI8x16Add => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI8x16Add,
                )
                .base
            }
            IrOpcode::kI8x16AddSatS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI8x16AddSatS,
                )
                .base
            }
            IrOpcode::kI8x16AddSatU => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI8x16AddSatU,
                )
                .base
            }
            IrOpcode::kI8x16Sub => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI8x16Sub,
                )
                .base
            }
            IrOpcode::kI8x16SubSatS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI8x16SubSatS,
                )
                .base
            }
            IrOpcode::kI8x16SubSatU => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI8x16SubSatU,
                )
                .base
            }
            IrOpcode::kI8x16MinS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI8x16MinS,
                )
                .base
            }
            IrOpcode::kI8x16MinU => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI8x16MinU,
                )
                .base
            }
            IrOpcode::kI8x16MaxS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI8x16MaxS,
                )
                .base
            }
            IrOpcode::kI8x16MaxU => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI8x16MaxU,
                )
                .base
            }
            IrOpcode::kI8x16RoundingAverageU => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI8x16RoundingAverageU,
                )
                .base
            }
            IrOpcode::kI16x8Q15MulRSatS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8Q15MulRSatS,
                )
                .base
            }
            IrOpcode::kI16x8SConvertI32x4 => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8SConvertI32x4,
                )
                .base
            }
            IrOpcode::kI16x8UConvertI32x4 => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8UConvertI32x4,
                )
                .base
            }
            IrOpcode::kI16x8Add => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8Add,
                )
                .base
            }
            IrOpcode::kI16x8AddSatS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8AddSatS,
                )
                .base
            }
            IrOpcode::kI16x8AddSatU => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8AddSatU,
                )
                .base
            }
            IrOpcode::kI16x8Sub => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8Sub,
                )
                .base
            }
            IrOpcode::kI16x8SubSatS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8SubSatS,
                )
                .base
            }
            IrOpcode::kI16x8SubSatU => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8SubSatU,
                )
                .base
            }
            IrOpcode::kI16x8Mul => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8Mul,
                )
                .base
            }
            IrOpcode::kI16x8MinS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8MinS,
                )
                .base
            }
            IrOpcode::kI16x8MinU => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8MinU,
                )
                .base
            }
            IrOpcode::kI16x8MaxS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8MaxS,
                )
                .base
            }
            IrOpcode::kI16x8MaxU => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8MaxU,
                )
                .base
            }
            IrOpcode::kI16x8RoundingAverageU => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8RoundingAverageU,
                )
                .base
            }
            IrOpcode::kI32x4Add => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI32x4Add,
                )
                .base
            }
            IrOpcode::kI32x4Sub => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI32x4Sub,
                )
                .base
            }
            IrOpcode::kI32x4Mul => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI32x4Mul,
                )
                .base
            }
            IrOpcode::kI32x4MinS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI32x4MinS,
                )
                .base
            }
            IrOpcode::kI32x4MinU => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI32x4MinU,
                )
                .base
            }
            IrOpcode::kI32x4MaxS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI32x4MaxS,
                )
                .base
            }
            IrOpcode::kI32x4MaxU => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI32x4MaxU,
                )
                .base
            }
            IrOpcode::kI32x4DotI16x8S => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI32x4DotI16x8S,
                )
                .base
            }
            IrOpcode::kI64x2Add => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI64x2Add,
                )
                .base
            }
            IrOpcode::kI64x2Sub => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI64x2Sub,
                )
                .base
            }
            IrOpcode::kI64x2Mul => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI64x2Mul,
                )
                .base
            }
            IrOpcode::kI64x2Eq => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI64x2Eq,
                )
                .base
            }
            IrOpcode::kI64x2Ne => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI64x2Ne,
                )
                .base
            }
            IrOpcode::kI64x2GtS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI64x2GtS,
                )
                .base
            }
            IrOpcode::kI64x2GeS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI64x2GeS,
                )
                .base
            }
            IrOpcode::kF32x4Add => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF32x4Add,
                )
                .base
            }
            IrOpcode::kF32x4Sub => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF32x4Sub,
                )
                .base
            }
            IrOpcode::kF32x4Mul => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF32x4Mul,
                )
                .base
            }
            IrOpcode::kF32x4Div => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF32x4Div,
                )
                .base
            }
            IrOpcode::kF32x4Min => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF32x4Min,
                )
                .base
            }
            IrOpcode::kF32x4Max => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF32x4Max,
                )
                .base
            }
            IrOpcode::kF32x4Pmin => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF32x4Pmin,
                )
                .base
            }
            IrOpcode::kF32x4Pmax => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF32x4Pmax,
                )
                .base
            }
            IrOpcode::kF64x2Add => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF64x2Add,
                )
                .base
            }
            IrOpcode::kF64x2Sub => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF64x2Sub,
                )
                .base
            }
            IrOpcode::kF64x2Mul => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF64x2Mul,
                )
                .base
            }
            IrOpcode::kF64x2Div => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF64x2Div,
                )
                .base
            }
            IrOpcode::kF64x2Min => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF64x2Min,
                )
                .base
            }
            IrOpcode::kF64x2Max => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF64x2Max,
                )
                .base
            }
            IrOpcode::kF64x2Pmin => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF64x2Pmin,
                )
                .base
            }
            IrOpcode::kF64x2Pmax => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF64x2Pmax,
                )
                .base
            }
            IrOpcode::kF32x4RelaxedMin => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF32x4RelaxedMin,
                )
                .base
            }
            IrOpcode::kF32x4RelaxedMax => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF32x4RelaxedMax,
                )
                .base
            }
            IrOpcode::kF64x2RelaxedMin => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF64x2RelaxedMin,
                )
                .base
            }
            IrOpcode::kF64x2RelaxedMax => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kF64x2RelaxedMax,
                )
                .base
            }
            IrOpcode::kI16x8RelaxedQ15MulRS => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8RelaxedQ15MulRS,
                )
                .base
            }
            IrOpcode::kI16x8DotI8x16I7x16S => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8DotI8x16I7x16S,
                )
                .base
            }
            IrOpcode::kI16x8ExtMulLowI8x16S => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8ExtMulLowI8x16S,
                )
                .base
            }
            IrOpcode::kI16x8ExtMulHighI8x16S => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8ExtMulHighI8x16S,
                )
                .base
            }
            IrOpcode::kI16x8ExtMulLowI8x16U => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8ExtMulLowI8x16U,
                )
                .base
            }
            IrOpcode::kI16x8ExtMulHighI8x16U => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI16x8ExtMulHighI8x16U,
                )
                .base
            }
            IrOpcode::kI32x4ExtMulLowI16x8S => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI32x4ExtMulLowI16x8S,
                )
                .base
            }
            IrOpcode::kI32x4ExtMulHighI16x8S => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI32x4ExtMulHighI16x8S,
                )
                .base
            }
            IrOpcode::kI32x4ExtMulLowI16x8U => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI32x4ExtMulLowI16x8U,
                )
                .base
            }
            IrOpcode::kI32x4ExtMulHighI16x8U => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI32x4ExtMulHighI16x8U,
                )
                .base
            }
            IrOpcode::kI64x2ExtMulLowI32x4S => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI64x2ExtMulLowI32x4S,
                )
                .base
            }
            IrOpcode::kI64x2ExtMulHighI32x4S => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI64x2ExtMulHighI32x4S,
                )
                .base
            }
            IrOpcode::kI64x2ExtMulLowI32x4U => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI64x2ExtMulLowI32x4U,
                )
                .base
            }
            IrOpcode::kI64x2ExtMulHighI32x4U => {
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    simd128_binop_op_kind::kI64x2ExtMulHighI32x4U,
                )
                .base
            }
            IrOpcode::kI8x16Swizzle => {
                let relaxed = *OpParameter_bool(Node::op(node));
                AssemblerOpInterface_9451::Simd128Binop(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    if relaxed {
                        simd128_binop_op_kind::kI8x16RelaxedSwizzle
                    } else {
                        simd128_binop_op_kind::kI8x16Swizzle
                    },
                )
                .base
            }
            IrOpcode::kS128Not => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kS128Not,
                )
                .base
            }
            IrOpcode::kF32x4DemoteF64x2Zero => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF32x4DemoteF64x2Zero,
                )
                .base
            }
            IrOpcode::kF64x2PromoteLowF32x4 => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF64x2PromoteLowF32x4,
                )
                .base
            }
            IrOpcode::kI8x16Abs => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI8x16Abs,
                )
                .base
            }
            IrOpcode::kI8x16Neg => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI8x16Neg,
                )
                .base
            }
            IrOpcode::kI8x16Popcnt => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI8x16Popcnt,
                )
                .base
            }
            IrOpcode::kI16x8ExtAddPairwiseI8x16S => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI16x8ExtAddPairwiseI8x16S,
                )
                .base
            }
            IrOpcode::kI16x8ExtAddPairwiseI8x16U => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI16x8ExtAddPairwiseI8x16U,
                )
                .base
            }
            IrOpcode::kI32x4ExtAddPairwiseI16x8S => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI32x4ExtAddPairwiseI16x8S,
                )
                .base
            }
            IrOpcode::kI32x4ExtAddPairwiseI16x8U => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI32x4ExtAddPairwiseI16x8U,
                )
                .base
            }
            IrOpcode::kI16x8Abs => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI16x8Abs,
                )
                .base
            }
            IrOpcode::kI16x8Neg => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI16x8Neg,
                )
                .base
            }
            IrOpcode::kI32x4Abs => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI32x4Abs,
                )
                .base
            }
            IrOpcode::kI32x4Neg => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI32x4Neg,
                )
                .base
            }
            IrOpcode::kI64x2Abs => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI64x2Abs,
                )
                .base
            }
            IrOpcode::kI64x2Neg => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI64x2Neg,
                )
                .base
            }
            IrOpcode::kF32x4Abs => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF32x4Abs,
                )
                .base
            }
            IrOpcode::kF32x4Neg => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF32x4Neg,
                )
                .base
            }
            IrOpcode::kF32x4Sqrt => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF32x4Sqrt,
                )
                .base
            }
            IrOpcode::kF64x2Abs => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF64x2Abs,
                )
                .base
            }
            IrOpcode::kF64x2Neg => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF64x2Neg,
                )
                .base
            }
            IrOpcode::kF64x2Sqrt => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF64x2Sqrt,
                )
                .base
            }
            IrOpcode::kI32x4SConvertF32x4 => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI32x4SConvertF32x4,
                )
                .base
            }
            IrOpcode::kI32x4UConvertF32x4 => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI32x4UConvertF32x4,
                )
                .base
            }
            IrOpcode::kF32x4SConvertI32x4 => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF32x4SConvertI32x4,
                )
                .base
            }
            IrOpcode::kF32x4UConvertI32x4 => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF32x4UConvertI32x4,
                )
                .base
            }
            IrOpcode::kI32x4TruncSatF64x2SZero => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI32x4TruncSatF64x2SZero,
                )
                .base
            }
            IrOpcode::kI32x4TruncSatF64x2UZero => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI32x4TruncSatF64x2UZero,
                )
                .base
            }
            IrOpcode::kF64x2ConvertLowI32x4S => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF64x2ConvertLowI32x4S,
                )
                .base
            }
            IrOpcode::kF64x2ConvertLowI32x4U => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF64x2ConvertLowI32x4U,
                )
                .base
            }
            IrOpcode::kI32x4RelaxedTruncF32x4S => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI32x4RelaxedTruncF32x4S,
                )
                .base
            }
            IrOpcode::kI32x4RelaxedTruncF32x4U => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI32x4RelaxedTruncF32x4U,
                )
                .base
            }
            IrOpcode::kI32x4RelaxedTruncF64x2SZero => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI32x4RelaxedTruncF64x2SZero,
                )
                .base
            }
            IrOpcode::kI32x4RelaxedTruncF64x2UZero => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI32x4RelaxedTruncF64x2UZero,
                )
                .base
            }
            IrOpcode::kI16x8SConvertI8x16Low => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI16x8SConvertI8x16Low,
                )
                .base
            }
            IrOpcode::kI16x8SConvertI8x16High => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI16x8SConvertI8x16High,
                )
                .base
            }
            IrOpcode::kI16x8UConvertI8x16Low => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI16x8UConvertI8x16Low,
                )
                .base
            }
            IrOpcode::kI16x8UConvertI8x16High => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI16x8UConvertI8x16High,
                )
                .base
            }
            IrOpcode::kI32x4SConvertI16x8Low => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI32x4SConvertI16x8Low,
                )
                .base
            }
            IrOpcode::kI32x4SConvertI16x8High => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI32x4SConvertI16x8High,
                )
                .base
            }
            IrOpcode::kI32x4UConvertI16x8Low => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI32x4UConvertI16x8Low,
                )
                .base
            }
            IrOpcode::kI32x4UConvertI16x8High => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI32x4UConvertI16x8High,
                )
                .base
            }
            IrOpcode::kI64x2SConvertI32x4Low => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI64x2SConvertI32x4Low,
                )
                .base
            }
            IrOpcode::kI64x2SConvertI32x4High => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI64x2SConvertI32x4High,
                )
                .base
            }
            IrOpcode::kI64x2UConvertI32x4Low => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI64x2UConvertI32x4Low,
                )
                .base
            }
            IrOpcode::kI64x2UConvertI32x4High => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI64x2UConvertI32x4High,
                )
                .base
            }
            IrOpcode::kF16x8Abs => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF16x8Abs,
                )
                .base
            }
            IrOpcode::kF16x8Neg => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF16x8Neg,
                )
                .base
            }
            IrOpcode::kF16x8Sqrt => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF16x8Sqrt,
                )
                .base
            }
            IrOpcode::kF16x8Ceil => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF16x8Ceil,
                )
                .base
            }
            IrOpcode::kF16x8Floor => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF16x8Floor,
                )
                .base
            }
            IrOpcode::kF16x8Trunc => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF16x8Trunc,
                )
                .base
            }
            IrOpcode::kF16x8NearestInt => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF16x8NearestInt,
                )
                .base
            }
            IrOpcode::kI16x8SConvertF16x8 => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI16x8SConvertF16x8,
                )
                .base
            }
            IrOpcode::kI16x8UConvertF16x8 => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kI16x8UConvertF16x8,
                )
                .base
            }
            IrOpcode::kF16x8SConvertI16x8 => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF16x8SConvertI16x8,
                )
                .base
            }
            IrOpcode::kF16x8UConvertI16x8 => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF16x8UConvertI16x8,
                )
                .base
            }
            IrOpcode::kF16x8DemoteF32x4Zero => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF16x8DemoteF32x4Zero,
                )
                .base
            }
            IrOpcode::kF16x8DemoteF64x2Zero => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF16x8DemoteF64x2Zero,
                )
                .base
            }
            IrOpcode::kF32x4PromoteLowF16x8 => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF32x4PromoteLowF16x8,
                )
                .base
            }
            IrOpcode::kF32x4Ceil => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF32x4Ceil,
                )
                .base
            }
            IrOpcode::kF32x4Floor => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF32x4Floor,
                )
                .base
            }
            IrOpcode::kF32x4Trunc => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF32x4Trunc,
                )
                .base
            }
            IrOpcode::kF32x4NearestInt => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF32x4NearestInt,
                )
                .base
            }
            IrOpcode::kF64x2Ceil => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF64x2Ceil,
                )
                .base
            }
            IrOpcode::kF64x2Floor => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF64x2Floor,
                )
                .base
            }
            IrOpcode::kF64x2Trunc => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF64x2Trunc,
                )
                .base
            }
            IrOpcode::kF64x2NearestInt => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kF64x2NearestInt,
                )
                .base
            }
            IrOpcode::kSimd128ReverseBytes => {
                AssemblerOpInterface_9451::Simd128Unary(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_unary_op_kind::kSimd128ReverseBytes,
                )
                .base
            }
            IrOpcode::kI8x16Shl => {
                AssemblerOpInterface_9451::Simd128Shift(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    Self::Map_Word32(this, Node::InputAt(node, 1)),
                    simd128_shift_op_kind::kI8x16Shl,
                )
                .base
            }
            IrOpcode::kI8x16ShrS => {
                AssemblerOpInterface_9451::Simd128Shift(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    Self::Map_Word32(this, Node::InputAt(node, 1)),
                    simd128_shift_op_kind::kI8x16ShrS,
                )
                .base
            }
            IrOpcode::kI8x16ShrU => {
                AssemblerOpInterface_9451::Simd128Shift(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    Self::Map_Word32(this, Node::InputAt(node, 1)),
                    simd128_shift_op_kind::kI8x16ShrU,
                )
                .base
            }
            IrOpcode::kI16x8Shl => {
                AssemblerOpInterface_9451::Simd128Shift(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    Self::Map_Word32(this, Node::InputAt(node, 1)),
                    simd128_shift_op_kind::kI16x8Shl,
                )
                .base
            }
            IrOpcode::kI16x8ShrS => {
                AssemblerOpInterface_9451::Simd128Shift(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    Self::Map_Word32(this, Node::InputAt(node, 1)),
                    simd128_shift_op_kind::kI16x8ShrS,
                )
                .base
            }
            IrOpcode::kI16x8ShrU => {
                AssemblerOpInterface_9451::Simd128Shift(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    Self::Map_Word32(this, Node::InputAt(node, 1)),
                    simd128_shift_op_kind::kI16x8ShrU,
                )
                .base
            }
            IrOpcode::kI32x4Shl => {
                AssemblerOpInterface_9451::Simd128Shift(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    Self::Map_Word32(this, Node::InputAt(node, 1)),
                    simd128_shift_op_kind::kI32x4Shl,
                )
                .base
            }
            IrOpcode::kI32x4ShrS => {
                AssemblerOpInterface_9451::Simd128Shift(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    Self::Map_Word32(this, Node::InputAt(node, 1)),
                    simd128_shift_op_kind::kI32x4ShrS,
                )
                .base
            }
            IrOpcode::kI32x4ShrU => {
                AssemblerOpInterface_9451::Simd128Shift(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    Self::Map_Word32(this, Node::InputAt(node, 1)),
                    simd128_shift_op_kind::kI32x4ShrU,
                )
                .base
            }
            IrOpcode::kI64x2Shl => {
                AssemblerOpInterface_9451::Simd128Shift(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    Self::Map_Word32(this, Node::InputAt(node, 1)),
                    simd128_shift_op_kind::kI64x2Shl,
                )
                .base
            }
            IrOpcode::kI64x2ShrS => {
                AssemblerOpInterface_9451::Simd128Shift(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    Self::Map_Word32(this, Node::InputAt(node, 1)),
                    simd128_shift_op_kind::kI64x2ShrS,
                )
                .base
            }
            IrOpcode::kI64x2ShrU => {
                AssemblerOpInterface_9451::Simd128Shift(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    Self::Map_Word32(this, Node::InputAt(node, 1)),
                    simd128_shift_op_kind::kI64x2ShrU,
                )
                .base
            }
            IrOpcode::kV128AnyTrue => {
                AssemblerOpInterface_9451::Simd128Test(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_test_op_kind::kV128AnyTrue,
                )
                .base
            }
            IrOpcode::kI8x16AllTrue => {
                AssemblerOpInterface_9451::Simd128Test(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_test_op_kind::kI8x16AllTrue,
                )
                .base
            }
            IrOpcode::kI8x16BitMask => {
                AssemblerOpInterface_9451::Simd128Test(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_test_op_kind::kI8x16BitMask,
                )
                .base
            }
            IrOpcode::kI16x8AllTrue => {
                AssemblerOpInterface_9451::Simd128Test(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_test_op_kind::kI16x8AllTrue,
                )
                .base
            }
            IrOpcode::kI16x8BitMask => {
                AssemblerOpInterface_9451::Simd128Test(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_test_op_kind::kI16x8BitMask,
                )
                .base
            }
            IrOpcode::kI32x4AllTrue => {
                AssemblerOpInterface_9451::Simd128Test(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_test_op_kind::kI32x4AllTrue,
                )
                .base
            }
            IrOpcode::kI32x4BitMask => {
                AssemblerOpInterface_9451::Simd128Test(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_test_op_kind::kI32x4BitMask,
                )
                .base
            }
            IrOpcode::kI64x2AllTrue => {
                AssemblerOpInterface_9451::Simd128Test(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_test_op_kind::kI64x2AllTrue,
                )
                .base
            }
            IrOpcode::kI64x2BitMask => {
                AssemblerOpInterface_9451::Simd128Test(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_test_op_kind::kI64x2BitMask,
                )
                .base
            }
            IrOpcode::kI8x16Splat => {
                AssemblerOpInterface_9451::Simd128Splat(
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
                    Self::Map_Any(this, Node::InputAt(node, 0)),
                    simd128_splat_op_kind::kI8x16,
                )
                .base
            }
            IrOpcode::kI16x8Splat => {
                AssemblerOpInterface_9451::Simd128Splat(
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
                    Self::Map_Any(this, Node::InputAt(node, 0)),
                    simd128_splat_op_kind::kI16x8,
                )
                .base
            }
            IrOpcode::kI32x4Splat => {
                AssemblerOpInterface_9451::Simd128Splat(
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
                    Self::Map_Any(this, Node::InputAt(node, 0)),
                    simd128_splat_op_kind::kI32x4,
                )
                .base
            }
            IrOpcode::kI64x2Splat => {
                AssemblerOpInterface_9451::Simd128Splat(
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
                    Self::Map_Any(this, Node::InputAt(node, 0)),
                    simd128_splat_op_kind::kI64x2,
                )
                .base
            }
            IrOpcode::kF32x4Splat => {
                AssemblerOpInterface_9451::Simd128Splat(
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
                    Self::Map_Any(this, Node::InputAt(node, 0)),
                    simd128_splat_op_kind::kF32x4,
                )
                .base
            }
            IrOpcode::kF64x2Splat => {
                AssemblerOpInterface_9451::Simd128Splat(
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
                    Self::Map_Any(this, Node::InputAt(node, 0)),
                    simd128_splat_op_kind::kF64x2,
                )
                .base
            }
            IrOpcode::kF16x8Splat => {
                AssemblerOpInterface_9451::Simd128Splat(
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
                    Self::Map_Any(this, Node::InputAt(node, 0)),
                    simd128_splat_op_kind::kF16x8,
                )
                .base
            }
            IrOpcode::kS128Select => {
                AssemblerOpInterface_9451::Simd128Ternary(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    simd128_ternary_op_kind::kS128Select,
                )
                .base
            }
            IrOpcode::kI8x16RelaxedLaneSelect => {
                AssemblerOpInterface_9451::Simd128Ternary(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    simd128_ternary_op_kind::kI8x16RelaxedLaneSelect,
                )
                .base
            }
            IrOpcode::kI16x8RelaxedLaneSelect => {
                AssemblerOpInterface_9451::Simd128Ternary(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    simd128_ternary_op_kind::kI16x8RelaxedLaneSelect,
                )
                .base
            }
            IrOpcode::kI32x4RelaxedLaneSelect => {
                AssemblerOpInterface_9451::Simd128Ternary(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    simd128_ternary_op_kind::kI32x4RelaxedLaneSelect,
                )
                .base
            }
            IrOpcode::kI64x2RelaxedLaneSelect => {
                AssemblerOpInterface_9451::Simd128Ternary(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    simd128_ternary_op_kind::kI64x2RelaxedLaneSelect,
                )
                .base
            }
            IrOpcode::kF32x4Qfma => {
                AssemblerOpInterface_9451::Simd128Ternary(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    simd128_ternary_op_kind::kF32x4Qfma,
                )
                .base
            }
            IrOpcode::kF32x4Qfms => {
                AssemblerOpInterface_9451::Simd128Ternary(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    simd128_ternary_op_kind::kF32x4Qfms,
                )
                .base
            }
            IrOpcode::kF64x2Qfma => {
                AssemblerOpInterface_9451::Simd128Ternary(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    simd128_ternary_op_kind::kF64x2Qfma,
                )
                .base
            }
            IrOpcode::kF64x2Qfms => {
                AssemblerOpInterface_9451::Simd128Ternary(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    simd128_ternary_op_kind::kF64x2Qfms,
                )
                .base
            }
            IrOpcode::kI32x4DotI8x16I7x16AddS => {
                AssemblerOpInterface_9451::Simd128Ternary(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    simd128_ternary_op_kind::kI32x4DotI8x16I7x16AddS,
                )
                .base
            }
            IrOpcode::kF16x8Qfma => {
                AssemblerOpInterface_9451::Simd128Ternary(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    simd128_ternary_op_kind::kF16x8Qfma,
                )
                .base
            }
            IrOpcode::kF16x8Qfms => {
                AssemblerOpInterface_9451::Simd128Ternary(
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
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 1))),
                    V_Simd128::new_OpIndex(Self::Map(this, Node::InputAt(node, 2))),
                    simd128_ternary_op_kind::kF16x8Qfms,
                )
                .base
            }
            IrOpcode::kI8x16ExtractLaneS => {
                AssemblerOpInterface_9451::Simd128ExtractLane(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_extract_lane_op_kind::kI8x16S,
                    *OpParameter_i32(Node::op(node)) as u8,
                )
                .base
            }
            IrOpcode::kI8x16ExtractLaneU => {
                AssemblerOpInterface_9451::Simd128ExtractLane(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_extract_lane_op_kind::kI8x16U,
                    *OpParameter_i32(Node::op(node)) as u8,
                )
                .base
            }
            IrOpcode::kI16x8ExtractLaneS => {
                AssemblerOpInterface_9451::Simd128ExtractLane(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_extract_lane_op_kind::kI16x8S,
                    *OpParameter_i32(Node::op(node)) as u8,
                )
                .base
            }
            IrOpcode::kI16x8ExtractLaneU => {
                AssemblerOpInterface_9451::Simd128ExtractLane(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_extract_lane_op_kind::kI16x8U,
                    *OpParameter_i32(Node::op(node)) as u8,
                )
                .base
            }
            IrOpcode::kI32x4ExtractLane => {
                AssemblerOpInterface_9451::Simd128ExtractLane(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_extract_lane_op_kind::kI32x4,
                    *OpParameter_i32(Node::op(node)) as u8,
                )
                .base
            }
            IrOpcode::kI64x2ExtractLane => {
                AssemblerOpInterface_9451::Simd128ExtractLane(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_extract_lane_op_kind::kI64x2,
                    *OpParameter_i32(Node::op(node)) as u8,
                )
                .base
            }
            IrOpcode::kF32x4ExtractLane => {
                AssemblerOpInterface_9451::Simd128ExtractLane(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_extract_lane_op_kind::kF32x4,
                    *OpParameter_i32(Node::op(node)) as u8,
                )
                .base
            }
            IrOpcode::kF64x2ExtractLane => {
                AssemblerOpInterface_9451::Simd128ExtractLane(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    simd128_extract_lane_op_kind::kF64x2,
                    *OpParameter_i32(Node::op(node)) as u8,
                )
                .base
            }
            IrOpcode::kI8x16ReplaceLane => {
                AssemblerOpInterface_9451::Simd128ReplaceLane(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    Self::Map_Any(this, Node::InputAt(node, 1)),
                    simd128_replace_lane_op_kind::kI8x16,
                    *OpParameter_i32(Node::op(node)) as u8,
                )
                .base
            }
            IrOpcode::kI16x8ReplaceLane => {
                AssemblerOpInterface_9451::Simd128ReplaceLane(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    Self::Map_Any(this, Node::InputAt(node, 1)),
                    simd128_replace_lane_op_kind::kI16x8,
                    *OpParameter_i32(Node::op(node)) as u8,
                )
                .base
            }
            IrOpcode::kI32x4ReplaceLane => {
                AssemblerOpInterface_9451::Simd128ReplaceLane(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    Self::Map_Any(this, Node::InputAt(node, 1)),
                    simd128_replace_lane_op_kind::kI32x4,
                    *OpParameter_i32(Node::op(node)) as u8,
                )
                .base
            }
            IrOpcode::kI64x2ReplaceLane => {
                AssemblerOpInterface_9451::Simd128ReplaceLane(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    Self::Map_Any(this, Node::InputAt(node, 1)),
                    simd128_replace_lane_op_kind::kI64x2,
                    *OpParameter_i32(Node::op(node)) as u8,
                )
                .base
            }
            IrOpcode::kF32x4ReplaceLane => {
                AssemblerOpInterface_9451::Simd128ReplaceLane(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    Self::Map_Any(this, Node::InputAt(node, 1)),
                    simd128_replace_lane_op_kind::kF32x4,
                    *OpParameter_i32(Node::op(node)) as u8,
                )
                .base
            }
            IrOpcode::kF64x2ReplaceLane => {
                AssemblerOpInterface_9451::Simd128ReplaceLane(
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
                    Self::Map_Simd128(this, Node::InputAt(node, 0)),
                    Self::Map_Any(this, Node::InputAt(node, 1)),
                    simd128_replace_lane_op_kind::kF64x2,
                    *OpParameter_i32(Node::op(node)) as u8,
                )
                .base
            }
            IrOpcode::kLoadStackPointer => AssemblerOpInterface_9451::LoadStackPointer(
                &raw mut (*Self::Asm(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base,
            ),
            IrOpcode::kSetStackPointer => {
                AssemblerOpInterface_9451::SetStackPointer(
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
                    V_Word64::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                );
                OpIndex::Invalid()
            }
            IrOpcode::kJSStackCheck => {
                let mut kind: JSStackCheckOp_Kind = 0;
                match *OpParameter_StackCheckKind(Node::op(node)) {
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
                let context = V_Context::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let frame_state = Self::Map_LazyFrameState(this, Node::InputAt(node, 1));
                AssemblerOpInterface_9451::JSStackCheck(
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
                    context,
                    OptionalV_LazyFrameState::new_LazyFrameState(frame_state),
                    kind,
                );
                if NodeProperties::IsExceptionalCall(node, std::ptr::null_mut::<*mut Node>()) {
                    AssemblerOpInterface_9451::Goto(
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
                        Self::Map_BasicBlock_ptr(this, BasicBlock::SuccessorAt(block, 0)),
                    );
                }
                OpIndex::Invalid()
            }
            IrOpcode::kInt32PairAdd
            | IrOpcode::kInt32PairSub
            | IrOpcode::kInt32PairMul
            | IrOpcode::kWord32PairShl
            | IrOpcode::kWord32PairSar
            | IrOpcode::kWord32PairShr => {
                let left_low = V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 0)));
                let left_high = V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 1)));
                let right_low = V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 2)));
                let right_high = V_Word32::new_OpIndex(Self::Map(this, Node::InputAt(node, 3)));
                let mut kind: Word32PairBinopOp_Kind = 0;
                match Node::opcode(node) {
                    IrOpcode::kInt32PairAdd => {
                        kind = word32_pair_binop_op_kind::kAdd;
                    }
                    IrOpcode::kInt32PairSub => {
                        kind = word32_pair_binop_op_kind::kSub;
                    }
                    IrOpcode::kInt32PairMul => {
                        kind = word32_pair_binop_op_kind::kMul;
                    }
                    IrOpcode::kWord32PairShl => {
                        kind = word32_pair_binop_op_kind::kShiftLeft;
                    }
                    IrOpcode::kWord32PairSar => {
                        kind = word32_pair_binop_op_kind::kShiftRightArithmetic;
                    }
                    IrOpcode::kWord32PairShr => {
                        kind = word32_pair_binop_op_kind::kShiftRightLogical;
                    }
                    _ => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                }
                AssemblerOpInterface_9451::Word32PairBinop(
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
                    left_low,
                    left_high,
                    right_low,
                    right_high,
                    kind,
                )
                .base
            }
            IrOpcode::kGetContinuationPreservedEmbedderData => {
                AssemblerOpInterface_9451::GetContinuationPreservedEmbedderData(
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
                )
                .base
            }
            IrOpcode::kSetContinuationPreservedEmbedderData => {
                AssemblerOpInterface_9451::SetContinuationPreservedEmbedderData(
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
                    V_Object::new_OpIndex(Self::Map(this, Node::InputAt(node, 0))),
                );
                OpIndex::Invalid()
            }
            _ => {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl(op_shl_char_traits_i8_i8_ptr(cerr.p(), c"unsupported node type: ".as_ptr()), Node::op(node)),
                    c"\n".as_ptr(),
                );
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
        value: Variable,
        int64_rep: CFunctionInfo_Int64Representation,
        return_type: CTypeInfo_Type,
        result: V_Object,
    ) {
        match return_type {
            c_type_info_type::kVoid => {
                VariableReducer_fdf2::SetVariable(
                    &raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base,
                    value,
                    AssemblerOpInterface_9451::UndefinedConstant(
                        &raw mut (*GraphBuilder::Asm((*this).this_))
                            .base_ExplicitTruncationReducer_14fc
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                    )
                    .base,
                );
                return;
            }
            c_type_info_type::kBool => {
                {
                    let mut state = rt::room!(AssemblerOpInterface_9451_ControlFlowHelper_IfState);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface_9451::ControlFlowHelper_EndIf(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface_9451::ControlFlowHelper_BindIf(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConditionWithHint::new(
                                    AssemblerOpInterface_9451::Word32BitwiseOr(
                                        &raw mut (*GraphBuilder::Asm((*this).this_))
                                            .base_ExplicitTruncationReducer_14fc
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_9451::TaggedEqual(
                                            &raw mut (*GraphBuilder::Asm((*this).this_))
                                                .base_ExplicitTruncationReducer_14fc
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            V_MaybeObject::new_Object(result),
                                            V_MaybeObject::new_True(AssemblerOpInterface_9451::TrueConstant(
                                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                                    .base_ExplicitTruncationReducer_14fc
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                            )),
                                        )),
                                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_9451::TaggedEqual(
                                            &raw mut (*GraphBuilder::Asm((*this).this_))
                                                .base_ExplicitTruncationReducer_14fc
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            V_MaybeObject::new_Object(result),
                                            V_MaybeObject::new_False(AssemblerOpInterface_9451::FalseConstant(
                                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                                    .base_ExplicitTruncationReducer_14fc
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                            )),
                                        )),
                                    ),
                                    branch_hint::kTrue,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            VariableReducer_fdf2::SetVariable(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base,
                                value,
                                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntagged(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    V_JSPrimitive::new_Boolean(V_Boolean::Cast_Object(result)),
                                    convert_js_primitive_to_untagged_op_untagged_kind::kBit,
                                    convert_js_primitive_to_untagged_op_input_assumptions::kBoolean,
                                )
                                .base,
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterface_9451::ControlFlowHelper_BindElse(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface_9451::RuntimeAbort(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                abort_reason::kFastCallFallbackInvalid,
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface_9451::ControlFlowHelper_FinishIfBlock(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                return;
            }
            c_type_info_type::kInt32 => {
                {
                    let mut state = rt::room!(AssemblerOpInterface_9451_ControlFlowHelper_IfState);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface_9451::ControlFlowHelper_EndIf(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface_9451::ControlFlowHelper_BindIf(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConditionWithHint::new(
                                    AssemblerOpInterface_9451::ObjectIsNumber(
                                        &raw mut (*GraphBuilder::Asm((*this).this_))
                                            .base_ExplicitTruncationReducer_14fc
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        result,
                                    ),
                                    branch_hint::kTrue,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            VariableReducer_fdf2::SetVariable(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base,
                                value,
                                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntagged(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    V_JSPrimitive::new_Number(V_Number::Cast_Object(result)),
                                    convert_js_primitive_to_untagged_op_untagged_kind::kInt32,
                                    convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball,
                                )
                                .base,
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterface_9451::ControlFlowHelper_BindElse(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface_9451::RuntimeAbort(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                abort_reason::kFastCallFallbackInvalid,
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface_9451::ControlFlowHelper_FinishIfBlock(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                return;
            }
            c_type_info_type::kUint32 => {
                {
                    let mut state = rt::room!(AssemblerOpInterface_9451_ControlFlowHelper_IfState);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface_9451::ControlFlowHelper_EndIf(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface_9451::ControlFlowHelper_BindIf(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConditionWithHint::new(
                                    AssemblerOpInterface_9451::ObjectIsNumber(
                                        &raw mut (*GraphBuilder::Asm((*this).this_))
                                            .base_ExplicitTruncationReducer_14fc
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        result,
                                    ),
                                    branch_hint::kTrue,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            VariableReducer_fdf2::SetVariable(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base,
                                value,
                                AssemblerOpInterface_9451::ConvertJSPrimitiveToUntagged(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    V_JSPrimitive::new_Number(V_Number::Cast_Object(result)),
                                    convert_js_primitive_to_untagged_op_untagged_kind::kUint32,
                                    convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball,
                                )
                                .base,
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterface_9451::ControlFlowHelper_BindElse(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface_9451::RuntimeAbort(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                abort_reason::kFastCallFallbackInvalid,
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface_9451::ControlFlowHelper_FinishIfBlock(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            );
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
                        let mut state = rt::room!(AssemblerOpInterface_9451_ControlFlowHelper_IfState);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface_9451::ControlFlowHelper_EndIf(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterface_9451::ControlFlowHelper_BindIf(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConditionWithHint::new(
                                        AssemblerOpInterface_9451::ObjectIsBigInt(
                                            &raw mut (*GraphBuilder::Asm((*this).this_))
                                                .base_ExplicitTruncationReducer_14fc
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            result,
                                        ),
                                        branch_hint::kTrue,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                VariableReducer_fdf2::SetVariable(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base,
                                    value,
                                    AssemblerOpInterface_9451::TruncateJSPrimitiveToUntagged(
                                        &raw mut (*GraphBuilder::Asm((*this).this_))
                                            .base_ExplicitTruncationReducer_14fc
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        V_JSPrimitive::new_BigInt(V_BigInt::Cast_Object(result)),
                                        truncate_js_primitive_to_untagged_op_untagged_kind::kInt64,
                                        truncate_js_primitive_to_untagged_op_input_assumptions::kBigInt,
                                    )
                                    .base,
                                );
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterface_9451::ControlFlowHelper_BindElse(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                AssemblerOpInterface_9451::RuntimeAbort(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    abort_reason::kFastCallFallbackInvalid,
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterface_9451::ControlFlowHelper_FinishIfBlock(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                } else {
                    {
                        let mut state = rt::room!(AssemblerOpInterface_9451_ControlFlowHelper_IfState);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface_9451::ControlFlowHelper_EndIf(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterface_9451::ControlFlowHelper_BindIf(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConditionWithHint::new(
                                        AssemblerOpInterface_9451::ObjectIsNumber(
                                            &raw mut (*GraphBuilder::Asm((*this).this_))
                                                .base_ExplicitTruncationReducer_14fc
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            result,
                                        ),
                                        branch_hint::kTrue,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                let tuple = AssemblerOpInterface_9451::TryTruncateFloat64ToInt64(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    V_Float64::Cast_Untagged(AssemblerOpInterface_9451::ConvertJSPrimitiveToUntagged(
                                        &raw mut (*GraphBuilder::Asm((*this).this_))
                                            .base_ExplicitTruncationReducer_14fc
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        V_JSPrimitive::new_Number(V_Number::Cast_Object(result)),
                                        convert_js_primitive_to_untagged_op_untagged_kind::kFloat64,
                                        convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball,
                                    )),
                                );
                                {
                                    let mut state = rt::room!(AssemblerOpInterface_9451_ControlFlowHelper_IfState);
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterface_9451::ControlFlowHelper_EndIf(
                                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                                    .base_ExplicitTruncationReducer_14fc
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                &raw mut state,
                                            );
                                        } else if iteration == 0 && {
                                            bound = AssemblerOpInterface_9451::ControlFlowHelper_BindIf(
                                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                                    .base_ExplicitTruncationReducer_14fc
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConditionWithHint::new(
                                                    AssemblerOpInterface_9451::Word32Equal(
                                                        &raw mut (*GraphBuilder::Asm((*this).this_))
                                                            .base_ExplicitTruncationReducer_14fc
                                                            .base
                                                            .base
                                                            .base
                                                            .base
                                                            .base
                                                            .base
                                                            .base
                                                            .base,
                                                        ConstOrV_Word32_u32::new_Word32(
                                                            AssemblerOpInterface_9451::Projection_1_Word64_Word32(
                                                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                                                    .base_ExplicitTruncationReducer_14fc
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base,
                                                                tuple,
                                                            ),
                                                        ),
                                                        ConstOrV_Word32_u32::new(TryChangeOp::kSuccessValue),
                                                    ),
                                                    branch_hint::kNone,
                                                ),
                                                &raw mut state,
                                            ) as i32;
                                            bound
                                        } != 0
                                        {
                                            VariableReducer_fdf2::SetVariable(
                                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                                    .base_ExplicitTruncationReducer_14fc
                                                    .base
                                                    .base
                                                    .base,
                                                value,
                                                AssemblerOpInterface_9451::ChangeInt64ToFloat64(
                                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                                        .base_ExplicitTruncationReducer_14fc
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base,
                                                    ConstOrV_Word64_usize::new_Word64(
                                                        AssemblerOpInterface_9451::Projection_0_Word64_Word32(
                                                            &raw mut (*GraphBuilder::Asm((*this).this_))
                                                                .base_ExplicitTruncationReducer_14fc
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base,
                                                            tuple,
                                                        ),
                                                    ),
                                                )
                                                .base,
                                            );
                                        } else if iteration == 1 && {
                                            bound = AssemblerOpInterface_9451::ControlFlowHelper_BindElse(
                                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                                    .base_ExplicitTruncationReducer_14fc
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                &raw mut state,
                                            ) as i32;
                                            bound
                                        } != 0
                                        {
                                            AssemblerOpInterface_9451::RuntimeAbort(
                                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                                    .base_ExplicitTruncationReducer_14fc
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                abort_reason::kFastCallFallbackInvalid,
                                            );
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterface_9451::ControlFlowHelper_FinishIfBlock(
                                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                                    .base_ExplicitTruncationReducer_14fc
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                &raw mut state,
                                            );
                                        }
                                        bound = false as i32;
                                        iteration = iteration.wrapping_add(1);
                                    }
                                }
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterface_9451::ControlFlowHelper_BindElse(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                AssemblerOpInterface_9451::RuntimeAbort(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    abort_reason::kFastCallFallbackInvalid,
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterface_9451::ControlFlowHelper_FinishIfBlock(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    &raw mut state,
                                );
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
                        let mut state = rt::room!(AssemblerOpInterface_9451_ControlFlowHelper_IfState);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface_9451::ControlFlowHelper_EndIf(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterface_9451::ControlFlowHelper_BindIf(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConditionWithHint::new(
                                        AssemblerOpInterface_9451::ObjectIsBigInt(
                                            &raw mut (*GraphBuilder::Asm((*this).this_))
                                                .base_ExplicitTruncationReducer_14fc
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            result,
                                        ),
                                        branch_hint::kTrue,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                VariableReducer_fdf2::SetVariable(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base,
                                    value,
                                    AssemblerOpInterface_9451::TruncateJSPrimitiveToUntagged(
                                        &raw mut (*GraphBuilder::Asm((*this).this_))
                                            .base_ExplicitTruncationReducer_14fc
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        V_JSPrimitive::new_BigInt(V_BigInt::Cast_Object(result)),
                                        truncate_js_primitive_to_untagged_op_untagged_kind::kInt64,
                                        truncate_js_primitive_to_untagged_op_input_assumptions::kBigInt,
                                    )
                                    .base,
                                );
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterface_9451::ControlFlowHelper_BindElse(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                AssemblerOpInterface_9451::RuntimeAbort(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    abort_reason::kFastCallFallbackInvalid,
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterface_9451::ControlFlowHelper_FinishIfBlock(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration = iteration.wrapping_add(1);
                        }
                    }
                } else {
                    {
                        let mut state = rt::room!(AssemblerOpInterface_9451_ControlFlowHelper_IfState);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface_9451::ControlFlowHelper_EndIf(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    &raw mut state,
                                );
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterface_9451::ControlFlowHelper_BindIf(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConditionWithHint::new(
                                        AssemblerOpInterface_9451::ObjectIsNumber(
                                            &raw mut (*GraphBuilder::Asm((*this).this_))
                                                .base_ExplicitTruncationReducer_14fc
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                            result,
                                        ),
                                        branch_hint::kTrue,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                let tuple = AssemblerOpInterface_9451::TryTruncateFloat64ToUint64(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    V_Float64::Cast_Untagged(AssemblerOpInterface_9451::ConvertJSPrimitiveToUntagged(
                                        &raw mut (*GraphBuilder::Asm((*this).this_))
                                            .base_ExplicitTruncationReducer_14fc
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        V_JSPrimitive::new_Number(V_Number::Cast_Object(result)),
                                        convert_js_primitive_to_untagged_op_untagged_kind::kFloat64,
                                        convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball,
                                    )),
                                );
                                {
                                    let mut state = rt::room!(AssemblerOpInterface_9451_ControlFlowHelper_IfState);
                                    let mut iteration: i32 = 0;
                                    let mut bound = false as i32;
                                    while iteration < 3 {
                                        if iteration == 2 {
                                            AssemblerOpInterface_9451::ControlFlowHelper_EndIf(
                                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                                    .base_ExplicitTruncationReducer_14fc
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                &raw mut state,
                                            );
                                        } else if iteration == 0 && {
                                            bound = AssemblerOpInterface_9451::ControlFlowHelper_BindIf(
                                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                                    .base_ExplicitTruncationReducer_14fc
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                ConditionWithHint::new(
                                                    AssemblerOpInterface_9451::Word32Equal(
                                                        &raw mut (*GraphBuilder::Asm((*this).this_))
                                                            .base_ExplicitTruncationReducer_14fc
                                                            .base
                                                            .base
                                                            .base
                                                            .base
                                                            .base
                                                            .base
                                                            .base
                                                            .base,
                                                        ConstOrV_Word32_u32::new_Word32(
                                                            AssemblerOpInterface_9451::Projection_1_Word64_Word32(
                                                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                                                    .base_ExplicitTruncationReducer_14fc
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base
                                                                    .base,
                                                                tuple,
                                                            ),
                                                        ),
                                                        ConstOrV_Word32_u32::new(TryChangeOp::kSuccessValue),
                                                    ),
                                                    branch_hint::kNone,
                                                ),
                                                &raw mut state,
                                            ) as i32;
                                            bound
                                        } != 0
                                        {
                                            VariableReducer_fdf2::SetVariable(
                                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                                    .base_ExplicitTruncationReducer_14fc
                                                    .base
                                                    .base
                                                    .base,
                                                value,
                                                AssemblerOpInterface_9451::ChangeUint64ToFloat64(
                                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                                        .base_ExplicitTruncationReducer_14fc
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base
                                                        .base,
                                                    ConstOrV_Word64_usize::new_Word64(
                                                        AssemblerOpInterface_9451::Projection_0_Word64_Word32(
                                                            &raw mut (*GraphBuilder::Asm((*this).this_))
                                                                .base_ExplicitTruncationReducer_14fc
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base
                                                                .base,
                                                            tuple,
                                                        ),
                                                    ),
                                                )
                                                .base,
                                            );
                                        } else if iteration == 1 && {
                                            bound = AssemblerOpInterface_9451::ControlFlowHelper_BindElse(
                                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                                    .base_ExplicitTruncationReducer_14fc
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                &raw mut state,
                                            ) as i32;
                                            bound
                                        } != 0
                                        {
                                            AssemblerOpInterface_9451::RuntimeAbort(
                                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                                    .base_ExplicitTruncationReducer_14fc
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                abort_reason::kFastCallFallbackInvalid,
                                            );
                                        }
                                        if bound != 0 {
                                            AssemblerOpInterface_9451::ControlFlowHelper_FinishIfBlock(
                                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                                    .base_ExplicitTruncationReducer_14fc
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base
                                                    .base,
                                                &raw mut state,
                                            );
                                        }
                                        bound = false as i32;
                                        iteration = iteration.wrapping_add(1);
                                    }
                                }
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterface_9451::ControlFlowHelper_BindElse(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                AssemblerOpInterface_9451::RuntimeAbort(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    abort_reason::kFastCallFallbackInvalid,
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterface_9451::ControlFlowHelper_FinishIfBlock(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    &raw mut state,
                                );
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
                    let mut state = rt::room!(AssemblerOpInterface_9451_ControlFlowHelper_IfState);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface_9451::ControlFlowHelper_EndIf(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface_9451::ControlFlowHelper_BindIf(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConditionWithHint::new(
                                    AssemblerOpInterface_9451::ObjectIsNumber(
                                        &raw mut (*GraphBuilder::Asm((*this).this_))
                                            .base_ExplicitTruncationReducer_14fc
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        result,
                                    ),
                                    branch_hint::kTrue,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            let f = V_Float64::Cast_Untagged(AssemblerOpInterface_9451::ConvertJSPrimitiveToUntagged(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                V_JSPrimitive::new_Number(V_Number::Cast_Object(result)),
                                convert_js_primitive_to_untagged_op_untagged_kind::kFloat64,
                                convert_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball,
                            ));
                            if return_type == c_type_info_type::kFloat32 {
                                VariableReducer_fdf2::SetVariable(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base,
                                    value,
                                    AssemblerOpInterface_9451::TruncateFloat64ToFloat32(
                                        &raw mut (*GraphBuilder::Asm((*this).this_))
                                            .base_ExplicitTruncationReducer_14fc
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        ConstOrV_Float64_f64::new_Float64(f),
                                    )
                                    .base,
                                );
                            } else {
                                VariableReducer_fdf2::SetVariable(
                                    &raw mut (*GraphBuilder::Asm((*this).this_))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base,
                                    value,
                                    f.base,
                                );
                            }
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterface_9451::ControlFlowHelper_BindElse(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface_9451::RuntimeAbort(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                abort_reason::kFastCallFallbackInvalid,
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface_9451::ControlFlowHelper_FinishIfBlock(
                                &raw mut (*GraphBuilder::Asm((*this).this_))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                return;
            }
            c_type_info_type::kPointer => {
                VariableReducer_fdf2::SetVariable(
                    &raw mut (*GraphBuilder::Asm((*this).this_)).base_ExplicitTruncationReducer_14fc.base.base.base,
                    value,
                    result.base,
                );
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
) -> optional_BailoutReason {
    rt::local!(builder, GraphBuilder);
    GraphBuilder::ctor(builder, data, phase_zone, schedule, linkage);
    let _builder = rt::guard(builder);
    GraphBuilder::Run(builder)
}
