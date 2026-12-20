// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/simplified-lowering.cc, src/compiler/simplified-lowering.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_fast_api_calls::{
    CFunctionInfo, CFunctionInfo_Int64Representation, CTypeInfo, c_function_info_int64_representation,
    c_type_info_flags, c_type_info_type,
};
use crate::include::v8_internal::{Is64, SmiValuesAre32Bits};
use crate::lib::__hash_table::__hash_const_iterator_edd3;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_178e3, reverse_iterator};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_iterator_145d};
use crate::lib::__utility::pair::pair_const_Node_ptr_e8ba;
use crate::lib::__vector::vector::vector_WasmFunction;
use crate::lib::ios::ios_base;
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __map_iterator, map_Node_ptr_653b};
use crate::lib::queue::queue_Node_ptr_ZoneDeque_Node_ptr;
use crate::lib::stack::__Cr_stack_NodeState_ZoneDeque_NodeState_e4c3c;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_7a4cb, __hash_map_const_iterator, unordered_map_Node_ptr_6cb6};
use crate::opaque::__value_type_Node_ptr_ZoneVector_Node_ptr;
use crate::src::base::flags::{Flags, base_op_and_T_T_da37f};
use crate::src::base::iterator::base_Reversed_T_104_4e1c9;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_be768};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::machine_type::{
    CanBeTaggedPointer, CanBeTrustedPointer, IsAnyTagged, MachineReprToString, MachineRepresentation, MachineSemantic,
    MachineType, machine_representation, machine_semantic,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::Signature;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::{
    ExternalArrayType, branch_hint, convert_receiver_mode, kExternalBigInt64Array, kExternalBigUint64Array,
    kExternalFloat16Array, kExternalFloat32Array, kExternalFloat64Array, kExternalInt16Array, kExternalInt32Array,
    kExternalInt8Array, kExternalUint16Array, kExternalUint32Array, kExternalUint8Array, kExternalUint8ClampedArray,
    kMaxInt, kMinInt, silence_nan_mode, stub_call_mode,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{
    AssertParameters, AssertParametersOf, BranchParametersOf, CallDescriptorOf, CommonOperatorBuilder,
    ExitMachineGraphParameters, ExitMachineGraphParametersOf, FrameState, ObjectIdOf, ParameterIndexOf,
    PhiRepresentationOf, SelectParametersOf, SparseInputMask, SparseInputMaskOf, branch_semantics,
};
use crate::src::compiler::compiler_source_position_table::{SourcePositionTable, SourcePositionTable_Scope};
use crate::src::compiler::diamond::Diamond;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{FrameStateInfo, frame_state_type};
use crate::src::compiler::globals::{BaseTaggedness, CheckForMinusZeroMode, check_for_minus_zero_mode, kTaggedBase};
use crate::src::compiler::heap_refs::{BigIntRef, ObjectRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded};
use crate::src::compiler::js_operator::{JSCallOrConstructNode, JSWasmCallNode, JSWasmCallParameters};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{LoadRepresentationOf, MachineOperatorBuilder};
use crate::src::compiler::node::{Edge, Node, Node_Inputs_const_iterator, Node_UseEdges_iterator, Node_Uses_const_iterator};
use crate::src::compiler::node_matchers::{FloatMatcher, Int32BinopMatcher, IntMatcher, Uint32BinopMatcher, ValueMatcher};
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::node_origin_table::{NodeOriginTable, NodeOriginTable_Scope};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operation_typer::OperationTyper;
use crate::src::compiler::operator::{
    OpEqualTo_f64, OpHash_f64, OpParameter, Operator, compiler_OpEqualTo_686cf, compiler_OpHash_b52b5, op_shl,
};
use crate::src::compiler::representation_change::RepresentationChanger;
use crate::src::compiler::simplified_lowering_verifier::SimplifiedLoweringVerifier;
use crate::src::compiler::simplified_operator::{
    BigIntOperationHintOf, BigIntOperationParameters, BigIntOperationParametersOf, CheckBoundsParameters,
    CheckBoundsParametersOf, CheckFloat64HoleParameters, CheckFloat64HoleParametersOf, CheckHomomorphicParameters,
    CheckHomomorphicParametersOf, CheckMapsParameters, CheckMapsParametersOf, CheckParameters, CheckParametersOf,
    DoubleMapParameterOf, ElementAccess, ElementAccessOf, ExternalArrayTypeOf, FastApiCallNode, FastApiCallParameters,
    FastApiCallParametersOf, FastMapParameterOf, FieldAccess, FieldAccessOf, NumberOperationHint,
    NumberOperationHintOf, NumberOperationParameters, NumberOperationParametersOf, SilenceNanModeOf,
    SimplifiedOperatorBuilder, SpeculativeBigIntAsNParameters, SpeculativeBigIntAsNParametersOf,
    big_int_operation_hint, check_bounds_flag, check_float64_hole_mode, number_operation_hint,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_graph_visualizer::{JSONGraphWriter, TurboJsonFile};
use crate::src::compiler::turbofan_types::{HeapConstantType, Type};
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::{
    IdentifyZeros, Truncation, UseInfo, kDistinguishZeros, kIdentifyZeros, type_check_kind,
};
use crate::src::compiler::write_barrier_kind::{
    WriteBarrierKind, kFullWriteBarrier, kMapWriteBarrier, kNoWriteBarrier, kPointerWriteBarrier,
    kTrustedPointerWriteBarrier,
};
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, deoptimize_reason};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::Handle;
use crate::src::numbers::conversions::{DoubleToSmiInteger, IsSmiDouble};
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::{PrintF, SetOncePointer};
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::value_type::{CanonicalValueType, kF32, kF64, kI32, kI64, kRef, kRefNull};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneMap_Node_ptr_ZoneVector_Node_ptr, ZoneQueue, ZoneStack, ZoneVector};
use rt::offset_of;

pub static kSimplifiedLoweringReducerName: rt::Global<*const i8> = rt::Global::new(c"SimplifiedLowering".as_ptr());

/// Representation selection and lowering of {Simplified} operators to machine
/// operators are interwined. We use a fixpoint calculation to compute both the
/// output representation and the best possible lowering for {Simplified} nodes.
/// Representation change insertion ensures that all values are in the correct
/// machine representation after this phase, as dictated by the machine
/// operators themselves.
pub type Phase = u32;
/// 1.) PROPAGATE: Traverse the graph from the end, pushing usage information
///     backwards from uses to definitions, around cycles in phis, according
///     to local rules for each operator.
///     During this phase, the usage information for a node determines the best
///     possible lowering for each operator so far, and that in turn determines
///     the output representation.
///     Therefore, to be correct, this phase must iterate to a fixpoint before
///     the next phase can begin.
pub const PROPAGATE: Phase = 0;
/// 2.) RETYPE: Propagate types from type feedback forwards.
pub const RETYPE: Phase = 1;
/// 3.) LOWER: perform lowering for all {Simplified} nodes by replacing some
///     operators for some nodes, expanding some nodes to multiple nodes, or
///     removing some (redundant) nodes.
///     During this phase, use the {RepresentationChanger} to insert
///     representation changes between uses that demand a particular
///     representation and nodes that produce a different representation.
pub const LOWER: Phase = 2;

pub unsafe fn MachineRepresentationFromArrayType(array_type: ExternalArrayType) -> MachineRepresentation {
    match array_type {
        kExternalUint8Array | kExternalUint8ClampedArray | kExternalInt8Array => return machine_representation::kWord8,
        kExternalUint16Array | kExternalInt16Array => return machine_representation::kWord16,
        kExternalUint32Array | kExternalInt32Array => return machine_representation::kWord32,
        kExternalFloat16Array => return machine_representation::kFloat16RawBits,
        kExternalFloat32Array => return machine_representation::kFloat32,
        kExternalFloat64Array => return machine_representation::kFloat64,
        kExternalBigInt64Array | kExternalBigUint64Array => return machine_representation::kWord64,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn CheckedUseInfoAsWord32FromHint(
    hint: NumberOperationHint,
    identify_zeros: IdentifyZeros,
    feedback: *const FeedbackSource,
) -> UseInfo {
    match hint {
        number_operation_hint::kSignedSmall | number_operation_hint::kSignedSmallInputs => {
            return UseInfo::CheckedSignedSmallAsWord32(identify_zeros, *feedback);
        }
        number_operation_hint::kAdditiveSafeInteger | number_operation_hint::kNumber => {
            return UseInfo::CheckedNumberAsWord32(*feedback);
        }
        number_operation_hint::kNumberOrBoolean => {
            // Not used currently.
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        number_operation_hint::kNumberOrOddball => return UseInfo::CheckedNumberOrOddballAsWord32(*feedback),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn CheckedUseInfoAsFloat64FromHint(
    hint: NumberOperationHint,
    feedback: *const FeedbackSource,
    identify_zeros: IdentifyZeros,
) -> UseInfo {
    match hint {
        number_operation_hint::kSignedSmall | number_operation_hint::kSignedSmallInputs => {
            // Not used currently.
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        number_operation_hint::kAdditiveSafeInteger | number_operation_hint::kNumber => {
            return UseInfo::CheckedNumberAsFloat64(identify_zeros, *feedback);
        }
        number_operation_hint::kNumberOrBoolean => {
            return UseInfo::CheckedNumberOrBooleanAsFloat64(identify_zeros, *feedback);
        }
        number_operation_hint::kNumberOrOddball => {
            return UseInfo::CheckedNumberOrOddballAsFloat64(identify_zeros, *feedback);
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn TruncatingUseInfoFromRepresentation(rep: MachineRepresentation, type_hint: *const Type) -> UseInfo {
    match rep {
        machine_representation::kTaggedSigned => return UseInfo::TaggedSigned(),
        machine_representation::kTaggedPointer => return UseInfo::TaggedPointer(),
        machine_representation::kTagged
        | machine_representation::kTrustedPointer
        | machine_representation::kMapWord => return UseInfo::AnyTagged(),
        machine_representation::kFloat64 => {
            if Type::Maybe(type_hint, Type::Undefined()) {
                return UseInfo::TruncatingFloat64OrUndefined(kDistinguishZeros);
            }
            return UseInfo::TruncatingFloat64(kDistinguishZeros);
        }
        machine_representation::kFloat32 => return UseInfo::Float32(),
        machine_representation::kFloat16RawBits => return UseInfo::Float16RawBits(),
        machine_representation::kWord8 | machine_representation::kWord16 | machine_representation::kWord32 => {
            return UseInfo::TruncatingWord32();
        }
        machine_representation::kWord64 => return UseInfo::TruncatingWord64(),
        machine_representation::kBit => return UseInfo::Bool(),
        machine_representation::kCompressedPointer
        | machine_representation::kCompressed
        | machine_representation::kProtectedPointer
        | machine_representation::kSandboxedPointer
        | machine_representation::kFloat16
        | machine_representation::kSimd128
        | machine_representation::kSimd256
        | machine_representation::kNone => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn UseInfoForBasePointer(access: *const FieldAccess) -> UseInfo {
    if FieldAccess::tag(access) != 0 { UseInfo::AnyTagged() } else { UseInfo::Word() }
}

pub unsafe fn UseInfoForBasePointer_ElementAccess_ref(access: *const ElementAccess) -> UseInfo {
    if ElementAccess::tag(access) != 0 { UseInfo::AnyTagged() } else { UseInfo::Word() }
}

pub unsafe fn ReplaceEffectControlUses(node: *mut Node, effect: *mut Node, control: *mut Node) {
    let range_1 = Node::use_edges(node);
    let mut begin_1 = range_1.begin();
    let end_1 = range_1.end();
    while begin_1.op_ne(end_1) {
        let mut edge = begin_1.op_deref();
        if NodeProperties::IsControlEdge(edge) {
            Edge::UpdateTo(&raw mut edge, control);
        } else if NodeProperties::IsEffectEdge(edge) {
            Edge::UpdateTo(&raw mut edge, effect);
        }
        Node_UseEdges_iterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn CanOverflowSigned32(
    op: *const Operator,
    mut left: Type,
    mut right: Type,
    type_cache: *const TypeCache,
    type_zone: *mut Zone,
) -> bool {
    // We assume the inputs are checked Signed32 (or known statically to be
    // Signed32). Technically, the inputs could also be minus zero, which we treat
    // as 0 for the purpose of this function.
    if Type::Maybe(&raw const left, Type::MinusZero()) {
        left = Type::Union(left, (*type_cache).kSingletonZero, type_zone);
    }
    if Type::Maybe(&raw const right, Type::MinusZero()) {
        right = Type::Union(right, (*type_cache).kSingletonZero, type_zone);
    }
    left = Type::Intersect(left, Type::Signed32(), type_zone);
    right = Type::Intersect(right, Type::Signed32(), type_zone);
    if left.IsNone() || right.IsNone() {
        return false;
    }
    match Operator::opcode(op) as IrOpcode_Value {
        IrOpcode::kSpeculativeSmallIntegerAdd => {
            Type::Max(&raw const left) + Type::Max(&raw const right) > kMaxInt as f64
                || Type::Min(&raw const left) + Type::Min(&raw const right) < kMinInt as f64
        }
        IrOpcode::kSpeculativeSmallIntegerSubtract => {
            Type::Max(&raw const left) - Type::Min(&raw const right) > kMaxInt as f64
                || Type::Min(&raw const left) - Type::Max(&raw const right) < kMinInt as f64
        }
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn IsSomePositiveOrderedNumber(type_: Type) -> bool {
    Type::Is(&raw const type_, Type::OrderedNumber()) && (type_.IsNone() || Type::Min(&raw const type_) > 0.0)
}

#[inline]
pub unsafe fn IsLargeBigInt(type_: Type) -> bool {
    Type::Is(&raw const type_, Type::BigInt())
        && !Type::Is(&raw const type_, Type::SignedBigInt64())
        && !Type::Is(&raw const type_, Type::UnsignedBigInt64())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONGraphWriterWithVerifierTypes_vtable {
    pub GetType: unsafe fn(*mut JSONGraphWriterWithVerifierTypes, *mut Node) -> __Cr_optional_15d95<Type>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONGraphWriterWithVerifierTypes {
    pub base: JSONGraphWriter,
    pub verifier_: *mut SimplifiedLoweringVerifier,
}

pub static JSONGraphWriterWithVerifierTypes_VTABLE: rt::Const<(rt::VTable<JSONGraphWriterWithVerifierTypes_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSONGraphWriterWithVerifierTypes_vtable { GetType: JSONGraphWriterWithVerifierTypes::GetType },
    },));

impl JSONGraphWriterWithVerifierTypes {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        os: *mut ostream,
        graph: *const TFGraph,
        positions: *const SourcePositionTable,
        origins: *const NodeOriginTable,
        verifier: *mut SimplifiedLoweringVerifier,
    ) {
        JSONGraphWriter::ctor(this as *mut JSONGraphWriter, os, graph, positions, origins);
        (*this).base.vptr = &raw const JSONGraphWriterWithVerifierTypes_VTABLE.0.0.slots as *const rt::Table;
        (*this).verifier_ = verifier;
    }

    #[inline]
    pub unsafe fn GetType(this: *mut Self, node: *mut Node) -> __Cr_optional_15d95<Type> {
        SimplifiedLoweringVerifier::GetType((*this).verifier_, node)
    }
}

pub unsafe fn IsLoadFloat16ArrayElement(node: *mut Node) -> bool {
    let opcode = Operator::opcode(Node::op(node));
    (opcode as i32 == IrOpcode::kLoadTypedElement as i32 || opcode as i32 == IrOpcode::kLoadDataViewElement as i32)
        && ExternalArrayTypeOf(Node::op(node)) == kExternalFloat16Array
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationSelector {
    pub jsgraph_: *mut JSGraph,
    pub broker_: *mut JSHeapBroker,
    /// Temporary zone.
    pub zone_: *mut Zone,
    /// Map from node to its uses that might need to be revisited.
    pub might_need_revisit_: ZoneMap_Node_ptr_ZoneVector_Node_ptr,
    /// number of nodes in the graph
    pub count_: usize,
    /// node id -> usage information
    pub info_: ZoneVector<RepresentationSelector_NodeInfo>,
    /// replacements to be done after lowering
    pub replacements_: ZoneVector<*mut Node>,
    /// for inserting representation changes
    pub changer_: *mut RepresentationChanger,
    /// Queue for revisiting nodes.
    pub revisit_queue_: ZoneQueue<*mut Node>,
    /// Order in which to traverse the nodes.
    pub traversal_nodes_: ZoneVector<*mut Node>,
    /// TODO(danno): RepresentationSelector shouldn't know anything about the
    /// source positions table, but must for now since there currently is no other
    /// way to pass down source position information to nodes created during
    /// lowering. Once this phase becomes a vanilla reducer, it should get source
    /// position information via the SourcePositionWrapper like all other reducers.
    pub source_positions_: *mut SourcePositionTable,
    pub node_origins_: *mut NodeOriginTable,
    pub type_cache_: *const TypeCache,
    /// helper for the feedback typer
    pub op_typer_: OperationTyper,
    pub singleton_true_: Type,
    pub singleton_false_: Type,
    pub tick_counter_: *mut TickCounter,
    pub linkage_: *mut Linkage,
    pub observe_node_manager_: *mut ObserveNodeManager,
    /// Used to verify output graph.
    pub verifier_: *mut SimplifiedLoweringVerifier,
}

impl rt::Destroy for RepresentationSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut RepresentationSelector) { RepresentationSelector::dtor(this) }
}

impl RepresentationSelector {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneQueue::<*mut Node>::dtor::<64, 64>(&raw mut (*this).revisit_queue_);
        ZoneMap_Node_ptr_ZoneVector_Node_ptr::dtor(&raw mut (*this).might_need_revisit_);
    }
}

/// Information for each node tracked during the fixpoint.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationSelector_NodeInfo {
    pub state_: RepresentationSelector_NodeInfo_State,
    /// Output representation.
    pub representation_: MachineRepresentation,
    /// Information about uses.
    pub truncation_: Truncation,
    pub weakened_: bool,
    pub restriction_type_: Type,
    pub feedback_type_: Type,
}

impl RepresentationSelector_NodeInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            state_: Self::kUnvisited,
            representation_: machine_representation::kNone,
            truncation_: Truncation::None_(),
            weakened_: false,
            restriction_type_: Type::Any(),
            feedback_type_: Type::new(),
        }
    }

    /// Adds new use to the node. Returns true if something has changed
    /// and the node has to be requeued.
    #[inline]
    pub unsafe fn AddUse(this: *mut Self, info: UseInfo) -> bool {
        let old_truncation = (*this).truncation_;
        (*this).truncation_ = Truncation::Generalize((*this).truncation_, UseInfo::truncation(&raw const info));
        (*this).truncation_.op_ne(old_truncation)
    }

    #[inline]
    pub unsafe fn set_queued(this: *mut Self) { (*this).state_ = Self::kQueued; }

    #[inline]
    pub unsafe fn set_visited(this: *mut Self) { (*this).state_ = Self::kVisited; }

    #[inline]
    pub unsafe fn set_pushed(this: *mut Self) { (*this).state_ = Self::kPushed; }

    #[inline]
    pub unsafe fn reset_state(this: *mut Self) { (*this).state_ = Self::kUnvisited; }

    #[inline]
    pub unsafe fn visited(this: *const Self) -> bool { (*this).state_ == Self::kVisited }

    #[inline]
    pub unsafe fn queued(this: *const Self) -> bool { (*this).state_ == Self::kQueued }

    #[inline]
    pub unsafe fn pushed(this: *const Self) -> bool { (*this).state_ == Self::kPushed }

    #[inline]
    pub unsafe fn unvisited(this: *const Self) -> bool { (*this).state_ == Self::kUnvisited }

    #[inline]
    pub unsafe fn truncation(this: *const Self) -> Truncation { (*this).truncation_ }

    #[inline]
    pub unsafe fn set_output(this: *mut Self, output: MachineRepresentation) { (*this).representation_ = output; }

    #[inline]
    pub unsafe fn representation(this: *const Self) -> MachineRepresentation { (*this).representation_ }

    /// Helpers for feedback typing.
    #[inline]
    pub unsafe fn set_feedback_type(this: *mut Self, type_: Type) { (*this).feedback_type_ = type_; }

    #[inline]
    pub unsafe fn feedback_type(this: *const Self) -> Type { (*this).feedback_type_ }

    #[inline]
    pub unsafe fn set_weakened(this: *mut Self) { (*this).weakened_ = true; }

    #[inline]
    pub unsafe fn weakened(this: *const Self) -> bool { (*this).weakened_ }

    #[inline]
    pub unsafe fn set_restriction_type(this: *mut Self, type_: Type) { (*this).restriction_type_ = type_; }

    #[inline]
    pub unsafe fn restriction_type(this: *const Self) -> Type { (*this).restriction_type_ }
}

/// Fields are ordered to avoid mixing byte and word size fields to minimize
/// padding.
pub type RepresentationSelector_NodeInfo_State = u8;
impl RepresentationSelector_NodeInfo {
    pub const kUnvisited: RepresentationSelector_NodeInfo_State = 0;
    pub const kPushed: RepresentationSelector_NodeInfo_State = 1;
    pub const kVisited: RepresentationSelector_NodeInfo_State = 2;
    pub const kQueued: RepresentationSelector_NodeInfo_State = 3;
}

impl RepresentationSelector {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
        zone: *mut Zone,
        changer: *mut RepresentationChanger,
        source_positions: *mut SourcePositionTable,
        node_origins: *mut NodeOriginTable,
        tick_counter: *mut TickCounter,
        linkage: *mut Linkage,
        observe_node_manager: *mut ObserveNodeManager,
        verifier: *mut SimplifiedLoweringVerifier,
    ) {
        (*this).jsgraph_ = jsgraph;
        (*this).broker_ = broker;
        (*this).zone_ = zone;
        ZoneMap_Node_ptr_ZoneVector_Node_ptr::ctor(&raw mut (*this).might_need_revisit_, zone);
        (*this).count_ = TFGraph::NodeCount(MachineGraph::graph(jsgraph as *const MachineGraph));
        (*this).info_ =
            ZoneVector::<RepresentationSelector_NodeInfo>::internal_new_usize_Zone_ptr_1d9a0((*this).count_, zone);
        (*this).replacements_ = ZoneVector::<*mut Node>::new(zone);
        (*this).changer_ = changer;
        (*this).revisit_queue_ = ZoneQueue::<*mut Node>::new(zone);
        (*this).traversal_nodes_ = ZoneVector::<*mut Node>::new(zone);
        (*this).source_positions_ = source_positions;
        (*this).node_origins_ = node_origins;
        (*this).type_cache_ = TypeCache::Get();
        OperationTyper::ctor(&raw mut (*this).op_typer_, broker, Self::graph_zone(this));
        (*this).singleton_true_ = Type::new();
        (*this).singleton_false_ = Type::new();
        (*this).tick_counter_ = tick_counter;
        (*this).linkage_ = linkage;
        (*this).observe_node_manager_ = observe_node_manager;
        (*this).verifier_ = verifier;
        (*this).singleton_true_ = Type::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(
            broker,
            JSHeapBroker::true_value(broker).base,
            Self::graph_zone(this),
        );
        (*this).singleton_false_ = Type::Constant_JSHeapBroker_ptr_ObjectRef_Zone_ptr(
            broker,
            JSHeapBroker::false_value(broker).base,
            Self::graph_zone(this),
        );
    }

    #[inline]
    pub unsafe fn verification_enabled(this: *const Self) -> bool { !(*this).verifier_.is_null() }

    #[inline]
    pub unsafe fn ResetNodeInfoState(this: *mut Self) {
        // Clean up for the next phase.
        for info in rt::each(
            ZoneVector::<RepresentationSelector_NodeInfo>::begin(&raw mut (*this).info_),
            ZoneVector::<RepresentationSelector_NodeInfo>::end(&raw mut (*this).info_),
        ) {
            RepresentationSelector_NodeInfo::reset_state(info);
        }
    }

    #[inline]
    pub unsafe fn TypeOf(this: *mut Self, node: *mut Node) -> Type {
        let type_ = RepresentationSelector_NodeInfo::feedback_type(Self::GetInfo(this, node));
        if type_.IsInvalid() { NodeProperties::GetType(node) } else { type_ }
    }

    #[inline]
    pub unsafe fn FeedbackTypeOf(this: *mut Self, node: *mut Node) -> Type {
        let type_ = RepresentationSelector_NodeInfo::feedback_type(Self::GetInfo(this, node));
        if type_.IsInvalid() { Type::None_() } else { type_ }
    }

    #[inline]
    pub unsafe fn TypePhi(this: *mut Self, node: *mut Node) -> Type {
        let arity = Operator::ValueInputCount(Node::op(node));
        let mut type_ = Self::FeedbackTypeOf(this, Node::InputAt(node, 0));
        for i in 1..arity {
            type_ = OperationTyper::Merge(
                &raw mut (*this).op_typer_,
                type_,
                Self::FeedbackTypeOf(this, Node::InputAt(node, i)),
            );
        }
        type_
    }

    #[inline]
    pub unsafe fn TypeSelect(this: *mut Self, node: *mut Node) -> Type {
        OperationTyper::Merge(
            &raw mut (*this).op_typer_,
            Self::FeedbackTypeOf(this, Node::InputAt(node, 1)),
            Self::FeedbackTypeOf(this, Node::InputAt(node, 2)),
        )
    }

    #[inline]
    pub unsafe fn UpdateFeedbackType(this: *mut Self, node: *mut Node) -> bool {
        if Operator::ValueOutputCount(Node::op(node)) == 0 {
            return false;
        }
        if (IrOpcode::IsMachineOpcode(Node::opcode(node)) || IrOpcode::IsMachineConstantOpcode(Node::opcode(node)))
            && Node::opcode(node) != IrOpcode::kLoadFramePointer
        {}
        // For any non-phi node just wait until we get all inputs typed. We only
        // allow untyped inputs for phi nodes because phis are the only places
        // where cycles need to be broken.
        if Node::opcode(node) != IrOpcode::kPhi {
            for i in 0..Operator::ValueInputCount(Node::op(node)) {
                if RepresentationSelector_NodeInfo::feedback_type(Self::GetInfo(this, Node::InputAt(node, i)))
                    .IsInvalid()
                {
                    return false;
                }
            }
        }
        let info = Self::GetInfo(this, node);
        let type_ = RepresentationSelector_NodeInfo::feedback_type(info);
        // We preload these values here to avoid increasing the binary size too
        // much, which happens if we inline the calls into the macros below.
        let mut input0_type = Type::new();
        if Node::InputCount(node) > 0 {
            input0_type = Self::FeedbackTypeOf(this, Node::InputAt(node, 0));
        }
        let mut input1_type = Type::new();
        if Node::InputCount(node) > 1 {
            input1_type = Self::FeedbackTypeOf(this, Node::InputAt(node, 1));
        }
        let mut new_type: Type;
        match Node::opcode(node) {
            IrOpcode::kNumberAdd => {
                new_type = OperationTyper::NumberAdd(&raw mut (*this).op_typer_, input0_type, input1_type);
            }
            IrOpcode::kNumberSubtract => {
                new_type = OperationTyper::NumberSubtract(&raw mut (*this).op_typer_, input0_type, input1_type);
            }
            IrOpcode::kNumberMultiply => {
                new_type = OperationTyper::NumberMultiply(&raw mut (*this).op_typer_, input0_type, input1_type);
            }
            IrOpcode::kNumberDivide => {
                new_type = OperationTyper::NumberDivide(&raw mut (*this).op_typer_, input0_type, input1_type);
            }
            IrOpcode::kNumberModulus => {
                new_type = OperationTyper::NumberModulus(&raw mut (*this).op_typer_, input0_type, input1_type);
            }
            IrOpcode::kNumberBitwiseOr => {
                new_type = OperationTyper::NumberBitwiseOr(&raw mut (*this).op_typer_, input0_type, input1_type);
            }
            IrOpcode::kNumberBitwiseXor => {
                new_type = OperationTyper::NumberBitwiseXor(&raw mut (*this).op_typer_, input0_type, input1_type);
            }
            IrOpcode::kNumberBitwiseAnd => {
                new_type = OperationTyper::NumberBitwiseAnd(&raw mut (*this).op_typer_, input0_type, input1_type);
            }
            IrOpcode::kNumberShiftLeft => {
                new_type = OperationTyper::NumberShiftLeft(&raw mut (*this).op_typer_, input0_type, input1_type);
            }
            IrOpcode::kNumberShiftRight => {
                new_type = OperationTyper::NumberShiftRight(&raw mut (*this).op_typer_, input0_type, input1_type);
            }
            IrOpcode::kNumberShiftRightLogical => {
                new_type =
                    OperationTyper::NumberShiftRightLogical(&raw mut (*this).op_typer_, input0_type, input1_type);
            }
            IrOpcode::kNumberAtan2 => {
                new_type = OperationTyper::NumberAtan2(&raw mut (*this).op_typer_, input0_type, input1_type);
            }
            IrOpcode::kNumberImul => {
                new_type = OperationTyper::NumberImul(&raw mut (*this).op_typer_, input0_type, input1_type);
            }
            IrOpcode::kNumberMax => {
                new_type = OperationTyper::NumberMax(&raw mut (*this).op_typer_, input0_type, input1_type);
            }
            IrOpcode::kNumberMin => {
                new_type = OperationTyper::NumberMin(&raw mut (*this).op_typer_, input0_type, input1_type);
            }
            IrOpcode::kNumberPow => {
                new_type = OperationTyper::NumberPow(&raw mut (*this).op_typer_, input0_type, input1_type);
            }
            IrOpcode::kSameValue => {
                new_type = OperationTyper::SameValue(&raw mut (*this).op_typer_, input0_type, input1_type);
            }
            IrOpcode::kSpeculativeNumberAdd => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeNumberAdd(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeNumberSubtract => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeNumberSubtract(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeNumberMultiply => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeNumberMultiply(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeNumberPow => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeNumberPow(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeNumberDivide => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeNumberDivide(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeNumberModulus => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeNumberModulus(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeNumberBitwiseAnd => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeNumberBitwiseAnd(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeNumberBitwiseOr => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeNumberBitwiseOr(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeNumberBitwiseXor => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeNumberBitwiseXor(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeNumberShiftLeft => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeNumberShiftLeft(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeNumberShiftRight => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeNumberShiftRight(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeNumberShiftRightLogical => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeNumberShiftRightLogical(
                        &raw mut (*this).op_typer_,
                        input0_type,
                        input1_type,
                    ),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeAdditiveSafeIntegerAdd => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeAdditiveSafeIntegerAdd(
                        &raw mut (*this).op_typer_,
                        input0_type,
                        input1_type,
                    ),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeAdditiveSafeIntegerSubtract => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeAdditiveSafeIntegerSubtract(
                        &raw mut (*this).op_typer_,
                        input0_type,
                        input1_type,
                    ),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeSmallIntegerAdd => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeSmallIntegerAdd(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeSmallIntegerSubtract => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeSmallIntegerSubtract(
                        &raw mut (*this).op_typer_,
                        input0_type,
                        input1_type,
                    ),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeBigIntAdd => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeBigIntAdd(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeBigIntSubtract => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeBigIntSubtract(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeBigIntMultiply => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeBigIntMultiply(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeBigIntDivide => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeBigIntDivide(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeBigIntModulus => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeBigIntModulus(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeBigIntBitwiseAnd => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeBigIntBitwiseAnd(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeBigIntBitwiseOr => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeBigIntBitwiseOr(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeBigIntBitwiseXor => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeBigIntBitwiseXor(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeBigIntShiftLeft => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeBigIntShiftLeft(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kSpeculativeBigIntShiftRight => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeBigIntShiftRight(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kNumberAbs => {
                new_type = OperationTyper::NumberAbs(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberAcos => {
                new_type = OperationTyper::NumberAcos(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberAcosh => {
                new_type = OperationTyper::NumberAcosh(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberAsin => {
                new_type = OperationTyper::NumberAsin(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberAsinh => {
                new_type = OperationTyper::NumberAsinh(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberAtan => {
                new_type = OperationTyper::NumberAtan(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberAtanh => {
                new_type = OperationTyper::NumberAtanh(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberCbrt => {
                new_type = OperationTyper::NumberCbrt(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberCeil => {
                new_type = OperationTyper::NumberCeil(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberClz32 => {
                new_type = OperationTyper::NumberClz32(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberCos => {
                new_type = OperationTyper::NumberCos(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberCosh => {
                new_type = OperationTyper::NumberCosh(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberExp => {
                new_type = OperationTyper::NumberExp(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberExpm1 => {
                new_type = OperationTyper::NumberExpm1(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberFloor => {
                new_type = OperationTyper::NumberFloor(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberFround => {
                new_type = OperationTyper::NumberFround(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberLog => {
                new_type = OperationTyper::NumberLog(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberLog1p => {
                new_type = OperationTyper::NumberLog1p(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberLog2 => {
                new_type = OperationTyper::NumberLog2(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberLog10 => {
                new_type = OperationTyper::NumberLog10(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberRound => {
                new_type = OperationTyper::NumberRound(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberSign => {
                new_type = OperationTyper::NumberSign(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberSin => {
                new_type = OperationTyper::NumberSin(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberSinh => {
                new_type = OperationTyper::NumberSinh(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberSqrt => {
                new_type = OperationTyper::NumberSqrt(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberTan => {
                new_type = OperationTyper::NumberTan(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberTanh => {
                new_type = OperationTyper::NumberTanh(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberTrunc => {
                new_type = OperationTyper::NumberTrunc(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberToBoolean => {
                new_type = OperationTyper::NumberToBoolean(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberToInt32 => {
                new_type = OperationTyper::NumberToInt32(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberToString => {
                new_type = OperationTyper::NumberToString(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberToUint32 => {
                new_type = OperationTyper::NumberToUint32(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberToUint8Clamped => {
                new_type = OperationTyper::NumberToUint8Clamped(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kIntegral32OrMinusZeroToBigInt => {
                new_type = OperationTyper::Integral32OrMinusZeroToBigInt(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kNumberSilenceNaN => {
                new_type = OperationTyper::NumberSilenceNaN(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kSpeculativeToNumber => {
                new_type = Type::Intersect(
                    OperationTyper::SpeculativeToNumber(&raw mut (*this).op_typer_, input0_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kConvertReceiver => {
                new_type = OperationTyper::ConvertReceiver(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kPlainPrimitiveToNumber => {
                new_type = OperationTyper::ToNumber(&raw mut (*this).op_typer_, input0_type);
            }
            IrOpcode::kCheckBounds => {
                new_type = Type::Intersect(
                    OperationTyper::CheckBounds(&raw mut (*this).op_typer_, input0_type, input1_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kCheckFloat64Hole => {
                new_type = Type::Intersect(
                    OperationTyper::CheckFloat64Hole(&raw mut (*this).op_typer_, input0_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kCheckNumber => {
                new_type = Type::Intersect(
                    OperationTyper::CheckNumber(&raw mut (*this).op_typer_, input0_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kCheckNumberOrUndefined => {
                new_type = Type::Intersect(
                    OperationTyper::CheckNumberOrUndefined(&raw mut (*this).op_typer_, input0_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kCheckNumberFitsInt32 => {
                new_type = Type::Intersect(
                    OperationTyper::CheckNumberFitsInt32(&raw mut (*this).op_typer_, input0_type),
                    RepresentationSelector_NodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcode::kPhi => {
                new_type = Self::TypePhi(this, node);
                if !type_.IsInvalid() {
                    new_type = Self::Weaken(this, node, type_, new_type);
                }
            }
            IrOpcode::kConvertTaggedHoleToUndefined => {
                new_type = OperationTyper::ConvertTaggedHoleToUndefined(
                    &raw mut (*this).op_typer_,
                    Self::FeedbackTypeOf(this, Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kTypeGuard => {
                new_type = OperationTyper::TypeTypeGuard(
                    &raw mut (*this).op_typer_,
                    Node::op(node),
                    Self::FeedbackTypeOf(this, Node::InputAt(node, 0)),
                );
            }
            IrOpcode::kSelect => {
                let p = SelectParametersOf(Node::op(node));
                if (*p).semantics() == branch_semantics::kMachine {
                    if type_.IsInvalid() {
                        RepresentationSelector_NodeInfo::set_feedback_type(
                            Self::GetInfo(this, node),
                            NodeProperties::GetType(node),
                        );
                        return true;
                    }
                    return false;
                }
                new_type = Self::TypeSelect(this, node);
            }
            _ => {
                // Shortcut for operations that we do not handle.
                if type_.IsInvalid() {
                    RepresentationSelector_NodeInfo::set_feedback_type(
                        Self::GetInfo(this, node),
                        NodeProperties::GetType(node),
                    );
                    return true;
                }
                return false;
            }
        }
        // We need to guarantee that the feedback type is a subtype of the upper
        // bound. Naively that should hold, but weakening can actually produce
        // a bigger type if we are unlucky with ordering of phi typing. To be
        // really sure, just intersect the upper bound with the feedback type.
        new_type = Type::Intersect(Self::GetUpperBound(this, node), new_type, Self::graph_zone(this));
        if !type_.IsInvalid() && Type::Is(&raw const new_type, type_) {
            return false;
        }
        RepresentationSelector_NodeInfo::set_feedback_type(Self::GetInfo(this, node), new_type);
        if FlagValues::trace_representation.to_bool() {
            Self::PrintNodeFeedbackType(this, node);
        }
        true
    }

    #[inline]
    pub unsafe fn PrintNodeFeedbackType(this: *mut Self, n: *mut Node) {
        rt::local!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"#".as_ptr()), Node::id(n)),
                    c":".as_ptr(),
                ),
                Node::op(n),
            ),
            c"(".as_ptr(),
        );
        let mut j: i32 = 0;
        let range_1 = Node::inputs(n);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let i = begin_1.op_deref();
            let is_1 = j > 0;
            j = j.wrapping_add(1);
            if is_1 {
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c", ".as_ptr());
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"#".as_ptr()), Node::id(i)),
                    c":".as_ptr(),
                ),
                Operator::mnemonic(Node::op(i)),
            );
            Node_Inputs_const_iterator::op_inc(&raw mut begin_1);
        }
        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c")".as_ptr());
        if NodeProperties::IsTyped(n) {
            let static_type = NodeProperties::GetType(n);
            crate::src::compiler::turbofan_types::op_shl(
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"  [Static type: ".as_ptr()),
                static_type,
            );
            let feedback_type = RepresentationSelector_NodeInfo::feedback_type(Self::GetInfo(this, n));
            if !feedback_type.IsInvalid() && feedback_type.op_ne(static_type) {
                crate::src::compiler::turbofan_types::op_shl(
                    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c", Feedback type: ".as_ptr()),
                    feedback_type,
                );
            }
            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"]".as_ptr());
        }
        ostream::__Cr_op_shl_fn_54236(os as *mut ostream, Some(endl_i8_char_traits_i8));
    }

    #[inline]
    pub unsafe fn Weaken(this: *mut Self, node: *mut Node, previous_type: Type, current_type: Type) -> Type {
        // If the types have nothing to do with integers, return the types.
        let integer = (*(*this).type_cache_).kInteger;
        if !Type::Maybe(&raw const previous_type, integer) {
            return current_type;
        }
        let current_integer = Type::Intersect(current_type, integer, Self::graph_zone(this));
        let previous_integer = Type::Intersect(previous_type, integer, Self::graph_zone(this));
        // Once we start weakening a node, we should always weaken.
        if !RepresentationSelector_NodeInfo::weakened(Self::GetInfo(this, node)) {
            // Only weaken if there is range involved; we should converge quickly
            // for all other types (the exception is a union of many constants,
            // but we currently do not increase the number of constants in unions).
            let previous = Type::GetRange(&raw const previous_integer);
            let current = Type::GetRange(&raw const current_integer);
            if current.IsInvalid() || previous.IsInvalid() {
                return current_type;
            }
            // Range is involved => we are weakening.
            RepresentationSelector_NodeInfo::set_weakened(Self::GetInfo(this, node));
        }
        Type::Union(
            current_type,
            OperationTyper::WeakenRange(&raw mut (*this).op_typer_, previous_integer, current_integer),
            Self::graph_zone(this),
        )
    }

    /// Generates a pre-order traversal of the nodes, starting with End.
    #[inline]
    pub unsafe fn GenerateTraversal(this: *mut Self) {
        // Reset previous state.
        Self::ResetNodeInfoState(this);
        ZoneVector::<*mut Node>::internal_clear_b4641(&raw mut (*this).traversal_nodes_);
        (*this).count_ = TFGraph::NodeCount(Self::graph(this));
        ZoneVector::<RepresentationSelector_NodeInfo>::internal_resize_usize_a0f8d(
            &raw mut (*this).info_,
            (*this).count_,
        );
        let mut stack = ZoneStack::<RepresentationSelector_NodeState>::new((*this).zone_);
        let _stack = rt::guard(&raw mut stack);
        __Cr_stack_NodeState_ZoneDeque_NodeState_e4c3c::__Cr_push_T_fe67f::<32>(
            &raw mut stack.base,
            &mut RepresentationSelector_NodeState { node: TFGraph::end(Self::graph(this)), input_index: 0 },
        );
        RepresentationSelector_NodeInfo::set_pushed(Self::GetInfo(this, TFGraph::end(Self::graph(this))));
        while !__Cr_stack_NodeState_ZoneDeque_NodeState_e4c3c::__Cr_empty_const_c3bf3(&raw const stack.base) {
            let current = __Cr_stack_NodeState_ZoneDeque_NodeState_e4c3c::__Cr_top_ce181::<32>(&raw mut stack.base);
            let node = (*current).node;
            // If there is an unvisited input, push it and continue with that node.
            let mut pushed_unvisited = false;
            while (*current).input_index < Node::InputCount(node) {
                let input = Node::InputAt(node, (*current).input_index);
                let input_info = Self::GetInfo(this, input);
                (*current).input_index = (*current).input_index.wrapping_add(1);
                if RepresentationSelector_NodeInfo::unvisited(input_info) {
                    RepresentationSelector_NodeInfo::set_pushed(input_info);
                    __Cr_stack_NodeState_ZoneDeque_NodeState_e4c3c::__Cr_push_T_fe67f::<32>(
                        &raw mut stack.base,
                        &mut RepresentationSelector_NodeState { node: input, input_index: 0 },
                    );
                    pushed_unvisited = true;
                    break;
                } else if RepresentationSelector_NodeInfo::pushed(input_info) {
                    // Optimization for the Retype phase.
                    // If we had already pushed (and not visited) an input, it means that
                    // the current node will be visited in the Retype phase before one of
                    // its inputs. If this happens, the current node might need to be
                    // revisited.
                    Self::MarkAsPossibleRevisit(this, node, input);
                }
            }
            if pushed_unvisited {
                continue;
            }
            __Cr_stack_NodeState_ZoneDeque_NodeState_e4c3c::__Cr_pop_ab3a7::<32>(&raw mut stack.base);
            let info = Self::GetInfo(this, node);
            RepresentationSelector_NodeInfo::set_visited(info);
            // Generate the traversal
            ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut (*this).traversal_nodes_, &raw const node);
        }
    }

    #[inline]
    pub unsafe fn PushNodeToRevisitIfVisited(this: *mut Self, node: *mut Node) {
        let info = Self::GetInfo(this, node);
        if RepresentationSelector_NodeInfo::visited(info) {
            if FlagValues::trace_representation.to_bool() {
                PrintF(c" QUEUEING #%d: %s\n".as_ptr(), rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))));
            }
            RepresentationSelector_NodeInfo::set_queued(info);
            queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_T_64019(&raw mut (*this).revisit_queue_.base, &raw const node);
        }
    }

    /// Tries to update the feedback type of the node, as well as setting its
    /// machine representation (in VisitNode). Returns true iff updating the
    /// feedback type is successful.
    #[inline]
    pub unsafe fn RetypeNode(this: *mut Self, node: *mut Node) -> bool {
        let info = Self::GetInfo(this, node);
        RepresentationSelector_NodeInfo::set_visited(info);
        let updated = Self::UpdateFeedbackType(this, node);
        if FlagValues::trace_representation.to_bool() {
            PrintF(c" visit #%d: %s\n".as_ptr(), rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))));
        }
        Self::VisitNode_1(
            this,
            node,
            RepresentationSelector_NodeInfo::truncation(info),
            std::ptr::null_mut::<SimplifiedLowering>(),
        );
        if FlagValues::trace_representation.to_bool() {
            PrintF(
                c"  ==> output %s\n".as_ptr(),
                rt::va!(MachineReprToString(RepresentationSelector_NodeInfo::representation(info))),
            );
        }
        updated
    }

    /// Visits the node and marks it as visited. Inside of VisitNode, we might
    /// change the truncation of one of our inputs (see EnqueueInput<PROPAGATE> for
    /// this). If we change the truncation of an already visited node, we will add
    /// it to the revisit queue.
    #[inline]
    pub unsafe fn PropagateTruncation(this: *mut Self, node: *mut Node) {
        let info = Self::GetInfo(this, node);
        RepresentationSelector_NodeInfo::set_visited(info);
        if FlagValues::trace_representation.to_bool() {
            PrintF(
                c" visit #%d: %s (trunc: %s)\n".as_ptr(),
                rt::va!(
                    Node::id(node),
                    Operator::mnemonic(Node::op(node)),
                    Truncation::description(&RepresentationSelector_NodeInfo::truncation(info))
                ),
            );
        }
        Self::VisitNode_0(
            this,
            node,
            RepresentationSelector_NodeInfo::truncation(info),
            std::ptr::null_mut::<SimplifiedLowering>(),
        );
    }

    /// Backward propagation of truncations to a fixpoint.
    #[inline]
    pub unsafe fn RunPropagatePhase(this: *mut Self) {
        if FlagValues::trace_representation.to_bool() {
            PrintF(c"--{Propagate phase}--\n".as_ptr(), rt::va!());
        }
        Self::ResetNodeInfoState(this);
        // Process nodes in reverse post order, with End as the root.
        let range_1 = base_Reversed_T_104_4e1c9::<*mut Node>(&raw mut (*this).traversal_nodes_);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<*mut Node>(begin_1, end_1) {
            let node = *begin_1.__Cr_op_deref_const_71233();
            Self::PropagateTruncation(this, node);
            while !queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_empty_const_58325(&raw const (*this).revisit_queue_.base) {
                let revisited_node =
                    *queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_front_c336d::<64>(&raw mut (*this).revisit_queue_.base);
                queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_pop_d05ad::<64>(&raw mut (*this).revisit_queue_.base);
                Self::PropagateTruncation(this, revisited_node);
            }
            reverse_iterator::<*mut *mut Node>::__Cr_op_inc_a5871(&raw mut begin_1);
        }
    }

    /// Forward propagation of types from type feedback to a fixpoint.
    #[inline]
    pub unsafe fn RunRetypePhase(this: *mut Self) {
        if FlagValues::trace_representation.to_bool() {
            PrintF(c"--{Retype phase}--\n".as_ptr(), rt::va!());
        }
        Self::ResetNodeInfoState(this);
        let mut it = ZoneVector::<*mut Node>::cbegin(&raw const (*this).traversal_nodes_);
        while it != ZoneVector::<*mut Node>::cend(&raw const (*this).traversal_nodes_) {
            'next: {
                let node = *it;
                if !Self::RetypeNode(this, node) {
                    break 'next;
                }
                let revisit_it = map_Node_ptr_653b::find(&raw mut (*this).might_need_revisit_.base, &raw const node);
                if __Cr_op_eq_T_T_414b9::<
                    *mut Node,
                    ZoneVector<*mut Node>,
                    __Cr___tree_node_c55ed<__value_type_Node_ptr_ZoneVector_Node_ptr, pair_const_Node_ptr_e8ba>,
                >(revisit_it, map_Node_ptr_653b::end(&raw mut (*this).might_need_revisit_.base))
                {
                    break 'next;
                }
                let range_1 = &raw mut (*__map_iterator::<__tree_iterator_145d>::__Cr_op_arrow_const_f7497(
                    &raw const revisit_it,
                ))
                .second;
                for user in rt::values(ZoneVector::<*mut Node>::begin(range_1), ZoneVector::<*mut Node>::end(range_1)) {
                    Self::PushNodeToRevisitIfVisited(this, user);
                }
                // Process the revisit queue.
                while !queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_empty_const_58325(&raw const (*this).revisit_queue_.base)
                {
                    let revisit_node = *queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_front_c336d::<64>(
                        &raw mut (*this).revisit_queue_.base,
                    );
                    queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_pop_d05ad::<64>(&raw mut (*this).revisit_queue_.base);
                    if !Self::RetypeNode(this, revisit_node) {
                        continue;
                    }
                    // Here we need to check all uses since we can't easily know which
                    // nodes will need to be revisited due to having an input which was
                    // a revisited node.
                    let range_2 = Node::uses(revisit_node);
                    let mut begin_2 = range_2.begin();
                    let end_2 = range_2.end();
                    while begin_2.op_ne(end_2) {
                        let user = begin_2.op_deref();
                        Self::PushNodeToRevisitIfVisited(this, user);
                        Node_Uses_const_iterator::op_inc(&raw mut begin_2);
                    }
                }
            }
            it = it.add(1);
        }
    }

    /// Lowering and change insertion phase.
    #[inline]
    pub unsafe fn RunLowerPhase(this: *mut Self, lowering: *mut SimplifiedLowering) {
        if FlagValues::trace_representation.to_bool() {
            PrintF(c"--{Lower phase}--\n".as_ptr(), rt::va!());
        }
        let mut it = ZoneVector::<*mut Node>::cbegin(&raw const (*this).traversal_nodes_);
        while it != ZoneVector::<*mut Node>::cend(&raw const (*this).traversal_nodes_) {
            {
                let node = *it;
                let info = Self::GetInfo(this, node);
                if FlagValues::trace_representation.to_bool() {
                    PrintF(c" visit #%d: %s\n".as_ptr(), rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))));
                }
                // Reuse {VisitNode()} so the representation rules are in one place.
                let _scope = rt::scoped(SourcePositionTable_Scope::new(
                    (*this).source_positions_,
                    SourcePositionTable::GetSourcePosition_Node_ptr((*this).source_positions_, node),
                ));
                let _origin_scope = rt::scoped(NodeOriginTable_Scope::new(
                    (*this).node_origins_,
                    c"simplified lowering".as_ptr(),
                    node,
                ));
                Self::VisitNode_2(this, node, RepresentationSelector_NodeInfo::truncation(info), lowering);
            }
            it = it.add(1);
        }
        // Perform the final replacements.
        let mut i = ZoneVector::<*mut Node>::begin(&raw mut (*this).replacements_);
        while i != ZoneVector::<*mut Node>::end(&raw mut (*this).replacements_) {
            let node = *i;
            i = i.add(1);
            let replacement = *i;
            Node::ReplaceUses(node, replacement);
            Node::Kill(node);
            // We also need to replace the node in the rest of the vector.
            let mut j = i.add(1);
            while j != ZoneVector::<*mut Node>::end(&raw mut (*this).replacements_) {
                j = j.add(1);
                if *j == node {
                    *j = replacement;
                }
                j = j.add(1);
            }
            i = i.add(1);
        }
    }

    #[inline]
    pub unsafe fn RunVerifyPhase(this: *mut Self, compilation_info: *mut OptimizedCompilationInfo) {
        if FlagValues::trace_representation.to_bool() {
            PrintF(c"--{Verify Phase}--\n".as_ptr(), rt::va!());
        }
        // Patch pending type overrides.
        let range_1 = SimplifiedLoweringVerifier::machine_uses_of_constants((*this).verifier_);
        let mut begin_1 = unordered_map_Node_ptr_6cb6::begin_const(range_1 as *const unordered_map_Node_ptr_6cb6);
        let end_1 = unordered_map_Node_ptr_6cb6::end_const(range_1 as *const unordered_map_Node_ptr_6cb6);
        while !__Cr_op_eq_T_T_7a4cb::<*mut Node, ZoneVector<*mut Node>>(begin_1, end_1) {
            let parts = begin_1.op_deref();
            let constant = &raw const (*parts).first;
            let uses = &raw const (*parts).second;
            let typed_constant = Self::InsertTypeOverrideForVerifier(this, &Type::Machine(), *constant);
            for use_ in rt::values(ZoneVector::<*mut Node>::begin_const(uses), ZoneVector::<*mut Node>::end_const(uses))
            {
                let mut i: i32 = 0;
                while i < Node::InputCount(use_) {
                    if Node::InputAt(use_, i) == *constant {
                        Node::ReplaceInput(use_, i, typed_constant);
                    }
                    i += 1;
                }
            }
            __hash_map_const_iterator::<__hash_const_iterator_edd3>::op_inc(&raw mut begin_1);
        }
        // Generate a new traversal containing all the new nodes created during
        // lowering.
        Self::GenerateTraversal(this);
        // Set node types to the refined types computed during retyping.
        for node in rt::values(
            ZoneVector::<*mut Node>::begin(&raw mut (*this).traversal_nodes_),
            ZoneVector::<*mut Node>::end(&raw mut (*this).traversal_nodes_),
        ) {
            let info = Self::GetInfo(this, node);
            if !RepresentationSelector_NodeInfo::feedback_type(info).IsInvalid() {
                NodeProperties::SetType(node, RepresentationSelector_NodeInfo::feedback_type(info));
            }
        }
        // Print graph.
        if !compilation_info.is_null() && OptimizedCompilationInfo::trace_turbo_json(compilation_info) {
            rt::local!(scope, UnparkedScopeIfNeeded);
            UnparkedScopeIfNeeded::ctor(scope, (*this).broker_, true);
            let _scope = rt::guard(scope);
            rt::local!(json_of, TurboJsonFile);
            TurboJsonFile::ctor(json_of, compilation_info, ios_base::app);
            let _json_of = rt::guard(json_of);
            rt::local!(writer, JSONGraphWriter);
            JSONGraphWriter::ctor(
                writer,
                json_of as *mut ostream,
                Self::graph(this),
                (*this).source_positions_,
                (*this).node_origins_,
            );
            JSONGraphWriter::PrintPhase(writer, c"V8.TFSimplifiedLowering [after lower]".as_ptr());
        }
        // Verify all nodes.
        for node in rt::values(
            ZoneVector::<*mut Node>::begin(&raw mut (*this).traversal_nodes_),
            ZoneVector::<*mut Node>::end(&raw mut (*this).traversal_nodes_),
        ) {
            SimplifiedLoweringVerifier::VisitNode((*this).verifier_, node, &raw mut (*this).op_typer_);
        }
        // Print graph.
        if !compilation_info.is_null() && OptimizedCompilationInfo::trace_turbo_json(compilation_info) {
            rt::local!(scope, UnparkedScopeIfNeeded);
            UnparkedScopeIfNeeded::ctor(scope, (*this).broker_, true);
            let _scope_2 = rt::guard(scope);
            rt::local!(json_of, TurboJsonFile);
            TurboJsonFile::ctor(json_of, compilation_info, ios_base::app);
            let _json_of_2 = rt::guard(json_of);
            rt::local!(writer, JSONGraphWriterWithVerifierTypes);
            JSONGraphWriterWithVerifierTypes::ctor(
                writer,
                json_of as *mut ostream,
                Self::graph(this),
                (*this).source_positions_,
                (*this).node_origins_,
                (*this).verifier_,
            );
            JSONGraphWriter::PrintPhase(
                writer as *mut JSONGraphWriter,
                c"V8.TFSimplifiedLowering [after verify]".as_ptr(),
            );
        }
        // Eliminate all introduced hints.
        let range_5 = SimplifiedLoweringVerifier::inserted_hints((*this).verifier_);
        for node in
            rt::values(ZoneVector::<*mut Node>::begin_const(range_5), ZoneVector::<*mut Node>::end_const(range_5))
        {
            let input = Node::InputAt(node, 0);
            Node::ReplaceUses(node, input);
            Node::Kill(node);
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, lowering: *mut SimplifiedLowering) {
        Self::GenerateTraversal(this);
        Self::RunPropagatePhase(this);
        Self::RunRetypePhase(this);
        Self::RunLowerPhase(this, lowering);
        if Self::verification_enabled(this) {
            Self::RunVerifyPhase(this, (*lowering).info_);
        }
    }

    /// Just assert for Retype and Lower. Propagate specialized below.
    #[inline]
    pub unsafe fn EnqueueInput(this: *mut Self, use_node: *mut Node, index: i32, use_info: UseInfo) {}

    #[inline]
    pub unsafe fn propagate<const T: u32>() -> bool { T == PROPAGATE }

    #[inline]
    pub unsafe fn retype<const T: u32>() -> bool { T == RETYPE }

    #[inline]
    pub unsafe fn lower<const T: u32>() -> bool { T == LOWER }

    /// Just assert for Retype and Lower. Propagate specialized below.
    #[inline]
    pub unsafe fn ProcessRemainingInputs(this: *mut Self, node: *mut Node, index: i32) {}

    #[inline]
    pub unsafe fn GetUpperBound(this: *mut Self, node: *mut Node) -> Type { NodeProperties::GetType(node) }

    #[inline]
    pub unsafe fn InputCannotBe(this: *mut Self, node: *mut Node, type_: Type) -> bool {
        !Type::Maybe(&Self::GetUpperBound(this, Node::InputAt(node, 0)), type_)
    }

    #[inline]
    pub unsafe fn InputIs(this: *mut Self, node: *mut Node, type_: Type) -> bool {
        Type::Is(&Self::GetUpperBound(this, Node::InputAt(node, 0)), type_)
    }

    #[inline]
    pub unsafe fn BothInputsAreSigned32(this: *mut Self, node: *mut Node) -> bool {
        Self::BothInputsAre(this, node, Type::Signed32())
    }

    #[inline]
    pub unsafe fn BothInputsAreUnsigned32(this: *mut Self, node: *mut Node) -> bool {
        Self::BothInputsAre(this, node, Type::Unsigned32())
    }

    #[inline]
    pub unsafe fn BothInputsAre(this: *mut Self, node: *mut Node, type_: Type) -> bool {
        Type::Is(&Self::GetUpperBound(this, Node::InputAt(node, 0)), type_)
            && Type::Is(&Self::GetUpperBound(this, Node::InputAt(node, 1)), type_)
    }

    #[inline]
    pub unsafe fn IsNodeRepresentationTagged(this: *mut Self, node: *mut Node) -> bool {
        let representation = RepresentationSelector_NodeInfo::representation(Self::GetInfo(this, node));
        IsAnyTagged(representation)
    }

    #[inline]
    pub unsafe fn OneInputCannotBe(this: *mut Self, node: *mut Node, type_: Type) -> bool {
        !Type::Maybe(&Self::GetUpperBound(this, Node::InputAt(node, 0)), type_)
            || !Type::Maybe(&Self::GetUpperBound(this, Node::InputAt(node, 1)), type_)
    }

    #[inline]
    pub unsafe fn ChangeToDeadValue(this: *mut Self, node: *mut Node, mut effect: *mut Node, control: *mut Node) {
        // If the node is unreachable, insert an Unreachable node and mark the
        // value dead.
        // TODO(jarin,turbofan) Find a way to unify/merge this insertion with
        // InsertUnreachableIfNecessary.
        effect = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Unreachable(Self::common(this)),
            effect,
            control,
        );
        let unreachable = effect;
        let dead_value = CommonOperatorBuilder::DeadValue(
            Self::common(this),
            RepresentationSelector_NodeInfo::representation(Self::GetInfo(this, node)),
            1,
        );
        Node::ReplaceInput(node, 0, unreachable);
        Node::TrimInputCount(node, Operator::ValueInputCount(dead_value));
        ReplaceEffectControlUses(node, effect, control);
        Self::ChangeOp(this, node, dead_value);
    }

    /// This function is a generalization of ChangeToPureOp. It can be used to
    /// replace a node that is part of the effect and control chain by a value-only
    /// node (one without effect or control outputs).
    #[inline]
    pub unsafe fn ReplaceWithValueNode(this: *mut Self, node: *mut Node, replacement: *mut Node) {
        if Operator::EffectInputCount(Node::op(node)) > 0 {
            if Self::TypeOf(this, node).IsNone() {
                Self::ChangeToDeadValue(
                    this,
                    node,
                    NodeProperties::GetEffectInput(node, 0),
                    NodeProperties::GetControlInput(node, 0),
                );
                return;
            }
        }
        Self::DeferReplacement(this, node, replacement);
    }

    #[inline]
    pub unsafe fn ReplaceWithPureNode(this: *mut Self, node: *mut Node, pure_node: *mut Node) {
        Self::ReplaceWithValueNode(this, node, pure_node);
    }

    #[inline]
    pub unsafe fn ChangeToPureOp(this: *mut Self, node: *mut Node, new_op: *const Operator) {
        if Operator::EffectInputCount(Node::op(node)) > 0 {
            let control = NodeProperties::GetControlInput(node, 0);
            let effect = NodeProperties::GetEffectInput(node, 0);
            if Self::TypeOf(this, node).IsNone() {
                Self::ChangeToDeadValue(this, node, effect, control);
                return;
            }
            // Rewire the effect and control chains.
            Node::TrimInputCount(node, Operator::ValueInputCount(new_op));
            ReplaceEffectControlUses(node, effect, control);
        }
        Self::ChangeOp(this, node, new_op);
    }

    #[inline]
    pub unsafe fn ChangeUnaryToPureBinaryOp(
        this: *mut Self,
        node: *mut Node,
        new_op: *const Operator,
        new_input_index: i32,
        new_input: *mut Node,
    ) {
        if Operator::EffectInputCount(Node::op(node)) > 0 {
            let control = NodeProperties::GetControlInput(node, 0);
            let effect = NodeProperties::GetEffectInput(node, 0);
            if Self::TypeOf(this, node).IsNone() {
                Self::ChangeToDeadValue(this, node, effect, control);
                return;
            }
            Node::TrimInputCount(node, Operator::ValueInputCount(Node::op(node)));
            ReplaceEffectControlUses(node, effect, control);
        }
        if new_input_index == 0 {
            Node::InsertInput(node, MachineGraph::zone((*this).jsgraph_ as *const MachineGraph), 0, new_input);
        } else {
            Node::AppendInput(node, MachineGraph::zone((*this).jsgraph_ as *const MachineGraph), new_input);
        }
        Self::ChangeOp(this, node, new_op);
    }

    /// Converts input {index} of {node} according to given UseInfo {use},
    /// assuming the type of the input is {input_type}. If {input_type} is null,
    /// it takes the input from the input node {TypeOf(node->InputAt(index))}.
    #[inline]
    pub unsafe fn ConvertInput(this: *mut Self, node: *mut Node, index: i32, use_: UseInfo, mut input_type: Type) {
        // In the change phase, insert a change before the use if necessary.
        if UseInfo::representation(&raw const use_) == machine_representation::kNone {
            // No input requirement on the use.
            return;
        }
        let mut input = Node::InputAt(node, index);
        let input_info = Self::GetInfo(this, input);
        let input_rep = RepresentationSelector_NodeInfo::representation(input_info);
        if input_rep != UseInfo::representation(&raw const use_)
            || UseInfo::type_check(&raw const use_) != type_check_kind::kNone
        {
            // Output representation doesn't match usage.
            if FlagValues::trace_representation.to_bool() {
                PrintF(
                    c"  change: #%d:%s(@%d #%d:%s) ".as_ptr(),
                    rt::va!(
                        Node::id(node),
                        Operator::mnemonic(Node::op(node)),
                        index,
                        Node::id(input),
                        Operator::mnemonic(Node::op(input))
                    ),
                );
            }
            if FlagValues::trace_representation.to_bool() {
                PrintF(
                    c"from %s to %s:%s\n".as_ptr(),
                    rt::va!(
                        MachineReprToString(RepresentationSelector_NodeInfo::representation(input_info)),
                        MachineReprToString(UseInfo::representation(&raw const use_)),
                        Truncation::description(&UseInfo::truncation(&raw const use_))
                    ),
                );
            }
            if input_type.IsInvalid() {
                input_type = Self::TypeOf(this, input);
            } else {
                // This case is reached when ConvertInput is called for TypeGuard nodes
                // which explicitly set the {input_type} for their input. In order to
                // correctly verify the resulting graph, we have to preserve this
                // forced type for the verifier.
                input = Self::InsertTypeOverrideForVerifier(this, &raw const input_type, input);
            }
            let n =
                RepresentationChanger::GetRepresentationFor((*this).changer_, input, input_rep, input_type, node, use_);
            Node::ReplaceInput(node, index, n);
        }
    }

    /// Marks node as a possible revisit since it is a use of input that will be
    /// visited before input is visited.
    #[inline]
    pub unsafe fn MarkAsPossibleRevisit(this: *mut Self, node: *mut Node, input: *mut Node) {
        let mut it = map_Node_ptr_653b::find(&raw mut (*this).might_need_revisit_.base, &raw const input);
        if __Cr_op_eq_T_T_414b9::<
            *mut Node,
            ZoneVector<*mut Node>,
            __Cr___tree_node_c55ed<__value_type_Node_ptr_ZoneVector_Node_ptr, pair_const_Node_ptr_e8ba>,
        >(it, map_Node_ptr_653b::end(&raw mut (*this).might_need_revisit_.base))
        {
            {
                rt::local!(t_1, pair_const_Node_ptr_e8ba);
                let mut t_2 = ZoneVector::<*mut Node>::new(Self::zone(this));
                pair_const_Node_ptr_e8ba::__Cr_ctor_T_T_155_39f13(t_1, input, &raw mut t_2);
                it = map_Node_ptr_653b::insert_pair_const_Node_ptr_e8ba_ref(
                    &raw mut (*this).might_need_revisit_.base,
                    t_1,
                )
                .first;
            }
        }
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(
            &raw mut (*__map_iterator::<__tree_iterator_145d>::__Cr_op_arrow_const_f7497(&raw const it)).second,
            &raw const node,
        );
        if FlagValues::trace_representation.to_bool() {
            PrintF(
                c" Marking #%d: %s as needing revisit due to #%d: %s\n".as_ptr(),
                rt::va!(
                    Node::id(node),
                    Operator::mnemonic(Node::op(node)),
                    Node::id(input),
                    Operator::mnemonic(Node::op(input))
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn VisitReturn_2(this: *mut Self, node: *mut Node) {
        let first_effect_index = NodeProperties::FirstEffectIndex(node);
        // Visit integer slot count to pop
        Self::ProcessInput_2(this, node, 0, UseInfo::TruncatingWord32());
        // Visit value, context and frame state inputs as tagged.
        for i in 1..first_effect_index {
            Self::ProcessInput_2(this, node, i, UseInfo::AnyTagged());
        }
        // Only enqueue other inputs (effects, control).
    }

    #[inline]
    pub unsafe fn VisitReturn_0(this: *mut Self, node: *mut Node) {
        let first_effect_index = NodeProperties::FirstEffectIndex(node);
        // Visit integer slot count to pop
        Self::ProcessInput_0(this, node, 0, UseInfo::TruncatingWord32());
        // Visit value, context and frame state inputs as tagged.
        for i in 1..first_effect_index {
            Self::ProcessInput_0(this, node, i, UseInfo::AnyTagged());
        }
        // Only enqueue other inputs (effects, control).
        let mut i = first_effect_index;
        while i < Node::InputCount(node) {
            Self::EnqueueInput_0(this, node, i, UseInfo::None_());
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn VisitReturn_1(this: *mut Self, node: *mut Node) {
        let first_effect_index = NodeProperties::FirstEffectIndex(node);
        // Visit integer slot count to pop
        Self::ProcessInput_1(this, node, 0, UseInfo::TruncatingWord32());
        // Visit value, context and frame state inputs as tagged.
        for i in 1..first_effect_index {
            Self::ProcessInput_1(this, node, i, UseInfo::AnyTagged());
        }
        // Only enqueue other inputs (effects, control).
    }

    /// Helper for an unused node. If the operation still needs to guarantee valid
    /// inputs, it can propate its input {use}.
    #[inline]
    pub unsafe fn VisitUnused_2(this: *mut Self, node: *mut Node, use_: UseInfo) {
        let first_effect_index = NodeProperties::FirstEffectIndex(node);
        for i in 0..first_effect_index {
            Self::ProcessInput_2(this, node, i, use_);
        }
        if Self::lower::<2>() {
            if FlagValues::trace_representation.to_bool() {
                PrintF(
                    c"disconnecting unused #%d:%s\n".as_ptr(),
                    rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))),
                );
            }
            Self::DisconnectFromEffectAndControl(this, node);
            Node::NullAllInputs(node); // Node is now dead.
            Self::DeferReplacement(
                this,
                node,
                TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::Plug(Self::common(this))),
            );
        }
    }

    #[inline]
    pub unsafe fn VisitUnused_0(this: *mut Self, node: *mut Node, use_: UseInfo) {
        let first_effect_index = NodeProperties::FirstEffectIndex(node);
        for i in 0..first_effect_index {
            Self::ProcessInput_0(this, node, i, use_);
        }
        Self::ProcessRemainingInputs_0(this, node, first_effect_index);
        if Self::lower::<0>() {
            if FlagValues::trace_representation.to_bool() {
                PrintF(
                    c"disconnecting unused #%d:%s\n".as_ptr(),
                    rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))),
                );
            }
            Self::DisconnectFromEffectAndControl(this, node);
            Node::NullAllInputs(node); // Node is now dead.
            Self::DeferReplacement(
                this,
                node,
                TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::Plug(Self::common(this))),
            );
        }
    }

    #[inline]
    pub unsafe fn VisitUnused_1(this: *mut Self, node: *mut Node, use_: UseInfo) {
        let first_effect_index = NodeProperties::FirstEffectIndex(node);
        for i in 0..first_effect_index {
            Self::ProcessInput_1(this, node, i, use_);
        }
        if Self::lower::<1>() {
            if FlagValues::trace_representation.to_bool() {
                PrintF(
                    c"disconnecting unused #%d:%s\n".as_ptr(),
                    rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))),
                );
            }
            Self::DisconnectFromEffectAndControl(this, node);
            Node::NullAllInputs(node); // Node is now dead.
            Self::DeferReplacement(
                this,
                node,
                TFGraph::NewNode(Self::graph(this), CommonOperatorBuilder::Plug(Self::common(this))),
            );
        }
    }

    /// Helper for no-op node.
    #[inline]
    pub unsafe fn VisitNoop_2(this: *mut Self, node: *mut Node, truncation: Truncation, restriction_type: Type) {
        if truncation.IsUnused() {
            Self::VisitUnused_2(this, node, UseInfo::None_());
            return;
        }
        let representation = Self::GetOutputInfoForPhi(this, Self::TypeOf(this, node), truncation);
        Self::VisitUnop_2(
            this,
            node,
            UseInfo::new(representation, truncation, type_check_kind::kNone, FeedbackSource::new()),
            representation,
            restriction_type,
        );
        if Self::lower::<2>() {
            Self::DeferReplacement(this, node, Node::InputAt(node, 0));
        }
    }

    #[inline]
    pub unsafe fn VisitNoop_0(this: *mut Self, node: *mut Node, truncation: Truncation, restriction_type: Type) {
        if truncation.IsUnused() {
            Self::VisitUnused_0(this, node, UseInfo::None_());
            return;
        }
        let representation = Self::GetOutputInfoForPhi(this, Self::TypeOf(this, node), truncation);
        Self::VisitUnop_0(
            this,
            node,
            UseInfo::new(representation, truncation, type_check_kind::kNone, FeedbackSource::new()),
            representation,
            restriction_type,
        );
        if Self::lower::<0>() {
            Self::DeferReplacement(this, node, Node::InputAt(node, 0));
        }
    }

    #[inline]
    pub unsafe fn VisitNoop_1(this: *mut Self, node: *mut Node, truncation: Truncation, restriction_type: Type) {
        if truncation.IsUnused() {
            Self::VisitUnused_1(this, node, UseInfo::None_());
            return;
        }
        let representation = Self::GetOutputInfoForPhi(this, Self::TypeOf(this, node), truncation);
        Self::VisitUnop_1(
            this,
            node,
            UseInfo::new(representation, truncation, type_check_kind::kNone, FeedbackSource::new()),
            representation,
            restriction_type,
        );
        if Self::lower::<1>() {
            Self::DeferReplacement(this, node, Node::InputAt(node, 0));
        }
    }

    /// Helper for binops of the R x L -> O variety.
    #[inline]
    pub unsafe fn VisitBinop_2_UseInfo(
        this: *mut Self,
        node: *mut Node,
        left_use: UseInfo,
        right_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    ) {
        Self::ProcessInput_2(this, node, 0, left_use);
        Self::ProcessInput_2(this, node, 1, right_use);
        Self::SetOutput_2(this, node, output, restriction_type);
    }

    #[inline]
    pub unsafe fn VisitBinop_0_UseInfo(
        this: *mut Self,
        node: *mut Node,
        left_use: UseInfo,
        right_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    ) {
        Self::ProcessInput_0(this, node, 0, left_use);
        Self::ProcessInput_0(this, node, 1, right_use);
        let mut i: i32 = 2;
        while i < Node::InputCount(node) {
            Self::EnqueueInput_0(this, node, i, UseInfo::None_());
            i += 1;
        }
        Self::SetOutput_0(this, node, output, restriction_type);
    }

    #[inline]
    pub unsafe fn VisitBinop_1_UseInfo(
        this: *mut Self,
        node: *mut Node,
        left_use: UseInfo,
        right_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    ) {
        Self::ProcessInput_1(this, node, 0, left_use);
        Self::ProcessInput_1(this, node, 1, right_use);
        Self::SetOutput_1(this, node, output, restriction_type);
    }

    /// Helper for binops of the I x I -> O variety.
    #[inline]
    pub unsafe fn VisitBinop_2(
        this: *mut Self,
        node: *mut Node,
        input_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    ) {
        Self::VisitBinop_2_UseInfo(this, node, input_use, input_use, output, restriction_type);
    }

    #[inline]
    pub unsafe fn VisitBinop_0(
        this: *mut Self,
        node: *mut Node,
        input_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    ) {
        Self::VisitBinop_0_UseInfo(this, node, input_use, input_use, output, restriction_type);
    }

    #[inline]
    pub unsafe fn VisitBinop_1(
        this: *mut Self,
        node: *mut Node,
        input_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    ) {
        Self::VisitBinop_1_UseInfo(this, node, input_use, input_use, output, restriction_type);
    }

    #[inline]
    pub unsafe fn VisitSpeculativeInt32Binop_2(this: *mut Self, node: *mut Node) {
        if Self::BothInputsAre(this, node, Type::NumberOrOddball()) {
            Self::VisitBinop_2(this, node, UseInfo::TruncatingWord32(), machine_representation::kWord32, Type::Any());
            return;
        }
        let hint = NumberOperationHintOf(Node::op(node));
        Self::VisitBinop_2(
            this,
            node,
            CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
            machine_representation::kWord32,
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn VisitSpeculativeInt32Binop_0(this: *mut Self, node: *mut Node) {
        if Self::BothInputsAre(this, node, Type::NumberOrOddball()) {
            Self::VisitBinop_0(this, node, UseInfo::TruncatingWord32(), machine_representation::kWord32, Type::Any());
            return;
        }
        let hint = NumberOperationHintOf(Node::op(node));
        Self::VisitBinop_0(
            this,
            node,
            CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
            machine_representation::kWord32,
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn VisitSpeculativeInt32Binop_1(this: *mut Self, node: *mut Node) {
        if Self::BothInputsAre(this, node, Type::NumberOrOddball()) {
            Self::VisitBinop_1(this, node, UseInfo::TruncatingWord32(), machine_representation::kWord32, Type::Any());
            return;
        }
        let hint = NumberOperationHintOf(Node::op(node));
        Self::VisitBinop_1(
            this,
            node,
            CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
            machine_representation::kWord32,
            Type::Any(),
        );
    }

    /// Helper for unops of the I -> O variety.
    #[inline]
    pub unsafe fn VisitUnop_2(
        this: *mut Self,
        node: *mut Node,
        input_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    ) {
        Self::ProcessInput_2(this, node, 0, input_use);
        Self::SetOutput_2(this, node, output, restriction_type);
    }

    #[inline]
    pub unsafe fn VisitUnop_0(
        this: *mut Self,
        node: *mut Node,
        input_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    ) {
        Self::ProcessInput_0(this, node, 0, input_use);
        Self::ProcessRemainingInputs_0(this, node, 1);
        Self::SetOutput_0(this, node, output, restriction_type);
    }

    #[inline]
    pub unsafe fn VisitUnop_1(
        this: *mut Self,
        node: *mut Node,
        input_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    ) {
        Self::ProcessInput_1(this, node, 0, input_use);
        Self::SetOutput_1(this, node, output, restriction_type);
    }

    /// Helper for leaf nodes.
    #[inline]
    pub unsafe fn VisitLeaf_2(this: *mut Self, node: *mut Node, output: MachineRepresentation) {
        Self::SetOutput_2(this, node, output, Type::Any());
    }

    #[inline]
    pub unsafe fn VisitLeaf_0(this: *mut Self, node: *mut Node, output: MachineRepresentation) {
        Self::SetOutput_0(this, node, output, Type::Any());
    }

    #[inline]
    pub unsafe fn VisitLeaf_1(this: *mut Self, node: *mut Node, output: MachineRepresentation) {
        Self::SetOutput_1(this, node, output, Type::Any());
    }

    // Helpers for specific types of binops.

    #[inline]
    pub unsafe fn VisitFloat64Binop_2(this: *mut Self, node: *mut Node) {
        Self::VisitBinop_2(
            this,
            node,
            UseInfo::TruncatingFloat64(kDistinguishZeros),
            machine_representation::kFloat64,
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn VisitFloat64Binop_0(this: *mut Self, node: *mut Node) {
        Self::VisitBinop_0(
            this,
            node,
            UseInfo::TruncatingFloat64(kDistinguishZeros),
            machine_representation::kFloat64,
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn VisitFloat64Binop_1(this: *mut Self, node: *mut Node) {
        Self::VisitBinop_1(
            this,
            node,
            UseInfo::TruncatingFloat64(kDistinguishZeros),
            machine_representation::kFloat64,
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn VisitInt64Binop_2(this: *mut Self, node: *mut Node) {
        Self::VisitBinop_2(
            this,
            node,
            UseInfo::Word64(kDistinguishZeros),
            machine_representation::kWord64,
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn VisitInt64Binop_0(this: *mut Self, node: *mut Node) {
        Self::VisitBinop_0(
            this,
            node,
            UseInfo::Word64(kDistinguishZeros),
            machine_representation::kWord64,
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn VisitInt64Binop_1(this: *mut Self, node: *mut Node) {
        Self::VisitBinop_1(
            this,
            node,
            UseInfo::Word64(kDistinguishZeros),
            machine_representation::kWord64,
            Type::Any(),
        );
    }

    #[inline]
    pub unsafe fn VisitWord32TruncatingBinop_2(this: *mut Self, node: *mut Node) {
        Self::VisitBinop_2(this, node, UseInfo::TruncatingWord32(), machine_representation::kWord32, Type::Any());
    }

    #[inline]
    pub unsafe fn VisitWord32TruncatingBinop_0(this: *mut Self, node: *mut Node) {
        Self::VisitBinop_0(this, node, UseInfo::TruncatingWord32(), machine_representation::kWord32, Type::Any());
    }

    #[inline]
    pub unsafe fn VisitWord32TruncatingBinop_1(this: *mut Self, node: *mut Node) {
        Self::VisitBinop_1(this, node, UseInfo::TruncatingWord32(), machine_representation::kWord32, Type::Any());
    }

    /// Infer representation for phi-like nodes.
    #[inline]
    pub unsafe fn GetOutputInfoForPhi(this: *mut Self, type_: Type, use_: Truncation) -> MachineRepresentation {
        // Compute the representation.
        if Type::Is(&raw const type_, Type::None_()) {
            return machine_representation::kNone;
        } else if Type::Is(&raw const type_, Type::Signed32()) || Type::Is(&raw const type_, Type::Unsigned32()) {
            return machine_representation::kWord32;
        } else if Type::Is(&raw const type_, Type::NumberOrOddball())
            && use_.IsUsedAsWord32()
            && !use_.check_safe_integer()
        {
            return machine_representation::kWord32;
        } else if Type::Is(&raw const type_, Type::Boolean()) {
            return machine_representation::kBit;
        } else if Type::Is(&raw const type_, Type::NumberOrOddball()) && use_.TruncatesOddballAndBigIntToNumber() {
            return machine_representation::kFloat64;
        } else if Type::Is(&raw const type_, Type::Union(Type::SignedSmall(), Type::NaN(), Self::zone(this))) {
            // TODO(turbofan): For Phis that return either NaN or some Smi, it's
            // beneficial to not go all the way to double, unless the uses are
            // double uses. For tagging that just means some potentially expensive
            // allocation code; we might want to do the same for -0 as well?
            return machine_representation::kTagged;
        } else if Type::Is(&raw const type_, (*TypeCache::Get()).kAdditiveSafeIntegerFeedback)
            && Is64()
            && use_.check_safe_integer()
        {
            return machine_representation::kWord64;
        } else if Type::Is(&raw const type_, Type::Number()) {
            return machine_representation::kFloat64;
        } else if Type::Is(&raw const type_, Type::BigInt()) && Is64() && use_.IsUsedAsWord64() {
            return machine_representation::kWord64;
        } else if Type::Is(&raw const type_, Type::ExternalPointer())
            || Type::Is(&raw const type_, Type::SandboxedPointer())
        {
            return MachineType::PointerRepresentation();
        }
        machine_representation::kTagged
    }

    /// Helper for handling selects.
    #[inline]
    pub unsafe fn VisitSelect_2(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        Self::ProcessInput_2(this, node, 0, UseInfo::Bool());
        let output = Self::GetOutputInfoForPhi(this, Self::TypeOf(this, node), truncation);
        Self::SetOutput_2(this, node, output, Type::Any());
        if Self::lower::<2>() {
            // Update the select operator.
            let p = *SelectParametersOf(Node::op(node));
            if output != p.representation() {
                Self::ChangeOp(
                    this,
                    node,
                    CommonOperatorBuilder::Select(
                        SimplifiedLowering::common(lowering),
                        output,
                        p.hint(),
                        branch_semantics::kUnspecified,
                    ),
                );
            }
        }
        // Convert inputs to the output representation of this phi, pass the
        // truncation truncation along.
        let input_use = UseInfo::new(output, truncation, type_check_kind::kNone, FeedbackSource::new());
        Self::ProcessInput_2(this, node, 1, input_use);
        Self::ProcessInput_2(this, node, 2, input_use);
    }

    #[inline]
    pub unsafe fn VisitSelect_0(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        Self::ProcessInput_0(this, node, 0, UseInfo::Bool());
        let output = Self::GetOutputInfoForPhi(this, Self::TypeOf(this, node), truncation);
        Self::SetOutput_0(this, node, output, Type::Any());
        if Self::lower::<0>() {
            // Update the select operator.
            let p = *SelectParametersOf(Node::op(node));
            if output != p.representation() {
                Self::ChangeOp(
                    this,
                    node,
                    CommonOperatorBuilder::Select(
                        SimplifiedLowering::common(lowering),
                        output,
                        p.hint(),
                        branch_semantics::kUnspecified,
                    ),
                );
            }
        }
        // Convert inputs to the output representation of this phi, pass the
        // truncation truncation along.
        let input_use = UseInfo::new(output, truncation, type_check_kind::kNone, FeedbackSource::new());
        Self::ProcessInput_0(this, node, 1, input_use);
        Self::ProcessInput_0(this, node, 2, input_use);
    }

    #[inline]
    pub unsafe fn VisitSelect_1(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        Self::ProcessInput_1(this, node, 0, UseInfo::Bool());
        let output = Self::GetOutputInfoForPhi(this, Self::TypeOf(this, node), truncation);
        Self::SetOutput_1(this, node, output, Type::Any());
        if Self::lower::<1>() {
            // Update the select operator.
            let p = *SelectParametersOf(Node::op(node));
            if output != p.representation() {
                Self::ChangeOp(
                    this,
                    node,
                    CommonOperatorBuilder::Select(
                        SimplifiedLowering::common(lowering),
                        output,
                        p.hint(),
                        branch_semantics::kUnspecified,
                    ),
                );
            }
        }
        // Convert inputs to the output representation of this phi, pass the
        // truncation truncation along.
        let input_use = UseInfo::new(output, truncation, type_check_kind::kNone, FeedbackSource::new());
        Self::ProcessInput_1(this, node, 1, input_use);
        Self::ProcessInput_1(this, node, 2, input_use);
    }

    /// Helper for handling phis.
    #[inline]
    pub unsafe fn VisitPhi_2(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        // If we already have a non-tagged representation set in the Phi node, it
        // does come from subgraphs using machine operators we introduced early in
        // the pipeline. In this case, we just keep the representation.
        let mut output = PhiRepresentationOf(Node::op(node));
        if output == machine_representation::kTagged {
            output = Self::GetOutputInfoForPhi(this, Self::TypeOf(this, node), truncation);
        }
        // Only set the output representation if not running with type
        // feedback. (Feedback typing will set the representation.)
        Self::SetOutput_2(this, node, output, Type::Any());
        let values = Operator::ValueInputCount(Node::op(node));
        if Self::lower::<2>() {
            // Update the phi operator.
            if output != PhiRepresentationOf(Node::op(node)) {
                Self::ChangeOp(
                    this,
                    node,
                    CommonOperatorBuilder::Phi(SimplifiedLowering::common(lowering), output, values),
                );
            }
        }
        // Convert inputs to the output representation of this phi, pass the
        // truncation along.
        let input_use = UseInfo::new(output, truncation, type_check_kind::kNone, FeedbackSource::new());
        let mut i: i32 = 0;
        while i < Node::InputCount(node) {
            Self::ProcessInput_2(this, node, i, if i < values { input_use } else { UseInfo::None_() });
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn VisitPhi_0(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        // If we already have a non-tagged representation set in the Phi node, it
        // does come from subgraphs using machine operators we introduced early in
        // the pipeline. In this case, we just keep the representation.
        let mut output = PhiRepresentationOf(Node::op(node));
        if output == machine_representation::kTagged {
            output = Self::GetOutputInfoForPhi(this, Self::TypeOf(this, node), truncation);
        }
        // Only set the output representation if not running with type
        // feedback. (Feedback typing will set the representation.)
        Self::SetOutput_0(this, node, output, Type::Any());
        let values = Operator::ValueInputCount(Node::op(node));
        if Self::lower::<0>() {
            // Update the phi operator.
            if output != PhiRepresentationOf(Node::op(node)) {
                Self::ChangeOp(
                    this,
                    node,
                    CommonOperatorBuilder::Phi(SimplifiedLowering::common(lowering), output, values),
                );
            }
        }
        // Convert inputs to the output representation of this phi, pass the
        // truncation along.
        let input_use = UseInfo::new(output, truncation, type_check_kind::kNone, FeedbackSource::new());
        let mut i: i32 = 0;
        while i < Node::InputCount(node) {
            Self::ProcessInput_0(this, node, i, if i < values { input_use } else { UseInfo::None_() });
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn VisitPhi_1(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        // If we already have a non-tagged representation set in the Phi node, it
        // does come from subgraphs using machine operators we introduced early in
        // the pipeline. In this case, we just keep the representation.
        let mut output = PhiRepresentationOf(Node::op(node));
        if output == machine_representation::kTagged {
            output = Self::GetOutputInfoForPhi(this, Self::TypeOf(this, node), truncation);
        }
        // Only set the output representation if not running with type
        // feedback. (Feedback typing will set the representation.)
        Self::SetOutput_1(this, node, output, Type::Any());
        let values = Operator::ValueInputCount(Node::op(node));
        if Self::lower::<1>() {
            // Update the phi operator.
            if output != PhiRepresentationOf(Node::op(node)) {
                Self::ChangeOp(
                    this,
                    node,
                    CommonOperatorBuilder::Phi(SimplifiedLowering::common(lowering), output, values),
                );
            }
        }
        // Convert inputs to the output representation of this phi, pass the
        // truncation along.
        let input_use = UseInfo::new(output, truncation, type_check_kind::kNone, FeedbackSource::new());
        let mut i: i32 = 0;
        while i < Node::InputCount(node) {
            Self::ProcessInput_1(this, node, i, if i < values { input_use } else { UseInfo::None_() });
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn VisitObjectIs_2(this: *mut Self, node: *mut Node, type_: Type, lowering: *mut SimplifiedLowering) {
        let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
        if Type::Is(&raw const input_type, type_) {
            Self::VisitUnop_2(this, node, UseInfo::None_(), machine_representation::kBit, Type::Any());
            if Self::lower::<2>() {
                Self::DeferReplacement(
                    this,
                    node,
                    Self::InsertTypeOverrideForVerifier(
                        this,
                        &Self::true_type(this),
                        MachineGraph::Int32Constant(SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph, 1),
                    ),
                );
            }
        } else {
            Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
            if Self::lower::<2>() && !Type::Maybe(&raw const input_type, type_) {
                Self::DeferReplacement(
                    this,
                    node,
                    Self::InsertTypeOverrideForVerifier(
                        this,
                        &Self::false_type(this),
                        MachineGraph::Int32Constant(SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph, 0),
                    ),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn VisitObjectIs_0(this: *mut Self, node: *mut Node, type_: Type, lowering: *mut SimplifiedLowering) {
        let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
        if Type::Is(&raw const input_type, type_) {
            Self::VisitUnop_0(this, node, UseInfo::None_(), machine_representation::kBit, Type::Any());
            if Self::lower::<0>() {
                Self::DeferReplacement(
                    this,
                    node,
                    Self::InsertTypeOverrideForVerifier(
                        this,
                        &Self::true_type(this),
                        MachineGraph::Int32Constant(SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph, 1),
                    ),
                );
            }
        } else {
            Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
            if Self::lower::<0>() && !Type::Maybe(&raw const input_type, type_) {
                Self::DeferReplacement(
                    this,
                    node,
                    Self::InsertTypeOverrideForVerifier(
                        this,
                        &Self::false_type(this),
                        MachineGraph::Int32Constant(SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph, 0),
                    ),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn VisitObjectIs_1(this: *mut Self, node: *mut Node, type_: Type, lowering: *mut SimplifiedLowering) {
        let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
        if Type::Is(&raw const input_type, type_) {
            Self::VisitUnop_1(this, node, UseInfo::None_(), machine_representation::kBit, Type::Any());
            if Self::lower::<1>() {
                Self::DeferReplacement(
                    this,
                    node,
                    Self::InsertTypeOverrideForVerifier(
                        this,
                        &Self::true_type(this),
                        MachineGraph::Int32Constant(SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph, 1),
                    ),
                );
            }
        } else {
            Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
            if Self::lower::<1>() && !Type::Maybe(&raw const input_type, type_) {
                Self::DeferReplacement(
                    this,
                    node,
                    Self::InsertTypeOverrideForVerifier(
                        this,
                        &Self::false_type(this),
                        MachineGraph::Int32Constant(SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph, 0),
                    ),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn VisitCheck_2(this: *mut Self, node: *mut Node, type_: Type, lowering: *mut SimplifiedLowering) {
        if Self::InputIs(this, node, type_) {
            Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kTaggedPointer, Type::Any());
            if Self::lower::<2>() {
                Self::DeferReplacement(this, node, Node::InputAt(node, 0));
            }
        } else {
            Self::VisitUnop_2(
                this,
                node,
                UseInfo::CheckedHeapObjectAsTaggedPointer(FeedbackSource::new()),
                machine_representation::kTaggedPointer,
                Type::Any(),
            );
        }
    }

    #[inline]
    pub unsafe fn VisitCheck_0(this: *mut Self, node: *mut Node, type_: Type, lowering: *mut SimplifiedLowering) {
        if Self::InputIs(this, node, type_) {
            Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kTaggedPointer, Type::Any());
            if Self::lower::<0>() {
                Self::DeferReplacement(this, node, Node::InputAt(node, 0));
            }
        } else {
            Self::VisitUnop_0(
                this,
                node,
                UseInfo::CheckedHeapObjectAsTaggedPointer(FeedbackSource::new()),
                machine_representation::kTaggedPointer,
                Type::Any(),
            );
        }
    }

    #[inline]
    pub unsafe fn VisitCheck_1(this: *mut Self, node: *mut Node, type_: Type, lowering: *mut SimplifiedLowering) {
        if Self::InputIs(this, node, type_) {
            Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kTaggedPointer, Type::Any());
            if Self::lower::<1>() {
                Self::DeferReplacement(this, node, Node::InputAt(node, 0));
            }
        } else {
            Self::VisitUnop_1(
                this,
                node,
                UseInfo::CheckedHeapObjectAsTaggedPointer(FeedbackSource::new()),
                machine_representation::kTaggedPointer,
                Type::Any(),
            );
        }
    }

    #[inline]
    pub unsafe fn VisitCall_2(this: *mut Self, node: *mut Node, lowering: *mut SimplifiedLowering) {
        let call_descriptor = CallDescriptorOf(Node::op(node));
        let params = CallDescriptor::ParameterCount(call_descriptor) as i32;
        let value_input_count = Operator::ValueInputCount(Node::op(node));
        // The target of the call.
        Self::ProcessInput_2(this, node, 0, UseInfo::Any());
        // For the parameters (indexes [1, ..., params]), propagate representation
        // information from call descriptor.
        let mut i: i32 = 1;
        while i <= params {
            Self::ProcessInput_2(
                this,
                node,
                i,
                TruncatingUseInfoFromRepresentation(
                    CallDescriptor::GetInputType(call_descriptor, i as usize).representation(),
                    &Type::Any(),
                ),
            );
            i = i.wrapping_add(1);
        }
        // Rest of the value inputs.
        for i in params.wrapping_add(1)..value_input_count {
            Self::ProcessInput_2(this, node, i, UseInfo::AnyTagged());
        }
        // Effect and Control.
        if CallDescriptor::ReturnCount(call_descriptor) > 0 {
            Self::SetOutput_2(
                this,
                node,
                CallDescriptor::GetReturnType(call_descriptor, 0).representation(),
                Type::Any(),
            );
        } else {
            Self::SetOutput_2(this, node, machine_representation::kTagged, Type::Any());
        }
    }

    #[inline]
    pub unsafe fn VisitCall_0(this: *mut Self, node: *mut Node, lowering: *mut SimplifiedLowering) {
        let call_descriptor = CallDescriptorOf(Node::op(node));
        let params = CallDescriptor::ParameterCount(call_descriptor) as i32;
        let value_input_count = Operator::ValueInputCount(Node::op(node));
        // The target of the call.
        Self::ProcessInput_0(this, node, 0, UseInfo::Any());
        // For the parameters (indexes [1, ..., params]), propagate representation
        // information from call descriptor.
        let mut i: i32 = 1;
        while i <= params {
            Self::ProcessInput_0(
                this,
                node,
                i,
                TruncatingUseInfoFromRepresentation(
                    CallDescriptor::GetInputType(call_descriptor, i as usize).representation(),
                    &Type::Any(),
                ),
            );
            i = i.wrapping_add(1);
        }
        // Rest of the value inputs.
        for i in params.wrapping_add(1)..value_input_count {
            Self::ProcessInput_0(this, node, i, UseInfo::AnyTagged());
        }
        // Effect and Control.
        Self::ProcessRemainingInputs_0(this, node, value_input_count);
        if CallDescriptor::ReturnCount(call_descriptor) > 0 {
            Self::SetOutput_0(
                this,
                node,
                CallDescriptor::GetReturnType(call_descriptor, 0).representation(),
                Type::Any(),
            );
        } else {
            Self::SetOutput_0(this, node, machine_representation::kTagged, Type::Any());
        }
    }

    #[inline]
    pub unsafe fn VisitCall_1(this: *mut Self, node: *mut Node, lowering: *mut SimplifiedLowering) {
        let call_descriptor = CallDescriptorOf(Node::op(node));
        let params = CallDescriptor::ParameterCount(call_descriptor) as i32;
        let value_input_count = Operator::ValueInputCount(Node::op(node));
        // The target of the call.
        Self::ProcessInput_1(this, node, 0, UseInfo::Any());
        // For the parameters (indexes [1, ..., params]), propagate representation
        // information from call descriptor.
        let mut i: i32 = 1;
        while i <= params {
            Self::ProcessInput_1(
                this,
                node,
                i,
                TruncatingUseInfoFromRepresentation(
                    CallDescriptor::GetInputType(call_descriptor, i as usize).representation(),
                    &Type::Any(),
                ),
            );
            i = i.wrapping_add(1);
        }
        // Rest of the value inputs.
        for i in params.wrapping_add(1)..value_input_count {
            Self::ProcessInput_1(this, node, i, UseInfo::AnyTagged());
        }
        // Effect and Control.
        if CallDescriptor::ReturnCount(call_descriptor) > 0 {
            Self::SetOutput_1(
                this,
                node,
                CallDescriptor::GetReturnType(call_descriptor, 0).representation(),
                Type::Any(),
            );
        } else {
            Self::SetOutput_1(this, node, machine_representation::kTagged, Type::Any());
        }
    }

    #[inline]
    pub unsafe fn MaskShiftOperand(this: *mut Self, node: *mut Node, rhs_type: Type) {
        if !Type::Is(&raw const rhs_type, (*(*this).type_cache_).kZeroToThirtyOne) {
            let rhs = NodeProperties::GetValueInput(node, 1);
            Node::ReplaceInput(
                node,
                1,
                TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    MachineOperatorBuilder::Word32And(MachineGraph::machine((*this).jsgraph_ as *const MachineGraph)),
                    rhs,
                    MachineGraph::Int32Constant((*this).jsgraph_ as *mut MachineGraph, 0x1F),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn DeoptValueSemanticOf(type_: Type) -> MachineSemantic {
        // We only need signedness to do deopt correctly.
        if Type::Is(&raw const type_, Type::Signed32()) {
            machine_semantic::kInt32
        } else if Type::Is(&raw const type_, Type::Unsigned32()) {
            machine_semantic::kUint32
        } else {
            machine_semantic::kAny
        }
    }

    #[inline]
    pub unsafe fn DeoptMachineTypeOf(rep: MachineRepresentation, type_: Type) -> MachineType {
        if type_.IsNone() {
            return MachineType::None_();
        }
        // Do not distinguish between various Tagged variations.
        if IsAnyTagged(rep) {
            return MachineType::AnyTagged();
        }
        if rep == machine_representation::kWord64 {
            if Type::Is(&raw const type_, Type::SignedBigInt64()) {
                return MachineType::SignedBigInt64();
            }
            if Type::Is(&raw const type_, Type::UnsignedBigInt64()) {
                return MachineType::UnsignedBigInt64();
            }
            if Type::Is(&raw const type_, Type::BigInt()) {
                return MachineType::AnyTagged();
            }
            return MachineType::new_MachineRepresentation(rep, machine_semantic::kInt64);
        }
        let machine_type = MachineType::new_MachineRepresentation(rep, Self::DeoptValueSemanticOf(type_));
        machine_type
    }

    #[inline]
    pub unsafe fn VisitStateValues_2(this: *mut Self, node: *mut Node) {
        // If the StateValues' first input is the receiver, it needs to be converted
        // to tagged, such that we don't need to allocate when computing stack
        // traces.
        // TODO(nicohartmann): This is only relevant for lazy frames, but there is
        // currently no easy way to tell if a frame is eager or lazy; fix.
        let mut first_input_is_receiver = false;
        let range_1 = Node::uses(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_ = begin_1.op_deref();
            if Node::opcode(use_) == IrOpcode::kFrameState {
                let frame_state = FrameState::new(use_);
                match FrameStateInfo::type_(frame_state.frame_state_info()) {
                    frame_state_type::kUnoptimizedFunction
                    | frame_state_type::kJavaScriptBuiltinContinuation
                    | frame_state_type::kJavaScriptBuiltinContinuationWithCatch => {
                        if Node::InputCount(use_) > FrameState::kFrameStateParametersInput
                            && Node::InputAt(use_, FrameState::kFrameStateParametersInput) == node
                        {
                            first_input_is_receiver = true;
                        }
                    }
                    _ => {}
                }
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
        if Self::propagate::<2>() {
            let mut i: i32 = 0;
            if first_input_is_receiver {
                i = i.wrapping_add(1);
            }
            while i < Node::InputCount(node) {
                if IsLargeBigInt(Self::TypeOf(this, Node::InputAt(node, i))) {
                    // BigInt64s are rematerialized in deoptimization. The other BigInts
                    // must be rematerialized before deoptimization. By propagating an
                    // AnyTagged use, the RepresentationChanger is going to insert the
                    // necessary conversions.
                } else if IsLoadFloat16ArrayElement(Node::InputAt(node, i)) {
                    // Loads from Float16Arrays are raw bits as word16s but have the
                    // Number type, since not all archs have native float16
                    // representation. Rematerialize them as float64s in deoptimization.
                }
                i += 1;
            }
        } else if Self::lower::<2>() {
            let zone = MachineGraph::zone((*this).jsgraph_ as *const MachineGraph);
            let types = Zone::internal_New_T_102_41a51::<ZoneVector<MachineType>>(
                zone,
                ZoneVector::<MachineType>::internal_new_usize_Zone_ptr_a01d3(Node::InputCount(node) as usize, zone),
            );
            let mut i: i32 = 0;
            if first_input_is_receiver {
                let receiver = Node::InputAt(node, 0);
                Self::ConvertInput(this, node, 0, UseInfo::AnyTagged(), Type::Invalid());
                *ZoneVector::<MachineType>::op_index(types, i as usize) =
                    Self::DeoptMachineTypeOf(machine_representation::kTagged, Self::TypeOf(this, receiver));
                i = i.wrapping_add(1);
            }
            while i < Node::InputCount(node) {
                let input = Node::InputAt(node, i);
                let mut input_rep = RepresentationSelector_NodeInfo::representation(Self::GetInfo(this, input));
                if IsLargeBigInt(Self::TypeOf(this, input)) {
                    Self::ConvertInput(this, node, i, UseInfo::AnyTagged(), Type::Invalid());
                } else if IsLoadFloat16ArrayElement(input) {
                    Self::ConvertInput(this, node, i, UseInfo::Float64(), Type::Invalid());
                    input_rep = machine_representation::kFloat64;
                }
                *ZoneVector::<MachineType>::op_index(types, i as usize) =
                    Self::DeoptMachineTypeOf(input_rep, Self::TypeOf(this, input));
                i += 1;
            }
            let mask = SparseInputMaskOf(Node::op(node));
            Self::ChangeOp(this, node, CommonOperatorBuilder::TypedStateValues(Self::common(this), types, mask));
        }
        Self::SetOutput_2(this, node, machine_representation::kTagged, Type::Any());
    }

    #[inline]
    pub unsafe fn VisitStateValues_0(this: *mut Self, node: *mut Node) {
        // If the StateValues' first input is the receiver, it needs to be converted
        // to tagged, such that we don't need to allocate when computing stack
        // traces.
        // TODO(nicohartmann): This is only relevant for lazy frames, but there is
        // currently no easy way to tell if a frame is eager or lazy; fix.
        let mut first_input_is_receiver = false;
        let range_1 = Node::uses(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_ = begin_1.op_deref();
            if Node::opcode(use_) == IrOpcode::kFrameState {
                let frame_state = FrameState::new(use_);
                match FrameStateInfo::type_(frame_state.frame_state_info()) {
                    frame_state_type::kUnoptimizedFunction
                    | frame_state_type::kJavaScriptBuiltinContinuation
                    | frame_state_type::kJavaScriptBuiltinContinuationWithCatch => {
                        if Node::InputCount(use_) > FrameState::kFrameStateParametersInput
                            && Node::InputAt(use_, FrameState::kFrameStateParametersInput) == node
                        {
                            first_input_is_receiver = true;
                        }
                    }
                    _ => {}
                }
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
        if Self::propagate::<0>() {
            let mut i: i32 = 0;
            if first_input_is_receiver {
                Self::EnqueueInput_0(this, node, i, UseInfo::AnyTagged());
                i = i.wrapping_add(1);
            }
            while i < Node::InputCount(node) {
                if IsLargeBigInt(Self::TypeOf(this, Node::InputAt(node, i))) {
                    // BigInt64s are rematerialized in deoptimization. The other BigInts
                    // must be rematerialized before deoptimization. By propagating an
                    // AnyTagged use, the RepresentationChanger is going to insert the
                    // necessary conversions.
                    Self::EnqueueInput_0(this, node, i, UseInfo::AnyTagged());
                } else if IsLoadFloat16ArrayElement(Node::InputAt(node, i)) {
                    // Loads from Float16Arrays are raw bits as word16s but have the
                    // Number type, since not all archs have native float16
                    // representation. Rematerialize them as float64s in deoptimization.
                    Self::EnqueueInput_0(this, node, i, UseInfo::Float64());
                } else {
                    Self::EnqueueInput_0(this, node, i, UseInfo::Any());
                }
                i += 1;
            }
        } else if Self::lower::<0>() {
            let zone = MachineGraph::zone((*this).jsgraph_ as *const MachineGraph);
            let types = Zone::internal_New_T_102_41a51::<ZoneVector<MachineType>>(
                zone,
                ZoneVector::<MachineType>::internal_new_usize_Zone_ptr_a01d3(Node::InputCount(node) as usize, zone),
            );
            let mut i: i32 = 0;
            if first_input_is_receiver {
                let receiver = Node::InputAt(node, 0);
                Self::ConvertInput(this, node, 0, UseInfo::AnyTagged(), Type::Invalid());
                *ZoneVector::<MachineType>::op_index(types, i as usize) =
                    Self::DeoptMachineTypeOf(machine_representation::kTagged, Self::TypeOf(this, receiver));
                i = i.wrapping_add(1);
            }
            while i < Node::InputCount(node) {
                let input = Node::InputAt(node, i);
                let mut input_rep = RepresentationSelector_NodeInfo::representation(Self::GetInfo(this, input));
                if IsLargeBigInt(Self::TypeOf(this, input)) {
                    Self::ConvertInput(this, node, i, UseInfo::AnyTagged(), Type::Invalid());
                } else if IsLoadFloat16ArrayElement(input) {
                    Self::ConvertInput(this, node, i, UseInfo::Float64(), Type::Invalid());
                    input_rep = machine_representation::kFloat64;
                }
                *ZoneVector::<MachineType>::op_index(types, i as usize) =
                    Self::DeoptMachineTypeOf(input_rep, Self::TypeOf(this, input));
                i += 1;
            }
            let mask = SparseInputMaskOf(Node::op(node));
            Self::ChangeOp(this, node, CommonOperatorBuilder::TypedStateValues(Self::common(this), types, mask));
        }
        Self::SetOutput_0(this, node, machine_representation::kTagged, Type::Any());
    }

    #[inline]
    pub unsafe fn VisitStateValues_1(this: *mut Self, node: *mut Node) {
        // If the StateValues' first input is the receiver, it needs to be converted
        // to tagged, such that we don't need to allocate when computing stack
        // traces.
        // TODO(nicohartmann): This is only relevant for lazy frames, but there is
        // currently no easy way to tell if a frame is eager or lazy; fix.
        let mut first_input_is_receiver = false;
        let range_1 = Node::uses(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_ = begin_1.op_deref();
            if Node::opcode(use_) == IrOpcode::kFrameState {
                let frame_state = FrameState::new(use_);
                match FrameStateInfo::type_(frame_state.frame_state_info()) {
                    frame_state_type::kUnoptimizedFunction
                    | frame_state_type::kJavaScriptBuiltinContinuation
                    | frame_state_type::kJavaScriptBuiltinContinuationWithCatch => {
                        if Node::InputCount(use_) > FrameState::kFrameStateParametersInput
                            && Node::InputAt(use_, FrameState::kFrameStateParametersInput) == node
                        {
                            first_input_is_receiver = true;
                        }
                    }
                    _ => {}
                }
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
        if Self::propagate::<1>() {
            let mut i: i32 = 0;
            if first_input_is_receiver {
                i = i.wrapping_add(1);
            }
            while i < Node::InputCount(node) {
                if IsLargeBigInt(Self::TypeOf(this, Node::InputAt(node, i))) {
                    // BigInt64s are rematerialized in deoptimization. The other BigInts
                    // must be rematerialized before deoptimization. By propagating an
                    // AnyTagged use, the RepresentationChanger is going to insert the
                    // necessary conversions.
                } else if IsLoadFloat16ArrayElement(Node::InputAt(node, i)) {
                    // Loads from Float16Arrays are raw bits as word16s but have the
                    // Number type, since not all archs have native float16
                    // representation. Rematerialize them as float64s in deoptimization.
                }
                i += 1;
            }
        } else if Self::lower::<1>() {
            let zone = MachineGraph::zone((*this).jsgraph_ as *const MachineGraph);
            let types = Zone::internal_New_T_102_41a51::<ZoneVector<MachineType>>(
                zone,
                ZoneVector::<MachineType>::internal_new_usize_Zone_ptr_a01d3(Node::InputCount(node) as usize, zone),
            );
            let mut i: i32 = 0;
            if first_input_is_receiver {
                let receiver = Node::InputAt(node, 0);
                Self::ConvertInput(this, node, 0, UseInfo::AnyTagged(), Type::Invalid());
                *ZoneVector::<MachineType>::op_index(types, i as usize) =
                    Self::DeoptMachineTypeOf(machine_representation::kTagged, Self::TypeOf(this, receiver));
                i = i.wrapping_add(1);
            }
            while i < Node::InputCount(node) {
                let input = Node::InputAt(node, i);
                let mut input_rep = RepresentationSelector_NodeInfo::representation(Self::GetInfo(this, input));
                if IsLargeBigInt(Self::TypeOf(this, input)) {
                    Self::ConvertInput(this, node, i, UseInfo::AnyTagged(), Type::Invalid());
                } else if IsLoadFloat16ArrayElement(input) {
                    Self::ConvertInput(this, node, i, UseInfo::Float64(), Type::Invalid());
                    input_rep = machine_representation::kFloat64;
                }
                *ZoneVector::<MachineType>::op_index(types, i as usize) =
                    Self::DeoptMachineTypeOf(input_rep, Self::TypeOf(this, input));
                i += 1;
            }
            let mask = SparseInputMaskOf(Node::op(node));
            Self::ChangeOp(this, node, CommonOperatorBuilder::TypedStateValues(Self::common(this), types, mask));
        }
        Self::SetOutput_1(this, node, machine_representation::kTagged, Type::Any());
    }

    #[inline]
    pub unsafe fn VisitFrameState_2(this: *mut Self, node: FrameState) {
        Self::ProcessInput_2(
            this,
            node.base.base.to_Node_ptr(),
            FrameState::kFrameStateParametersInput,
            UseInfo::AnyTagged(),
        );
        Self::ProcessInput_2(
            this,
            node.base.base.to_Node_ptr(),
            FrameState::kFrameStateLocalsInput,
            UseInfo::AnyTagged(),
        );
        // Accumulator is a special flower - we need to remember its type in
        // a singleton typed-state-values node (as if it was a singleton
        // state-values node).
        let mut accumulator = node.stack();
        if Self::propagate::<2>() {
            if !IsLargeBigInt(Self::TypeOf(this, accumulator)) {
                IsLoadFloat16ArrayElement(accumulator);
            }
        } else if Self::lower::<2>() {
            let mut accumulator_rep = RepresentationSelector_NodeInfo::representation(Self::GetInfo(this, accumulator));
            let accumulator_type = Self::TypeOf(this, accumulator);
            if IsLargeBigInt(accumulator_type) {
                Self::ConvertInput(
                    this,
                    node.base.base.to_Node_ptr(),
                    FrameState::kFrameStateStackInput,
                    UseInfo::AnyTagged(),
                    Type::Invalid(),
                );
                accumulator = node.stack();
            } else if IsLoadFloat16ArrayElement(accumulator) {
                Self::ConvertInput(
                    this,
                    node.base.base.to_Node_ptr(),
                    FrameState::kFrameStateStackInput,
                    UseInfo::Float64(),
                    Type::Invalid(),
                );
                accumulator = node.stack();
                accumulator_rep = machine_representation::kFloat64;
            }
            let zone = MachineGraph::zone((*this).jsgraph_ as *const MachineGraph);
            if accumulator == JSGraph::OptimizedOutConstant((*this).jsgraph_).to_Node_ptr() {
                Node::ReplaceInput(
                    node.base.base.op_arrow(),
                    FrameState::kFrameStateStackInput,
                    JSGraph::SingleDeadTypedStateValues((*this).jsgraph_).to_Node_ptr(),
                );
            } else {
                let types = Zone::internal_New_T_102_41a51::<ZoneVector<MachineType>>(
                    zone,
                    ZoneVector::<MachineType>::internal_new_usize_Zone_ptr_a01d3(1, zone),
                );
                *ZoneVector::<MachineType>::op_index(types, 0) =
                    Self::DeoptMachineTypeOf(accumulator_rep, accumulator_type);
                Node::ReplaceInput(
                    node.base.base.op_arrow(),
                    FrameState::kFrameStateStackInput,
                    TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        MachineGraph::graph((*this).jsgraph_ as *const MachineGraph),
                        CommonOperatorBuilder::TypedStateValues(Self::common(this), types, SparseInputMask::Dense()),
                        node.stack(),
                    ),
                );
            }
        }
        Self::ProcessInput_2(
            this,
            node.base.base.to_Node_ptr(),
            FrameState::kFrameStateContextInput,
            UseInfo::AnyTagged(),
        );
        Self::ProcessInput_2(
            this,
            node.base.base.to_Node_ptr(),
            FrameState::kFrameStateFunctionInput,
            UseInfo::AnyTagged(),
        );
        Self::ProcessInput_2(
            this,
            node.base.base.to_Node_ptr(),
            FrameState::kFrameStateOuterStateInput,
            UseInfo::AnyTagged(),
        );
        Self::SetOutput_2(this, node.base.base.to_Node_ptr(), machine_representation::kTagged, Type::Any());
    }

    #[inline]
    pub unsafe fn VisitFrameState_0(this: *mut Self, node: FrameState) {
        Self::ProcessInput_0(
            this,
            node.base.base.to_Node_ptr(),
            FrameState::kFrameStateParametersInput,
            UseInfo::AnyTagged(),
        );
        Self::ProcessInput_0(
            this,
            node.base.base.to_Node_ptr(),
            FrameState::kFrameStateLocalsInput,
            UseInfo::AnyTagged(),
        );
        // Accumulator is a special flower - we need to remember its type in
        // a singleton typed-state-values node (as if it was a singleton
        // state-values node).
        let mut accumulator = node.stack();
        if Self::propagate::<0>() {
            if IsLargeBigInt(Self::TypeOf(this, accumulator)) {
                Self::EnqueueInput_0(
                    this,
                    node.base.base.to_Node_ptr(),
                    FrameState::kFrameStateStackInput,
                    UseInfo::AnyTagged(),
                );
            } else if IsLoadFloat16ArrayElement(accumulator) {
                Self::EnqueueInput_0(
                    this,
                    node.base.base.to_Node_ptr(),
                    FrameState::kFrameStateStackInput,
                    UseInfo::Float64(),
                );
            } else {
                Self::EnqueueInput_0(
                    this,
                    node.base.base.to_Node_ptr(),
                    FrameState::kFrameStateStackInput,
                    UseInfo::Any(),
                );
            }
        } else if Self::lower::<0>() {
            let mut accumulator_rep = RepresentationSelector_NodeInfo::representation(Self::GetInfo(this, accumulator));
            let accumulator_type = Self::TypeOf(this, accumulator);
            if IsLargeBigInt(accumulator_type) {
                Self::ConvertInput(
                    this,
                    node.base.base.to_Node_ptr(),
                    FrameState::kFrameStateStackInput,
                    UseInfo::AnyTagged(),
                    Type::Invalid(),
                );
                accumulator = node.stack();
            } else if IsLoadFloat16ArrayElement(accumulator) {
                Self::ConvertInput(
                    this,
                    node.base.base.to_Node_ptr(),
                    FrameState::kFrameStateStackInput,
                    UseInfo::Float64(),
                    Type::Invalid(),
                );
                accumulator = node.stack();
                accumulator_rep = machine_representation::kFloat64;
            }
            let zone = MachineGraph::zone((*this).jsgraph_ as *const MachineGraph);
            if accumulator == JSGraph::OptimizedOutConstant((*this).jsgraph_).to_Node_ptr() {
                Node::ReplaceInput(
                    node.base.base.op_arrow(),
                    FrameState::kFrameStateStackInput,
                    JSGraph::SingleDeadTypedStateValues((*this).jsgraph_).to_Node_ptr(),
                );
            } else {
                let types = Zone::internal_New_T_102_41a51::<ZoneVector<MachineType>>(
                    zone,
                    ZoneVector::<MachineType>::internal_new_usize_Zone_ptr_a01d3(1, zone),
                );
                *ZoneVector::<MachineType>::op_index(types, 0) =
                    Self::DeoptMachineTypeOf(accumulator_rep, accumulator_type);
                Node::ReplaceInput(
                    node.base.base.op_arrow(),
                    FrameState::kFrameStateStackInput,
                    TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        MachineGraph::graph((*this).jsgraph_ as *const MachineGraph),
                        CommonOperatorBuilder::TypedStateValues(Self::common(this), types, SparseInputMask::Dense()),
                        node.stack(),
                    ),
                );
            }
        }
        Self::ProcessInput_0(
            this,
            node.base.base.to_Node_ptr(),
            FrameState::kFrameStateContextInput,
            UseInfo::AnyTagged(),
        );
        Self::ProcessInput_0(
            this,
            node.base.base.to_Node_ptr(),
            FrameState::kFrameStateFunctionInput,
            UseInfo::AnyTagged(),
        );
        Self::ProcessInput_0(
            this,
            node.base.base.to_Node_ptr(),
            FrameState::kFrameStateOuterStateInput,
            UseInfo::AnyTagged(),
        );
        Self::SetOutput_0(this, node.base.base.to_Node_ptr(), machine_representation::kTagged, Type::Any());
    }

    #[inline]
    pub unsafe fn VisitFrameState_1(this: *mut Self, node: FrameState) {
        Self::ProcessInput_1(
            this,
            node.base.base.to_Node_ptr(),
            FrameState::kFrameStateParametersInput,
            UseInfo::AnyTagged(),
        );
        Self::ProcessInput_1(
            this,
            node.base.base.to_Node_ptr(),
            FrameState::kFrameStateLocalsInput,
            UseInfo::AnyTagged(),
        );
        // Accumulator is a special flower - we need to remember its type in
        // a singleton typed-state-values node (as if it was a singleton
        // state-values node).
        let mut accumulator = node.stack();
        if Self::propagate::<1>() {
            if !IsLargeBigInt(Self::TypeOf(this, accumulator)) {
                IsLoadFloat16ArrayElement(accumulator);
            }
        } else if Self::lower::<1>() {
            let mut accumulator_rep = RepresentationSelector_NodeInfo::representation(Self::GetInfo(this, accumulator));
            let accumulator_type = Self::TypeOf(this, accumulator);
            if IsLargeBigInt(accumulator_type) {
                Self::ConvertInput(
                    this,
                    node.base.base.to_Node_ptr(),
                    FrameState::kFrameStateStackInput,
                    UseInfo::AnyTagged(),
                    Type::Invalid(),
                );
                accumulator = node.stack();
            } else if IsLoadFloat16ArrayElement(accumulator) {
                Self::ConvertInput(
                    this,
                    node.base.base.to_Node_ptr(),
                    FrameState::kFrameStateStackInput,
                    UseInfo::Float64(),
                    Type::Invalid(),
                );
                accumulator = node.stack();
                accumulator_rep = machine_representation::kFloat64;
            }
            let zone = MachineGraph::zone((*this).jsgraph_ as *const MachineGraph);
            if accumulator == JSGraph::OptimizedOutConstant((*this).jsgraph_).to_Node_ptr() {
                Node::ReplaceInput(
                    node.base.base.op_arrow(),
                    FrameState::kFrameStateStackInput,
                    JSGraph::SingleDeadTypedStateValues((*this).jsgraph_).to_Node_ptr(),
                );
            } else {
                let types = Zone::internal_New_T_102_41a51::<ZoneVector<MachineType>>(
                    zone,
                    ZoneVector::<MachineType>::internal_new_usize_Zone_ptr_a01d3(1, zone),
                );
                *ZoneVector::<MachineType>::op_index(types, 0) =
                    Self::DeoptMachineTypeOf(accumulator_rep, accumulator_type);
                Node::ReplaceInput(
                    node.base.base.op_arrow(),
                    FrameState::kFrameStateStackInput,
                    TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                        MachineGraph::graph((*this).jsgraph_ as *const MachineGraph),
                        CommonOperatorBuilder::TypedStateValues(Self::common(this), types, SparseInputMask::Dense()),
                        node.stack(),
                    ),
                );
            }
        }
        Self::ProcessInput_1(
            this,
            node.base.base.to_Node_ptr(),
            FrameState::kFrameStateContextInput,
            UseInfo::AnyTagged(),
        );
        Self::ProcessInput_1(
            this,
            node.base.base.to_Node_ptr(),
            FrameState::kFrameStateFunctionInput,
            UseInfo::AnyTagged(),
        );
        Self::ProcessInput_1(
            this,
            node.base.base.to_Node_ptr(),
            FrameState::kFrameStateOuterStateInput,
            UseInfo::AnyTagged(),
        );
        Self::SetOutput_1(this, node.base.base.to_Node_ptr(), machine_representation::kTagged, Type::Any());
    }

    #[inline]
    pub unsafe fn VisitObjectState_2(this: *mut Self, node: *mut Node) {
        if Self::propagate::<2>() {
            let mut i: i32 = 0;
            while i < Node::InputCount(node) {
                if !IsLargeBigInt(Self::TypeOf(this, Node::InputAt(node, i))) {
                    IsLoadFloat16ArrayElement(Node::InputAt(node, i));
                }
                i += 1;
            }
        } else if Self::lower::<2>() {
            let zone = MachineGraph::zone((*this).jsgraph_ as *const MachineGraph);
            let types = Zone::internal_New_T_102_41a51::<ZoneVector<MachineType>>(
                zone,
                ZoneVector::<MachineType>::internal_new_usize_Zone_ptr_a01d3(Node::InputCount(node) as usize, zone),
            );
            let mut i: i32 = 0;
            while i < Node::InputCount(node) {
                let input = Node::InputAt(node, i);
                let mut input_rep = RepresentationSelector_NodeInfo::representation(Self::GetInfo(this, input));
                if IsLargeBigInt(Self::TypeOf(this, input)) {
                    Self::ConvertInput(this, node, i, UseInfo::AnyTagged(), Type::Invalid());
                } else if IsLoadFloat16ArrayElement(input) {
                    Self::ConvertInput(this, node, i, UseInfo::Float64(), Type::Invalid());
                    input_rep = machine_representation::kFloat64;
                }
                *ZoneVector::<MachineType>::op_index(types, i as usize) =
                    Self::DeoptMachineTypeOf(input_rep, Self::TypeOf(this, input));
                i += 1;
            }
            Self::ChangeOp(
                this,
                node,
                CommonOperatorBuilder::TypedObjectState(Self::common(this), ObjectIdOf(Node::op(node)), types),
            );
        }
        Self::SetOutput_2(this, node, machine_representation::kTagged, Type::Any());
    }

    #[inline]
    pub unsafe fn VisitObjectState_0(this: *mut Self, node: *mut Node) {
        if Self::propagate::<0>() {
            let mut i: i32 = 0;
            while i < Node::InputCount(node) {
                if IsLargeBigInt(Self::TypeOf(this, Node::InputAt(node, i))) {
                    Self::EnqueueInput_0(this, node, i, UseInfo::AnyTagged());
                } else if IsLoadFloat16ArrayElement(Node::InputAt(node, i)) {
                    Self::EnqueueInput_0(this, node, i, UseInfo::Float64());
                } else {
                    Self::EnqueueInput_0(this, node, i, UseInfo::Any());
                }
                i += 1;
            }
        } else if Self::lower::<0>() {
            let zone = MachineGraph::zone((*this).jsgraph_ as *const MachineGraph);
            let types = Zone::internal_New_T_102_41a51::<ZoneVector<MachineType>>(
                zone,
                ZoneVector::<MachineType>::internal_new_usize_Zone_ptr_a01d3(Node::InputCount(node) as usize, zone),
            );
            let mut i: i32 = 0;
            while i < Node::InputCount(node) {
                let input = Node::InputAt(node, i);
                let mut input_rep = RepresentationSelector_NodeInfo::representation(Self::GetInfo(this, input));
                if IsLargeBigInt(Self::TypeOf(this, input)) {
                    Self::ConvertInput(this, node, i, UseInfo::AnyTagged(), Type::Invalid());
                } else if IsLoadFloat16ArrayElement(input) {
                    Self::ConvertInput(this, node, i, UseInfo::Float64(), Type::Invalid());
                    input_rep = machine_representation::kFloat64;
                }
                *ZoneVector::<MachineType>::op_index(types, i as usize) =
                    Self::DeoptMachineTypeOf(input_rep, Self::TypeOf(this, input));
                i += 1;
            }
            Self::ChangeOp(
                this,
                node,
                CommonOperatorBuilder::TypedObjectState(Self::common(this), ObjectIdOf(Node::op(node)), types),
            );
        }
        Self::SetOutput_0(this, node, machine_representation::kTagged, Type::Any());
    }

    #[inline]
    pub unsafe fn VisitObjectState_1(this: *mut Self, node: *mut Node) {
        if Self::propagate::<1>() {
            let mut i: i32 = 0;
            while i < Node::InputCount(node) {
                if !IsLargeBigInt(Self::TypeOf(this, Node::InputAt(node, i))) {
                    IsLoadFloat16ArrayElement(Node::InputAt(node, i));
                }
                i += 1;
            }
        } else if Self::lower::<1>() {
            let zone = MachineGraph::zone((*this).jsgraph_ as *const MachineGraph);
            let types = Zone::internal_New_T_102_41a51::<ZoneVector<MachineType>>(
                zone,
                ZoneVector::<MachineType>::internal_new_usize_Zone_ptr_a01d3(Node::InputCount(node) as usize, zone),
            );
            let mut i: i32 = 0;
            while i < Node::InputCount(node) {
                let input = Node::InputAt(node, i);
                let mut input_rep = RepresentationSelector_NodeInfo::representation(Self::GetInfo(this, input));
                if IsLargeBigInt(Self::TypeOf(this, input)) {
                    Self::ConvertInput(this, node, i, UseInfo::AnyTagged(), Type::Invalid());
                } else if IsLoadFloat16ArrayElement(input) {
                    Self::ConvertInput(this, node, i, UseInfo::Float64(), Type::Invalid());
                    input_rep = machine_representation::kFloat64;
                }
                *ZoneVector::<MachineType>::op_index(types, i as usize) =
                    Self::DeoptMachineTypeOf(input_rep, Self::TypeOf(this, input));
                i += 1;
            }
            Self::ChangeOp(
                this,
                node,
                CommonOperatorBuilder::TypedObjectState(Self::common(this), ObjectIdOf(Node::op(node)), types),
            );
        }
        Self::SetOutput_1(this, node, machine_representation::kTagged, Type::Any());
    }

    #[inline]
    pub unsafe fn Int32Op(this: *mut Self, node: *mut Node) -> *const Operator {
        RepresentationChanger::Int32OperatorFor((*this).changer_, Node::opcode(node))
    }

    #[inline]
    pub unsafe fn Int32OverflowOp(this: *mut Self, node: *mut Node) -> *const Operator {
        RepresentationChanger::Int32OverflowOperatorFor((*this).changer_, Node::opcode(node))
    }

    #[inline]
    pub unsafe fn AdditiveSafeIntegerOverflowOp(this: *mut Self, node: *mut Node) -> *const Operator {
        RepresentationChanger::AdditiveSafeIntegerOverflowOperatorFor((*this).changer_, Node::opcode(node))
    }

    #[inline]
    pub unsafe fn Int64Op(this: *mut Self, node: *mut Node) -> *const Operator {
        RepresentationChanger::Int64OperatorFor((*this).changer_, Node::opcode(node))
    }

    #[inline]
    pub unsafe fn Int64OverflowOp(this: *mut Self, node: *mut Node) -> *const Operator {
        RepresentationChanger::Int64OverflowOperatorFor((*this).changer_, Node::opcode(node))
    }

    #[inline]
    pub unsafe fn BigIntOp(this: *mut Self, node: *mut Node) -> *const Operator {
        RepresentationChanger::BigIntOperatorFor((*this).changer_, Node::opcode(node))
    }

    #[inline]
    pub unsafe fn Uint32Op(this: *mut Self, node: *mut Node) -> *const Operator {
        RepresentationChanger::Uint32OperatorFor((*this).changer_, Node::opcode(node))
    }

    #[inline]
    pub unsafe fn Uint32OverflowOp(this: *mut Self, node: *mut Node) -> *const Operator {
        RepresentationChanger::Uint32OverflowOperatorFor((*this).changer_, Node::opcode(node))
    }

    #[inline]
    pub unsafe fn Float64Op(this: *mut Self, node: *mut Node) -> *const Operator {
        RepresentationChanger::Float64OperatorFor((*this).changer_, Node::opcode(node))
    }

    #[inline]
    pub unsafe fn WriteBarrierKindFor(
        this: *mut Self,
        base_taggedness: BaseTaggedness,
        field_representation: MachineRepresentation,
        field_type: Type,
        value_representation: MachineRepresentation,
        value: *mut Node,
    ) -> WriteBarrierKind {
        if CanBeTrustedPointer(field_representation) {
            return kTrustedPointerWriteBarrier;
        } else if base_taggedness == kTaggedBase && CanBeTaggedPointer(field_representation) {
            let value_type = NodeProperties::GetType(value);
            if field_representation != machine_representation::kTaggedPointer
                && value_representation == machine_representation::kTaggedSigned
            {
                // Write barriers are only for stores of heap objects. Stores to
                // kTaggedPointer fields convert kTaggedSigned inputs into HeapNumbers
                // during ProcessInput, so they still require a write barrier.
                return kNoWriteBarrier;
            }
            if Type::Is(&raw const field_type, Type::BooleanOrNullOrUndefined())
                || Type::Is(&raw const value_type, Type::BooleanOrNullOrUndefined())
            {
                // Write barriers are not necessary when storing true, false, null or
                // undefined, because these special oddballs are always in the root set.
                return kNoWriteBarrier;
            }
            if value_type.IsHeapConstant() {
                let mut root_index: RootIndex = 0;
                let roots_table = Isolate::roots_table(JSGraph::isolate((*this).jsgraph_)) as *const RootsTable;
                if RootsTable::IsRootHandle_HeapObject(
                    roots_table,
                    HeapConstantType::Value(Type::AsHeapConstant(&raw const value_type)),
                    &raw mut root_index,
                ) {
                    if RootsTable::IsImmortalImmovable(root_index) {
                        // Write barriers are unnecessary for immortal immovable roots.
                        return kNoWriteBarrier;
                    }
                }
            }
            if field_representation == machine_representation::kTaggedPointer
                || value_representation == machine_representation::kTaggedPointer
            {
                // Write barriers for heap objects are cheaper.
                return kPointerWriteBarrier;
            }
            let m = FloatMatcher::<f64, 23>::compiler_new_Node_ptr_1260b(value);
            if ValueMatcher::<f64, 23>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
                if IsSmiDouble(*ValueMatcher::<f64, 23>::compiler_ResolvedValue_const_3004d(&raw const m.base)) {
                    // Storing a smi doesn't need a write barrier.
                    return kNoWriteBarrier;
                }
                // The NumberConstant will be represented as HeapNumber.
                return kPointerWriteBarrier;
            }
            return kFullWriteBarrier;
        }
        kNoWriteBarrier
    }

    #[inline]
    pub unsafe fn WriteBarrierKindFor_i32(
        this: *mut Self,
        base_taggedness: BaseTaggedness,
        field_representation: MachineRepresentation,
        field_offset: i32,
        field_type: Type,
        value_representation: MachineRepresentation,
        value: *mut Node,
    ) -> WriteBarrierKind {
        let mut write_barrier_kind = Self::WriteBarrierKindFor(
            this,
            base_taggedness,
            field_representation,
            field_type,
            value_representation,
            value,
        );
        if write_barrier_kind != kNoWriteBarrier {
            if base_taggedness == kTaggedBase && field_offset as usize == offset_of!(HeapObject, map_) {
                write_barrier_kind = kMapWriteBarrier;
            }
        }
        write_barrier_kind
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
    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified((*this).jsgraph_)
    }

    #[inline]
    pub unsafe fn VisitForCheckedInt32Mul_2(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        input0_type: Type,
        input1_type: Type,
        input_use: UseInfo,
    ) {
        // A -0 input is impossible or will cause a deopt.
        let mz_mode: CheckForMinusZeroMode;
        let restriction: Type;
        if IsSomePositiveOrderedNumber(input0_type) || IsSomePositiveOrderedNumber(input1_type) {
            mz_mode = check_for_minus_zero_mode::kDontCheckForMinusZero;
            restriction = Type::Signed32();
        } else if truncation.IdentifiesZeroAndMinusZero() {
            mz_mode = check_for_minus_zero_mode::kDontCheckForMinusZero;
            restriction = Type::Signed32OrMinusZero();
        } else {
            mz_mode = check_for_minus_zero_mode::kCheckForMinusZero;
            restriction = Type::Signed32();
        }
        Self::VisitBinop_2(this, node, input_use, machine_representation::kWord32, restriction);
        if Self::lower::<2>() {
            Self::ChangeOp(this, node, SimplifiedOperatorBuilder::CheckedInt32Mul(Self::simplified(this), mz_mode));
        }
    }

    #[inline]
    pub unsafe fn VisitForCheckedInt32Mul_0(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        input0_type: Type,
        input1_type: Type,
        input_use: UseInfo,
    ) {
        // A -0 input is impossible or will cause a deopt.
        let mz_mode: CheckForMinusZeroMode;
        let restriction: Type;
        if IsSomePositiveOrderedNumber(input0_type) || IsSomePositiveOrderedNumber(input1_type) {
            mz_mode = check_for_minus_zero_mode::kDontCheckForMinusZero;
            restriction = Type::Signed32();
        } else if truncation.IdentifiesZeroAndMinusZero() {
            mz_mode = check_for_minus_zero_mode::kDontCheckForMinusZero;
            restriction = Type::Signed32OrMinusZero();
        } else {
            mz_mode = check_for_minus_zero_mode::kCheckForMinusZero;
            restriction = Type::Signed32();
        }
        Self::VisitBinop_0(this, node, input_use, machine_representation::kWord32, restriction);
        if Self::lower::<0>() {
            Self::ChangeOp(this, node, SimplifiedOperatorBuilder::CheckedInt32Mul(Self::simplified(this), mz_mode));
        }
    }

    #[inline]
    pub unsafe fn VisitForCheckedInt32Mul_1(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        input0_type: Type,
        input1_type: Type,
        input_use: UseInfo,
    ) {
        // A -0 input is impossible or will cause a deopt.
        let mz_mode: CheckForMinusZeroMode;
        let restriction: Type;
        if IsSomePositiveOrderedNumber(input0_type) || IsSomePositiveOrderedNumber(input1_type) {
            mz_mode = check_for_minus_zero_mode::kDontCheckForMinusZero;
            restriction = Type::Signed32();
        } else if truncation.IdentifiesZeroAndMinusZero() {
            mz_mode = check_for_minus_zero_mode::kDontCheckForMinusZero;
            restriction = Type::Signed32OrMinusZero();
        } else {
            mz_mode = check_for_minus_zero_mode::kCheckForMinusZero;
            restriction = Type::Signed32();
        }
        Self::VisitBinop_1(this, node, input_use, machine_representation::kWord32, restriction);
        if Self::lower::<1>() {
            Self::ChangeOp(this, node, SimplifiedOperatorBuilder::CheckedInt32Mul(Self::simplified(this), mz_mode));
        }
    }

    #[inline]
    pub unsafe fn ChangeToInt32OverflowOp(this: *mut Self, node: *mut Node) {
        Self::ChangeOp(this, node, Self::Int32OverflowOp(this, node));
    }

    #[inline]
    pub unsafe fn ChangeToUint32OverflowOp(this: *mut Self, node: *mut Node) {
        Self::ChangeOp(this, node, Self::Uint32OverflowOp(this, node));
    }

    #[inline]
    pub unsafe fn VisitSpeculativeSmallIntegerAdditiveOp_2(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        let left_upper = Self::GetUpperBound(this, Node::InputAt(node, 0));
        let right_upper = Self::GetUpperBound(this, Node::InputAt(node, 1));
        if Type::Is(&raw const left_upper, (*(*this).type_cache_).kAdditiveSafeIntegerOrMinusZero)
            && Type::Is(&raw const right_upper, (*(*this).type_cache_).kAdditiveSafeIntegerOrMinusZero)
        {
            // Only eliminate the node if its typing rule can be satisfied, namely
            // that a safe integer is produced.
            if truncation.IsUnused() {
                Self::VisitUnused_2(this, node, UseInfo::None_());
                return;
            }
            // If we know how to interpret the result or if the users only care
            // about the low 32-bits, we can truncate to Word32 do a wrapping
            // addition.
            if Type::Is(&Self::GetUpperBound(this, node), Type::Signed32())
                || Type::Is(&Self::GetUpperBound(this, node), Type::Unsigned32())
                || truncation.IsUsedAsWord32()
            {
                // => Int32Add/Sub
                Self::VisitWord32TruncatingBinop_2(this, node);
                if Self::lower::<2>() {
                    Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                }
                return;
            }
        }
        // Try to use type feedback.
        let hint = number_operation_hint::kSignedSmall;
        let left_feedback_type = Self::TypeOf(this, Node::InputAt(node, 0));
        let right_feedback_type = Self::TypeOf(this, Node::InputAt(node, 1));
        // Using Signed32 as restriction type amounts to promising there won't be
        // signed overflow. This is incompatible with relying on a Word32 truncation
        // in order to skip the overflow check.  Similarly, we must not drop -0 from
        // the result type unless we deopt for -0 inputs.
        let restriction: Type = if truncation.IsUsedAsWord32() {
            Type::Any()
        } else if truncation.identify_zeros() == kIdentifyZeros {
            Type::Signed32OrMinusZero()
        } else {
            Type::Signed32()
        };
        // Handle the case when no int32 checks on inputs are necessary (but
        // an overflow check is needed on the output). Note that we do not
        // have to do any check if at most one side can be minus zero. For
        // subtraction we need to handle the case of -0 - 0 properly, since
        // that can produce -0.
        let left_constraint_type: Type = if Node::opcode(node) == IrOpcode::kSpeculativeSmallIntegerAdd {
            Type::Signed32OrMinusZero()
        } else {
            Type::Signed32()
        };
        if Type::Is(&raw const left_upper, left_constraint_type)
            && Type::Is(&raw const right_upper, Type::Signed32OrMinusZero())
            && (Type::Is(&raw const left_upper, Type::Signed32()) || Type::Is(&raw const right_upper, Type::Signed32()))
        {
            Self::VisitBinop_2(this, node, UseInfo::TruncatingWord32(), machine_representation::kWord32, restriction);
        } else {
            // If the output's truncation is identify-zeros, we can pass it
            // along. Moreover, if the operation is addition and we know the
            // right-hand side is not minus zero, we do not have to distinguish
            // between 0 and -0.
            let mut left_identify_zeros = truncation.identify_zeros();
            if Node::opcode(node) == IrOpcode::kSpeculativeSmallIntegerAdd
                && !Type::Maybe(&raw const right_feedback_type, Type::MinusZero())
            {
                left_identify_zeros = kIdentifyZeros;
            }
            let left_use = CheckedUseInfoAsWord32FromHint(hint, left_identify_zeros, &FeedbackSource::new());
            // For CheckedInt32Add and CheckedInt32Sub, we don't need to do
            // a minus zero check for the right hand side, since we already
            // know that the left hand side is a proper Signed32 value,
            // potentially guarded by a check.
            let right_use = CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new());
            Self::VisitBinop_2_UseInfo(this, node, left_use, right_use, machine_representation::kWord32, restriction);
        }
        if Self::lower::<2>() {
            if truncation.IsUsedAsWord32()
                || !CanOverflowSigned32(
                    Node::op(node),
                    left_feedback_type,
                    right_feedback_type,
                    (*this).type_cache_,
                    Self::graph_zone(this),
                )
            {
                Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
            } else {
                Self::ChangeToInt32OverflowOp(this, node);
            }
        }
    }

    #[inline]
    pub unsafe fn VisitSpeculativeSmallIntegerAdditiveOp_0(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        let left_upper = Self::GetUpperBound(this, Node::InputAt(node, 0));
        let right_upper = Self::GetUpperBound(this, Node::InputAt(node, 1));
        if Type::Is(&raw const left_upper, (*(*this).type_cache_).kAdditiveSafeIntegerOrMinusZero)
            && Type::Is(&raw const right_upper, (*(*this).type_cache_).kAdditiveSafeIntegerOrMinusZero)
        {
            // Only eliminate the node if its typing rule can be satisfied, namely
            // that a safe integer is produced.
            if truncation.IsUnused() {
                Self::VisitUnused_0(this, node, UseInfo::None_());
                return;
            }
            // If we know how to interpret the result or if the users only care
            // about the low 32-bits, we can truncate to Word32 do a wrapping
            // addition.
            if Type::Is(&Self::GetUpperBound(this, node), Type::Signed32())
                || Type::Is(&Self::GetUpperBound(this, node), Type::Unsigned32())
                || truncation.IsUsedAsWord32()
            {
                // => Int32Add/Sub
                Self::VisitWord32TruncatingBinop_0(this, node);
                if Self::lower::<0>() {
                    Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                }
                return;
            }
        }
        // Try to use type feedback.
        let hint = number_operation_hint::kSignedSmall;
        let left_feedback_type = Self::TypeOf(this, Node::InputAt(node, 0));
        let right_feedback_type = Self::TypeOf(this, Node::InputAt(node, 1));
        // Using Signed32 as restriction type amounts to promising there won't be
        // signed overflow. This is incompatible with relying on a Word32 truncation
        // in order to skip the overflow check.  Similarly, we must not drop -0 from
        // the result type unless we deopt for -0 inputs.
        let restriction: Type = if truncation.IsUsedAsWord32() {
            Type::Any()
        } else if truncation.identify_zeros() == kIdentifyZeros {
            Type::Signed32OrMinusZero()
        } else {
            Type::Signed32()
        };
        // Handle the case when no int32 checks on inputs are necessary (but
        // an overflow check is needed on the output). Note that we do not
        // have to do any check if at most one side can be minus zero. For
        // subtraction we need to handle the case of -0 - 0 properly, since
        // that can produce -0.
        let left_constraint_type: Type = if Node::opcode(node) == IrOpcode::kSpeculativeSmallIntegerAdd {
            Type::Signed32OrMinusZero()
        } else {
            Type::Signed32()
        };
        if Type::Is(&raw const left_upper, left_constraint_type)
            && Type::Is(&raw const right_upper, Type::Signed32OrMinusZero())
            && (Type::Is(&raw const left_upper, Type::Signed32()) || Type::Is(&raw const right_upper, Type::Signed32()))
        {
            Self::VisitBinop_0(this, node, UseInfo::TruncatingWord32(), machine_representation::kWord32, restriction);
        } else {
            // If the output's truncation is identify-zeros, we can pass it
            // along. Moreover, if the operation is addition and we know the
            // right-hand side is not minus zero, we do not have to distinguish
            // between 0 and -0.
            let mut left_identify_zeros = truncation.identify_zeros();
            if Node::opcode(node) == IrOpcode::kSpeculativeSmallIntegerAdd
                && !Type::Maybe(&raw const right_feedback_type, Type::MinusZero())
            {
                left_identify_zeros = kIdentifyZeros;
            }
            let left_use = CheckedUseInfoAsWord32FromHint(hint, left_identify_zeros, &FeedbackSource::new());
            // For CheckedInt32Add and CheckedInt32Sub, we don't need to do
            // a minus zero check for the right hand side, since we already
            // know that the left hand side is a proper Signed32 value,
            // potentially guarded by a check.
            let right_use = CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new());
            Self::VisitBinop_0_UseInfo(this, node, left_use, right_use, machine_representation::kWord32, restriction);
        }
        if Self::lower::<0>() {
            if truncation.IsUsedAsWord32()
                || !CanOverflowSigned32(
                    Node::op(node),
                    left_feedback_type,
                    right_feedback_type,
                    (*this).type_cache_,
                    Self::graph_zone(this),
                )
            {
                Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
            } else {
                Self::ChangeToInt32OverflowOp(this, node);
            }
        }
    }

    #[inline]
    pub unsafe fn VisitSpeculativeSmallIntegerAdditiveOp_1(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        let left_upper = Self::GetUpperBound(this, Node::InputAt(node, 0));
        let right_upper = Self::GetUpperBound(this, Node::InputAt(node, 1));
        if Type::Is(&raw const left_upper, (*(*this).type_cache_).kAdditiveSafeIntegerOrMinusZero)
            && Type::Is(&raw const right_upper, (*(*this).type_cache_).kAdditiveSafeIntegerOrMinusZero)
        {
            // Only eliminate the node if its typing rule can be satisfied, namely
            // that a safe integer is produced.
            if truncation.IsUnused() {
                Self::VisitUnused_1(this, node, UseInfo::None_());
                return;
            }
            // If we know how to interpret the result or if the users only care
            // about the low 32-bits, we can truncate to Word32 do a wrapping
            // addition.
            if Type::Is(&Self::GetUpperBound(this, node), Type::Signed32())
                || Type::Is(&Self::GetUpperBound(this, node), Type::Unsigned32())
                || truncation.IsUsedAsWord32()
            {
                // => Int32Add/Sub
                Self::VisitWord32TruncatingBinop_1(this, node);
                if Self::lower::<1>() {
                    Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                }
                return;
            }
        }
        // Try to use type feedback.
        let hint = number_operation_hint::kSignedSmall;
        let left_feedback_type = Self::TypeOf(this, Node::InputAt(node, 0));
        let right_feedback_type = Self::TypeOf(this, Node::InputAt(node, 1));
        // Using Signed32 as restriction type amounts to promising there won't be
        // signed overflow. This is incompatible with relying on a Word32 truncation
        // in order to skip the overflow check.  Similarly, we must not drop -0 from
        // the result type unless we deopt for -0 inputs.
        let restriction: Type = if truncation.IsUsedAsWord32() {
            Type::Any()
        } else if truncation.identify_zeros() == kIdentifyZeros {
            Type::Signed32OrMinusZero()
        } else {
            Type::Signed32()
        };
        // Handle the case when no int32 checks on inputs are necessary (but
        // an overflow check is needed on the output). Note that we do not
        // have to do any check if at most one side can be minus zero. For
        // subtraction we need to handle the case of -0 - 0 properly, since
        // that can produce -0.
        let left_constraint_type: Type = if Node::opcode(node) == IrOpcode::kSpeculativeSmallIntegerAdd {
            Type::Signed32OrMinusZero()
        } else {
            Type::Signed32()
        };
        if Type::Is(&raw const left_upper, left_constraint_type)
            && Type::Is(&raw const right_upper, Type::Signed32OrMinusZero())
            && (Type::Is(&raw const left_upper, Type::Signed32()) || Type::Is(&raw const right_upper, Type::Signed32()))
        {
            Self::VisitBinop_1(this, node, UseInfo::TruncatingWord32(), machine_representation::kWord32, restriction);
        } else {
            // If the output's truncation is identify-zeros, we can pass it
            // along. Moreover, if the operation is addition and we know the
            // right-hand side is not minus zero, we do not have to distinguish
            // between 0 and -0.
            let mut left_identify_zeros = truncation.identify_zeros();
            if Node::opcode(node) == IrOpcode::kSpeculativeSmallIntegerAdd
                && !Type::Maybe(&raw const right_feedback_type, Type::MinusZero())
            {
                left_identify_zeros = kIdentifyZeros;
            }
            let left_use = CheckedUseInfoAsWord32FromHint(hint, left_identify_zeros, &FeedbackSource::new());
            // For CheckedInt32Add and CheckedInt32Sub, we don't need to do
            // a minus zero check for the right hand side, since we already
            // know that the left hand side is a proper Signed32 value,
            // potentially guarded by a check.
            let right_use = CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new());
            Self::VisitBinop_1_UseInfo(this, node, left_use, right_use, machine_representation::kWord32, restriction);
        }
        if Self::lower::<1>() {
            if truncation.IsUsedAsWord32()
                || !CanOverflowSigned32(
                    Node::op(node),
                    left_feedback_type,
                    right_feedback_type,
                    (*this).type_cache_,
                    Self::graph_zone(this),
                )
            {
                Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
            } else {
                Self::ChangeToInt32OverflowOp(this, node);
            }
        }
    }

    #[inline]
    pub unsafe fn CanSpeculateAdditiveSafeInteger(this: *mut Self, node: *mut Node) -> bool {
        if !FlagValues::turbofan_additive_safe_int_feedback.to_bool() {
            return false;
        }
        NumberOperationHintOf(Node::op(node)) == number_operation_hint::kAdditiveSafeInteger
    }

    #[inline]
    pub unsafe fn VisitSpeculativeAdditiveOp_2(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        if Self::BothInputsAre(this, node, Type::Integral32())
            || (Self::BothInputsAre(this, node, Type::Integral32OrMinusZero())
                && truncation.IdentifiesZeroAndMinusZero())
        {
            if Type::Is(&Self::GetUpperBound(this, node), Type::Signed32())
                || Type::Is(&Self::GetUpperBound(this, node), Type::Unsigned32())
                || truncation.IsUsedAsWord32()
            {
                // => Int32Add/Sub
                Self::VisitBinop_2(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<2>() {
                    Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                }
                return;
            }
        }
        if Self::CanSpeculateAdditiveSafeInteger(this, node) {
            if truncation.IsUnused() {
                if Self::lower::<2>() && Self::TypeOf(this, node).IsNone() {
                    Self::DeferReplacement(
                        this,
                        node,
                        Self::InsertUnconditionalDeopt(
                            this,
                            node,
                            deoptimize_reason::kNotAdditiveSafeInteger,
                            &FeedbackSource::new(),
                        ),
                    );
                    Self::VisitUnused_2(this, node, UseInfo::None_());
                    return;
                }
                Self::VisitUnused_2(this, node, UseInfo::CheckedSafeIntTruncatingWord32(FeedbackSource::new()));
                return;
            }
            if truncation.IsUsedAsWord32() && !Self::TypeOf(this, node).IsNone() {
                // This case handles addition where the result might be truncated to
                // word32. Even if the inputs might be larger than 2^32, we can safely
                // perform 32-bit addition *here* if the inputs are in the additive
                // safe range. We *must* propagate the CheckedSafeIntTruncatingWord32
                // information. This is because we need to ensure that we deoptimize
                // if either input is not an integer, or not in the range.
                // => Int32Add/Sub
                Self::VisitBinop_2(
                    this,
                    node,
                    UseInfo::CheckedSafeIntTruncatingWord32(FeedbackSource::new()),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<2>() {
                    Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                }
                return;
            }
            // The Word64 path is only profitable when at least one operand is
            // statically in the AdditiveSafeInteger range; otherwise the
            // CheckedSafeIntAsWord64 input conversion (range check + deopt) is
            // more expensive than a Float64 add. Use the static (pre-RETYPE)
            // type so the decision is consistent across PROPAGATE/RETYPE/LOWER.
            let lhs_type = NodeProperties::GetType(Node::InputAt(node, 0));
            let rhs_type = NodeProperties::GetType(Node::InputAt(node, 1));
            if Type::Is(&raw const lhs_type, (*(*this).type_cache_).kAdditiveSafeInteger)
                || Type::Is(&raw const rhs_type, (*(*this).type_cache_).kAdditiveSafeInteger)
            {
                // => AdditiveSafeIntegerAdd/Sub
                Self::VisitBinop_2(
                    this,
                    node,
                    UseInfo::CheckedSafeIntAsWord64(FeedbackSource::new()),
                    machine_representation::kWord64,
                    (*(*this).type_cache_).kAdditiveSafeIntegerFeedback,
                );
                if Self::lower::<2>() {
                    Self::ChangeOp(this, node, Self::AdditiveSafeIntegerOverflowOp(this, node));
                }
                return;
            }
            // Inputs aren't statically in the safe-int range, so a Word64 lowering
            // would be dominated by CheckedSafeIntAsWord64's range check. Lower to
            // Float64Add instead — but the input UseInfo must keep
            // check_safe_integer=true to stay compatible with the Word32-checked
            // and Word64-checked sub-paths above (PROPAGATE may revisit this node
            // as the truncation generalizes, and the per-input truncation lattice
            // requires check_safe_integer to monotonically rise). Representation
            // change only consults TypeCheckKind, so emitting the standard
            // CheckedNumberOrOddballAsFloat64 conversion plus a ck=true marker
            // does not change codegen.
            Self::VisitBinop_2(
                this,
                node,
                UseInfo::new(
                    machine_representation::kFloat64,
                    Truncation::Any(kDistinguishZeros, /* check_safe_integer= */ true),
                    type_check_kind::kNumberOrOddball,
                    FeedbackSource::new(),
                ),
                machine_representation::kFloat64,
                Type::Number(),
            );
            if Self::lower::<2>() {
                Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
            }
            return;
        }
        // Default case => Float64Add/Sub
        Self::VisitBinop_2(
            this,
            node,
            UseInfo::CheckedNumberOrOddballAsFloat64(kDistinguishZeros, FeedbackSource::new()),
            machine_representation::kFloat64,
            Type::Number(),
        );
        if Self::lower::<2>() {
            Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
        }
    }

    #[inline]
    pub unsafe fn VisitSpeculativeAdditiveOp_0(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        if Self::BothInputsAre(this, node, Type::Integral32())
            || (Self::BothInputsAre(this, node, Type::Integral32OrMinusZero())
                && truncation.IdentifiesZeroAndMinusZero())
        {
            if Type::Is(&Self::GetUpperBound(this, node), Type::Signed32())
                || Type::Is(&Self::GetUpperBound(this, node), Type::Unsigned32())
                || truncation.IsUsedAsWord32()
            {
                // => Int32Add/Sub
                Self::VisitBinop_0(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<0>() {
                    Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                }
                return;
            }
        }
        if Self::CanSpeculateAdditiveSafeInteger(this, node) {
            if truncation.IsUnused() {
                if Self::lower::<0>() && Self::TypeOf(this, node).IsNone() {
                    Self::DeferReplacement(
                        this,
                        node,
                        Self::InsertUnconditionalDeopt(
                            this,
                            node,
                            deoptimize_reason::kNotAdditiveSafeInteger,
                            &FeedbackSource::new(),
                        ),
                    );
                    Self::VisitUnused_0(this, node, UseInfo::None_());
                    return;
                }
                Self::VisitUnused_0(this, node, UseInfo::CheckedSafeIntTruncatingWord32(FeedbackSource::new()));
                return;
            }
            if truncation.IsUsedAsWord32() && !Self::TypeOf(this, node).IsNone() {
                // This case handles addition where the result might be truncated to
                // word32. Even if the inputs might be larger than 2^32, we can safely
                // perform 32-bit addition *here* if the inputs are in the additive
                // safe range. We *must* propagate the CheckedSafeIntTruncatingWord32
                // information. This is because we need to ensure that we deoptimize
                // if either input is not an integer, or not in the range.
                // => Int32Add/Sub
                Self::VisitBinop_0(
                    this,
                    node,
                    UseInfo::CheckedSafeIntTruncatingWord32(FeedbackSource::new()),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<0>() {
                    Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                }
                return;
            }
            // The Word64 path is only profitable when at least one operand is
            // statically in the AdditiveSafeInteger range; otherwise the
            // CheckedSafeIntAsWord64 input conversion (range check + deopt) is
            // more expensive than a Float64 add. Use the static (pre-RETYPE)
            // type so the decision is consistent across PROPAGATE/RETYPE/LOWER.
            let lhs_type = NodeProperties::GetType(Node::InputAt(node, 0));
            let rhs_type = NodeProperties::GetType(Node::InputAt(node, 1));
            if Type::Is(&raw const lhs_type, (*(*this).type_cache_).kAdditiveSafeInteger)
                || Type::Is(&raw const rhs_type, (*(*this).type_cache_).kAdditiveSafeInteger)
            {
                // => AdditiveSafeIntegerAdd/Sub
                Self::VisitBinop_0(
                    this,
                    node,
                    UseInfo::CheckedSafeIntAsWord64(FeedbackSource::new()),
                    machine_representation::kWord64,
                    (*(*this).type_cache_).kAdditiveSafeIntegerFeedback,
                );
                if Self::lower::<0>() {
                    Self::ChangeOp(this, node, Self::AdditiveSafeIntegerOverflowOp(this, node));
                }
                return;
            }
            // Inputs aren't statically in the safe-int range, so a Word64 lowering
            // would be dominated by CheckedSafeIntAsWord64's range check. Lower to
            // Float64Add instead — but the input UseInfo must keep
            // check_safe_integer=true to stay compatible with the Word32-checked
            // and Word64-checked sub-paths above (PROPAGATE may revisit this node
            // as the truncation generalizes, and the per-input truncation lattice
            // requires check_safe_integer to monotonically rise). Representation
            // change only consults TypeCheckKind, so emitting the standard
            // CheckedNumberOrOddballAsFloat64 conversion plus a ck=true marker
            // does not change codegen.
            Self::VisitBinop_0(
                this,
                node,
                UseInfo::new(
                    machine_representation::kFloat64,
                    Truncation::Any(kDistinguishZeros, /* check_safe_integer= */ true),
                    type_check_kind::kNumberOrOddball,
                    FeedbackSource::new(),
                ),
                machine_representation::kFloat64,
                Type::Number(),
            );
            if Self::lower::<0>() {
                Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
            }
            return;
        }
        // Default case => Float64Add/Sub
        Self::VisitBinop_0(
            this,
            node,
            UseInfo::CheckedNumberOrOddballAsFloat64(kDistinguishZeros, FeedbackSource::new()),
            machine_representation::kFloat64,
            Type::Number(),
        );
        if Self::lower::<0>() {
            Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
        }
    }

    #[inline]
    pub unsafe fn VisitSpeculativeAdditiveOp_1(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        if Self::BothInputsAre(this, node, Type::Integral32())
            || (Self::BothInputsAre(this, node, Type::Integral32OrMinusZero())
                && truncation.IdentifiesZeroAndMinusZero())
        {
            if Type::Is(&Self::GetUpperBound(this, node), Type::Signed32())
                || Type::Is(&Self::GetUpperBound(this, node), Type::Unsigned32())
                || truncation.IsUsedAsWord32()
            {
                // => Int32Add/Sub
                Self::VisitBinop_1(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<1>() {
                    Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                }
                return;
            }
        }
        if Self::CanSpeculateAdditiveSafeInteger(this, node) {
            if truncation.IsUnused() {
                if Self::lower::<1>() && Self::TypeOf(this, node).IsNone() {
                    Self::DeferReplacement(
                        this,
                        node,
                        Self::InsertUnconditionalDeopt(
                            this,
                            node,
                            deoptimize_reason::kNotAdditiveSafeInteger,
                            &FeedbackSource::new(),
                        ),
                    );
                    Self::VisitUnused_1(this, node, UseInfo::None_());
                    return;
                }
                Self::VisitUnused_1(this, node, UseInfo::CheckedSafeIntTruncatingWord32(FeedbackSource::new()));
                return;
            }
            if truncation.IsUsedAsWord32() && !Self::TypeOf(this, node).IsNone() {
                // This case handles addition where the result might be truncated to
                // word32. Even if the inputs might be larger than 2^32, we can safely
                // perform 32-bit addition *here* if the inputs are in the additive
                // safe range. We *must* propagate the CheckedSafeIntTruncatingWord32
                // information. This is because we need to ensure that we deoptimize
                // if either input is not an integer, or not in the range.
                // => Int32Add/Sub
                Self::VisitBinop_1(
                    this,
                    node,
                    UseInfo::CheckedSafeIntTruncatingWord32(FeedbackSource::new()),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<1>() {
                    Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                }
                return;
            }
            // The Word64 path is only profitable when at least one operand is
            // statically in the AdditiveSafeInteger range; otherwise the
            // CheckedSafeIntAsWord64 input conversion (range check + deopt) is
            // more expensive than a Float64 add. Use the static (pre-RETYPE)
            // type so the decision is consistent across PROPAGATE/RETYPE/LOWER.
            let lhs_type = NodeProperties::GetType(Node::InputAt(node, 0));
            let rhs_type = NodeProperties::GetType(Node::InputAt(node, 1));
            if Type::Is(&raw const lhs_type, (*(*this).type_cache_).kAdditiveSafeInteger)
                || Type::Is(&raw const rhs_type, (*(*this).type_cache_).kAdditiveSafeInteger)
            {
                // => AdditiveSafeIntegerAdd/Sub
                Self::VisitBinop_1(
                    this,
                    node,
                    UseInfo::CheckedSafeIntAsWord64(FeedbackSource::new()),
                    machine_representation::kWord64,
                    (*(*this).type_cache_).kAdditiveSafeIntegerFeedback,
                );
                if Self::lower::<1>() {
                    Self::ChangeOp(this, node, Self::AdditiveSafeIntegerOverflowOp(this, node));
                }
                return;
            }
            // Inputs aren't statically in the safe-int range, so a Word64 lowering
            // would be dominated by CheckedSafeIntAsWord64's range check. Lower to
            // Float64Add instead — but the input UseInfo must keep
            // check_safe_integer=true to stay compatible with the Word32-checked
            // and Word64-checked sub-paths above (PROPAGATE may revisit this node
            // as the truncation generalizes, and the per-input truncation lattice
            // requires check_safe_integer to monotonically rise). Representation
            // change only consults TypeCheckKind, so emitting the standard
            // CheckedNumberOrOddballAsFloat64 conversion plus a ck=true marker
            // does not change codegen.
            Self::VisitBinop_1(
                this,
                node,
                UseInfo::new(
                    machine_representation::kFloat64,
                    Truncation::Any(kDistinguishZeros, /* check_safe_integer= */ true),
                    type_check_kind::kNumberOrOddball,
                    FeedbackSource::new(),
                ),
                machine_representation::kFloat64,
                Type::Number(),
            );
            if Self::lower::<1>() {
                Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
            }
            return;
        }
        // Default case => Float64Add/Sub
        Self::VisitBinop_1(
            this,
            node,
            UseInfo::CheckedNumberOrOddballAsFloat64(kDistinguishZeros, FeedbackSource::new()),
            machine_representation::kFloat64,
            Type::Number(),
        );
        if Self::lower::<1>() {
            Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
        }
    }

    #[inline]
    pub unsafe fn VisitSpeculativeNumberModulus_2(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        // Int32Mod/Uint32Mod silently return 0 for mod-by-zero. That is fine for
        // a plain word32 truncation (NaN | 0 == 0), but NOT when the caller
        // requested a safe-integer check: such a caller expects to see NaN so it
        // can deopt. Gate the integer shortcut on !check_safe_integer() when the
        // trigger is the truncation alone.
        if Self::BothInputsAre(this, node, Type::Unsigned32OrMinusZeroOrNaN())
            && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                || Type::Is(&NodeProperties::GetType(node), Type::Unsigned32()))
        {
            // => unsigned Uint32Mod
            Self::VisitWord32TruncatingBinop_2(this, node);
            if Self::lower::<2>() {
                Self::DeferReplacement(this, node, SimplifiedLowering::Uint32Mod(lowering, node));
            }
            return;
        }
        if Self::BothInputsAre(this, node, Type::Signed32OrMinusZeroOrNaN())
            && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                || Type::Is(&NodeProperties::GetType(node), Type::Signed32()))
        {
            // => signed Int32Mod
            Self::VisitWord32TruncatingBinop_2(this, node);
            if Self::lower::<2>() {
                Self::DeferReplacement(this, node, SimplifiedLowering::Int32Mod(lowering, node));
            }
            return;
        }
        // Try to use type feedback.
        let hint = NumberOperationHintOf(Node::op(node));
        // Handle the case when no uint32 checks on inputs are necessary
        // (but an overflow check is needed on the output).
        if Self::BothInputsAreUnsigned32(this, node) {
            if hint == number_operation_hint::kSignedSmall {
                Self::VisitBinop_2(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Unsigned32(),
                );
                if Self::lower::<2>() {
                    Self::ChangeToUint32OverflowOp(this, node);
                }
                return;
            }
        }
        // Handle the case when no int32 checks on inputs are necessary
        // (but an overflow check is needed on the output).
        if Self::BothInputsAre(this, node, Type::Signed32()) {
            // If both the inputs the feedback are int32, use the overflow op.
            if hint == number_operation_hint::kSignedSmall {
                Self::VisitBinop_2(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Signed32(),
                );
                if Self::lower::<2>() {
                    Self::ChangeToInt32OverflowOp(this, node);
                }
                return;
            }
        }
        if hint == number_operation_hint::kSignedSmall {
            // If the result is truncated, we only need to check the inputs.
            // For the left hand side we just propagate the identify zeros
            // mode of the {truncation}; and for modulus the sign of the
            // right hand side doesn't matter anyways, so in particular there's
            // no observable difference between a 0 and a -0 then.
            let lhs_use = CheckedUseInfoAsWord32FromHint(hint, truncation.identify_zeros(), &FeedbackSource::new());
            let rhs_use = CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new());
            if truncation.IsUsedAsWord32() && !truncation.check_safe_integer() {
                Self::VisitBinop_2_UseInfo(this, node, lhs_use, rhs_use, machine_representation::kWord32, Type::Any());
                if Self::lower::<2>() {
                    Self::ReplaceWithValueNode(this, node, SimplifiedLowering::Int32Mod(lowering, node));
                }
            } else if Self::BothInputsAre(this, node, Type::Unsigned32OrMinusZeroOrNaN()) {
                let restriction: Type = if truncation.IdentifiesZeroAndMinusZero()
                    && Type::Maybe(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::MinusZero())
                {
                    Type::Unsigned32OrMinusZero()
                } else {
                    Type::Unsigned32()
                };
                Self::VisitBinop_2_UseInfo(this, node, lhs_use, rhs_use, machine_representation::kWord32, restriction);
                if Self::lower::<2>() {
                    Self::ChangeToUint32OverflowOp(this, node);
                }
            } else {
                let restriction: Type = if truncation.IdentifiesZeroAndMinusZero()
                    && Type::Maybe(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::MinusZero())
                {
                    Type::Signed32OrMinusZero()
                } else {
                    Type::Signed32()
                };
                Self::VisitBinop_2_UseInfo(this, node, lhs_use, rhs_use, machine_representation::kWord32, restriction);
                if Self::lower::<2>() {
                    Self::ChangeToInt32OverflowOp(this, node);
                }
            }
            return;
        }
        if Type::Is(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::Unsigned32())
            && Type::Is(&Self::TypeOf(this, Node::InputAt(node, 1)), Type::Unsigned32())
            && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                || Type::Is(&NodeProperties::GetType(node), Type::Unsigned32()))
        {
            Self::VisitBinop_2(
                this,
                node,
                UseInfo::TruncatingWord32(),
                machine_representation::kWord32,
                Type::Number(),
            );
            if Self::lower::<2>() {
                Self::DeferReplacement(this, node, SimplifiedLowering::Uint32Mod(lowering, node));
            }
            return;
        }
        if Type::Is(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::Signed32())
            && Type::Is(&Self::TypeOf(this, Node::InputAt(node, 1)), Type::Signed32())
            && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                || Type::Is(&NodeProperties::GetType(node), Type::Signed32()))
        {
            Self::VisitBinop_2(
                this,
                node,
                UseInfo::TruncatingWord32(),
                machine_representation::kWord32,
                Type::Number(),
            );
            if Self::lower::<2>() {
                Self::DeferReplacement(this, node, SimplifiedLowering::Int32Mod(lowering, node));
            }
            return;
        }
        // default case => Float64Mod
        // For the left hand side we just propagate the identify zeros
        // mode of the {truncation}; and for modulus the sign of the
        // right hand side doesn't matter anyways, so in particular there's
        // no observable difference between a 0 and a -0 then.
        let lhs_use = UseInfo::CheckedNumberOrOddballAsFloat64(truncation.identify_zeros(), FeedbackSource::new());
        let rhs_use = UseInfo::CheckedNumberOrOddballAsFloat64(kIdentifyZeros, FeedbackSource::new());
        Self::VisitBinop_2_UseInfo(this, node, lhs_use, rhs_use, machine_representation::kFloat64, Type::Number());
        if Self::lower::<2>() {
            Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
        }
    }

    #[inline]
    pub unsafe fn VisitSpeculativeNumberModulus_0(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        // Int32Mod/Uint32Mod silently return 0 for mod-by-zero. That is fine for
        // a plain word32 truncation (NaN | 0 == 0), but NOT when the caller
        // requested a safe-integer check: such a caller expects to see NaN so it
        // can deopt. Gate the integer shortcut on !check_safe_integer() when the
        // trigger is the truncation alone.
        if Self::BothInputsAre(this, node, Type::Unsigned32OrMinusZeroOrNaN())
            && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                || Type::Is(&NodeProperties::GetType(node), Type::Unsigned32()))
        {
            // => unsigned Uint32Mod
            Self::VisitWord32TruncatingBinop_0(this, node);
            if Self::lower::<0>() {
                Self::DeferReplacement(this, node, SimplifiedLowering::Uint32Mod(lowering, node));
            }
            return;
        }
        if Self::BothInputsAre(this, node, Type::Signed32OrMinusZeroOrNaN())
            && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                || Type::Is(&NodeProperties::GetType(node), Type::Signed32()))
        {
            // => signed Int32Mod
            Self::VisitWord32TruncatingBinop_0(this, node);
            if Self::lower::<0>() {
                Self::DeferReplacement(this, node, SimplifiedLowering::Int32Mod(lowering, node));
            }
            return;
        }
        // Try to use type feedback.
        let hint = NumberOperationHintOf(Node::op(node));
        // Handle the case when no uint32 checks on inputs are necessary
        // (but an overflow check is needed on the output).
        if Self::BothInputsAreUnsigned32(this, node) {
            if hint == number_operation_hint::kSignedSmall {
                Self::VisitBinop_0(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Unsigned32(),
                );
                if Self::lower::<0>() {
                    Self::ChangeToUint32OverflowOp(this, node);
                }
                return;
            }
        }
        // Handle the case when no int32 checks on inputs are necessary
        // (but an overflow check is needed on the output).
        if Self::BothInputsAre(this, node, Type::Signed32()) {
            // If both the inputs the feedback are int32, use the overflow op.
            if hint == number_operation_hint::kSignedSmall {
                Self::VisitBinop_0(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Signed32(),
                );
                if Self::lower::<0>() {
                    Self::ChangeToInt32OverflowOp(this, node);
                }
                return;
            }
        }
        if hint == number_operation_hint::kSignedSmall {
            // If the result is truncated, we only need to check the inputs.
            // For the left hand side we just propagate the identify zeros
            // mode of the {truncation}; and for modulus the sign of the
            // right hand side doesn't matter anyways, so in particular there's
            // no observable difference between a 0 and a -0 then.
            let lhs_use = CheckedUseInfoAsWord32FromHint(hint, truncation.identify_zeros(), &FeedbackSource::new());
            let rhs_use = CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new());
            if truncation.IsUsedAsWord32() && !truncation.check_safe_integer() {
                Self::VisitBinop_0_UseInfo(this, node, lhs_use, rhs_use, machine_representation::kWord32, Type::Any());
                if Self::lower::<0>() {
                    Self::ReplaceWithValueNode(this, node, SimplifiedLowering::Int32Mod(lowering, node));
                }
            } else if Self::BothInputsAre(this, node, Type::Unsigned32OrMinusZeroOrNaN()) {
                let restriction: Type = if truncation.IdentifiesZeroAndMinusZero()
                    && Type::Maybe(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::MinusZero())
                {
                    Type::Unsigned32OrMinusZero()
                } else {
                    Type::Unsigned32()
                };
                Self::VisitBinop_0_UseInfo(this, node, lhs_use, rhs_use, machine_representation::kWord32, restriction);
                if Self::lower::<0>() {
                    Self::ChangeToUint32OverflowOp(this, node);
                }
            } else {
                let restriction: Type = if truncation.IdentifiesZeroAndMinusZero()
                    && Type::Maybe(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::MinusZero())
                {
                    Type::Signed32OrMinusZero()
                } else {
                    Type::Signed32()
                };
                Self::VisitBinop_0_UseInfo(this, node, lhs_use, rhs_use, machine_representation::kWord32, restriction);
                if Self::lower::<0>() {
                    Self::ChangeToInt32OverflowOp(this, node);
                }
            }
            return;
        }
        if Type::Is(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::Unsigned32())
            && Type::Is(&Self::TypeOf(this, Node::InputAt(node, 1)), Type::Unsigned32())
            && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                || Type::Is(&NodeProperties::GetType(node), Type::Unsigned32()))
        {
            Self::VisitBinop_0(
                this,
                node,
                UseInfo::TruncatingWord32(),
                machine_representation::kWord32,
                Type::Number(),
            );
            if Self::lower::<0>() {
                Self::DeferReplacement(this, node, SimplifiedLowering::Uint32Mod(lowering, node));
            }
            return;
        }
        if Type::Is(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::Signed32())
            && Type::Is(&Self::TypeOf(this, Node::InputAt(node, 1)), Type::Signed32())
            && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                || Type::Is(&NodeProperties::GetType(node), Type::Signed32()))
        {
            Self::VisitBinop_0(
                this,
                node,
                UseInfo::TruncatingWord32(),
                machine_representation::kWord32,
                Type::Number(),
            );
            if Self::lower::<0>() {
                Self::DeferReplacement(this, node, SimplifiedLowering::Int32Mod(lowering, node));
            }
            return;
        }
        // default case => Float64Mod
        // For the left hand side we just propagate the identify zeros
        // mode of the {truncation}; and for modulus the sign of the
        // right hand side doesn't matter anyways, so in particular there's
        // no observable difference between a 0 and a -0 then.
        let lhs_use = UseInfo::CheckedNumberOrOddballAsFloat64(truncation.identify_zeros(), FeedbackSource::new());
        let rhs_use = UseInfo::CheckedNumberOrOddballAsFloat64(kIdentifyZeros, FeedbackSource::new());
        Self::VisitBinop_0_UseInfo(this, node, lhs_use, rhs_use, machine_representation::kFloat64, Type::Number());
        if Self::lower::<0>() {
            Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
        }
    }

    #[inline]
    pub unsafe fn VisitSpeculativeNumberModulus_1(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        // Int32Mod/Uint32Mod silently return 0 for mod-by-zero. That is fine for
        // a plain word32 truncation (NaN | 0 == 0), but NOT when the caller
        // requested a safe-integer check: such a caller expects to see NaN so it
        // can deopt. Gate the integer shortcut on !check_safe_integer() when the
        // trigger is the truncation alone.
        if Self::BothInputsAre(this, node, Type::Unsigned32OrMinusZeroOrNaN())
            && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                || Type::Is(&NodeProperties::GetType(node), Type::Unsigned32()))
        {
            // => unsigned Uint32Mod
            Self::VisitWord32TruncatingBinop_1(this, node);
            if Self::lower::<1>() {
                Self::DeferReplacement(this, node, SimplifiedLowering::Uint32Mod(lowering, node));
            }
            return;
        }
        if Self::BothInputsAre(this, node, Type::Signed32OrMinusZeroOrNaN())
            && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                || Type::Is(&NodeProperties::GetType(node), Type::Signed32()))
        {
            // => signed Int32Mod
            Self::VisitWord32TruncatingBinop_1(this, node);
            if Self::lower::<1>() {
                Self::DeferReplacement(this, node, SimplifiedLowering::Int32Mod(lowering, node));
            }
            return;
        }
        // Try to use type feedback.
        let hint = NumberOperationHintOf(Node::op(node));
        // Handle the case when no uint32 checks on inputs are necessary
        // (but an overflow check is needed on the output).
        if Self::BothInputsAreUnsigned32(this, node) {
            if hint == number_operation_hint::kSignedSmall {
                Self::VisitBinop_1(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Unsigned32(),
                );
                if Self::lower::<1>() {
                    Self::ChangeToUint32OverflowOp(this, node);
                }
                return;
            }
        }
        // Handle the case when no int32 checks on inputs are necessary
        // (but an overflow check is needed on the output).
        if Self::BothInputsAre(this, node, Type::Signed32()) {
            // If both the inputs the feedback are int32, use the overflow op.
            if hint == number_operation_hint::kSignedSmall {
                Self::VisitBinop_1(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Signed32(),
                );
                if Self::lower::<1>() {
                    Self::ChangeToInt32OverflowOp(this, node);
                }
                return;
            }
        }
        if hint == number_operation_hint::kSignedSmall {
            // If the result is truncated, we only need to check the inputs.
            // For the left hand side we just propagate the identify zeros
            // mode of the {truncation}; and for modulus the sign of the
            // right hand side doesn't matter anyways, so in particular there's
            // no observable difference between a 0 and a -0 then.
            let lhs_use = CheckedUseInfoAsWord32FromHint(hint, truncation.identify_zeros(), &FeedbackSource::new());
            let rhs_use = CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new());
            if truncation.IsUsedAsWord32() && !truncation.check_safe_integer() {
                Self::VisitBinop_1_UseInfo(this, node, lhs_use, rhs_use, machine_representation::kWord32, Type::Any());
                if Self::lower::<1>() {
                    Self::ReplaceWithValueNode(this, node, SimplifiedLowering::Int32Mod(lowering, node));
                }
            } else if Self::BothInputsAre(this, node, Type::Unsigned32OrMinusZeroOrNaN()) {
                let restriction: Type = if truncation.IdentifiesZeroAndMinusZero()
                    && Type::Maybe(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::MinusZero())
                {
                    Type::Unsigned32OrMinusZero()
                } else {
                    Type::Unsigned32()
                };
                Self::VisitBinop_1_UseInfo(this, node, lhs_use, rhs_use, machine_representation::kWord32, restriction);
                if Self::lower::<1>() {
                    Self::ChangeToUint32OverflowOp(this, node);
                }
            } else {
                let restriction: Type = if truncation.IdentifiesZeroAndMinusZero()
                    && Type::Maybe(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::MinusZero())
                {
                    Type::Signed32OrMinusZero()
                } else {
                    Type::Signed32()
                };
                Self::VisitBinop_1_UseInfo(this, node, lhs_use, rhs_use, machine_representation::kWord32, restriction);
                if Self::lower::<1>() {
                    Self::ChangeToInt32OverflowOp(this, node);
                }
            }
            return;
        }
        if Type::Is(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::Unsigned32())
            && Type::Is(&Self::TypeOf(this, Node::InputAt(node, 1)), Type::Unsigned32())
            && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                || Type::Is(&NodeProperties::GetType(node), Type::Unsigned32()))
        {
            Self::VisitBinop_1(
                this,
                node,
                UseInfo::TruncatingWord32(),
                machine_representation::kWord32,
                Type::Number(),
            );
            if Self::lower::<1>() {
                Self::DeferReplacement(this, node, SimplifiedLowering::Uint32Mod(lowering, node));
            }
            return;
        }
        if Type::Is(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::Signed32())
            && Type::Is(&Self::TypeOf(this, Node::InputAt(node, 1)), Type::Signed32())
            && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                || Type::Is(&NodeProperties::GetType(node), Type::Signed32()))
        {
            Self::VisitBinop_1(
                this,
                node,
                UseInfo::TruncatingWord32(),
                machine_representation::kWord32,
                Type::Number(),
            );
            if Self::lower::<1>() {
                Self::DeferReplacement(this, node, SimplifiedLowering::Int32Mod(lowering, node));
            }
            return;
        }
        // default case => Float64Mod
        // For the left hand side we just propagate the identify zeros
        // mode of the {truncation}; and for modulus the sign of the
        // right hand side doesn't matter anyways, so in particular there's
        // no observable difference between a 0 and a -0 then.
        let lhs_use = UseInfo::CheckedNumberOrOddballAsFloat64(truncation.identify_zeros(), FeedbackSource::new());
        let rhs_use = UseInfo::CheckedNumberOrOddballAsFloat64(kIdentifyZeros, FeedbackSource::new());
        Self::VisitBinop_1_UseInfo(this, node, lhs_use, rhs_use, machine_representation::kFloat64, Type::Number());
        if Self::lower::<1>() {
            Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
        }
    }

    #[inline]
    pub unsafe fn VisitCheckBounds_2(this: *mut Self, node: *mut Node, lowering: *mut SimplifiedLowering) {
        let p = CheckBoundsParametersOf(Node::op(node));
        let feedback = CheckParameters::feedback(CheckBoundsParameters::check_parameters(p));
        let index_type = Self::TypeOf(this, Node::InputAt(node, 0));
        let length_type = Self::TypeOf(this, Node::InputAt(node, 1));
        let allow_64_bit = base_op_and_T_T_da37f(CheckBoundsParameters::flags(p), check_bounds_flag::kAllow64BitBounds)
            .base_to_u8_const_a53a3()
            != 0;
        // Conversions, if requested and needed, will be handled by the
        // representation changer, not by the lower-level Checked*Bounds operators.
        let mut new_flags = <Flags<u8>>::without(
            &CheckBoundsParameters::flags(p),
            <Flags<u8>>::base_new_T_a7beb(check_bounds_flag::kConvertStringAndMinusZero),
        );
        if Type::Is(&raw const length_type, Type::Unsigned31()) {
            if Type::Is(&raw const index_type, Type::Integral32())
                || (Type::Is(&raw const index_type, Type::Integral32OrMinusZero())
                    && base_op_and_T_T_da37f(
                        CheckBoundsParameters::flags(p),
                        check_bounds_flag::kConvertStringAndMinusZero,
                    )
                    .base_to_u8_const_a53a3()
                        != 0)
            {
                // Map the values in the [-2^31,-1] range to the [2^31,2^32-1] range,
                // which will be considered out-of-bounds because the {length_type} is
                // limited to Unsigned31. This also converts -0 to 0.
                Self::VisitBinop_2(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<2>() {
                    if index_type.IsNone()
                        || length_type.IsNone()
                        || (Type::Min(&raw const index_type) >= 0.0
                            && Type::Max(&raw const index_type) < Type::Min(&raw const length_type))
                    {
                        // The bounds check is redundant if we already know that
                        // the index is within the bounds of [0.0, length[.
                        // TODO(neis): Move this into TypedOptimization?
                        if FlagValues::turbo_typer_hardening.to_bool() {
                            <Flags<u8>>::base_op_or_assign_T_c7051(
                                &raw mut new_flags,
                                check_bounds_flag::kAbortOnOutOfBounds,
                            );
                        } else {
                            Self::DeferReplacement(this, node, NodeProperties::GetValueInput(node, 0));
                            return;
                        }
                    }
                    Self::ChangeOp(
                        this,
                        node,
                        SimplifiedOperatorBuilder::CheckedUint32Bounds(Self::simplified(this), feedback, new_flags),
                    );
                }
            } else if base_op_and_T_T_da37f(
                CheckBoundsParameters::flags(p),
                check_bounds_flag::kConvertStringAndMinusZero,
            )
            .base_to_u8_const_a53a3()
                != 0
            {
                if MachineOperatorBuilder::Is64(MachineGraph::machine((*this).jsgraph_ as *const MachineGraph)) {
                    let index_use = UseInfo::CheckedTaggedAsArrayIndex(*feedback);
                    let bound_use: UseInfo =
                        if allow_64_bit { UseInfo::Word64(kDistinguishZeros) } else { UseInfo::TruncatingWord32() };
                    Self::VisitBinop_2_UseInfo(
                        this,
                        node,
                        index_use,
                        bound_use,
                        machine_representation::kWord64,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        if allow_64_bit {
                            Self::ChangeOp(
                                this,
                                node,
                                SimplifiedOperatorBuilder::CheckedUint64Bounds(
                                    Self::simplified(this),
                                    feedback,
                                    new_flags,
                                ),
                            );
                        } else {
                            let bound = Node::InputAt(node, 1);
                            let zero_extended = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                Self::graph(this),
                                MachineOperatorBuilder::ChangeUint32ToUint64(SimplifiedLowering::machine(lowering)),
                                bound,
                            );
                            Node::ReplaceInput(node, 1, zero_extended);
                            Self::ChangeOp(
                                this,
                                node,
                                SimplifiedOperatorBuilder::CheckedUint64Bounds(
                                    Self::simplified(this),
                                    feedback,
                                    new_flags,
                                ),
                            );
                        }
                    }
                } else {
                    Self::VisitBinop_2_UseInfo(
                        this,
                        node,
                        UseInfo::CheckedTaggedAsArrayIndex(*feedback),
                        UseInfo::Word(),
                        MachineType::PointerRepresentation(),
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::CheckedUint32Bounds(Self::simplified(this), feedback, new_flags),
                        );
                    }
                }
            } else {
                Self::VisitBinop_2_UseInfo(
                    this,
                    node,
                    UseInfo::CheckedSigned32AsWord32(kDistinguishZeros, *feedback),
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<2>() {
                    Self::ChangeOp(
                        this,
                        node,
                        SimplifiedOperatorBuilder::CheckedUint32Bounds(Self::simplified(this), feedback, new_flags),
                    );
                }
            }
        } else {
            rt::check!(
                Type::Is(&raw const length_type, (*(*this).type_cache_).kPositiveSafeInteger),
                V8_Fatal,
                c"length_type.Is(type_cache_->kPositiveSafeInteger)"
            );
            rt::check!(allow_64_bit, V8_Fatal, c"allow_64_bit");
            let zero_handling: IdentifyZeros = if base_op_and_T_T_da37f(
                CheckBoundsParameters::flags(p),
                check_bounds_flag::kConvertStringAndMinusZero,
            )
            .base_to_u8_const_a53a3()
                != 0
            {
                kIdentifyZeros
            } else {
                kDistinguishZeros
            };
            Self::VisitBinop_2_UseInfo(
                this,
                node,
                UseInfo::CheckedSigned64AsWord64(zero_handling, *feedback),
                UseInfo::Word64(kDistinguishZeros),
                machine_representation::kWord64,
                Type::Any(),
            );
            if Self::lower::<2>() {
                Self::ChangeOp(
                    this,
                    node,
                    SimplifiedOperatorBuilder::CheckedUint64Bounds(Self::simplified(this), feedback, new_flags),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn VisitCheckBounds_0(this: *mut Self, node: *mut Node, lowering: *mut SimplifiedLowering) {
        let p = CheckBoundsParametersOf(Node::op(node));
        let feedback = CheckParameters::feedback(CheckBoundsParameters::check_parameters(p));
        let index_type = Self::TypeOf(this, Node::InputAt(node, 0));
        let length_type = Self::TypeOf(this, Node::InputAt(node, 1));
        let allow_64_bit = base_op_and_T_T_da37f(CheckBoundsParameters::flags(p), check_bounds_flag::kAllow64BitBounds)
            .base_to_u8_const_a53a3()
            != 0;
        // Conversions, if requested and needed, will be handled by the
        // representation changer, not by the lower-level Checked*Bounds operators.
        let mut new_flags = <Flags<u8>>::without(
            &CheckBoundsParameters::flags(p),
            <Flags<u8>>::base_new_T_a7beb(check_bounds_flag::kConvertStringAndMinusZero),
        );
        if Type::Is(&raw const length_type, Type::Unsigned31()) {
            if Type::Is(&raw const index_type, Type::Integral32())
                || (Type::Is(&raw const index_type, Type::Integral32OrMinusZero())
                    && base_op_and_T_T_da37f(
                        CheckBoundsParameters::flags(p),
                        check_bounds_flag::kConvertStringAndMinusZero,
                    )
                    .base_to_u8_const_a53a3()
                        != 0)
            {
                // Map the values in the [-2^31,-1] range to the [2^31,2^32-1] range,
                // which will be considered out-of-bounds because the {length_type} is
                // limited to Unsigned31. This also converts -0 to 0.
                Self::VisitBinop_0(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<0>() {
                    if index_type.IsNone()
                        || length_type.IsNone()
                        || (Type::Min(&raw const index_type) >= 0.0
                            && Type::Max(&raw const index_type) < Type::Min(&raw const length_type))
                    {
                        // The bounds check is redundant if we already know that
                        // the index is within the bounds of [0.0, length[.
                        // TODO(neis): Move this into TypedOptimization?
                        if FlagValues::turbo_typer_hardening.to_bool() {
                            <Flags<u8>>::base_op_or_assign_T_c7051(
                                &raw mut new_flags,
                                check_bounds_flag::kAbortOnOutOfBounds,
                            );
                        } else {
                            Self::DeferReplacement(this, node, NodeProperties::GetValueInput(node, 0));
                            return;
                        }
                    }
                    Self::ChangeOp(
                        this,
                        node,
                        SimplifiedOperatorBuilder::CheckedUint32Bounds(Self::simplified(this), feedback, new_flags),
                    );
                }
            } else if base_op_and_T_T_da37f(
                CheckBoundsParameters::flags(p),
                check_bounds_flag::kConvertStringAndMinusZero,
            )
            .base_to_u8_const_a53a3()
                != 0
            {
                if MachineOperatorBuilder::Is64(MachineGraph::machine((*this).jsgraph_ as *const MachineGraph)) {
                    let index_use = UseInfo::CheckedTaggedAsArrayIndex(*feedback);
                    let bound_use: UseInfo =
                        if allow_64_bit { UseInfo::Word64(kDistinguishZeros) } else { UseInfo::TruncatingWord32() };
                    Self::VisitBinop_0_UseInfo(
                        this,
                        node,
                        index_use,
                        bound_use,
                        machine_representation::kWord64,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        if allow_64_bit {
                            Self::ChangeOp(
                                this,
                                node,
                                SimplifiedOperatorBuilder::CheckedUint64Bounds(
                                    Self::simplified(this),
                                    feedback,
                                    new_flags,
                                ),
                            );
                        } else {
                            let bound = Node::InputAt(node, 1);
                            let zero_extended = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                Self::graph(this),
                                MachineOperatorBuilder::ChangeUint32ToUint64(SimplifiedLowering::machine(lowering)),
                                bound,
                            );
                            Node::ReplaceInput(node, 1, zero_extended);
                            Self::ChangeOp(
                                this,
                                node,
                                SimplifiedOperatorBuilder::CheckedUint64Bounds(
                                    Self::simplified(this),
                                    feedback,
                                    new_flags,
                                ),
                            );
                        }
                    }
                } else {
                    Self::VisitBinop_0_UseInfo(
                        this,
                        node,
                        UseInfo::CheckedTaggedAsArrayIndex(*feedback),
                        UseInfo::Word(),
                        MachineType::PointerRepresentation(),
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::CheckedUint32Bounds(Self::simplified(this), feedback, new_flags),
                        );
                    }
                }
            } else {
                Self::VisitBinop_0_UseInfo(
                    this,
                    node,
                    UseInfo::CheckedSigned32AsWord32(kDistinguishZeros, *feedback),
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<0>() {
                    Self::ChangeOp(
                        this,
                        node,
                        SimplifiedOperatorBuilder::CheckedUint32Bounds(Self::simplified(this), feedback, new_flags),
                    );
                }
            }
        } else {
            rt::check!(
                Type::Is(&raw const length_type, (*(*this).type_cache_).kPositiveSafeInteger),
                V8_Fatal,
                c"length_type.Is(type_cache_->kPositiveSafeInteger)"
            );
            rt::check!(allow_64_bit, V8_Fatal, c"allow_64_bit");
            let zero_handling: IdentifyZeros = if base_op_and_T_T_da37f(
                CheckBoundsParameters::flags(p),
                check_bounds_flag::kConvertStringAndMinusZero,
            )
            .base_to_u8_const_a53a3()
                != 0
            {
                kIdentifyZeros
            } else {
                kDistinguishZeros
            };
            Self::VisitBinop_0_UseInfo(
                this,
                node,
                UseInfo::CheckedSigned64AsWord64(zero_handling, *feedback),
                UseInfo::Word64(kDistinguishZeros),
                machine_representation::kWord64,
                Type::Any(),
            );
            if Self::lower::<0>() {
                Self::ChangeOp(
                    this,
                    node,
                    SimplifiedOperatorBuilder::CheckedUint64Bounds(Self::simplified(this), feedback, new_flags),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn VisitCheckBounds_1(this: *mut Self, node: *mut Node, lowering: *mut SimplifiedLowering) {
        let p = CheckBoundsParametersOf(Node::op(node));
        let feedback = CheckParameters::feedback(CheckBoundsParameters::check_parameters(p));
        let index_type = Self::TypeOf(this, Node::InputAt(node, 0));
        let length_type = Self::TypeOf(this, Node::InputAt(node, 1));
        let allow_64_bit = base_op_and_T_T_da37f(CheckBoundsParameters::flags(p), check_bounds_flag::kAllow64BitBounds)
            .base_to_u8_const_a53a3()
            != 0;
        // Conversions, if requested and needed, will be handled by the
        // representation changer, not by the lower-level Checked*Bounds operators.
        let mut new_flags = <Flags<u8>>::without(
            &CheckBoundsParameters::flags(p),
            <Flags<u8>>::base_new_T_a7beb(check_bounds_flag::kConvertStringAndMinusZero),
        );
        if Type::Is(&raw const length_type, Type::Unsigned31()) {
            if Type::Is(&raw const index_type, Type::Integral32())
                || (Type::Is(&raw const index_type, Type::Integral32OrMinusZero())
                    && base_op_and_T_T_da37f(
                        CheckBoundsParameters::flags(p),
                        check_bounds_flag::kConvertStringAndMinusZero,
                    )
                    .base_to_u8_const_a53a3()
                        != 0)
            {
                // Map the values in the [-2^31,-1] range to the [2^31,2^32-1] range,
                // which will be considered out-of-bounds because the {length_type} is
                // limited to Unsigned31. This also converts -0 to 0.
                Self::VisitBinop_1(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<1>() {
                    if index_type.IsNone()
                        || length_type.IsNone()
                        || (Type::Min(&raw const index_type) >= 0.0
                            && Type::Max(&raw const index_type) < Type::Min(&raw const length_type))
                    {
                        // The bounds check is redundant if we already know that
                        // the index is within the bounds of [0.0, length[.
                        // TODO(neis): Move this into TypedOptimization?
                        if FlagValues::turbo_typer_hardening.to_bool() {
                            <Flags<u8>>::base_op_or_assign_T_c7051(
                                &raw mut new_flags,
                                check_bounds_flag::kAbortOnOutOfBounds,
                            );
                        } else {
                            Self::DeferReplacement(this, node, NodeProperties::GetValueInput(node, 0));
                            return;
                        }
                    }
                    Self::ChangeOp(
                        this,
                        node,
                        SimplifiedOperatorBuilder::CheckedUint32Bounds(Self::simplified(this), feedback, new_flags),
                    );
                }
            } else if base_op_and_T_T_da37f(
                CheckBoundsParameters::flags(p),
                check_bounds_flag::kConvertStringAndMinusZero,
            )
            .base_to_u8_const_a53a3()
                != 0
            {
                if MachineOperatorBuilder::Is64(MachineGraph::machine((*this).jsgraph_ as *const MachineGraph)) {
                    let index_use = UseInfo::CheckedTaggedAsArrayIndex(*feedback);
                    let bound_use: UseInfo =
                        if allow_64_bit { UseInfo::Word64(kDistinguishZeros) } else { UseInfo::TruncatingWord32() };
                    Self::VisitBinop_1_UseInfo(
                        this,
                        node,
                        index_use,
                        bound_use,
                        machine_representation::kWord64,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        if allow_64_bit {
                            Self::ChangeOp(
                                this,
                                node,
                                SimplifiedOperatorBuilder::CheckedUint64Bounds(
                                    Self::simplified(this),
                                    feedback,
                                    new_flags,
                                ),
                            );
                        } else {
                            let bound = Node::InputAt(node, 1);
                            let zero_extended = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                                Self::graph(this),
                                MachineOperatorBuilder::ChangeUint32ToUint64(SimplifiedLowering::machine(lowering)),
                                bound,
                            );
                            Node::ReplaceInput(node, 1, zero_extended);
                            Self::ChangeOp(
                                this,
                                node,
                                SimplifiedOperatorBuilder::CheckedUint64Bounds(
                                    Self::simplified(this),
                                    feedback,
                                    new_flags,
                                ),
                            );
                        }
                    }
                } else {
                    Self::VisitBinop_1_UseInfo(
                        this,
                        node,
                        UseInfo::CheckedTaggedAsArrayIndex(*feedback),
                        UseInfo::Word(),
                        MachineType::PointerRepresentation(),
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::CheckedUint32Bounds(Self::simplified(this), feedback, new_flags),
                        );
                    }
                }
            } else {
                Self::VisitBinop_1_UseInfo(
                    this,
                    node,
                    UseInfo::CheckedSigned32AsWord32(kDistinguishZeros, *feedback),
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<1>() {
                    Self::ChangeOp(
                        this,
                        node,
                        SimplifiedOperatorBuilder::CheckedUint32Bounds(Self::simplified(this), feedback, new_flags),
                    );
                }
            }
        } else {
            rt::check!(
                Type::Is(&raw const length_type, (*(*this).type_cache_).kPositiveSafeInteger),
                V8_Fatal,
                c"length_type.Is(type_cache_->kPositiveSafeInteger)"
            );
            rt::check!(allow_64_bit, V8_Fatal, c"allow_64_bit");
            let zero_handling: IdentifyZeros = if base_op_and_T_T_da37f(
                CheckBoundsParameters::flags(p),
                check_bounds_flag::kConvertStringAndMinusZero,
            )
            .base_to_u8_const_a53a3()
                != 0
            {
                kIdentifyZeros
            } else {
                kDistinguishZeros
            };
            Self::VisitBinop_1_UseInfo(
                this,
                node,
                UseInfo::CheckedSigned64AsWord64(zero_handling, *feedback),
                UseInfo::Word64(kDistinguishZeros),
                machine_representation::kWord64,
                Type::Any(),
            );
            if Self::lower::<1>() {
                Self::ChangeOp(
                    this,
                    node,
                    SimplifiedOperatorBuilder::CheckedUint64Bounds(Self::simplified(this), feedback, new_flags),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn UseInfoForFastApiCallArgument(
        this: *mut Self,
        type_: CTypeInfo,
        repr: CFunctionInfo_Int64Representation,
        feedback: *const FeedbackSource,
    ) -> UseInfo {
        let flags = type_.GetFlags();
        if (flags & c_type_info_flags::kEnforceRangeBit) != 0 || (flags & c_type_info_flags::kClampBit) != 0 {
            // If the parameter is marked as `kEnforceRange` or `kClampBit`, then
            // special type conversion gets added explicitly to the generated
            // code. Therefore it is sufficient here to only require here that the
            // value is a Float64, even though the C++ signature actually asks for
            // an `int32_t`.
            return UseInfo::CheckedNumberAsFloat64(kIdentifyZeros, *feedback);
        }
        match type_.GetType() {
            c_type_info_type::kVoid | c_type_info_type::kUint8 => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            c_type_info_type::kBool => return UseInfo::Bool(),
            c_type_info_type::kInt32 | c_type_info_type::kUint32 => return UseInfo::CheckedNumberAsWord32(*feedback),
            // TODO(mslekova): We deopt for unsafe integers, but ultimately we
            // want to make this less restrictive in order to stay on the fast
            // path.
            c_type_info_type::kInt64 => {
                if repr == c_function_info_int64_representation::kBigInt {
                    return UseInfo::CheckedBigIntTruncatingWord64(*feedback);
                } else if repr == c_function_info_int64_representation::kNumber {
                    return UseInfo::CheckedSigned64AsWord64(kIdentifyZeros, *feedback);
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            c_type_info_type::kUint64 => {
                if repr == c_function_info_int64_representation::kBigInt {
                    return UseInfo::CheckedBigIntTruncatingWord64(*feedback);
                } else if repr == c_function_info_int64_representation::kNumber {
                    return UseInfo::CheckedUnsigned64AsWord64(kIdentifyZeros, *feedback);
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
            c_type_info_type::kAny => return UseInfo::CheckedSigned64AsWord64(kIdentifyZeros, *feedback),
            c_type_info_type::kFloat32 | c_type_info_type::kFloat64 => {
                return UseInfo::CheckedNumberAsFloat64(kDistinguishZeros, *feedback);
            }
            c_type_info_type::kPointer
            | c_type_info_type::kV8Value
            | c_type_info_type::kSeqOneByteString
            | c_type_info_type::kApiObject => return UseInfo::AnyTagged(),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn VisitFastApiCall_2(this: *mut Self, node: *mut Node, lowering: *mut SimplifiedLowering) {
        let op_params = FastApiCallParametersOf(Node::op(node));
        // We only consider the first function signature here. In case of function
        // overloads, we only support the case of two functions that differ for one
        // argument, which must be a JSArray in one function and a TypedArray in the
        // other function, and both JSArrays and TypedArrays have the same UseInfo
        // UseInfo::AnyTagged(). All the other argument types must match.
        let c_signature = FastApiCallParameters::c_function(op_params).signature;
        let c_arg_count = (*c_signature).ArgumentCount() as i32;
        let call_descriptor = FastApiCallParameters::descriptor(op_params);
        // Arguments for CallApiCallbackOptimizedXXX builtin (including context)
        // plus JS arguments (including receiver).
        let slow_arg_count = CallDescriptor::ParameterCount(call_descriptor) as i32;
        let value_input_count = Operator::ValueInputCount(Node::op(node));
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(FastApiCallNode::ArityForArgc(c_arg_count, slow_arg_count), value_input_count);
        rt::check!(_cmp, V8_Fatal, c"FastApiCallNode::ArityForArgc(c_arg_count, slow_arg_count) == value_input_count");
        FastApiCallNode::new(node);
        // Propagate representation information from TypeInfo.
        let mut cursor: i32 = 0;
        for i in 0..c_arg_count {
            let use_info = Self::UseInfoForFastApiCallArgument(
                this,
                *CFunctionInfo::ArgumentInfo(c_signature, i as u32),
                (*c_signature).GetInt64Representation(),
                FastApiCallParameters::feedback(op_params),
            );
            Self::ProcessInput_2(this, node, cursor, use_info);
            cursor = cursor.wrapping_add(1);
        }
        // Callback data for fast call.
        Self::ProcessInput_2(this, node, cursor, UseInfo::AnyTagged());
        cursor = cursor.wrapping_add(1);
        // The call code for the slow call.
        Self::ProcessInput_2(this, node, cursor, UseInfo::AnyTagged());
        cursor = cursor.wrapping_add(1);
        // For the slow builtin parameters (indexes [1, ..., params]), propagate
        // representation information from call descriptor.
        let mut i: i32 = 1;
        while i <= slow_arg_count {
            Self::ProcessInput_2(
                this,
                node,
                cursor,
                TruncatingUseInfoFromRepresentation(
                    CallDescriptor::GetInputType(call_descriptor, i as usize).representation(),
                    &Type::Any(),
                ),
            );
            cursor = cursor.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        // Visit frame state input as tagged.
        Self::ProcessInput_2(this, node, cursor, UseInfo::AnyTagged());
        cursor = cursor.wrapping_add(1);
        // Effect and Control.
        let return_type = *CFunctionInfo::ReturnInfo(FastApiCallParameters::c_function(op_params).signature);
        match return_type.GetType() {
            c_type_info_type::kBool => {
                Self::SetOutput_2(this, node, machine_representation::kBit, Type::Any());
            }
            c_type_info_type::kFloat32 => {
                Self::SetOutput_2(this, node, machine_representation::kFloat32, Type::Any());
            }
            c_type_info_type::kFloat64 => {
                Self::SetOutput_2(this, node, machine_representation::kFloat64, Type::Any());
            }
            c_type_info_type::kInt32 => {
                Self::SetOutput_2(this, node, machine_representation::kWord32, Type::Any());
            }
            c_type_info_type::kInt64 | c_type_info_type::kUint64 => {
                if (*c_signature).GetInt64Representation() == c_function_info_int64_representation::kBigInt {
                    Self::SetOutput_2(this, node, machine_representation::kWord64, Type::Any());
                    return;
                }
                Self::SetOutput_2(this, node, machine_representation::kFloat64, Type::Any());
            }
            c_type_info_type::kSeqOneByteString => {
                Self::SetOutput_2(this, node, machine_representation::kTagged, Type::Any());
            }
            c_type_info_type::kUint32 => {
                Self::SetOutput_2(this, node, machine_representation::kWord32, Type::Any());
            }
            c_type_info_type::kUint8 => {
                Self::SetOutput_2(this, node, machine_representation::kWord8, Type::Any());
            }
            c_type_info_type::kAny => {
                // This type is only supposed to be used for parameters, not returns.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            c_type_info_type::kPointer
            | c_type_info_type::kApiObject
            | c_type_info_type::kV8Value
            | c_type_info_type::kVoid => {
                Self::SetOutput_2(this, node, machine_representation::kTagged, Type::Any());
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn VisitFastApiCall_0(this: *mut Self, node: *mut Node, lowering: *mut SimplifiedLowering) {
        let op_params = FastApiCallParametersOf(Node::op(node));
        // We only consider the first function signature here. In case of function
        // overloads, we only support the case of two functions that differ for one
        // argument, which must be a JSArray in one function and a TypedArray in the
        // other function, and both JSArrays and TypedArrays have the same UseInfo
        // UseInfo::AnyTagged(). All the other argument types must match.
        let c_signature = FastApiCallParameters::c_function(op_params).signature;
        let c_arg_count = (*c_signature).ArgumentCount() as i32;
        let call_descriptor = FastApiCallParameters::descriptor(op_params);
        // Arguments for CallApiCallbackOptimizedXXX builtin (including context)
        // plus JS arguments (including receiver).
        let slow_arg_count = CallDescriptor::ParameterCount(call_descriptor) as i32;
        let value_input_count = Operator::ValueInputCount(Node::op(node));
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(FastApiCallNode::ArityForArgc(c_arg_count, slow_arg_count), value_input_count);
        rt::check!(_cmp, V8_Fatal, c"FastApiCallNode::ArityForArgc(c_arg_count, slow_arg_count) == value_input_count");
        FastApiCallNode::new(node);
        // Propagate representation information from TypeInfo.
        let mut cursor: i32 = 0;
        for i in 0..c_arg_count {
            let use_info = Self::UseInfoForFastApiCallArgument(
                this,
                *CFunctionInfo::ArgumentInfo(c_signature, i as u32),
                (*c_signature).GetInt64Representation(),
                FastApiCallParameters::feedback(op_params),
            );
            Self::ProcessInput_0(this, node, cursor, use_info);
            cursor = cursor.wrapping_add(1);
        }
        // Callback data for fast call.
        Self::ProcessInput_0(this, node, cursor, UseInfo::AnyTagged());
        cursor = cursor.wrapping_add(1);
        // The call code for the slow call.
        Self::ProcessInput_0(this, node, cursor, UseInfo::AnyTagged());
        cursor = cursor.wrapping_add(1);
        // For the slow builtin parameters (indexes [1, ..., params]), propagate
        // representation information from call descriptor.
        let mut i: i32 = 1;
        while i <= slow_arg_count {
            Self::ProcessInput_0(
                this,
                node,
                cursor,
                TruncatingUseInfoFromRepresentation(
                    CallDescriptor::GetInputType(call_descriptor, i as usize).representation(),
                    &Type::Any(),
                ),
            );
            cursor = cursor.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        // Visit frame state input as tagged.
        Self::ProcessInput_0(this, node, cursor, UseInfo::AnyTagged());
        cursor = cursor.wrapping_add(1);
        // Effect and Control.
        Self::ProcessRemainingInputs_0(this, node, value_input_count);
        let return_type = *CFunctionInfo::ReturnInfo(FastApiCallParameters::c_function(op_params).signature);
        match return_type.GetType() {
            c_type_info_type::kBool => {
                Self::SetOutput_0(this, node, machine_representation::kBit, Type::Any());
            }
            c_type_info_type::kFloat32 => {
                Self::SetOutput_0(this, node, machine_representation::kFloat32, Type::Any());
            }
            c_type_info_type::kFloat64 => {
                Self::SetOutput_0(this, node, machine_representation::kFloat64, Type::Any());
            }
            c_type_info_type::kInt32 => {
                Self::SetOutput_0(this, node, machine_representation::kWord32, Type::Any());
            }
            c_type_info_type::kInt64 | c_type_info_type::kUint64 => {
                if (*c_signature).GetInt64Representation() == c_function_info_int64_representation::kBigInt {
                    Self::SetOutput_0(this, node, machine_representation::kWord64, Type::Any());
                    return;
                }
                Self::SetOutput_0(this, node, machine_representation::kFloat64, Type::Any());
            }
            c_type_info_type::kSeqOneByteString => {
                Self::SetOutput_0(this, node, machine_representation::kTagged, Type::Any());
            }
            c_type_info_type::kUint32 => {
                Self::SetOutput_0(this, node, machine_representation::kWord32, Type::Any());
            }
            c_type_info_type::kUint8 => {
                Self::SetOutput_0(this, node, machine_representation::kWord8, Type::Any());
            }
            c_type_info_type::kAny => {
                // This type is only supposed to be used for parameters, not returns.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            c_type_info_type::kPointer
            | c_type_info_type::kApiObject
            | c_type_info_type::kV8Value
            | c_type_info_type::kVoid => {
                Self::SetOutput_0(this, node, machine_representation::kTagged, Type::Any());
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn VisitFastApiCall_1(this: *mut Self, node: *mut Node, lowering: *mut SimplifiedLowering) {
        let op_params = FastApiCallParametersOf(Node::op(node));
        // We only consider the first function signature here. In case of function
        // overloads, we only support the case of two functions that differ for one
        // argument, which must be a JSArray in one function and a TypedArray in the
        // other function, and both JSArrays and TypedArrays have the same UseInfo
        // UseInfo::AnyTagged(). All the other argument types must match.
        let c_signature = FastApiCallParameters::c_function(op_params).signature;
        let c_arg_count = (*c_signature).ArgumentCount() as i32;
        let call_descriptor = FastApiCallParameters::descriptor(op_params);
        // Arguments for CallApiCallbackOptimizedXXX builtin (including context)
        // plus JS arguments (including receiver).
        let slow_arg_count = CallDescriptor::ParameterCount(call_descriptor) as i32;
        let value_input_count = Operator::ValueInputCount(Node::op(node));
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(FastApiCallNode::ArityForArgc(c_arg_count, slow_arg_count), value_input_count);
        rt::check!(_cmp, V8_Fatal, c"FastApiCallNode::ArityForArgc(c_arg_count, slow_arg_count) == value_input_count");
        FastApiCallNode::new(node);
        // Propagate representation information from TypeInfo.
        let mut cursor: i32 = 0;
        for i in 0..c_arg_count {
            let use_info = Self::UseInfoForFastApiCallArgument(
                this,
                *CFunctionInfo::ArgumentInfo(c_signature, i as u32),
                (*c_signature).GetInt64Representation(),
                FastApiCallParameters::feedback(op_params),
            );
            Self::ProcessInput_1(this, node, cursor, use_info);
            cursor = cursor.wrapping_add(1);
        }
        // Callback data for fast call.
        Self::ProcessInput_1(this, node, cursor, UseInfo::AnyTagged());
        cursor = cursor.wrapping_add(1);
        // The call code for the slow call.
        Self::ProcessInput_1(this, node, cursor, UseInfo::AnyTagged());
        cursor = cursor.wrapping_add(1);
        // For the slow builtin parameters (indexes [1, ..., params]), propagate
        // representation information from call descriptor.
        let mut i: i32 = 1;
        while i <= slow_arg_count {
            Self::ProcessInput_1(
                this,
                node,
                cursor,
                TruncatingUseInfoFromRepresentation(
                    CallDescriptor::GetInputType(call_descriptor, i as usize).representation(),
                    &Type::Any(),
                ),
            );
            cursor = cursor.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        // Visit frame state input as tagged.
        Self::ProcessInput_1(this, node, cursor, UseInfo::AnyTagged());
        cursor = cursor.wrapping_add(1);
        // Effect and Control.
        let return_type = *CFunctionInfo::ReturnInfo(FastApiCallParameters::c_function(op_params).signature);
        match return_type.GetType() {
            c_type_info_type::kBool => {
                Self::SetOutput_1(this, node, machine_representation::kBit, Type::Any());
            }
            c_type_info_type::kFloat32 => {
                Self::SetOutput_1(this, node, machine_representation::kFloat32, Type::Any());
            }
            c_type_info_type::kFloat64 => {
                Self::SetOutput_1(this, node, machine_representation::kFloat64, Type::Any());
            }
            c_type_info_type::kInt32 => {
                Self::SetOutput_1(this, node, machine_representation::kWord32, Type::Any());
            }
            c_type_info_type::kInt64 | c_type_info_type::kUint64 => {
                if (*c_signature).GetInt64Representation() == c_function_info_int64_representation::kBigInt {
                    Self::SetOutput_1(this, node, machine_representation::kWord64, Type::Any());
                    return;
                }
                Self::SetOutput_1(this, node, machine_representation::kFloat64, Type::Any());
            }
            c_type_info_type::kSeqOneByteString => {
                Self::SetOutput_1(this, node, machine_representation::kTagged, Type::Any());
            }
            c_type_info_type::kUint32 => {
                Self::SetOutput_1(this, node, machine_representation::kWord32, Type::Any());
            }
            c_type_info_type::kUint8 => {
                Self::SetOutput_1(this, node, machine_representation::kWord8, Type::Any());
            }
            c_type_info_type::kAny => {
                // This type is only supposed to be used for parameters, not returns.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            c_type_info_type::kPointer
            | c_type_info_type::kApiObject
            | c_type_info_type::kV8Value
            | c_type_info_type::kVoid => {
                Self::SetOutput_1(this, node, machine_representation::kTagged, Type::Any());
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn TryOptimizeBigInt64Shift_2(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) -> bool {
        if !truncation.IsUsedAsWord64() {
            return false;
        }
        let input_type = Self::GetUpperBound(this, Node::InputAt(node, 0));
        let shift_amount_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
        if !shift_amount_type.IsHeapConstant() {
            return false;
        }
        let ref_ = HeapConstantType::Ref(Type::AsHeapConstant(&raw const shift_amount_type));
        if !ObjectRef::IsBigInt(&raw const ref_.base) {
            return false;
        }
        let bigint = ObjectRef::AsBigInt(&raw const ref_.base);
        let mut lossless = false;
        let mut shift_amount = BigIntRef::AsInt64(&raw const bigint, &raw mut lossless);
        // We bail out if we cannot represent the shift amount correctly.
        if !lossless {
            return false;
        }
        // Canonicalize {shift_amount}.
        let mut is_shift_left = Node::opcode(node) == IrOpcode::kSpeculativeBigIntShiftLeft;
        if shift_amount < 0 {
            // A shift amount of abs(std::numeric_limits<int64_t>::min()) is not
            // representable.
            if shift_amount == isize::MIN {
                return false;
            }
            is_shift_left = !is_shift_left;
            shift_amount = shift_amount.wrapping_neg();
        }
        // If the operation is a *real* left shift, propagate truncation.
        // If it is a *real* right shift, the output representation is
        // word64 only if we know the input type is BigInt64.
        // Otherwise, fall through to using BigIntOperationHint.
        if is_shift_left {
            Self::VisitBinop_2_UseInfo(
                this,
                node,
                UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                UseInfo::Any(),
                machine_representation::kWord64,
                Type::Any(),
            );
            if Self::lower::<2>() {
                if shift_amount > 63 {
                    Self::DeferReplacement(
                        this,
                        node,
                        MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, 0),
                    );
                } else if shift_amount == 0 {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                } else {
                    Self::ReplaceWithPureNode(
                        this,
                        node,
                        TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            MachineOperatorBuilder::Word64Shl(SimplifiedLowering::machine(lowering)),
                            Node::InputAt(node, 0),
                            MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, shift_amount),
                        ),
                    );
                }
            }
            return true;
        } else if Type::Is(&raw const input_type, Type::SignedBigInt64()) {
            Self::VisitBinop_2_UseInfo(
                this,
                node,
                UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                UseInfo::Any(),
                machine_representation::kWord64,
                Type::Any(),
            );
            if Self::lower::<2>() {
                if shift_amount > 63 {
                    Self::ReplaceWithPureNode(
                        this,
                        node,
                        TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            MachineOperatorBuilder::Word64Sar(SimplifiedLowering::machine(lowering)),
                            Node::InputAt(node, 0),
                            MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, 63),
                        ),
                    );
                } else if shift_amount == 0 {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                } else {
                    Self::ReplaceWithPureNode(
                        this,
                        node,
                        TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            MachineOperatorBuilder::Word64Sar(SimplifiedLowering::machine(lowering)),
                            Node::InputAt(node, 0),
                            MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, shift_amount),
                        ),
                    );
                }
            }
            return true;
        } else if Type::Is(&raw const input_type, Type::UnsignedBigInt64()) {
            Self::VisitBinop_2_UseInfo(
                this,
                node,
                UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                UseInfo::Any(),
                machine_representation::kWord64,
                Type::Any(),
            );
            if Self::lower::<2>() {
                if shift_amount > 63 {
                    Self::DeferReplacement(
                        this,
                        node,
                        MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, 0),
                    );
                } else if shift_amount == 0 {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                } else {
                    Self::ReplaceWithPureNode(
                        this,
                        node,
                        TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            MachineOperatorBuilder::Word64Shr(SimplifiedLowering::machine(lowering)),
                            Node::InputAt(node, 0),
                            MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, shift_amount),
                        ),
                    );
                }
            }
            return true;
        }
        // None of the cases we can optimize here.
        false
    }

    #[inline]
    pub unsafe fn TryOptimizeBigInt64Shift_0(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) -> bool {
        if !truncation.IsUsedAsWord64() {
            return false;
        }
        let input_type = Self::GetUpperBound(this, Node::InputAt(node, 0));
        let shift_amount_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
        if !shift_amount_type.IsHeapConstant() {
            return false;
        }
        let ref_ = HeapConstantType::Ref(Type::AsHeapConstant(&raw const shift_amount_type));
        if !ObjectRef::IsBigInt(&raw const ref_.base) {
            return false;
        }
        let bigint = ObjectRef::AsBigInt(&raw const ref_.base);
        let mut lossless = false;
        let mut shift_amount = BigIntRef::AsInt64(&raw const bigint, &raw mut lossless);
        // We bail out if we cannot represent the shift amount correctly.
        if !lossless {
            return false;
        }
        // Canonicalize {shift_amount}.
        let mut is_shift_left = Node::opcode(node) == IrOpcode::kSpeculativeBigIntShiftLeft;
        if shift_amount < 0 {
            // A shift amount of abs(std::numeric_limits<int64_t>::min()) is not
            // representable.
            if shift_amount == isize::MIN {
                return false;
            }
            is_shift_left = !is_shift_left;
            shift_amount = shift_amount.wrapping_neg();
        }
        // If the operation is a *real* left shift, propagate truncation.
        // If it is a *real* right shift, the output representation is
        // word64 only if we know the input type is BigInt64.
        // Otherwise, fall through to using BigIntOperationHint.
        if is_shift_left {
            Self::VisitBinop_0_UseInfo(
                this,
                node,
                UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                UseInfo::Any(),
                machine_representation::kWord64,
                Type::Any(),
            );
            if Self::lower::<0>() {
                if shift_amount > 63 {
                    Self::DeferReplacement(
                        this,
                        node,
                        MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, 0),
                    );
                } else if shift_amount == 0 {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                } else {
                    Self::ReplaceWithPureNode(
                        this,
                        node,
                        TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            MachineOperatorBuilder::Word64Shl(SimplifiedLowering::machine(lowering)),
                            Node::InputAt(node, 0),
                            MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, shift_amount),
                        ),
                    );
                }
            }
            return true;
        } else if Type::Is(&raw const input_type, Type::SignedBigInt64()) {
            Self::VisitBinop_0_UseInfo(
                this,
                node,
                UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                UseInfo::Any(),
                machine_representation::kWord64,
                Type::Any(),
            );
            if Self::lower::<0>() {
                if shift_amount > 63 {
                    Self::ReplaceWithPureNode(
                        this,
                        node,
                        TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            MachineOperatorBuilder::Word64Sar(SimplifiedLowering::machine(lowering)),
                            Node::InputAt(node, 0),
                            MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, 63),
                        ),
                    );
                } else if shift_amount == 0 {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                } else {
                    Self::ReplaceWithPureNode(
                        this,
                        node,
                        TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            MachineOperatorBuilder::Word64Sar(SimplifiedLowering::machine(lowering)),
                            Node::InputAt(node, 0),
                            MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, shift_amount),
                        ),
                    );
                }
            }
            return true;
        } else if Type::Is(&raw const input_type, Type::UnsignedBigInt64()) {
            Self::VisitBinop_0_UseInfo(
                this,
                node,
                UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                UseInfo::Any(),
                machine_representation::kWord64,
                Type::Any(),
            );
            if Self::lower::<0>() {
                if shift_amount > 63 {
                    Self::DeferReplacement(
                        this,
                        node,
                        MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, 0),
                    );
                } else if shift_amount == 0 {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                } else {
                    Self::ReplaceWithPureNode(
                        this,
                        node,
                        TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            MachineOperatorBuilder::Word64Shr(SimplifiedLowering::machine(lowering)),
                            Node::InputAt(node, 0),
                            MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, shift_amount),
                        ),
                    );
                }
            }
            return true;
        }
        // None of the cases we can optimize here.
        false
    }

    #[inline]
    pub unsafe fn TryOptimizeBigInt64Shift_1(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) -> bool {
        if !truncation.IsUsedAsWord64() {
            return false;
        }
        let input_type = Self::GetUpperBound(this, Node::InputAt(node, 0));
        let shift_amount_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
        if !shift_amount_type.IsHeapConstant() {
            return false;
        }
        let ref_ = HeapConstantType::Ref(Type::AsHeapConstant(&raw const shift_amount_type));
        if !ObjectRef::IsBigInt(&raw const ref_.base) {
            return false;
        }
        let bigint = ObjectRef::AsBigInt(&raw const ref_.base);
        let mut lossless = false;
        let mut shift_amount = BigIntRef::AsInt64(&raw const bigint, &raw mut lossless);
        // We bail out if we cannot represent the shift amount correctly.
        if !lossless {
            return false;
        }
        // Canonicalize {shift_amount}.
        let mut is_shift_left = Node::opcode(node) == IrOpcode::kSpeculativeBigIntShiftLeft;
        if shift_amount < 0 {
            // A shift amount of abs(std::numeric_limits<int64_t>::min()) is not
            // representable.
            if shift_amount == isize::MIN {
                return false;
            }
            is_shift_left = !is_shift_left;
            shift_amount = shift_amount.wrapping_neg();
        }
        // If the operation is a *real* left shift, propagate truncation.
        // If it is a *real* right shift, the output representation is
        // word64 only if we know the input type is BigInt64.
        // Otherwise, fall through to using BigIntOperationHint.
        if is_shift_left {
            Self::VisitBinop_1_UseInfo(
                this,
                node,
                UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                UseInfo::Any(),
                machine_representation::kWord64,
                Type::Any(),
            );
            if Self::lower::<1>() {
                if shift_amount > 63 {
                    Self::DeferReplacement(
                        this,
                        node,
                        MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, 0),
                    );
                } else if shift_amount == 0 {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                } else {
                    Self::ReplaceWithPureNode(
                        this,
                        node,
                        TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            MachineOperatorBuilder::Word64Shl(SimplifiedLowering::machine(lowering)),
                            Node::InputAt(node, 0),
                            MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, shift_amount),
                        ),
                    );
                }
            }
            return true;
        } else if Type::Is(&raw const input_type, Type::SignedBigInt64()) {
            Self::VisitBinop_1_UseInfo(
                this,
                node,
                UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                UseInfo::Any(),
                machine_representation::kWord64,
                Type::Any(),
            );
            if Self::lower::<1>() {
                if shift_amount > 63 {
                    Self::ReplaceWithPureNode(
                        this,
                        node,
                        TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            MachineOperatorBuilder::Word64Sar(SimplifiedLowering::machine(lowering)),
                            Node::InputAt(node, 0),
                            MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, 63),
                        ),
                    );
                } else if shift_amount == 0 {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                } else {
                    Self::ReplaceWithPureNode(
                        this,
                        node,
                        TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            MachineOperatorBuilder::Word64Sar(SimplifiedLowering::machine(lowering)),
                            Node::InputAt(node, 0),
                            MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, shift_amount),
                        ),
                    );
                }
            }
            return true;
        } else if Type::Is(&raw const input_type, Type::UnsignedBigInt64()) {
            Self::VisitBinop_1_UseInfo(
                this,
                node,
                UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                UseInfo::Any(),
                machine_representation::kWord64,
                Type::Any(),
            );
            if Self::lower::<1>() {
                if shift_amount > 63 {
                    Self::DeferReplacement(
                        this,
                        node,
                        MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, 0),
                    );
                } else if shift_amount == 0 {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                } else {
                    Self::ReplaceWithPureNode(
                        this,
                        node,
                        TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            MachineOperatorBuilder::Word64Shr(SimplifiedLowering::machine(lowering)),
                            Node::InputAt(node, 0),
                            MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, shift_amount),
                        ),
                    );
                }
            }
            return true;
        }
        // None of the cases we can optimize here.
        false
    }

    #[inline]
    pub unsafe fn MachineTypeForWasmReturnType(type_: CanonicalValueType) -> MachineType {
        match type_.base.kind() {
            kI32 => MachineType::Int32(),
            kI64 => MachineType::Int64(),
            kF32 => MachineType::Float32(),
            kF64 => MachineType::Float64(),
            kRef | kRefNull => MachineType::AnyTagged(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn UseInfoForJSWasmCallArgument(
        this: *mut Self,
        input: *mut Node,
        type_: CanonicalValueType,
        feedback: *const FeedbackSource,
    ) -> UseInfo {
        // If the input type is a Number or Oddball, we can directly convert the
        // input into the Wasm native type of the argument. If not, we return
        // UseInfo::AnyTagged to signal that WasmWrapperGraphBuilder will need to
        // add Nodes to perform the conversion (in WasmWrapperGraphBuilder::FromJS).
        match type_.base.kind() {
            kI32 => UseInfo::CheckedNumberOrOddballAsWord32(*feedback),
            kI64 => UseInfo::CheckedBigIntTruncatingWord64(*feedback),
            kF32 | kF64 => {
                // For Float32, TruncateFloat64ToFloat32 will be inserted later in
                // WasmWrapperGraphBuilder::BuildJSToWasmWrapper.
                UseInfo::CheckedNumberOrOddballAsFloat64(kDistinguishZeros, *feedback)
            }
            kRef | kRefNull => UseInfo::AnyTagged(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn VisitJSWasmCall_2(this: *mut Self, node: *mut Node, lowering: *mut SimplifiedLowering) {
        let n = JSWasmCallNode::new(node);
        let params = JSWasmCallNode::Parameters(&raw const n);
        let wasm_module = NativeModule::module(JSWasmCallParameters::native_module(params));
        let wasm_signature = TypeCanonicalizer::LookupFunctionSignature(
            GetTypeCanonicalizer(),
            WasmModule::canonical_sig_id(
                wasm_module,
                (*vector_WasmFunction::op_index_const(
                    &raw const (*wasm_module).functions,
                    JSWasmCallParameters::function_index(params) as usize,
                ))
                .sig_index,
            ),
        );
        let wasm_arg_count =
            Signature::<CanonicalValueType>::parameter_count(wasm_signature as *const Signature<CanonicalValueType>)
                as i32;
        // Visit JSFunction and Receiver nodes.
        Self::ProcessInput_2(this, node, JSWasmCallNode::TargetIndex(), UseInfo::Any());
        Self::ProcessInput_2(this, node, JSWasmCallNode::ReceiverIndex(), UseInfo::Any());
        // Propagate representation information from TypeInfo.
        for i in 0..wasm_arg_count {
            let input = JSCallOrConstructNode::Argument(&raw const n.base, i);
            let use_info = Self::UseInfoForJSWasmCallArgument(
                this,
                input.to_Node_ptr(),
                Signature::<CanonicalValueType>::GetParam(
                    wasm_signature as *const Signature<CanonicalValueType>,
                    i as usize,
                ),
                JSWasmCallParameters::feedback(params),
            );
            Self::ProcessInput_2(this, node, JSCallOrConstructNode::ArgumentIndex(i), use_info);
        }
        // Visit value, context and frame state inputs as tagged.
        let first_effect_index = NodeProperties::FirstEffectIndex(node);
        let mut i = JSCallOrConstructNode::FirstArgumentIndex().wrapping_add(wasm_arg_count);
        while i < first_effect_index {
            Self::ProcessInput_2(this, node, i, UseInfo::AnyTagged());
            i += 1;
        }
        // Effect and Control.
        Self::ProcessRemainingInputs(this, node, NodeProperties::FirstEffectIndex(node));
        if Signature::<CanonicalValueType>::return_count(wasm_signature as *const Signature<CanonicalValueType>) == 1 {
            let return_type =
                Signature::<CanonicalValueType>::GetReturn(wasm_signature as *const Signature<CanonicalValueType>, 0);
            let machine_type = Self::MachineTypeForWasmReturnType(return_type);
            Self::SetOutput_2(
                this,
                node,
                machine_type.representation(),
                JSWasmCallNode::TypeForWasmReturnKind(return_type.base.kind()),
            );
        } else {
            Self::SetOutput_2(this, node, machine_representation::kTagged, Type::Any());
        }
        // The actual lowering of JSWasmCall nodes happens later, in the subsequent
        // "wasm-inlining" phase.
    }

    #[inline]
    pub unsafe fn VisitJSWasmCall_0(this: *mut Self, node: *mut Node, lowering: *mut SimplifiedLowering) {
        let n = JSWasmCallNode::new(node);
        let params = JSWasmCallNode::Parameters(&raw const n);
        let wasm_module = NativeModule::module(JSWasmCallParameters::native_module(params));
        let wasm_signature = TypeCanonicalizer::LookupFunctionSignature(
            GetTypeCanonicalizer(),
            WasmModule::canonical_sig_id(
                wasm_module,
                (*vector_WasmFunction::op_index_const(
                    &raw const (*wasm_module).functions,
                    JSWasmCallParameters::function_index(params) as usize,
                ))
                .sig_index,
            ),
        );
        let wasm_arg_count =
            Signature::<CanonicalValueType>::parameter_count(wasm_signature as *const Signature<CanonicalValueType>)
                as i32;
        // Visit JSFunction and Receiver nodes.
        Self::ProcessInput_0(this, node, JSWasmCallNode::TargetIndex(), UseInfo::Any());
        Self::ProcessInput_0(this, node, JSWasmCallNode::ReceiverIndex(), UseInfo::Any());
        // Propagate representation information from TypeInfo.
        for i in 0..wasm_arg_count {
            let input = JSCallOrConstructNode::Argument(&raw const n.base, i);
            let use_info = Self::UseInfoForJSWasmCallArgument(
                this,
                input.to_Node_ptr(),
                Signature::<CanonicalValueType>::GetParam(
                    wasm_signature as *const Signature<CanonicalValueType>,
                    i as usize,
                ),
                JSWasmCallParameters::feedback(params),
            );
            Self::ProcessInput_0(this, node, JSCallOrConstructNode::ArgumentIndex(i), use_info);
        }
        // Visit value, context and frame state inputs as tagged.
        let first_effect_index = NodeProperties::FirstEffectIndex(node);
        let mut i = JSCallOrConstructNode::FirstArgumentIndex().wrapping_add(wasm_arg_count);
        while i < first_effect_index {
            Self::ProcessInput_0(this, node, i, UseInfo::AnyTagged());
            i += 1;
        }
        // Effect and Control.
        Self::ProcessRemainingInputs_0(this, node, NodeProperties::FirstEffectIndex(node));
        if Signature::<CanonicalValueType>::return_count(wasm_signature as *const Signature<CanonicalValueType>) == 1 {
            let return_type =
                Signature::<CanonicalValueType>::GetReturn(wasm_signature as *const Signature<CanonicalValueType>, 0);
            let machine_type = Self::MachineTypeForWasmReturnType(return_type);
            Self::SetOutput_0(
                this,
                node,
                machine_type.representation(),
                JSWasmCallNode::TypeForWasmReturnKind(return_type.base.kind()),
            );
        } else {
            Self::SetOutput_0(this, node, machine_representation::kTagged, Type::Any());
        }
        // The actual lowering of JSWasmCall nodes happens later, in the subsequent
        // "wasm-inlining" phase.
    }

    #[inline]
    pub unsafe fn VisitJSWasmCall_1(this: *mut Self, node: *mut Node, lowering: *mut SimplifiedLowering) {
        let n = JSWasmCallNode::new(node);
        let params = JSWasmCallNode::Parameters(&raw const n);
        let wasm_module = NativeModule::module(JSWasmCallParameters::native_module(params));
        let wasm_signature = TypeCanonicalizer::LookupFunctionSignature(
            GetTypeCanonicalizer(),
            WasmModule::canonical_sig_id(
                wasm_module,
                (*vector_WasmFunction::op_index_const(
                    &raw const (*wasm_module).functions,
                    JSWasmCallParameters::function_index(params) as usize,
                ))
                .sig_index,
            ),
        );
        let wasm_arg_count =
            Signature::<CanonicalValueType>::parameter_count(wasm_signature as *const Signature<CanonicalValueType>)
                as i32;
        // Visit JSFunction and Receiver nodes.
        Self::ProcessInput_1(this, node, JSWasmCallNode::TargetIndex(), UseInfo::Any());
        Self::ProcessInput_1(this, node, JSWasmCallNode::ReceiverIndex(), UseInfo::Any());
        // Propagate representation information from TypeInfo.
        for i in 0..wasm_arg_count {
            let input = JSCallOrConstructNode::Argument(&raw const n.base, i);
            let use_info = Self::UseInfoForJSWasmCallArgument(
                this,
                input.to_Node_ptr(),
                Signature::<CanonicalValueType>::GetParam(
                    wasm_signature as *const Signature<CanonicalValueType>,
                    i as usize,
                ),
                JSWasmCallParameters::feedback(params),
            );
            Self::ProcessInput_1(this, node, JSCallOrConstructNode::ArgumentIndex(i), use_info);
        }
        // Visit value, context and frame state inputs as tagged.
        let first_effect_index = NodeProperties::FirstEffectIndex(node);
        let mut i = JSCallOrConstructNode::FirstArgumentIndex().wrapping_add(wasm_arg_count);
        while i < first_effect_index {
            Self::ProcessInput_1(this, node, i, UseInfo::AnyTagged());
            i += 1;
        }
        // Effect and Control.
        Self::ProcessRemainingInputs(this, node, NodeProperties::FirstEffectIndex(node));
        if Signature::<CanonicalValueType>::return_count(wasm_signature as *const Signature<CanonicalValueType>) == 1 {
            let return_type =
                Signature::<CanonicalValueType>::GetReturn(wasm_signature as *const Signature<CanonicalValueType>, 0);
            let machine_type = Self::MachineTypeForWasmReturnType(return_type);
            Self::SetOutput_1(
                this,
                node,
                machine_type.representation(),
                JSWasmCallNode::TypeForWasmReturnKind(return_type.base.kind()),
            );
        } else {
            Self::SetOutput_1(this, node, machine_representation::kTagged, Type::Any());
        }
        // The actual lowering of JSWasmCall nodes happens later, in the subsequent
        // "wasm-inlining" phase.
    }

    /// Dispatching routine for visiting the node {node} with the usage {use}.
    /// Depending on the operator, propagate new usage info to the inputs.
    #[inline]
    pub unsafe fn VisitNode_2(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        TickCounter::TickAndMaybeEnterSafepoint((*this).tick_counter_);
        if Self::lower::<2>() {
            // Kill non-effectful operations that have a None-type input and are thus
            // dead code. Otherwise we might end up lowering the operation in a way,
            // e.g. by replacing it with a constant, that cuts the dependency on a
            // deopting operation (the producer of the None type), possibly resulting
            // in a nonsense schedule.
            if Operator::EffectOutputCount(Node::op(node)) == 0
                && Operator::ControlOutputCount(Node::op(node)) == 0
                && Node::opcode(node) != IrOpcode::kDeadValue
                && Node::opcode(node) != IrOpcode::kStateValues
                && Node::opcode(node) != IrOpcode::kFrameState
                && Node::opcode(node) != IrOpcode::kPhi
            {
                rt::local!(dead_inputs, base_SmallVector_fb147<*mut Node, 2>);
                <base_SmallVector_fb147<*mut Node, 2>>::ctor::<{ base_kInlineSize_be768 }>(dead_inputs);
                let _dead_inputs = rt::guard(dead_inputs);
                let mut i: i32 = 0;
                while i < Operator::ValueInputCount(Node::op(node)) {
                    let input = Node::InputAt(node, i);
                    if Self::TypeOf(this, input).IsNone() {
                        <base_SmallVector_fb147<*mut Node, 2>>::base_push_back_T_935c9(dead_inputs, input);
                    }
                    i += 1;
                }
                if <base_SmallVector_fb147<*mut Node, 2>>::size(dead_inputs) > 0 {
                    let input_count = <base_SmallVector_fb147<*mut Node, 2>>::size(dead_inputs) as i32;
                    for i in 0..input_count {
                        Node::ReplaceInput(
                            node,
                            i,
                            *<base_SmallVector_fb147<*mut Node, 2>>::op_index(dead_inputs, i as usize),
                        );
                    }
                    Node::TrimInputCount(node, input_count);
                    Self::ChangeOp(
                        this,
                        node,
                        CommonOperatorBuilder::DeadValue(
                            Self::common(this),
                            RepresentationSelector_NodeInfo::representation(Self::GetInfo(this, node)),
                            input_count,
                        ),
                    );
                    RepresentationSelector_NodeInfo::set_feedback_type(Self::GetInfo(this, node), Type::None_());
                    return;
                }
            } else {
                // If any of the node's inputs is Type::None(), we turn it into an
                // Unreachable, but keep all value inputs.
                rt::local!(dead_inputs, base_SmallVector_fb147<*mut Node, 2>);
                <base_SmallVector_fb147<*mut Node, 2>>::ctor::<{ base_kInlineSize_be768 }>(dead_inputs);
                let _dead_inputs_2 = rt::guard(dead_inputs);
                if Operator::ValueOutputCount(Node::op(node)) > 0
                    && Operator::ControlOutputCount(Node::op(node)) == 0
                    && Node::opcode(node) != IrOpcode::kPhi
                    && Node::opcode(node) != IrOpcode::kDeadValue
                    && Node::opcode(node) != IrOpcode::kStateValues
                    && Node::opcode(node) != IrOpcode::kFrameState
                {
                    let mut i: i32 = 0;
                    while i < Operator::ValueInputCount(Node::op(node)) {
                        let input = Node::InputAt(node, i);
                        if Self::TypeOf(this, input).IsNone() {
                            <base_SmallVector_fb147<*mut Node, 2>>::base_push_back_T_935c9(dead_inputs, input);
                        }
                        i += 1;
                    }
                    let dead_input_count = <base_SmallVector_fb147<*mut Node, 2>>::size(dead_inputs) as i32;
                    if dead_input_count > 0 {
                        // This node is already unreachable, so handle it depending on
                        // control edge.
                        if Operator::ControlInputCount(Node::op(node)) > 0 {
                            let effect_input = NodeProperties::GetEffectInput(node, 0);
                            let control_input = NodeProperties::GetControlInput(node, 0);
                            let unreachable = TFGraph::NewNode_Node_ptr_Node_ptr(
                                Self::graph(this),
                                CommonOperatorBuilder::Unreachable(Self::common(this)),
                                effect_input,
                                control_input,
                            );
                            ReplaceEffectControlUses(node, unreachable, control_input);
                            // Now turn this node into a DeadValue.
                            for i in 0..dead_input_count {
                                Node::ReplaceInput(
                                    node,
                                    i,
                                    *<base_SmallVector_fb147<*mut Node, 2>>::op_index(dead_inputs, i as usize),
                                );
                            }
                            Node::TrimInputCount(node, dead_input_count);
                            Self::ChangeOp(
                                this,
                                node,
                                CommonOperatorBuilder::DeadValue(
                                    Self::common(this),
                                    RepresentationSelector_NodeInfo::representation(Self::GetInfo(this, node)),
                                    dead_input_count,
                                ),
                            );
                            return;
                        }
                    }
                }
                Self::InsertUnreachableIfNecessary_2(this, node);
            }
        }
        // Unconditionally eliminate unused pure nodes (only relevant if there's
        // a pure operation in between two effectful ones, where the last one
        // is unused).
        // Note: We must not do this for constants, as they are cached and we
        // would thus kill the cached {node} during lowering (i.e. replace all
        // uses with Dead), but at that point some node lowering might have
        // already taken the constant {node} from the cache (while it was not
        // yet killed) and we would afterwards replace that use with Dead as well.
        if Operator::ValueInputCount(Node::op(node)) > 0
            && Operator::HasProperty(Node::op(node), Operator::kPure)
            && truncation.IsUnused()
        {
            Self::VisitUnused_2(this, node, UseInfo::None_());
            return;
        }
        let on_1 = Node::opcode(node);
        match on_1 {
            // ------------------------------------------------------------------
            // Common operators.
            // ------------------------------------------------------------------
            IrOpcode::kStart => {
                // We use Start as a terminator for the frame state chain, so even
                // tho Start doesn't really produce a value, we have to say Tagged
                // here, otherwise the input conversion will fail.
                Self::VisitLeaf_2(this, node, machine_representation::kTagged);
            }
            IrOpcode::kParameter => {
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::None_(),
                    Linkage::GetParameterType(Self::linkage(this), ParameterIndexOf(Node::op(node))).representation(),
                    Type::Any(),
                );
            }
            IrOpcode::kInt32Constant => {
                Self::SetOutput_2(this, node, machine_representation::kWord32, Type::Any());
                if Self::verification_enabled(this) {
                    // During lowering, SimplifiedLowering generates Int32Constants which
                    // need to be treated differently by the verifier than the
                    // Int32Constants introduced explicitly in machine graphs. To be able
                    // to distinguish them, we record those that are being visited here
                    // because they were generated before SimplifiedLowering.
                    if Self::propagate::<2>() {
                        SimplifiedLoweringVerifier::RecordMachineUsesOfConstant(
                            (*this).verifier_,
                            node,
                            Node::uses(node),
                        );
                    }
                }
            }
            IrOpcode::kInt64Constant => {
                Self::VisitLeaf_2(this, node, machine_representation::kWord64);
            }
            IrOpcode::kExternalConstant => {
                Self::VisitLeaf_2(this, node, MachineType::PointerRepresentation());
            }
            IrOpcode::kNumberConstant => {
                let value = *OpParameter::<f64, OpEqualTo_f64, OpHash_f64>(Node::op(node));
                let mut value_as_int: i32 = 0;
                if DoubleToSmiInteger(value, &raw mut value_as_int) {
                    Self::VisitLeaf_2(this, node, machine_representation::kTaggedSigned);
                    if Self::lower::<2>() {
                        let smi = base_bit_cast_T_144_2b5b3::<Tagged_Smi, isize>(&Smi::FromInt(value_as_int));
                        let constant = Self::InsertTypeOverrideForVerifier(
                            this,
                            &NodeProperties::GetType(node),
                            MachineGraph::IntPtrConstant(
                                SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                smi,
                            ),
                        );
                        Self::DeferReplacement(this, node, constant);
                    }
                    return;
                }
                Self::VisitLeaf_2(this, node, machine_representation::kTagged);
            }
            IrOpcode::kHeapConstant => {
                Self::VisitLeaf_2(this, node, machine_representation::kTaggedPointer);
            }
            IrOpcode::kTrustedHeapConstant => {
                Self::VisitLeaf_2(this, node, machine_representation::kTaggedPointer);
            }
            IrOpcode::kPointerConstant => {
                Self::VisitLeaf_2(this, node, MachineType::PointerRepresentation());
                if Self::lower::<2>() {
                    let value = *OpParameter::<isize, compiler_OpEqualTo_686cf<isize>, compiler_OpHash_b52b5<isize>>(
                        Node::op(node),
                    );
                    Self::DeferReplacement(
                        this,
                        node,
                        MachineGraph::IntPtrConstant(SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph, value),
                    );
                }
            }
            IrOpcode::kBranch => {
                let p = BranchParametersOf(Node::op(node));
                if (*p).semantics() == branch_semantics::kMachine {
                    // If this is a machine branch, the condition is a machine operator,
                    // so we enter machine branch here.
                    Self::ProcessInput_2(this, node, 0, UseInfo::Any());
                } else {
                    Self::ProcessInput_2(this, node, 0, UseInfo::Bool());
                    if Self::lower::<2>() {
                        Self::ChangeOp(
                            this,
                            node,
                            CommonOperatorBuilder::Branch(Self::common(this), (*p).hint(), branch_semantics::kMachine),
                        );
                    }
                }
                Self::EnqueueInput(this, node, NodeProperties::FirstControlIndex(node), UseInfo::None_());
            }
            IrOpcode::kSwitch => {
                Self::ProcessInput_2(this, node, 0, UseInfo::TruncatingWord32());
                Self::EnqueueInput(this, node, NodeProperties::FirstControlIndex(node), UseInfo::None_());
            }
            IrOpcode::kSelect => {
                let p = SelectParametersOf(Node::op(node));
                if (*p).semantics() == branch_semantics::kMachine {
                    // If this is a machine select, all inputs are machine operators.
                    Self::ProcessInput_2(this, node, 0, UseInfo::Any());
                    Self::ProcessInput_2(this, node, 1, UseInfo::Any());
                    Self::ProcessInput_2(this, node, 2, UseInfo::Any());
                    Self::SetOutput_2(this, node, (*p).representation(), Type::Any());
                } else {
                    Self::VisitSelect_2(this, node, truncation, lowering);
                }
            }
            IrOpcode::kPhi => {
                Self::VisitPhi_2(this, node, truncation, lowering);
            }
            IrOpcode::kCall => {
                Self::VisitCall_2(this, node, lowering);
            }
            IrOpcode::kAssert => {
                let p = AssertParametersOf(Node::op(node));
                if AssertParameters::semantics(p) == branch_semantics::kMachine {
                    // If this is a machine condition already, we don't need to do
                    // anything.
                    Self::ProcessInput_2(this, node, 0, UseInfo::Any());
                } else {
                    Self::ProcessInput_2(this, node, 0, UseInfo::Bool());
                    if Self::lower::<2>() {
                        Self::ChangeOp(
                            this,
                            node,
                            CommonOperatorBuilder::Assert(
                                Self::common(this),
                                branch_semantics::kMachine,
                                AssertParameters::condition_string(p),
                                AssertParameters::file(p),
                                AssertParameters::line(p),
                            ),
                        );
                    }
                }
                Self::EnqueueInput(this, node, NodeProperties::FirstControlIndex(node), UseInfo::None_());
            }
            // ------------------------------------------------------------------
            // JavaScript operators.
            // ------------------------------------------------------------------
            IrOpcode::kJSToNumber | IrOpcode::kJSToNumberConvertBigInt | IrOpcode::kJSToNumeric => {
                Self::VisitInputs_2(this, node);
                // TODO(bmeurer): Optimize somewhat based on input type?
                if truncation.IsUsedAsWord32() && !truncation.check_safe_integer() {
                    Self::SetOutput_2(this, node, machine_representation::kWord32, Type::Any());
                    if Self::lower::<2>() {
                        SimplifiedLowering::DoJSToNumberOrNumericTruncatesToWord32(lowering, node, this);
                    }
                } else if truncation.TruncatesOddballAndBigIntToNumber() {
                    Self::SetOutput_2(this, node, machine_representation::kFloat64, Type::Any());
                    if Self::lower::<2>() {
                        SimplifiedLowering::DoJSToNumberOrNumericTruncatesToFloat64(lowering, node, this);
                    }
                } else {
                    Self::SetOutput_2(this, node, machine_representation::kTagged, Type::Any());
                }
            }
            IrOpcode::kJSToBigInt | IrOpcode::kJSToBigIntConvertNumber => {
                Self::VisitInputs_2(this, node);
                Self::SetOutput_2(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            // ------------------------------------------------------------------
            // Simplified operators.
            // ------------------------------------------------------------------
            IrOpcode::kToBoolean => {
                if truncation.IsUsedAsBool() {
                    Self::ProcessInput_2(this, node, 0, UseInfo::Bool());
                    Self::SetOutput_2(this, node, machine_representation::kBit, Type::Any());
                    if Self::lower::<2>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    Self::VisitInputs_2(this, node);
                    Self::SetOutput_2(this, node, machine_representation::kTaggedPointer, Type::Any());
                }
            }
            IrOpcode::kBooleanNot => {
                if Self::lower::<2>() {
                    let input_info = Self::GetInfo(this, Node::InputAt(node, 0));
                    if RepresentationSelector_NodeInfo::representation(input_info) == machine_representation::kBit {
                        // BooleanNot(x: kRepBit) => Word32Equal(x, #0)
                        Node::AppendInput(
                            node,
                            MachineGraph::zone((*this).jsgraph_ as *const MachineGraph),
                            MachineGraph::Int32Constant((*this).jsgraph_ as *mut MachineGraph, 0),
                        );
                        Self::ChangeOp(
                            this,
                            node,
                            MachineOperatorBuilder::Word32Equal(SimplifiedLowering::machine(lowering)),
                        );
                    } else if CanBeTaggedPointer(RepresentationSelector_NodeInfo::representation(input_info)) {
                        // BooleanNot(x: kRepTagged) => TaggedEqual(x, #false)
                        Node::AppendInput(
                            node,
                            MachineGraph::zone((*this).jsgraph_ as *const MachineGraph),
                            JSGraph::FalseConstant((*this).jsgraph_).to_Node_ptr(),
                        );
                        Self::ChangeOp(
                            this,
                            node,
                            MachineOperatorBuilder::TaggedEqual(SimplifiedLowering::machine(lowering)),
                        );
                    } else {
                        Self::DeferReplacement(
                            this,
                            node,
                            MachineGraph::Int32Constant(SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph, 0),
                        );
                    }
                } else {
                    // No input representation requirement; adapt during lowering.
                    Self::ProcessInput_2(this, node, 0, UseInfo::AnyTruncatingToBool());
                    Self::SetOutput_2(this, node, machine_representation::kBit, Type::Any());
                }
            }
            IrOpcode::kNumberEqual => {
                let lhs_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let rhs_type = Self::TypeOf(this, Node::InputAt(node, 1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass kIdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                // For equality we also handle the case that one side is non-zero, in
                // which case we allow to truncate NaN to 0 on the other side.
                if (Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZero())
                    && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZero()))
                    || (Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZeroOrNaN())
                        && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZeroOrNaN())
                        && Self::OneInputCannotBe(this, node, (*(*this).type_cache_).kZeroish))
                {
                    // => unsigned Int32Cmp
                    Self::VisitBinop_2(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::ChangeOp(this, node, Self::Uint32Op(this, node));
                    }
                    return;
                }
                if (Type::Is(&raw const lhs_type, Type::Signed32OrMinusZero())
                    && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZero()))
                    || (Type::Is(&raw const lhs_type, Type::Signed32OrMinusZeroOrNaN())
                        && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZeroOrNaN())
                        && Self::OneInputCannotBe(this, node, (*(*this).type_cache_).kZeroish))
                {
                    // => signed Int32Cmp
                    Self::VisitBinop_2(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::ChangeOp(this, node, Self::Int32Op(this, node));
                    }
                    return;
                }
                if Type::Is(&raw const lhs_type, Type::Boolean()) && Type::Is(&raw const rhs_type, Type::Boolean()) {
                    Self::VisitBinop_2(this, node, UseInfo::Bool(), machine_representation::kBit, Type::Any());
                    if Self::lower::<2>() {
                        Self::ChangeOp(
                            this,
                            node,
                            MachineOperatorBuilder::Word32Equal(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                // => Float64Cmp
                Self::VisitBinop_2(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kIdentifyZeros),
                    machine_representation::kBit,
                    Type::Any(),
                );
                if Self::lower::<2>() {
                    Self::ChangeOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberLessThan | IrOpcode::kNumberLessThanOrEqual => {
                let lhs_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let rhs_type = Self::TypeOf(this, Node::InputAt(node, 1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass kIdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                if Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZero())
                    && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZero())
                {
                    // => unsigned Int32Cmp
                    Self::VisitBinop_2(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::ChangeOp(this, node, Self::Uint32Op(this, node));
                    }
                } else if Type::Is(&raw const lhs_type, Type::Signed32OrMinusZero())
                    && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZero())
                {
                    // => signed Int32Cmp
                    Self::VisitBinop_2(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::ChangeOp(this, node, Self::Int32Op(this, node));
                    }
                } else {
                    // => Float64Cmp
                    Self::VisitBinop_2(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kIdentifyZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::ChangeOp(this, node, Self::Float64Op(this, node));
                    }
                }
            }
            IrOpcode::kSpeculativeSmallIntegerAdd | IrOpcode::kSpeculativeSmallIntegerSubtract => {
                Self::VisitSpeculativeSmallIntegerAdditiveOp_2(this, node, truncation, lowering);
            }
            IrOpcode::kSpeculativeAdditiveSafeIntegerAdd
            | IrOpcode::kSpeculativeAdditiveSafeIntegerSubtract
            | IrOpcode::kSpeculativeNumberAdd
            | IrOpcode::kSpeculativeNumberSubtract => {
                Self::VisitSpeculativeAdditiveOp_2(this, node, truncation, lowering);
            }
            IrOpcode::kSpeculativeNumberLessThan
            | IrOpcode::kSpeculativeNumberLessThanOrEqual
            | IrOpcode::kSpeculativeNumberEqual => {
                let lhs_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let rhs_type = Self::TypeOf(this, Node::InputAt(node, 1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass kIdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                if Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZero())
                    && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZero())
                {
                    // => unsigned Int32Cmp
                    Self::VisitBinop_2(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::ChangeToPureOp(this, node, Self::Uint32Op(this, node));
                    }
                    return;
                } else if Type::Is(&raw const lhs_type, Type::Signed32OrMinusZero())
                    && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZero())
                {
                    // => signed Int32Cmp
                    Self::VisitBinop_2(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                    }
                    return;
                } else if Type::Is(&raw const lhs_type, Type::Boolean())
                    && Type::Is(&raw const rhs_type, Type::Boolean())
                {
                    Self::VisitBinop_2(this, node, UseInfo::Bool(), machine_representation::kBit, Type::Any());
                    if Self::lower::<2>() {
                        Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                    }
                    return;
                }
                // Try to use type feedback.
                let hint = NumberOperationHintOf(Node::op(node));
                match hint {
                    number_operation_hint::kSignedSmall => {
                        if Self::propagate::<2>() {
                            Self::VisitBinop_2(
                                this,
                                node,
                                CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
                                machine_representation::kBit,
                                Type::Any(),
                            );
                        } else if Self::retype::<2>() {
                            Self::SetOutput_2(this, node, machine_representation::kBit, Type::Any());
                        } else {
                            let lhs = Node::InputAt(node, 0);
                            let rhs = Node::InputAt(node, 1);
                            if Self::IsNodeRepresentationTagged(this, lhs)
                                && Self::IsNodeRepresentationTagged(this, rhs)
                            {
                                Self::VisitBinop_2(
                                    this,
                                    node,
                                    UseInfo::CheckedSignedSmallAsTaggedSigned(FeedbackSource::new(), kIdentifyZeros),
                                    machine_representation::kBit,
                                    Type::Any(),
                                );
                                Self::ChangeToPureOp(
                                    this,
                                    node,
                                    RepresentationChanger::TaggedSignedOperatorFor(
                                        (*this).changer_,
                                        Node::opcode(node),
                                    ),
                                );
                            } else {
                                Self::VisitBinop_2(
                                    this,
                                    node,
                                    CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
                                    machine_representation::kBit,
                                    Type::Any(),
                                );
                                Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                            }
                        }
                        return;
                    }
                    number_operation_hint::kSignedSmallInputs | number_operation_hint::kAdditiveSafeInteger => {
                        // This doesn't make sense for compare operations.
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    number_operation_hint::kNumberOrOddball
                    | number_operation_hint::kNumberOrBoolean
                    | number_operation_hint::kNumber => {
                        if hint == number_operation_hint::kNumberOrOddball {
                            // Abstract and strict equality don't perform ToNumber conversions
                            // on Oddballs, so make sure we don't accidentially sneak in a
                            // hint with Oddball feedback here.
                        }
                        Self::VisitBinop_2(
                            this,
                            node,
                            CheckedUseInfoAsFloat64FromHint(hint, &FeedbackSource::new(), kIdentifyZeros),
                            machine_representation::kBit,
                            Type::Any(),
                        );
                        if Self::lower::<2>() {
                            Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                        }
                        return;
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            IrOpcode::kNumberAdd | IrOpcode::kNumberSubtract => {
                if Type::Is(
                    &Self::TypeOf(this, Node::InputAt(node, 0)),
                    (*(*this).type_cache_).kAdditiveSafeIntegerOrMinusZero,
                ) && Type::Is(
                    &Self::TypeOf(this, Node::InputAt(node, 1)),
                    (*(*this).type_cache_).kAdditiveSafeIntegerOrMinusZero,
                ) && (Type::Is(&Self::TypeOf(this, node), Type::Signed32())
                    || Type::Is(&Self::TypeOf(this, node), Type::Unsigned32())
                    || truncation.IsUsedAsWord32())
                {
                    // => Int32Add/Sub
                    Self::VisitWord32TruncatingBinop_2(this, node);
                    if Self::lower::<2>() {
                        Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                    }
                } else if MachineOperatorBuilder::Is64(MachineGraph::machine((*this).jsgraph_ as *const MachineGraph))
                    && Self::BothInputsAre(this, node, (*(*this).type_cache_).kSafeInteger)
                    && Type::Is(&Self::GetUpperBound(this, node), (*(*this).type_cache_).kSafeInteger)
                {
                    // => Int64Add/Sub
                    Self::VisitInt64Binop_2(this, node);
                    if Self::lower::<2>() {
                        Self::ChangeToPureOp(this, node, Self::Int64Op(this, node));
                    }
                } else {
                    // => Float64Add/Sub
                    Self::VisitFloat64Binop_2(this, node);
                    if Self::lower::<2>() {
                        Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                    }
                }
            }
            IrOpcode::kSpeculativeNumberMultiply => {
                if Self::BothInputsAre(this, node, Type::Integral32())
                    && (Type::Is(&NodeProperties::GetType(node), Type::Signed32())
                        || Type::Is(&NodeProperties::GetType(node), Type::Unsigned32())
                        || (truncation.IsUsedAsWord32()
                            && Type::Is(
                                &NodeProperties::GetType(node),
                                (*(*this).type_cache_).kSafeIntegerOrMinusZero,
                            )))
                {
                    // Multiply reduces to Int32Mul if the inputs are integers, and
                    // (a) the output is either known to be Signed32, or
                    // (b) the output is known to be Unsigned32, or
                    // (c) the uses are truncating and the result is in the safe
                    //     integer range.
                    Self::VisitWord32TruncatingBinop_2(this, node);
                    if Self::lower::<2>() {
                        Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                    }
                    return;
                }
                // Try to use type feedback.
                let hint = NumberOperationHintOf(Node::op(node));
                let input0_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let input1_type = Self::TypeOf(this, Node::InputAt(node, 1));
                // Handle the case when no int32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if Self::BothInputsAre(this, node, Type::Signed32()) {
                    // If both inputs and feedback are int32, use the overflow op.
                    if hint == number_operation_hint::kSignedSmall {
                        Self::VisitForCheckedInt32Mul_2(
                            this,
                            node,
                            truncation,
                            input0_type,
                            input1_type,
                            UseInfo::TruncatingWord32(),
                        );
                        return;
                    }
                }
                if hint == number_operation_hint::kSignedSmall {
                    Self::VisitForCheckedInt32Mul_2(
                        this,
                        node,
                        truncation,
                        input0_type,
                        input1_type,
                        CheckedUseInfoAsWord32FromHint(hint, kDistinguishZeros, &FeedbackSource::new()),
                    );
                    return;
                }
                // Checked float64 x float64 => float64
                Self::VisitBinop_2(
                    this,
                    node,
                    UseInfo::CheckedNumberOrOddballAsFloat64(kDistinguishZeros, FeedbackSource::new()),
                    machine_representation::kFloat64,
                    Type::Number(),
                );
                if Self::lower::<2>() {
                    Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberMultiply => {
                if Type::Is(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::Integral32())
                    && Type::Is(&Self::TypeOf(this, Node::InputAt(node, 1)), Type::Integral32())
                    && (Type::Is(&Self::TypeOf(this, node), Type::Signed32())
                        || Type::Is(&Self::TypeOf(this, node), Type::Unsigned32())
                        || (truncation.IsUsedAsWord32()
                            && Type::Is(&Self::TypeOf(this, node), (*(*this).type_cache_).kSafeIntegerOrMinusZero)))
                {
                    // Multiply reduces to Int32Mul if the inputs are integers, and
                    // (a) the output is either known to be Signed32, or
                    // (b) the output is known to be Unsigned32, or
                    // (c) the uses are truncating and the result is in the safe
                    //     integer range.
                    Self::VisitWord32TruncatingBinop_2(this, node);
                    if Self::lower::<2>() {
                        Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                    }
                    return;
                }
                // Number x Number => Float64Mul
                Self::VisitFloat64Binop_2(this, node);
                if Self::lower::<2>() {
                    Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kSpeculativeNumberDivide => {
                // Int32Div/Uint32Div silently return 0 for div-by-zero (instead of
                // producing ±Infinity/NaN). That is fine for a plain word32
                // truncation, but NOT when the caller requested a safe-integer
                // check: such a caller expects to see the non-integer result so it
                // can deopt. Gate the integer shortcut on !check_safe_integer() when
                // the trigger is the truncation alone.
                if Self::BothInputsAreUnsigned32(this, node)
                    && truncation.IsUsedAsWord32()
                    && !truncation.check_safe_integer()
                {
                    // => unsigned Uint32Div
                    Self::VisitWord32TruncatingBinop_2(this, node);
                    if Self::lower::<2>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Uint32Div(lowering, node));
                    }
                    return;
                }
                if Self::BothInputsAreSigned32(this, node) {
                    if Type::Is(&NodeProperties::GetType(node), Type::Signed32()) {
                        // => signed Int32Div
                        Self::VisitWord32TruncatingBinop_2(this, node);
                        if Self::lower::<2>() {
                            Self::DeferReplacement(this, node, SimplifiedLowering::Int32Div(lowering, node));
                        }
                        return;
                    }
                    if truncation.IsUsedAsWord32() && !truncation.check_safe_integer() {
                        // => signed Int32Div
                        Self::VisitWord32TruncatingBinop_2(this, node);
                        if Self::lower::<2>() {
                            Self::DeferReplacement(this, node, SimplifiedLowering::Int32Div(lowering, node));
                        }
                        return;
                    }
                }
                // Try to use type feedback.
                let hint = NumberOperationHintOf(Node::op(node));
                // Handle the case when no uint32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if Self::BothInputsAreUnsigned32(this, node) {
                    if hint == number_operation_hint::kSignedSmall {
                        Self::VisitBinop_2(
                            this,
                            node,
                            UseInfo::TruncatingWord32(),
                            machine_representation::kWord32,
                            Type::Unsigned32(),
                        );
                        if Self::lower::<2>() {
                            Self::ChangeToUint32OverflowOp(this, node);
                        }
                        return;
                    }
                }
                // Handle the case when no int32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if Self::BothInputsAreSigned32(this, node) {
                    // If both the inputs the feedback are int32, use the overflow op.
                    if hint == number_operation_hint::kSignedSmall {
                        Self::VisitBinop_2(
                            this,
                            node,
                            UseInfo::TruncatingWord32(),
                            machine_representation::kWord32,
                            Type::Signed32(),
                        );
                        if Self::lower::<2>() {
                            Self::ChangeToInt32OverflowOp(this, node);
                        }
                        return;
                    }
                }
                if hint == number_operation_hint::kSignedSmall || hint == number_operation_hint::kSignedSmallInputs {
                    // If the result is truncated, we only need to check the inputs.
                    if truncation.IsUsedAsWord32() && !truncation.check_safe_integer() {
                        Self::VisitBinop_2(
                            this,
                            node,
                            CheckedUseInfoAsWord32FromHint(hint, kDistinguishZeros, &FeedbackSource::new()),
                            machine_representation::kWord32,
                            Type::Any(),
                        );
                        if Self::lower::<2>() {
                            Self::ReplaceWithValueNode(this, node, SimplifiedLowering::Int32Div(lowering, node));
                        }
                        return;
                    } else if hint != number_operation_hint::kSignedSmallInputs {
                        Self::VisitBinop_2(
                            this,
                            node,
                            CheckedUseInfoAsWord32FromHint(hint, kDistinguishZeros, &FeedbackSource::new()),
                            machine_representation::kWord32,
                            Type::Signed32(),
                        );
                        if Self::lower::<2>() {
                            Self::ChangeToInt32OverflowOp(this, node);
                        }
                        return;
                    }
                }
                // default case => Float64Div
                Self::VisitBinop_2(
                    this,
                    node,
                    UseInfo::CheckedNumberOrOddballAsFloat64(kDistinguishZeros, FeedbackSource::new()),
                    machine_representation::kFloat64,
                    Type::Number(),
                );
                if Self::lower::<2>() {
                    Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberDivide => {
                // See SpeculativeNumberDivide: Int32Div/Uint32Div map div-by-zero to
                // 0, losing ±Infinity/NaN, which is only acceptable for a plain
                // word32 truncation — not when a safe-integer check is required.
                if Type::Is(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::Unsigned32())
                    && Type::Is(&Self::TypeOf(this, Node::InputAt(node, 1)), Type::Unsigned32())
                    && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                        || Type::Is(&Self::TypeOf(this, node), Type::Unsigned32()))
                {
                    // => unsigned Uint32Div
                    Self::VisitWord32TruncatingBinop_2(this, node);
                    if Self::lower::<2>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Uint32Div(lowering, node));
                    }
                    return;
                }
                if Type::Is(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::Signed32())
                    && Type::Is(&Self::TypeOf(this, Node::InputAt(node, 1)), Type::Signed32())
                    && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                        || Type::Is(&Self::TypeOf(this, node), Type::Signed32()))
                {
                    // => signed Int32Div
                    Self::VisitWord32TruncatingBinop_2(this, node);
                    if Self::lower::<2>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Int32Div(lowering, node));
                    }
                    return;
                }
                // Number x Number => Float64Div
                Self::VisitFloat64Binop_2(this, node);
                if Self::lower::<2>() {
                    Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kUnsigned32Divide => {
                rt::check!(
                    Type::Is(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::Unsigned32()),
                    V8_Fatal,
                    c"TypeOf(node->InputAt(0)).Is(Type::Unsigned32())"
                );
                rt::check!(
                    Type::Is(&Self::TypeOf(this, Node::InputAt(node, 1)), Type::Unsigned32()),
                    V8_Fatal,
                    c"TypeOf(node->InputAt(1)).Is(Type::Unsigned32())"
                );
                // => unsigned Uint32Div
                Self::VisitWord32TruncatingBinop_2(this, node);
                if Self::lower::<2>() {
                    Self::DeferReplacement(this, node, SimplifiedLowering::Uint32Div(lowering, node));
                }
            }
            IrOpcode::kSpeculativeNumberModulus => {
                Self::VisitSpeculativeNumberModulus_2(this, node, truncation, lowering);
            }
            IrOpcode::kNumberModulus => {
                let lhs_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let rhs_type = Self::TypeOf(this, Node::InputAt(node, 1));
                // Int32Mod/Uint32Mod silently return 0 for mod-by-zero. That is fine
                // for a plain word32 truncation (NaN | 0 == 0), but NOT when the
                // caller requested a safe-integer check: such a caller expects to see
                // NaN so it can deopt. Gate the integer shortcut on
                // !check_safe_integer() when the trigger is the truncation alone.
                if Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZeroOrNaN())
                    && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZeroOrNaN())
                    && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                        || Type::Is(&Self::TypeOf(this, node), Type::Unsigned32()))
                {
                    // => unsigned Uint32Mod
                    Self::VisitWord32TruncatingBinop_2(this, node);
                    if Self::lower::<2>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Uint32Mod(lowering, node));
                    }
                    return;
                }
                if Type::Is(&raw const lhs_type, Type::Signed32OrMinusZeroOrNaN())
                    && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZeroOrNaN())
                    && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                        || Type::Is(&Self::TypeOf(this, node), Type::Signed32())
                        || (truncation.IdentifiesZeroAndMinusZero()
                            && Type::Is(&Self::TypeOf(this, node), Type::Signed32OrMinusZero())))
                {
                    // => signed Int32Mod
                    Self::VisitWord32TruncatingBinop_2(this, node);
                    if Self::lower::<2>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Int32Mod(lowering, node));
                    }
                    return;
                }
                // => Float64Mod
                // For the left hand side we just propagate the identify zeros
                // mode of the {truncation}; and for modulus the sign of the
                // right hand side doesn't matter anyways, so in particular there's
                // no observable difference between a 0 and a -0 then.
                let lhs_use = UseInfo::TruncatingFloat64(truncation.identify_zeros());
                let rhs_use = UseInfo::TruncatingFloat64(kIdentifyZeros);
                Self::VisitBinop_2_UseInfo(this, node, lhs_use, rhs_use, machine_representation::kFloat64, Type::Any());
                if Self::lower::<2>() {
                    Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberBitwiseOr | IrOpcode::kNumberBitwiseXor | IrOpcode::kNumberBitwiseAnd => {
                Self::VisitWord32TruncatingBinop_2(this, node);
                if Self::lower::<2>() {
                    Self::ChangeOp(this, node, Self::Int32Op(this, node));
                }
            }
            IrOpcode::kSpeculativeNumberBitwiseOr
            | IrOpcode::kSpeculativeNumberBitwiseXor
            | IrOpcode::kSpeculativeNumberBitwiseAnd => {
                Self::VisitSpeculativeInt32Binop_2(this, node);
                if Self::lower::<2>() {
                    Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                }
            }
            IrOpcode::kNumberShiftLeft => {
                let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                Self::VisitBinop_2_UseInfo(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<2>() {
                    Self::MaskShiftOperand(this, node, rhs_type);
                    Self::ChangeToPureOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Shl(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kSpeculativeNumberShiftLeft => {
                if Self::BothInputsAre(this, node, Type::NumberOrOddball()) {
                    let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                    Self::VisitBinop_2_UseInfo(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::MaskShiftOperand(this, node, rhs_type);
                        Self::ChangeToPureOp(
                            this,
                            node,
                            MachineOperatorBuilder::Word32Shl(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                let hint = NumberOperationHintOf(Node::op(node));
                let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                Self::VisitBinop_2(
                    this,
                    node,
                    CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
                    machine_representation::kWord32,
                    Type::Signed32(),
                );
                if Self::lower::<2>() {
                    Self::MaskShiftOperand(this, node, rhs_type);
                    Self::ChangeToPureOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Shl(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kNumberShiftRight => {
                let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                Self::VisitBinop_2_UseInfo(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<2>() {
                    Self::MaskShiftOperand(this, node, rhs_type);
                    Self::ChangeToPureOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Sar(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kSpeculativeNumberShiftRight => {
                if Self::BothInputsAre(this, node, Type::NumberOrOddball()) {
                    let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                    Self::VisitBinop_2_UseInfo(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::MaskShiftOperand(this, node, rhs_type);
                        Self::ChangeToPureOp(
                            this,
                            node,
                            MachineOperatorBuilder::Word32Sar(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                let hint = NumberOperationHintOf(Node::op(node));
                let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                Self::VisitBinop_2(
                    this,
                    node,
                    CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
                    machine_representation::kWord32,
                    Type::Signed32(),
                );
                if Self::lower::<2>() {
                    Self::MaskShiftOperand(this, node, rhs_type);
                    Self::ChangeToPureOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Sar(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kNumberShiftRightLogical => {
                let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                Self::VisitBinop_2_UseInfo(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<2>() {
                    Self::MaskShiftOperand(this, node, rhs_type);
                    Self::ChangeToPureOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Shr(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kSpeculativeNumberShiftRightLogical => {
                let hint = NumberOperationHintOf(Node::op(node));
                let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                if Type::Is(&raw const rhs_type, (*(*this).type_cache_).kZeroish)
                    && hint == number_operation_hint::kSignedSmall
                    && !truncation.IsUsedAsWord32()
                {
                    // The SignedSmall or Signed32 feedback means that the results that we
                    // have seen so far were of type Unsigned31.  We speculate that this
                    // will continue to hold.  Moreover, since the RHS is 0, the result
                    // will just be the (converted) LHS.
                    Self::VisitBinop_2(
                        this,
                        node,
                        CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
                        machine_representation::kWord32,
                        Type::Unsigned31(),
                    );
                    if Self::lower::<2>() {
                        Node::RemoveInput(node, 1);
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::CheckedUint32ToInt32(
                                Self::simplified(this),
                                &FeedbackSource::new(),
                            ),
                        );
                    }
                    return;
                }
                if Self::BothInputsAre(this, node, Type::NumberOrOddball()) {
                    Self::VisitBinop_2_UseInfo(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::MaskShiftOperand(this, node, rhs_type);
                        Self::ChangeToPureOp(
                            this,
                            node,
                            MachineOperatorBuilder::Word32Shr(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                Self::VisitBinop_2(
                    this,
                    node,
                    CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
                    machine_representation::kWord32,
                    Type::Unsigned32(),
                );
                if Self::lower::<2>() {
                    Self::MaskShiftOperand(this, node, rhs_type);
                    Self::ChangeToPureOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Shr(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kNumberAbs => {
                // NumberAbs maps both 0 and -0 to 0, so we can generally
                // pass the kIdentifyZeros truncation to its input, and
                // choose to ignore minus zero in all cases.
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::Unsigned32OrMinusZero()) {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Type::Intersect(input_type, Type::Unsigned32(), Self::zone(this)),
                                Node::InputAt(node, 0),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, Type::Signed32OrMinusZero()) {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Type::Intersect(input_type, Type::Unsigned32(), Self::zone(this)),
                                SimplifiedLowering::Int32Abs(lowering, node),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, (*(*this).type_cache_).kPositiveIntegerOrNaN) {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kIdentifyZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kIdentifyZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::ChangeOp(this, node, Self::Float64Op(this, node));
                    }
                }
            }
            IrOpcode::kNumberClz32 => {
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<2>() {
                    Self::ChangeOp(this, node, Self::Uint32Op(this, node));
                }
            }
            IrOpcode::kNumberImul => {
                Self::VisitBinop_2_UseInfo(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<2>() {
                    Self::ChangeOp(this, node, Self::Uint32Op(this, node));
                }
            }
            IrOpcode::kNumberFround => {
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kFloat32,
                    Type::Any(),
                );
                if Self::lower::<2>() {
                    Self::ChangeOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberMax => {
                // It is safe to use the feedback types for left and right hand side
                // here, since we can only narrow those types and thus we can only
                // promise a more specific truncation.
                // For NumberMax we generally propagate whether the truncation
                // identifies zeros to the inputs, and we choose to ignore minus
                // zero in those cases.
                let lhs_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let rhs_type = Self::TypeOf(this, Node::InputAt(node, 1));
                if (Type::Is(&raw const lhs_type, Type::Unsigned32())
                    && Type::Is(&raw const rhs_type, Type::Unsigned32()))
                    || (Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZero())
                        && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZero())
                        && truncation.IdentifiesZeroAndMinusZero())
                {
                    Self::VisitWord32TruncatingBinop_2(this, node);
                    if Self::lower::<2>() {
                        SimplifiedLowering::DoMax(
                            lowering,
                            node,
                            MachineOperatorBuilder::Uint32LessThan(SimplifiedLowering::machine(lowering)),
                            machine_representation::kWord32,
                        );
                    }
                } else if (Type::Is(&raw const lhs_type, Type::Signed32())
                    && Type::Is(&raw const rhs_type, Type::Signed32()))
                    || (Type::Is(&raw const lhs_type, Type::Signed32OrMinusZero())
                        && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZero())
                        && truncation.IdentifiesZeroAndMinusZero())
                {
                    Self::VisitWord32TruncatingBinop_2(this, node);
                    if Self::lower::<2>() {
                        SimplifiedLowering::DoMax(
                            lowering,
                            node,
                            MachineOperatorBuilder::Int32LessThan(SimplifiedLowering::machine(lowering)),
                            machine_representation::kWord32,
                        );
                    }
                } else if MachineOperatorBuilder::Is64(MachineGraph::machine((*this).jsgraph_ as *const MachineGraph))
                    && Type::Is(&raw const lhs_type, (*(*this).type_cache_).kSafeInteger)
                    && Type::Is(&raw const rhs_type, (*(*this).type_cache_).kSafeInteger)
                {
                    Self::VisitInt64Binop_2(this, node);
                    if Self::lower::<2>() {
                        SimplifiedLowering::DoMax(
                            lowering,
                            node,
                            MachineOperatorBuilder::Int64LessThan(SimplifiedLowering::machine(lowering)),
                            machine_representation::kWord64,
                        );
                    }
                } else {
                    Self::VisitBinop_2(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(truncation.identify_zeros()),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        // If the right hand side is not NaN, and the left hand side
                        // is not NaN (or -0 if the difference between the zeros is
                        // observed), we can do a simple floating point comparison here.
                        if Type::Is(
                            &raw const lhs_type,
                            if truncation.IdentifiesZeroAndMinusZero() {
                                Type::OrderedNumber()
                            } else {
                                Type::PlainNumber()
                            },
                        ) && Type::Is(&raw const rhs_type, Type::OrderedNumber())
                        {
                            SimplifiedLowering::DoMax(
                                lowering,
                                node,
                                MachineOperatorBuilder::Float64LessThan(SimplifiedLowering::machine(lowering)),
                                machine_representation::kFloat64,
                            );
                        } else {
                            Self::ChangeOp(this, node, Self::Float64Op(this, node));
                        }
                    }
                }
            }
            IrOpcode::kNumberMin => {
                // It is safe to use the feedback types for left and right hand side
                // here, since we can only narrow those types and thus we can only
                // promise a more specific truncation.
                // For NumberMin we generally propagate whether the truncation
                // identifies zeros to the inputs, and we choose to ignore minus
                // zero in those cases.
                let lhs_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let rhs_type = Self::TypeOf(this, Node::InputAt(node, 1));
                if (Type::Is(&raw const lhs_type, Type::Unsigned32())
                    && Type::Is(&raw const rhs_type, Type::Unsigned32()))
                    || (Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZero())
                        && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZero())
                        && truncation.IdentifiesZeroAndMinusZero())
                {
                    Self::VisitWord32TruncatingBinop_2(this, node);
                    if Self::lower::<2>() {
                        SimplifiedLowering::DoMin(
                            lowering,
                            node,
                            MachineOperatorBuilder::Uint32LessThan(SimplifiedLowering::machine(lowering)),
                            machine_representation::kWord32,
                        );
                    }
                } else if (Type::Is(&raw const lhs_type, Type::Signed32())
                    && Type::Is(&raw const rhs_type, Type::Signed32()))
                    || (Type::Is(&raw const lhs_type, Type::Signed32OrMinusZero())
                        && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZero())
                        && truncation.IdentifiesZeroAndMinusZero())
                {
                    Self::VisitWord32TruncatingBinop_2(this, node);
                    if Self::lower::<2>() {
                        SimplifiedLowering::DoMin(
                            lowering,
                            node,
                            MachineOperatorBuilder::Int32LessThan(SimplifiedLowering::machine(lowering)),
                            machine_representation::kWord32,
                        );
                    }
                } else if MachineOperatorBuilder::Is64(MachineGraph::machine((*this).jsgraph_ as *const MachineGraph))
                    && Type::Is(&raw const lhs_type, (*(*this).type_cache_).kSafeInteger)
                    && Type::Is(&raw const rhs_type, (*(*this).type_cache_).kSafeInteger)
                {
                    Self::VisitInt64Binop_2(this, node);
                    if Self::lower::<2>() {
                        SimplifiedLowering::DoMin(
                            lowering,
                            node,
                            MachineOperatorBuilder::Int64LessThan(SimplifiedLowering::machine(lowering)),
                            machine_representation::kWord64,
                        );
                    }
                } else {
                    Self::VisitBinop_2(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(truncation.identify_zeros()),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        // If the left hand side is not NaN, and the right hand side
                        // is not NaN (or -0 if the difference between the zeros is
                        // observed), we can do a simple floating point comparison here.
                        if Type::Is(&raw const lhs_type, Type::OrderedNumber())
                            && Type::Is(
                                &raw const rhs_type,
                                if truncation.IdentifiesZeroAndMinusZero() {
                                    Type::OrderedNumber()
                                } else {
                                    Type::PlainNumber()
                                },
                            )
                        {
                            SimplifiedLowering::DoMin(
                                lowering,
                                node,
                                MachineOperatorBuilder::Float64LessThanOrEqual(SimplifiedLowering::machine(lowering)),
                                machine_representation::kFloat64,
                            );
                        } else {
                            Self::ChangeOp(this, node, Self::Float64Op(this, node));
                        }
                    }
                }
            }
            IrOpcode::kSpeculativeNumberPow => {
                // Checked float64 ** float64 => float64
                Self::VisitBinop_2(
                    this,
                    node,
                    UseInfo::CheckedNumberOrOddballAsFloat64(kDistinguishZeros, FeedbackSource::new()),
                    machine_representation::kFloat64,
                    Type::Number(),
                );
                if Self::lower::<2>() {
                    Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberAtan2 | IrOpcode::kNumberPow => {
                Self::VisitBinop_2(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kFloat64,
                    Type::Any(),
                );
                if Self::lower::<2>() {
                    Self::ChangeOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberCeil | IrOpcode::kNumberFloor | IrOpcode::kNumberRound | IrOpcode::kNumberTrunc => {
                // For NumberCeil, NumberFloor, NumberRound and NumberTrunc we propagate
                // the zero identification part of the truncation, and we turn them into
                // no-ops if we figure out (late) that their input is already an
                // integer, NaN or -0.
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(truncation.identify_zeros()),
                    machine_representation::kFloat64,
                    Type::Any(),
                );
                if Self::lower::<2>() {
                    if Type::Is(&raw const input_type, (*(*this).type_cache_).kIntegerOrMinusZeroOrNaN) {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    } else if Node::opcode(node) == IrOpcode::kNumberRound {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Float64Round(lowering, node));
                    } else {
                        Self::ChangeOp(this, node, Self::Float64Op(this, node));
                    }
                }
            }
            IrOpcode::kSpeculativeBigIntAsIntN | IrOpcode::kSpeculativeBigIntAsUintN => {
                let is_asuintn = Node::opcode(node) == IrOpcode::kSpeculativeBigIntAsUintN;
                let p = *SpeculativeBigIntAsNParametersOf(Node::op(node));
                Self::ProcessInput_2(
                    this,
                    node,
                    0,
                    UseInfo::CheckedBigIntTruncatingWord64(*SpeculativeBigIntAsNParameters::feedback(&raw const p)),
                );
                Self::SetOutput_2(
                    this,
                    node,
                    machine_representation::kWord64,
                    if is_asuintn { Type::UnsignedBigInt64() } else { Type::SignedBigInt64() },
                );
                if Self::lower::<2>() {
                    if SpeculativeBigIntAsNParameters::bits(&raw const p) == 0 {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Type::UnsignedBigInt63(),
                                MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, 0),
                            ),
                        );
                    } else if SpeculativeBigIntAsNParameters::bits(&raw const p) == 64 {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &if is_asuintn { Type::UnsignedBigInt64() } else { Type::SignedBigInt64() },
                                Node::InputAt(node, 0),
                            ),
                        );
                    } else if is_asuintn {
                        let mask = 1u64
                            .wrapping_shl(SpeculativeBigIntAsNParameters::bits(&raw const p) as u32)
                            .wrapping_sub(1) as usize;
                        Self::ChangeUnaryToPureBinaryOp(
                            this,
                            node,
                            MachineOperatorBuilder::Word64And(SimplifiedLowering::machine(lowering)),
                            1,
                            MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, mask as isize),
                        );
                    } else {
                        // We truncate the value to N bits, but to correctly interpret
                        // negative values, we have to fill the top (64-N) bits with the
                        // sign. This is done by shifting the value left and then back
                        // with an arithmetic right shift. E.g. for {value} =
                        // 0..0'0001'1101 (29n) and N = 3: {shifted} is 1010'0000'0..0
                        // after left shift by 61 bits, {unshifted} is 1..1'1111'1101
                        // after arithmetic right shift by 61. This is the 64 bit
                        // representation of -3 we expect for the signed 3 bit integer
                        // 101.
                        let shift = 64i32.wrapping_sub(SpeculativeBigIntAsNParameters::bits(&raw const p)) as usize;
                        let value = Node::InputAt(node, 0);
                        let shifted = TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            MachineOperatorBuilder::Word64Shl(SimplifiedLowering::machine(lowering)),
                            value,
                            MachineGraph::Uint64Constant((*this).jsgraph_ as *mut MachineGraph, shift),
                        );
                        let unshifted = TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            MachineOperatorBuilder::Word64Sar(SimplifiedLowering::machine(lowering)),
                            shifted,
                            MachineGraph::Uint64Constant((*this).jsgraph_ as *mut MachineGraph, shift),
                        );
                        Self::ReplaceWithPureNode(this, node, unshifted);
                    }
                }
            }
            IrOpcode::kNumberAcos
            | IrOpcode::kNumberAcosh
            | IrOpcode::kNumberAsin
            | IrOpcode::kNumberAsinh
            | IrOpcode::kNumberAtan
            | IrOpcode::kNumberAtanh
            | IrOpcode::kNumberCos
            | IrOpcode::kNumberCosh
            | IrOpcode::kNumberExp
            | IrOpcode::kNumberExpm1
            | IrOpcode::kNumberLog
            | IrOpcode::kNumberLog1p
            | IrOpcode::kNumberLog2
            | IrOpcode::kNumberLog10
            | IrOpcode::kNumberCbrt
            | IrOpcode::kNumberSin
            | IrOpcode::kNumberSinh
            | IrOpcode::kNumberTan
            | IrOpcode::kNumberTanh => {
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kFloat64,
                    Type::Any(),
                );
                if Self::lower::<2>() {
                    Self::ChangeOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberSign => {
                if Self::InputIs(this, node, Type::Signed32()) {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Int32Sign(lowering, node));
                    }
                } else {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Float64Sign(lowering, node));
                    }
                }
            }
            IrOpcode::kNumberSilenceNaN => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::OrderedNumber()) {
                    // No need to silence anything if the input cannot be NaN.
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    let mode = SilenceNanModeOf(Node::op(node));
                    if mode == silence_nan_mode::kPreserveUndefined
                        && Type::Maybe(&raw const input_type, Type::Undefined())
                    {
                        Self::VisitUnop_2(
                            this,
                            node,
                            UseInfo::TruncatingFloat64OrUndefined(kDistinguishZeros),
                            machine_representation::kFloat64,
                            Type::Any(),
                        );
                        // We preserve NumberSilenceNaN here and lower in graph builder.
                    } else {
                        Self::VisitUnop_2(
                            this,
                            node,
                            UseInfo::TruncatingFloat64(kDistinguishZeros),
                            machine_representation::kFloat64,
                            Type::Any(),
                        );
                        if Self::lower::<2>() {
                            Self::ChangeOp(this, node, Self::Float64Op(this, node));
                        }
                    }
                }
            }
            IrOpcode::kNumberSqrt => {
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kFloat64,
                    Type::Any(),
                );
                if Self::lower::<2>() {
                    Self::ChangeOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberToBoolean => {
                // For NumberToBoolean we don't care whether the input is 0 or
                // -0, since both of them are mapped to false anyways, so we
                // can generally pass kIdentifyZeros truncation.
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::Integral32OrMinusZeroOrNaN()) {
                    // 0, -0 and NaN all map to false, so we can safely truncate
                    // all of them to zero here.
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        SimplifiedLowering::DoIntegral32ToBit(lowering, node);
                    }
                } else if Type::Is(&raw const input_type, Type::OrderedNumber()) {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kIdentifyZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        SimplifiedLowering::DoOrderedNumberToBit(lowering, node);
                    }
                } else {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kIdentifyZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        SimplifiedLowering::DoNumberToBit(lowering, node);
                    }
                }
            }
            IrOpcode::kNumberToInt32 => {
                // Just change representation if necessary.
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<2>() {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kNumberToString => {
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kNumberToUint32 => {
                // Just change representation if necessary.
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<2>() {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kNumberToUint8Clamped => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, (*(*this).type_cache_).kUint8OrMinusZeroOrNaN) {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else if Type::Is(&raw const input_type, Type::Unsigned32OrMinusZeroOrNaN()) {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        SimplifiedLowering::DoUnsigned32ToUint8Clamped(lowering, node);
                    }
                } else if Type::Is(&raw const input_type, Type::Signed32OrMinusZeroOrNaN()) {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        SimplifiedLowering::DoSigned32ToUint8Clamped(lowering, node);
                    }
                } else if Type::Is(&raw const input_type, (*(*this).type_cache_).kIntegerOrMinusZeroOrNaN) {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        SimplifiedLowering::DoIntegerToUint8Clamped(lowering, node);
                    }
                } else {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        SimplifiedLowering::DoNumberToUint8Clamped(lowering, node);
                    }
                }
            }
            IrOpcode::kIntegral32OrMinusZeroToBigInt => {
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::Word64(kIdentifyZeros),
                    machine_representation::kWord64,
                    Type::Any(),
                );
                if Self::lower::<2>() {
                    Self::DeferReplacement(
                        this,
                        node,
                        Self::InsertTypeOverrideForVerifier(
                            this,
                            &NodeProperties::GetType(node),
                            Node::InputAt(node, 0),
                        ),
                    );
                }
            }
            IrOpcode::kReferenceEqual => {
                Self::VisitBinop_2(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
                if Self::lower::<2>() {
                    Self::ChangeOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Equal(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kSameValueNumbersOnly => {
                Self::VisitBinop_2(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kSameValue => {
                if truncation.IsUnused() {
                    Self::VisitUnused_2(this, node, UseInfo::None_());
                    return;
                }
                if Self::BothInputsAre(this, node, Type::Number()) {
                    Self::VisitBinop_2(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::NumberSameValue(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::VisitBinop_2(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                }
            }
            IrOpcode::kTypeOf => {
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kNewConsString => {
                Self::ProcessInput_2(this, node, 0, UseInfo::TruncatingWord32()); // length
                Self::ProcessInput_2(this, node, 1, UseInfo::AnyTagged()); // first
                Self::ProcessInput_2(this, node, 2, UseInfo::AnyTagged()); // second
                Self::SetOutput_2(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kSpeculativeBigIntAdd
            | IrOpcode::kSpeculativeBigIntSubtract
            | IrOpcode::kSpeculativeBigIntMultiply
            | IrOpcode::kSpeculativeBigIntDivide
            | IrOpcode::kSpeculativeBigIntModulus
            | IrOpcode::kSpeculativeBigIntBitwiseAnd
            | IrOpcode::kSpeculativeBigIntBitwiseOr
            | IrOpcode::kSpeculativeBigIntBitwiseXor
            | IrOpcode::kSpeculativeBigIntShiftLeft
            | IrOpcode::kSpeculativeBigIntShiftRight => {
                'case: {
                    'case2: {
                        'case3: {
                            match on_1 {
                                IrOpcode::kSpeculativeBigIntAdd
                                | IrOpcode::kSpeculativeBigIntSubtract
                                | IrOpcode::kSpeculativeBigIntMultiply => {}
                                IrOpcode::kSpeculativeBigIntDivide | IrOpcode::kSpeculativeBigIntModulus => {
                                    break 'case3;
                                }
                                IrOpcode::kSpeculativeBigIntBitwiseAnd
                                | IrOpcode::kSpeculativeBigIntBitwiseOr
                                | IrOpcode::kSpeculativeBigIntBitwiseXor => break 'case2,
                                _ => break 'case,
                            }
                            if truncation.IsUnused() && Self::BothInputsAre(this, node, Type::BigInt()) {
                                Self::VisitUnused_2(this, node, UseInfo::None_());
                                return;
                            }
                            if Is64() && truncation.IsUsedAsWord64() {
                                Self::VisitBinop_2(
                                    this,
                                    node,
                                    UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                                    machine_representation::kWord64,
                                    Type::Any(),
                                );
                                if Self::lower::<2>() {
                                    Self::ChangeToPureOp(this, node, Self::Int64Op(this, node));
                                }
                                return;
                            }
                            let hint = BigIntOperationHintOf(Node::op(node));
                            match hint {
                                big_int_operation_hint::kBigInt64 => {
                                    Self::VisitBinop_2(
                                        this,
                                        node,
                                        UseInfo::CheckedBigInt64AsWord64(FeedbackSource::new()),
                                        machine_representation::kWord64,
                                        Type::SignedBigInt64(),
                                    );
                                    if Self::lower::<2>() {
                                        Self::ChangeOp(this, node, Self::Int64OverflowOp(this, node));
                                    }
                                    return;
                                }
                                big_int_operation_hint::kBigInt => {
                                    Self::VisitBinop_2(
                                        this,
                                        node,
                                        UseInfo::CheckedBigIntAsTaggedPointer(FeedbackSource::new()),
                                        machine_representation::kTaggedPointer,
                                        Type::Any(),
                                    );
                                    if Self::lower::<2>() {
                                        Self::ChangeOp(this, node, Self::BigIntOp(this, node));
                                    }
                                    return;
                                }
                                _ => {}
                            }
                        }
                        if truncation.IsUnused() && Self::BothInputsAre(this, node, Type::BigInt()) {
                            Self::VisitUnused_2(this, node, UseInfo::None_());
                            return;
                        }
                        let hint = BigIntOperationHintOf(Node::op(node));
                        match hint {
                            big_int_operation_hint::kBigInt64 => {
                                Self::VisitBinop_2(
                                    this,
                                    node,
                                    UseInfo::CheckedBigInt64AsWord64(FeedbackSource::new()),
                                    machine_representation::kWord64,
                                    Type::SignedBigInt64(),
                                );
                                if Self::lower::<2>() {
                                    Self::ChangeOp(this, node, Self::Int64OverflowOp(this, node));
                                }
                                return;
                            }
                            big_int_operation_hint::kBigInt => {
                                Self::VisitBinop_2(
                                    this,
                                    node,
                                    UseInfo::CheckedBigIntAsTaggedPointer(FeedbackSource::new()),
                                    machine_representation::kTaggedPointer,
                                    Type::Any(),
                                );
                                if Self::lower::<2>() {
                                    Self::ChangeOp(this, node, Self::BigIntOp(this, node));
                                }
                                return;
                            }
                            _ => {}
                        }
                    }
                    if truncation.IsUnused() && Self::BothInputsAre(this, node, Type::BigInt()) {
                        Self::VisitUnused_2(this, node, UseInfo::None_());
                        return;
                    }
                    if Is64() && truncation.IsUsedAsWord64() {
                        Self::VisitBinop_2(
                            this,
                            node,
                            UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                            machine_representation::kWord64,
                            Type::Any(),
                        );
                        if Self::lower::<2>() {
                            Self::ChangeToPureOp(this, node, Self::Int64Op(this, node));
                        }
                        return;
                    }
                    let hint = BigIntOperationHintOf(Node::op(node));
                    match hint {
                        big_int_operation_hint::kBigInt64 => {
                            Self::VisitBinop_2(
                                this,
                                node,
                                UseInfo::CheckedBigInt64AsWord64(FeedbackSource::new()),
                                machine_representation::kWord64,
                                Type::SignedBigInt64(),
                            );
                            if Self::lower::<2>() {
                                Self::ChangeToPureOp(this, node, Self::Int64Op(this, node));
                            }
                            return;
                        }
                        big_int_operation_hint::kBigInt => {
                            Self::VisitBinop_2(
                                this,
                                node,
                                UseInfo::CheckedBigIntAsTaggedPointer(FeedbackSource::new()),
                                machine_representation::kTaggedPointer,
                                Type::Any(),
                            );
                            if Self::lower::<2>() {
                                Self::ChangeOp(this, node, Self::BigIntOp(this, node));
                            }
                            return;
                        }
                        _ => {}
                    }
                }
                if truncation.IsUnused() && Self::BothInputsAre(this, node, Type::BigInt()) {
                    Self::VisitUnused_2(this, node, UseInfo::None_());
                    return;
                }
                if Is64() && Self::TryOptimizeBigInt64Shift_2(this, node, truncation, lowering) {
                    return;
                }
                Self::VisitBinop_2(
                    this,
                    node,
                    UseInfo::CheckedBigIntAsTaggedPointer(FeedbackSource::new()),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
                if Self::lower::<2>() {
                    Self::ChangeOp(this, node, Self::BigIntOp(this, node));
                }
            }
            IrOpcode::kSpeculativeBigIntEqual
            | IrOpcode::kSpeculativeBigIntLessThan
            | IrOpcode::kSpeculativeBigIntLessThanOrEqual
            | IrOpcode::kSpeculativeBigIntNegate => {
                if matches!(
                    on_1,
                    IrOpcode::kSpeculativeBigIntEqual
                        | IrOpcode::kSpeculativeBigIntLessThan
                        | IrOpcode::kSpeculativeBigIntLessThanOrEqual
                ) {
                    // Loose equality can throw a TypeError when failing to cast an object
                    // operand to primitive.
                    if truncation.IsUnused() && Self::BothInputsAre(this, node, Type::BigInt()) {
                        Self::VisitUnused_2(this, node, UseInfo::None_());
                        return;
                    }
                    let hint = BigIntOperationHintOf(Node::op(node));
                    match hint {
                        big_int_operation_hint::kBigInt64 => {
                            Self::VisitBinop_2(
                                this,
                                node,
                                UseInfo::CheckedBigInt64AsWord64(FeedbackSource::new()),
                                machine_representation::kBit,
                                Type::Any(),
                            );
                            if Self::lower::<2>() {
                                Self::ChangeToPureOp(this, node, Self::Int64Op(this, node));
                            }
                            return;
                        }
                        big_int_operation_hint::kBigInt => {
                            Self::VisitBinop_2(
                                this,
                                node,
                                UseInfo::CheckedBigIntAsTaggedPointer(FeedbackSource::new()),
                                machine_representation::kTaggedPointer,
                                Type::Any(),
                            );
                            if Self::lower::<2>() {
                                Self::ChangeToPureOp(this, node, Self::BigIntOp(this, node));
                            }
                            return;
                        }
                        _ => {}
                    }
                }
                // NOTE: If truncation is Unused, we still need to preserve at least the
                // BigInt type check (see http://crbug.com/1431713 for some details).
                // We can use the standard lowering to word64 operations and have
                // following phases remove the unused truncation and subtraction
                // operations.
                if Is64() && truncation.IsUsedAsWord64() {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                        machine_representation::kWord64,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::ChangeUnaryToPureBinaryOp(
                            this,
                            node,
                            MachineOperatorBuilder::Int64Sub(SimplifiedLowering::machine(lowering)),
                            0,
                            MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, 0),
                        );
                    }
                } else {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::CheckedBigIntAsTaggedPointer(FeedbackSource::new()),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::ChangeToPureOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::BigIntNegate(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                }
            }
            IrOpcode::kStringConcat => {
                // TODO(turbofan): We currently depend on having this first length input
                // to make sure that the overflow check is properly scheduled before the
                // actual string concatenation. We should also use the length to pass it
                // to the builtin or decide in optimized code how to construct the
                // resulting string (i.e. cons string or sequential string).
                Self::ProcessInput_2(this, node, 0, UseInfo::TaggedSigned()); // length
                Self::ProcessInput_2(this, node, 1, UseInfo::AnyTagged()); // first
                Self::ProcessInput_2(this, node, 2, UseInfo::AnyTagged()); // second
                Self::SetOutput_2(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kStringEqual
            | IrOpcode::kStringLessThan
            | IrOpcode::kStringLessThanOrEqual
            | IrOpcode::kStringOrOddballStrictEqual => {
                Self::VisitBinop_2(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kStringCharCodeAt => {
                Self::VisitBinop_2_UseInfo(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    UseInfo::Word(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
            }
            IrOpcode::kStringCodePointAt => {
                Self::VisitBinop_2_UseInfo(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    UseInfo::Word(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
            }
            IrOpcode::kStringFromSingleCharCode => {
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kStringFromSingleCodePoint => {
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kStringFromCodePointAt => {
                Self::VisitBinop_2_UseInfo(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    UseInfo::Word(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kStringIndexOf => {
                Self::ProcessInput_2(this, node, 0, UseInfo::AnyTagged());
                Self::ProcessInput_2(this, node, 1, UseInfo::AnyTagged());
                Self::ProcessInput_2(this, node, 2, UseInfo::TaggedSigned());
                Self::SetOutput_2(this, node, machine_representation::kTaggedSigned, Type::Any());
            }
            IrOpcode::kStringLength | IrOpcode::kStringWrapperLength => {
                Self::VisitUnop_2(this, node, UseInfo::TaggedPointer(), machine_representation::kWord32, Type::Any());
            }
            IrOpcode::kTypedArrayLength => {
                Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), MachineType::PointerRepresentation(), Type::Any());
            }
            IrOpcode::kStringSubstring => {
                Self::ProcessInput_2(this, node, 0, UseInfo::AnyTagged());
                Self::ProcessInput_2(this, node, 1, UseInfo::TruncatingWord32());
                Self::ProcessInput_2(this, node, 2, UseInfo::TruncatingWord32());
                Self::SetOutput_2(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kStringToLowerCaseIntl | IrOpcode::kStringToUpperCaseIntl => {
                Self::ProcessInput_2(this, node, 0, UseInfo::AnyTagged());
                Self::ProcessInput_2(this, node, 1, UseInfo::TaggedPointer());
                Self::ProcessInput_2(this, node, 2, UseInfo::TaggedPointer());
                Self::SetOutput_2(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kStringLocaleCompareIntl => {
                Self::ProcessInput_2(this, node, 0, UseInfo::AnyTagged()); // localeCompareFn
                Self::ProcessInput_2(this, node, 1, UseInfo::AnyTagged()); // left
                Self::ProcessInput_2(this, node, 2, UseInfo::AnyTagged()); // right
                Self::ProcessInput_2(this, node, 3, UseInfo::AnyTagged()); // locales
                Self::ProcessInput_2(this, node, 4, UseInfo::TaggedPointer()); // context
                Self::ProcessInput_2(this, node, 5, UseInfo::TaggedPointer()); // frame_state
                Self::SetOutput_2(this, node, machine_representation::kTaggedSigned, Type::Any());
            }
            IrOpcode::kCheckBounds => {
                Self::VisitCheckBounds_2(this, node, lowering);
            }
            IrOpcode::kCheckHeapObject => {
                if Self::InputCannotBe(this, node, Type::SignedSmall()) {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                } else {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::CheckedHeapObjectAsTaggedPointer(FeedbackSource::new()),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                }
                if Self::lower::<2>() {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kCheckIf => {
                Self::ProcessInput_2(this, node, 0, UseInfo::Bool());
                Self::SetOutput_2(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kCheckInternalizedString => {
                Self::VisitCheck_2(this, node, Type::InternalizedString(), lowering);
            }
            IrOpcode::kCheckNumber => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::Number()) {
                    Self::VisitNoop_2(this, node, truncation, Type::Any());
                } else {
                    Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                }
            }
            IrOpcode::kCheckNumberOrUndefined => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let output_type = Type::Intersect(input_type, Type::NumberOrUndefined(), Self::zone(this));
                if Type::Is(&raw const input_type, Type::NumberOrUndefined()) {
                    if truncation.IsUnused() {
                        Self::VisitUnused_2(this, node, UseInfo::None_());
                    } else if truncation.TruncatesBooleanAndNullAndBigIntToNumber() {
                        Self::VisitUnop_2(
                            this,
                            node,
                            UseInfo::TruncatingFloat64OrUndefined(truncation.identify_zeros()),
                            machine_representation::kFloat64,
                            output_type,
                        );
                        if Self::lower::<2>() {
                            Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                        }
                    } else {
                        Self::VisitNoop_2(this, node, truncation, output_type);
                    }
                } else {
                    Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, output_type);
                }
            }
            IrOpcode::kCheckNumberFitsInt32 => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::Signed32()) {
                    Self::VisitNoop_2(this, node, truncation, Type::Any());
                } else {
                    Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                }
            }
            IrOpcode::kCheckReceiver => {
                Self::VisitCheck_2(this, node, Type::Receiver(), lowering);
            }
            IrOpcode::kCheckReceiverOrNullOrUndefined => {
                Self::VisitCheck_2(this, node, Type::ReceiverOrNullOrUndefined(), lowering);
            }
            IrOpcode::kCheckSmi => {
                let params = CheckParametersOf(Node::op(node));
                if SmiValuesAre32Bits() && truncation.IsUsedAsWord32() {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::CheckedSignedSmallAsWord32(kDistinguishZeros, *CheckParameters::feedback(params)),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                } else {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::CheckedSignedSmallAsTaggedSigned(
                            *CheckParameters::feedback(params),
                            kDistinguishZeros,
                        ),
                        machine_representation::kTaggedSigned,
                        Type::Any(),
                    );
                }
                if Self::lower::<2>() {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kCheckString => {
                let params = CheckParametersOf(Node::op(node));
                if Self::InputIs(this, node, Type::String_()) {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::CheckedHeapObjectAsTaggedPointer(*CheckParameters::feedback(params)),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                }
            }
            IrOpcode::kCheckStringOrStringWrapper => {
                let params = CheckParametersOf(Node::op(node));
                if Self::InputIs(this, node, Type::StringOrStringWrapper()) {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::CheckedHeapObjectAsTaggedPointer(*CheckParameters::feedback(params)),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                }
            }
            IrOpcode::kCheckStringOrOddball => {
                let params = CheckParametersOf(Node::op(node));
                if Self::InputIs(this, node, Type::StringOrOddball()) {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::CheckedHeapObjectAsTaggedPointer(*CheckParameters::feedback(params)),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                }
            }
            IrOpcode::kCheckSymbol => {
                Self::VisitCheck_2(this, node, Type::Symbol(), lowering);
            }
            IrOpcode::kAllocate => {
                Self::ProcessInput_2(this, node, 0, UseInfo::Word());
                Self::SetOutput_2(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kLoadFramePointer => {
                Self::SetOutput_2(this, node, MachineType::PointerRepresentation(), Type::Any());
            }
            IrOpcode::kLoadStackPointer => {
                Self::SetOutput_2(this, node, MachineType::PointerRepresentation(), Type::Any());
            }
            IrOpcode::kSetStackPointer => {
                Self::SetOutput_2(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kLoadMessage => {
                if truncation.IsUnused() {
                    Self::VisitUnused_2(this, node, UseInfo::None_());
                    return;
                }
                Self::VisitUnop_2(this, node, UseInfo::Word(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kStoreMessage => {
                Self::ProcessInput_2(this, node, 0, UseInfo::Word());
                Self::ProcessInput_2(this, node, 1, UseInfo::AnyTagged());
                Self::SetOutput_2(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kLoadFieldByIndex => {
                if truncation.IsUnused() {
                    Self::VisitUnused_2(this, node, UseInfo::None_());
                    return;
                }
                Self::VisitBinop_2_UseInfo(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    UseInfo::TruncatingWord32(),
                    machine_representation::kTagged,
                    Type::Any(),
                );
            }
            IrOpcode::kLoadDictionaryField => {
                Self::ProcessInput_2(this, node, 0, UseInfo::AnyTagged()); // lookup start object
                Self::ProcessInput_2(this, node, 1, UseInfo::AnyTagged()); // receiver
                Self::ProcessInput_2(this, node, 2, UseInfo::AnyTagged()); // context
                Self::ProcessInput_2(this, node, 3, UseInfo::AnyTagged()); // frame state
                Self::SetOutput_2(this, node, machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kLoadField => {
                if truncation.IsUnused() {
                    Self::VisitUnused_2(this, node, UseInfo::None_());
                    return;
                }
                let mut access = *FieldAccessOf(Node::op(node));
                let representation = access.machine_type.representation();
                Self::VisitUnop_2(this, node, UseInfoForBasePointer(&raw const access), representation, Type::Any());
            }
            IrOpcode::kStoreField => {
                let mut access = *FieldAccessOf(Node::op(node));
                let value_node = Node::InputAt(node, 1);
                let input_info = Self::GetInfo(this, value_node);
                let mut field_representation = access.machine_type.representation();
                // Convert to Smi if possible, such that we can avoid a write barrier.
                if field_representation == machine_representation::kTagged
                    && Type::Is(&Self::TypeOf(this, value_node), Type::SignedSmall())
                {
                    field_representation = machine_representation::kTaggedSigned;
                }
                let write_barrier_kind = Self::WriteBarrierKindFor_i32(
                    this,
                    access.base_is_tagged,
                    field_representation,
                    access.offset,
                    access.type_,
                    RepresentationSelector_NodeInfo::representation(input_info),
                    value_node,
                );
                Self::ProcessInput_2(this, node, 0, UseInfoForBasePointer(&raw const access));
                Self::ProcessInput_2(
                    this,
                    node,
                    1,
                    TruncatingUseInfoFromRepresentation(field_representation, &Type::Any()),
                );
                Self::SetOutput_2(this, node, machine_representation::kNone, Type::Any());
                if Self::lower::<2>() {
                    if write_barrier_kind < access.write_barrier_kind {
                        access.write_barrier_kind = write_barrier_kind;
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::StoreField(
                                JSGraph::simplified((*this).jsgraph_),
                                &raw const access,
                                true,
                            ),
                        );
                    }
                }
            }
            IrOpcode::kLoadElement => {
                if truncation.IsUnused() {
                    Self::VisitUnused_2(this, node, UseInfo::None_());
                    return;
                }
                let mut access = *ElementAccessOf(Node::op(node));
                Self::VisitBinop_2_UseInfo(
                    this,
                    node,
                    UseInfoForBasePointer_ElementAccess_ref(&raw const access),
                    UseInfo::Word(),
                    access.machine_type.representation(),
                    Type::Any(),
                );
            }
            IrOpcode::kLoadStackArgument => {
                if truncation.IsUnused() {
                    Self::VisitUnused_2(this, node, UseInfo::None_());
                    return;
                }
                Self::VisitBinop_2(this, node, UseInfo::Word(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kStoreElement => {
                let mut access = *ElementAccessOf(Node::op(node));
                let value_node = Node::InputAt(node, 2);
                let input_info = Self::GetInfo(this, value_node);
                let mut element_representation = access.machine_type.representation();
                // Convert to Smi if possible, such that we can avoid a write barrier.
                if element_representation == machine_representation::kTagged
                    && Type::Is(&Self::TypeOf(this, value_node), Type::SignedSmall())
                {
                    element_representation = machine_representation::kTaggedSigned;
                }
                let write_barrier_kind = Self::WriteBarrierKindFor(
                    this,
                    access.base_is_tagged,
                    element_representation,
                    access.type_,
                    RepresentationSelector_NodeInfo::representation(input_info),
                    value_node,
                );
                Self::ProcessInput_2(this, node, 0, UseInfoForBasePointer_ElementAccess_ref(&raw const access)); // base
                Self::ProcessInput_2(this, node, 1, UseInfo::Word()); // index
                Self::ProcessInput_2(
                    this,
                    node,
                    2,
                    TruncatingUseInfoFromRepresentation(element_representation, &raw const access.type_),
                ); // value
                Self::SetOutput_2(this, node, machine_representation::kNone, Type::Any());
                if Self::lower::<2>() {
                    if write_barrier_kind < access.write_barrier_kind {
                        access.write_barrier_kind = write_barrier_kind;
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::StoreElement(
                                JSGraph::simplified((*this).jsgraph_),
                                &raw const access,
                            ),
                        );
                    }
                }
            }
            IrOpcode::kNumberIsFloat64Hole => {
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kBit,
                    Type::Any(),
                );
            }
            IrOpcode::kTransitionAndStoreElement => {
                let value_type = Self::TypeOf(this, Node::InputAt(node, 2));
                Self::ProcessInput_2(this, node, 0, UseInfo::AnyTagged()); // array
                Self::ProcessInput_2(this, node, 1, UseInfo::Word()); // index
                if Type::Is(&raw const value_type, Type::SignedSmall()) {
                    Self::ProcessInput_2(this, node, 2, UseInfo::TruncatingWord32()); // value
                    if Self::lower::<2>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::StoreSignedSmallElement(Self::simplified(this)),
                        );
                    }
                } else if Type::Is(&raw const value_type, Type::Number()) {
                    Self::ProcessInput_2(this, node, 2, UseInfo::TruncatingFloat64(kDistinguishZeros)); // value
                    if Self::lower::<2>() {
                        let double_map = DoubleMapParameterOf(Node::op(node));
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::TransitionAndStoreNumberElement(
                                Self::simplified(this),
                                double_map,
                            ),
                        );
                    }
                } else if Type::Is(&raw const value_type, Type::NonNumber()) {
                    Self::ProcessInput_2(this, node, 2, UseInfo::AnyTagged()); // value
                    if Self::lower::<2>() {
                        let fast_map = FastMapParameterOf(Node::op(node));
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::TransitionAndStoreNonNumberElement(
                                Self::simplified(this),
                                fast_map,
                                value_type,
                            ),
                        );
                    }
                } else {
                    Self::ProcessInput_2(this, node, 2, UseInfo::AnyTagged()); // value
                }
                Self::SetOutput_2(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kLoadTypedElement => {
                let rep = MachineRepresentationFromArrayType(ExternalArrayTypeOf(Node::op(node)));
                Self::ProcessInput_2(this, node, 0, UseInfo::AnyTagged()); // buffer
                Self::ProcessInput_2(this, node, 1, UseInfo::AnyTagged()); // base pointer
                Self::ProcessInput_2(this, node, 2, UseInfo::Word()); // external pointer
                Self::ProcessInput_2(this, node, 3, UseInfo::Word()); // index
                Self::SetOutput_2(this, node, rep, Type::Any());
            }
            IrOpcode::kLoadDataViewElement => {
                let rep = MachineRepresentationFromArrayType(ExternalArrayTypeOf(Node::op(node)));
                Self::ProcessInput_2(this, node, 0, UseInfo::AnyTagged()); // object
                Self::ProcessInput_2(this, node, 1, UseInfo::Word()); // base
                Self::ProcessInput_2(this, node, 2, UseInfo::Word()); // index
                Self::ProcessInput_2(this, node, 3, UseInfo::Bool()); // little-endian
                Self::SetOutput_2(this, node, rep, Type::Any());
            }
            IrOpcode::kStoreTypedElement => {
                let rep = MachineRepresentationFromArrayType(ExternalArrayTypeOf(Node::op(node)));
                Self::ProcessInput_2(this, node, 0, UseInfo::AnyTagged()); // buffer
                Self::ProcessInput_2(this, node, 1, UseInfo::AnyTagged()); // base pointer
                Self::ProcessInput_2(this, node, 2, UseInfo::Word()); // external pointer
                Self::ProcessInput_2(this, node, 3, UseInfo::Word()); // index
                Self::ProcessInput_2(this, node, 4, TruncatingUseInfoFromRepresentation(rep, &Type::Any())); // value
                Self::SetOutput_2(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kStoreDataViewElement => {
                let rep = MachineRepresentationFromArrayType(ExternalArrayTypeOf(Node::op(node)));
                Self::ProcessInput_2(this, node, 0, UseInfo::AnyTagged()); // object
                Self::ProcessInput_2(this, node, 1, UseInfo::Word()); // base
                Self::ProcessInput_2(this, node, 2, UseInfo::Word()); // index
                Self::ProcessInput_2(this, node, 3, TruncatingUseInfoFromRepresentation(rep, &Type::Any())); // value
                Self::ProcessInput_2(this, node, 4, UseInfo::Bool()); // little-endian
                Self::SetOutput_2(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kConvertReceiver => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                Self::ProcessInput_2(this, node, 0, UseInfo::AnyTagged()); // object
                Self::ProcessInput_2(this, node, 1, UseInfo::AnyTagged()); // native_context
                Self::ProcessInput_2(this, node, 2, UseInfo::AnyTagged()); // global_proxy
                Self::SetOutput_2(this, node, machine_representation::kTaggedPointer, Type::Any());
                if Self::lower::<2>() {
                    // Try to optimize the {node} based on the input type.
                    if Type::Is(&raw const input_type, Type::Receiver()) {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    } else if Type::Is(&raw const input_type, Type::NullOrUndefined()) {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 2));
                    } else if !Type::Maybe(&raw const input_type, Type::NullOrUndefined()) {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::ConvertReceiver(
                                SimplifiedLowering::simplified(lowering),
                                convert_receiver_mode::kNotNullOrUndefined,
                            ),
                        );
                    }
                }
            }
            IrOpcode::kPlainPrimitiveToNumber => {
                if Self::InputIs(this, node, Type::Boolean()) {
                    Self::VisitUnop_2(this, node, UseInfo::Bool(), machine_representation::kWord32, Type::Any());
                    if Self::lower::<2>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertSemanticsHintForVerifier(this, Node::op(node), Node::InputAt(node, 0)),
                        );
                    }
                } else if Self::InputIs(this, node, Type::String_()) {
                    Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                    if Self::lower::<2>() {
                        Self::ChangeOp(this, node, SimplifiedOperatorBuilder::StringToNumber(Self::simplified(this)));
                    }
                } else if truncation.IsUsedAsWord32() && !truncation.check_safe_integer() {
                    if Self::InputIs(this, node, Type::NumberOrOddball()) {
                        Self::VisitUnop_2(
                            this,
                            node,
                            UseInfo::TruncatingWord32(),
                            machine_representation::kWord32,
                            Type::Any(),
                        );
                        if Self::lower::<2>() {
                            Self::DeferReplacement(
                                this,
                                node,
                                Self::InsertSemanticsHintForVerifier(this, Node::op(node), Node::InputAt(node, 0)),
                            );
                        }
                    } else {
                        Self::VisitUnop_2(
                            this,
                            node,
                            UseInfo::AnyTagged(),
                            machine_representation::kWord32,
                            Type::Any(),
                        );
                        if Self::lower::<2>() {
                            Self::ChangeOp(
                                this,
                                node,
                                SimplifiedOperatorBuilder::PlainPrimitiveToWord32(Self::simplified(this)),
                            );
                        }
                    }
                } else if truncation.TruncatesOddballAndBigIntToNumber() {
                    if Self::InputIs(this, node, Type::NumberOrOddball()) {
                        Self::VisitUnop_2(
                            this,
                            node,
                            UseInfo::TruncatingFloat64(kDistinguishZeros),
                            machine_representation::kFloat64,
                            Type::Any(),
                        );
                        if Self::lower::<2>() {
                            Self::DeferReplacement(
                                this,
                                node,
                                Self::InsertSemanticsHintForVerifier(this, Node::op(node), Node::InputAt(node, 0)),
                            );
                        }
                    } else {
                        Self::VisitUnop_2(
                            this,
                            node,
                            UseInfo::AnyTagged(),
                            machine_representation::kFloat64,
                            Type::Any(),
                        );
                        if Self::lower::<2>() {
                            Self::ChangeOp(
                                this,
                                node,
                                SimplifiedOperatorBuilder::PlainPrimitiveToFloat64(Self::simplified(this)),
                            );
                        }
                    }
                } else {
                    Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                }
            }
            IrOpcode::kSpeculativeToNumber => {
                let p = NumberOperationParametersOf(Node::op(node));
                match NumberOperationParameters::hint(p) {
                    number_operation_hint::kSignedSmall | number_operation_hint::kSignedSmallInputs => {
                        Self::VisitUnop_2(
                            this,
                            node,
                            CheckedUseInfoAsWord32FromHint(
                                NumberOperationParameters::hint(p),
                                kDistinguishZeros,
                                NumberOperationParameters::feedback(p),
                            ),
                            machine_representation::kWord32,
                            Type::Signed32(),
                        );
                    }
                    number_operation_hint::kAdditiveSafeInteger
                    | number_operation_hint::kNumber
                    | number_operation_hint::kNumberOrBoolean
                    | number_operation_hint::kNumberOrOddball => {
                        Self::VisitUnop_2(
                            this,
                            node,
                            CheckedUseInfoAsFloat64FromHint(
                                NumberOperationParameters::hint(p),
                                NumberOperationParameters::feedback(p),
                                kDistinguishZeros,
                            ),
                            machine_representation::kFloat64,
                            Type::Any(),
                        );
                    }
                    _ => {}
                }
                if Self::lower::<2>() {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kSpeculativeToBigInt => {
                if truncation.IsUnused() && Self::InputIs(this, node, Type::BigInt()) {
                    Self::VisitUnused_2(this, node, UseInfo::None_());
                    return;
                }
                if Is64() && truncation.IsUsedAsWord64() {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                        machine_representation::kWord64,
                        Type::Any(),
                    );
                } else {
                    let p = BigIntOperationParametersOf(Node::op(node));
                    match BigIntOperationParameters::hint(p) {
                        big_int_operation_hint::kBigInt64 => {
                            Self::VisitUnop_2(
                                this,
                                node,
                                UseInfo::CheckedBigInt64AsWord64(*BigIntOperationParameters::feedback(p)),
                                machine_representation::kWord64,
                                Type::Any(),
                            );
                        }
                        big_int_operation_hint::kBigInt => {
                            Self::VisitUnop_2(
                                this,
                                node,
                                UseInfo::CheckedBigIntAsTaggedPointer(*BigIntOperationParameters::feedback(p)),
                                machine_representation::kTaggedPointer,
                                Type::Any(),
                            );
                        }
                        _ => {}
                    }
                }
                if Self::lower::<2>() {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kObjectIsArrayBufferView => {
                // TODO(turbofan): Introduce a Type::ArrayBufferView?
                Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
            }
            IrOpcode::kObjectIsBigInt => {
                Self::VisitObjectIs_2(this, node, Type::BigInt(), lowering);
            }
            IrOpcode::kObjectIsCallable => {
                Self::VisitObjectIs_2(this, node, Type::Callable(), lowering);
            }
            IrOpcode::kObjectIsConstructor => {
                // TODO(turbofan): Introduce a Type::Constructor?
                Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
            }
            IrOpcode::kObjectIsDetectableCallable => {
                Self::VisitObjectIs_2(this, node, Type::DetectableCallable(), lowering);
            }
            IrOpcode::kObjectIsFiniteNumber => {
                let input_type = Self::GetUpperBound(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, (*(*this).type_cache_).kSafeInteger) {
                    Self::VisitUnop_2(this, node, UseInfo::None_(), machine_representation::kBit, Type::Any());
                    if Self::lower::<2>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::Maybe(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_2(this, node, UseInfo::Any(), machine_representation::kBit, Type::Any());
                    if Self::lower::<2>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::NumberIsFinite(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
                }
            }
            IrOpcode::kNumberIsFinite => {
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kBit,
                    Type::Any(),
                );
            }
            IrOpcode::kObjectIsSafeInteger => {
                let input_type = Self::GetUpperBound(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, (*(*this).type_cache_).kSafeInteger) {
                    Self::VisitUnop_2(this, node, UseInfo::None_(), machine_representation::kBit, Type::Any());
                    if Self::lower::<2>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::Maybe(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_2(this, node, UseInfo::Any(), machine_representation::kBit, Type::Any());
                    if Self::lower::<2>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::NumberIsSafeInteger(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
                }
            }
            IrOpcode::kNumberIsSafeInteger => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            IrOpcode::kObjectIsInteger => {
                let input_type = Self::GetUpperBound(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, (*(*this).type_cache_).kSafeInteger) {
                    Self::VisitUnop_2(this, node, UseInfo::None_(), machine_representation::kBit, Type::Any());
                    if Self::lower::<2>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::Maybe(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_2(this, node, UseInfo::Any(), machine_representation::kBit, Type::Any());
                    if Self::lower::<2>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::NumberIsInteger(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
                }
            }
            IrOpcode::kNumberIsInteger => {
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kBit,
                    Type::Any(),
                );
            }
            IrOpcode::kObjectIsMinusZero => {
                let input_type = Self::GetUpperBound(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::MinusZero()) {
                    Self::VisitUnop_2(this, node, UseInfo::None_(), machine_representation::kBit, Type::Any());
                    if Self::lower::<2>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::Maybe(&raw const input_type, Type::MinusZero()) {
                    Self::VisitUnop_2(this, node, UseInfo::Any(), machine_representation::kBit, Type::Any());
                    if Self::lower::<2>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::NumberIsMinusZero(Self::simplified(this)),
                        );
                    }
                } else {
                    Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
                }
            }
            IrOpcode::kObjectIsNaN => {
                let input_type = Self::GetUpperBound(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::NaN()) {
                    Self::VisitUnop_2(this, node, UseInfo::None_(), machine_representation::kBit, Type::Any());
                    if Self::lower::<2>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::Maybe(&raw const input_type, Type::NaN()) {
                    Self::VisitUnop_2(this, node, UseInfo::Any(), machine_representation::kBit, Type::Any());
                    if Self::lower::<2>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::ChangeOp(this, node, SimplifiedOperatorBuilder::NumberIsNaN(Self::simplified(this)));
                    }
                } else {
                    Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
                }
            }
            IrOpcode::kNumberIsNaN => {
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kBit,
                    Type::Any(),
                );
            }
            IrOpcode::kObjectIsNonCallable => {
                Self::VisitObjectIs_2(this, node, Type::NonCallable(), lowering);
            }
            IrOpcode::kObjectIsNumber => {
                Self::VisitObjectIs_2(this, node, Type::Number(), lowering);
            }
            IrOpcode::kObjectIsReceiver => {
                Self::VisitObjectIs_2(this, node, Type::Receiver(), lowering);
            }
            IrOpcode::kObjectIsSmi => {
                // TODO(turbofan): Optimize based on input representation.
                Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
            }
            IrOpcode::kObjectIsString => {
                Self::VisitObjectIs_2(this, node, Type::String_(), lowering);
            }
            IrOpcode::kObjectIsSymbol => {
                Self::VisitObjectIs_2(this, node, Type::Symbol(), lowering);
            }
            IrOpcode::kObjectIsUndetectable => {
                Self::VisitObjectIs_2(this, node, Type::Undetectable(), lowering);
            }
            IrOpcode::kArgumentsLength | IrOpcode::kRestLength => {
                Self::SetOutput_2(this, node, machine_representation::kTaggedSigned, Type::Any());
            }
            IrOpcode::kNewDoubleElements | IrOpcode::kNewSmiOrObjectElements => {
                Self::VisitUnop_2(this, node, UseInfo::Word(), machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kNewArgumentsElements => {
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::TaggedSigned(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kCheckFloat64Hole => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let mode = CheckFloat64HoleParameters::mode(CheckFloat64HoleParametersOf(Node::op(node)));
                if mode == check_float64_hole_mode::kAllowReturnHole {
                    // If {mode} is allow-return-hole _and_ the {truncation}
                    // identifies NaN and undefined, we can just pass along
                    // the {truncation} and completely wipe the {node}.
                    if truncation.IsUnused() {
                        Self::VisitUnused_2(this, node, UseInfo::None_());
                        return;
                    }
                    if truncation.TruncatesOddballAndBigIntToNumber() {
                        Self::VisitUnop_2(
                            this,
                            node,
                            UseInfo::TruncatingFloat64(kDistinguishZeros),
                            machine_representation::kFloat64,
                            Type::Any(),
                        );
                        if Self::lower::<2>() {
                            Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                        }
                        return;
                    }
                }
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::new(
                        machine_representation::kFloat64,
                        Truncation::Any(kDistinguishZeros, false),
                        type_check_kind::kNone,
                        FeedbackSource::new(),
                    ),
                    machine_representation::kFloat64,
                    Type::Number(),
                );
                if Self::lower::<2>() && Type::Is(&raw const input_type, Type::Number()) {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kChangeFloat64HoleToTagged => {
                // If the {truncation} identifies NaN and undefined, we can just pass
                // along the {truncation} and completely wipe the {node}.
                if truncation.IsUnused() {
                    Self::VisitUnused_2(this, node, UseInfo::None_());
                    return;
                }
                if truncation.TruncatesOddballAndBigIntToNumber() {
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                    return;
                }
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::new(
                        machine_representation::kFloat64,
                        Truncation::Any(kDistinguishZeros, false),
                        type_check_kind::kNone,
                        FeedbackSource::new(),
                    ),
                    machine_representation::kTagged,
                    Type::Any(),
                );
            }
            IrOpcode::kChangeFloat64OrUndefinedOrHoleToTagged => {
                // TODO(nicohartmann): Consider using truncation.
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::new(
                        machine_representation::kFloat64,
                        Truncation::BooleanAndNullAndBigIntToNumber(kDistinguishZeros),
                        type_check_kind::kNone,
                        FeedbackSource::new(),
                    ),
                    machine_representation::kTagged,
                    Type::Any(),
                );
            }
            IrOpcode::kCheckNotTaggedHole => {
                Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kCheckClosure => {
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::CheckedHeapObjectAsTaggedPointer(FeedbackSource::new()),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kConvertTaggedHoleToUndefined => {
                if Self::InputIs(this, node, Type::NumberOrHole())
                    && truncation.IsUsedAsWord32()
                    && !truncation.check_safe_integer()
                {
                    // Propagate the Word32 truncation.
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else if Self::InputIs(this, node, Type::NumberOrHole())
                    && truncation.TruncatesOddballAndBigIntToNumber()
                {
                    // Propagate the Float64 truncation.
                    Self::VisitUnop_2(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else if Self::InputIs(this, node, Type::NumberOrUndefinedOrHole())
                    && truncation.TruncatesBooleanAndNullAndBigIntToNumber()
                {
                    Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                } else if Self::InputIs(this, node, Type::NonInternal()) {
                    Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                    if Self::lower::<2>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    // TODO(turbofan): Add a (Tagged) truncation that identifies hole
                    // and undefined, i.e. for a[i] === obj cases.
                    Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                }
            }
            IrOpcode::kCheckEqualsSymbol | IrOpcode::kCheckEqualsInternalizedString => {
                Self::VisitBinop_2(this, node, UseInfo::AnyTagged(), machine_representation::kNone, Type::Any());
            }
            IrOpcode::kMapGuard => {
                // Eliminate MapGuard nodes here.
                Self::VisitUnused_2(this, node, UseInfo::None_());
            }
            IrOpcode::kCheckMaps => {
                let p = CheckMapsParametersOf(Node::op(node));
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::CheckedHeapObjectAsTaggedPointer(*CheckMapsParameters::feedback(p)),
                    machine_representation::kNone,
                    Type::Any(),
                );
            }
            IrOpcode::kCheckHomomorphic => {
                let p = CheckHomomorphicParametersOf(Node::op(node));
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::CheckedHeapObjectAsTaggedPointer(*CheckHomomorphicParameters::feedback(p)),
                    machine_representation::kNone,
                    Type::Any(),
                );
            }
            IrOpcode::kTransitionElementsKind => {
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::CheckedHeapObjectAsTaggedPointer(FeedbackSource::new()),
                    machine_representation::kNone,
                    Type::Any(),
                );
            }
            IrOpcode::kTransitionElementsKindOrCheckMap => {
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::CheckedHeapObjectAsTaggedPointer(FeedbackSource::new()),
                    machine_representation::kNone,
                    Type::Any(),
                );
            }
            IrOpcode::kCompareMaps => {
                Self::VisitUnop_2(
                    this,
                    node,
                    UseInfo::CheckedHeapObjectAsTaggedPointer(FeedbackSource::new()),
                    machine_representation::kBit,
                    Type::Any(),
                );
            }
            IrOpcode::kEnsureWritableFastElements => {
                Self::VisitBinop_2(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kMaybeGrowFastElements => {
                Self::ProcessInput_2(this, node, 0, UseInfo::AnyTagged()); // object
                Self::ProcessInput_2(this, node, 1, UseInfo::AnyTagged()); // elements
                Self::ProcessInput_2(this, node, 2, UseInfo::TruncatingWord32()); // index
                Self::ProcessInput_2(this, node, 3, UseInfo::TruncatingWord32()); // length
                Self::SetOutput_2(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kDateNow => {
                Self::VisitInputs_2(this, node);
                Self::SetOutput_2(this, node, machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kDoubleArrayMax => {
                Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kDoubleArrayMin => {
                Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kFrameState => {
                Self::VisitFrameState_2(this, FrameState::new(node));
            }
            IrOpcode::kStateValues => {
                Self::VisitStateValues_2(this, node);
            }
            IrOpcode::kObjectState => {
                Self::VisitObjectState_2(this, node);
            }
            IrOpcode::kObjectId => {
                Self::SetOutput_2(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kTypeGuard => {
                if truncation.IsUnused() {
                    Self::VisitUnused_2(this, node, UseInfo::None_());
                    return;
                }
                // We just get rid of the sigma here, choosing the best representation
                // for the sigma's type.
                let type_ = Self::TypeOf(this, node);
                let representation = Self::GetOutputInfoForPhi(this, type_, truncation);
                // Here we pretend that the input has the sigma's type for the
                // conversion.
                let use_ = UseInfo::new(representation, truncation, type_check_kind::kNone, FeedbackSource::new());
                if !Self::propagate::<2>() {
                    if Self::lower::<2>() {
                        Self::ConvertInput(this, node, 0, use_, type_);
                    }
                }
                Self::SetOutput_2(this, node, representation, Type::Any());
            }
            IrOpcode::kFinishRegion => {
                Self::VisitInputs_2(this, node);
                // Assume the output is tagged pointer.
                Self::SetOutput_2(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kReturn => {
                Self::VisitReturn_2(this, node);
                // Assume the output is tagged.
                Self::SetOutput_2(this, node, machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kFindOrderedHashMapEntry => {
                let key_type = Self::TypeOf(this, Node::InputAt(node, 1));
                if Type::Is(&raw const key_type, Type::Signed32OrMinusZero()) {
                    Self::VisitBinop_2_UseInfo(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        UseInfo::TruncatingWord32(),
                        MachineType::PointerRepresentation(),
                        Type::Any(),
                    );
                    if Self::lower::<2>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::FindOrderedHashMapEntryForInt32Key(
                                SimplifiedLowering::simplified(lowering),
                            ),
                        );
                    }
                } else {
                    Self::VisitBinop_2(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        machine_representation::kTaggedSigned,
                        Type::Any(),
                    );
                }
            }
            IrOpcode::kFindOrderedHashSetEntry => {
                Self::VisitBinop_2(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    machine_representation::kTaggedSigned,
                    Type::Any(),
                );
            }
            IrOpcode::kWeakCollectionGet => {
                Self::VisitBinop_2(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kFastApiCall => {
                Self::VisitFastApiCall_2(this, node, lowering);
            }
            // Operators with all inputs tagged and no or tagged output have uniform
            // handling.
            IrOpcode::kEnd
            | IrOpcode::kIfSuccess
            | IrOpcode::kIfException
            | IrOpcode::kIfTrue
            | IrOpcode::kIfFalse
            | IrOpcode::kIfValue
            | IrOpcode::kIfDefault
            | IrOpcode::kDeoptimize
            | IrOpcode::kEffectPhi
            | IrOpcode::kTerminate
            | IrOpcode::kCheckpoint
            | IrOpcode::kLoop
            | IrOpcode::kMerge
            | IrOpcode::kThrow
            | IrOpcode::kBeginRegion
            | IrOpcode::kProjection
            | IrOpcode::kOsrValue
            | IrOpcode::kArgumentsElementsState
            | IrOpcode::kArgumentsLengthState
            | IrOpcode::kUnreachable
            | IrOpcode::kRuntimeAbort
            | IrOpcode::kJSEqual
            | IrOpcode::kJSStrictEqual
            | IrOpcode::kJSLessThan
            | IrOpcode::kJSGreaterThan
            | IrOpcode::kJSLessThanOrEqual
            | IrOpcode::kJSGreaterThanOrEqual
            | IrOpcode::kJSBitwiseOr
            | IrOpcode::kJSBitwiseXor
            | IrOpcode::kJSBitwiseAnd
            | IrOpcode::kJSShiftLeft
            | IrOpcode::kJSShiftRight
            | IrOpcode::kJSShiftRightLogical
            | IrOpcode::kJSAdd
            | IrOpcode::kJSSubtract
            | IrOpcode::kJSMultiply
            | IrOpcode::kJSDivide
            | IrOpcode::kJSModulus
            | IrOpcode::kJSExponentiate
            | IrOpcode::kJSHasInPrototypeChain
            | IrOpcode::kJSInstanceOf
            | IrOpcode::kJSOrdinaryHasInstance
            | IrOpcode::kJSCloneObject
            | IrOpcode::kJSCreate
            | IrOpcode::kJSCreateArguments
            | IrOpcode::kJSCreateArray
            | IrOpcode::kJSCreateArrayFromIterable
            | IrOpcode::kJSCreateArrayIterator
            | IrOpcode::kJSCreateAsyncFunctionObject
            | IrOpcode::kJSCreateBoundFunction
            | IrOpcode::kJSCreateClosure
            | IrOpcode::kJSCreateCollectionIterator
            | IrOpcode::kJSCreateEmptyLiteralArray
            | IrOpcode::kJSCreateEmptyLiteralObject
            | IrOpcode::kJSCreateGeneratorObject
            | IrOpcode::kJSCreateIterResultObject
            | IrOpcode::kJSCreateKeyValueArray
            | IrOpcode::kJSCreateLiteralArray
            | IrOpcode::kJSCreateLiteralObject
            | IrOpcode::kJSCreateLiteralRegExp
            | IrOpcode::kJSCreateObject
            | IrOpcode::kJSCreateStringWrapper
            | IrOpcode::kJSCreatePromise
            | IrOpcode::kJSCreateStringIterator
            | IrOpcode::kJSCreateTypedArray
            | IrOpcode::kJSGetTemplateObject
            | IrOpcode::kJSLoadProperty
            | IrOpcode::kJSLoadNamed
            | IrOpcode::kJSLoadNamedFromSuper
            | IrOpcode::kJSLoadGlobal
            | IrOpcode::kJSSetKeyedProperty
            | IrOpcode::kJSDefineKeyedOwnProperty
            | IrOpcode::kJSSetNamedProperty
            | IrOpcode::kJSSetPrototypeProperties
            | IrOpcode::kJSDefineNamedOwnProperty
            | IrOpcode::kJSStoreGlobal
            | IrOpcode::kJSDefineKeyedOwnPropertyInLiteral
            | IrOpcode::kJSStoreInArrayLiteral
            | IrOpcode::kJSDeleteProperty
            | IrOpcode::kJSHasProperty
            | IrOpcode::kJSGetSuperConstructor
            | IrOpcode::kJSFindNonDefaultConstructorOrConstruct
            | IrOpcode::kJSHasContextExtension
            | IrOpcode::kJSLoadContextNoCell
            | IrOpcode::kJSLoadContext
            | IrOpcode::kJSStoreContextNoCell
            | IrOpcode::kJSStoreContext
            | IrOpcode::kJSCreateFunctionContext
            | IrOpcode::kJSCreateCatchContext
            | IrOpcode::kJSCreateWithContext
            | IrOpcode::kJSCreateBlockContext
            | IrOpcode::kJSCall
            | IrOpcode::kJSCallForwardVarargs
            | IrOpcode::kJSCallWithArrayLike
            | IrOpcode::kJSCallWithSpread
            | IrOpcode::kJSWasmCall
            | IrOpcode::kJSConstructForwardVarargs
            | IrOpcode::kJSConstructForwardAllArgs
            | IrOpcode::kJSConstruct
            | IrOpcode::kJSConstructWithArrayLike
            | IrOpcode::kJSConstructWithSpread
            | IrOpcode::kJSAsyncFunctionAwait
            | IrOpcode::kJSAsyncFunctionEnter
            | IrOpcode::kJSAsyncFunctionReject
            | IrOpcode::kJSAsyncFunctionResolve
            | IrOpcode::kJSCallRuntime
            | IrOpcode::kJSDetachContextCell
            | IrOpcode::kJSForInEnumerate
            | IrOpcode::kJSForInNext
            | IrOpcode::kJSForInPrepare
            | IrOpcode::kJSGetIterator
            | IrOpcode::kJSForOfNext
            | IrOpcode::kJSLoadMessage
            | IrOpcode::kJSStoreMessage
            | IrOpcode::kJSLoadModule
            | IrOpcode::kJSStoreModule
            | IrOpcode::kJSGetImportMeta
            | IrOpcode::kJSGeneratorStore
            | IrOpcode::kJSGeneratorRestoreContinuation
            | IrOpcode::kJSGeneratorRestoreContextNoCell
            | IrOpcode::kJSGeneratorRestoreRegister
            | IrOpcode::kJSGeneratorRestoreInputOrDebugPos
            | IrOpcode::kJSFulfillPromise
            | IrOpcode::kJSPerformPromiseThen
            | IrOpcode::kJSPromiseResolve
            | IrOpcode::kJSRejectPromise
            | IrOpcode::kJSResolvePromise
            | IrOpcode::kJSStackCheck
            | IrOpcode::kJSObjectIsArray
            | IrOpcode::kJSRegExpTest
            | IrOpcode::kJSDebugger
            | IrOpcode::kJSBitwiseNot
            | IrOpcode::kJSDecrement
            | IrOpcode::kJSIncrement
            | IrOpcode::kJSNegate
            | IrOpcode::kJSToLength
            | IrOpcode::kJSToName
            | IrOpcode::kJSToObject
            | IrOpcode::kJSToString
            | IrOpcode::kJSParseInt => {
                if Node::opcode(node) == IrOpcode::kJSWasmCall {
                    Self::VisitJSWasmCall_2(this, node, lowering);
                    return;
                }
                Self::VisitInputs_2(this, node);
                // Assume the output is tagged.
                Self::SetOutput_2(this, node, machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kDeadValue => {
                Self::ProcessInput_2(this, node, 0, UseInfo::Any());
                Self::SetOutput_2(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kMemoryBarrier => {
                Self::SetOutput_2(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kMajorGCForCompilerTesting => {
                Self::SetOutput_2(this, node, machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kStaticAssert => {
                Self::VisitUnop_2(this, node, UseInfo::Bool(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kAssertType => {
                Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kVerifyType => {
                let inputType = Self::TypeOf(this, Node::InputAt(node, 0));
                Self::VisitUnop_2(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, inputType);
                if Self::lower::<2>() {
                    if Type::CanBeAsserted(&raw const inputType) {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::AssertType(Self::simplified(this), inputType),
                        );
                    } else {
                        if !(*v8_flags.p()).fuzzing.to_bool() {
                            rt::fatal!(V8_Fatal, c"%%VerifyType: unsupported type");
                        }
                        Self::DisconnectFromEffectAndControl(this, node);
                    }
                }
            }
            IrOpcode::kCheckTurboshaftTypeOf => {
                let info = Self::GetInfo(this, Node::InputAt(node, 0));
                let input_rep = RepresentationSelector_NodeInfo::representation(info);
                Self::ProcessInput_2(
                    this,
                    node,
                    0,
                    UseInfo::new(input_rep, Truncation::None_(), type_check_kind::kNone, FeedbackSource::new()),
                );
                Self::ProcessInput_2(this, node, 1, UseInfo::Any());
                Self::SetOutput_2(this, node, input_rep, Type::Any());
            }
            IrOpcode::kDebugBreak => {}
            // Nodes from machine graphs.
            IrOpcode::kEnterMachineGraph => {
                let use_info = *OpParameter::<UseInfo, compiler_OpEqualTo_686cf<UseInfo>, compiler_OpHash_b52b5<UseInfo>>(
                    Node::op(node),
                );
                Self::ProcessInput_2(this, node, 0, use_info);
                Self::SetOutput_2(this, node, UseInfo::representation(&raw const use_info), Type::Any());
                if Self::lower::<2>() {
                    Self::DeferReplacement(
                        this,
                        node,
                        Self::InsertTypeOverrideForVerifier(this, &Type::Machine(), Node::InputAt(node, 0)),
                    );
                }
            }
            IrOpcode::kExitMachineGraph => {
                Self::ProcessInput_2(this, node, 0, UseInfo::Any());
                let p = ExitMachineGraphParametersOf(Node::op(node));
                Self::SetOutput_2(
                    this,
                    node,
                    (*p).output_representation(),
                    *ExitMachineGraphParameters::output_type(p),
                );
                if Self::lower::<2>() {
                    Self::DeferReplacement(
                        this,
                        node,
                        Self::InsertTypeOverrideForVerifier(
                            this,
                            ExitMachineGraphParameters::output_type(p),
                            Node::InputAt(node, 0),
                        ),
                    );
                }
            }
            IrOpcode::kInt32Add
            | IrOpcode::kInt32LessThanOrEqual
            | IrOpcode::kInt32Sub
            | IrOpcode::kUint32LessThan
            | IrOpcode::kUint32LessThanOrEqual
            | IrOpcode::kUint64LessThan
            | IrOpcode::kUint64LessThanOrEqual
            | IrOpcode::kUint32Div
            | IrOpcode::kWord32And
            | IrOpcode::kWord32Equal
            | IrOpcode::kWord32Or
            | IrOpcode::kWord32Shl
            | IrOpcode::kWord32Shr => {
                let mut i: i32 = 0;
                while i < Node::InputCount(node) {
                    Self::ProcessInput_2(this, node, i, UseInfo::Any());
                    i += 1;
                }
                Self::SetOutput_2(this, node, machine_representation::kWord32, Type::Any());
            }
            IrOpcode::kInt64Add
            | IrOpcode::kInt64Sub
            | IrOpcode::kUint64Div
            | IrOpcode::kWord64And
            | IrOpcode::kWord64Shl
            | IrOpcode::kWord64Shr
            | IrOpcode::kChangeUint32ToUint64 => {
                let mut i: i32 = 0;
                while i < Node::InputCount(node) {
                    Self::ProcessInput_2(this, node, i, UseInfo::Any());
                    i += 1;
                }
                Self::SetOutput_2(this, node, machine_representation::kWord64, Type::Any());
            }
            IrOpcode::kLoad => {
                let mut i: i32 = 0;
                while i < Node::InputCount(node) {
                    Self::ProcessInput_2(this, node, i, UseInfo::Any());
                    i += 1;
                }
                Self::SetOutput_2(this, node, LoadRepresentationOf(Node::op(node)).representation(), Type::Any());
            }
            IrOpcode::kGetContinuationPreservedEmbedderData => {
                Self::SetOutput_2(this, node, machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kSetContinuationPreservedEmbedderData => {
                Self::ProcessInput_2(this, node, 0, UseInfo::AnyTagged());
                Self::SetOutput_2(this, node, machine_representation::kNone, Type::Any());
            }
            _ => {
                V8_Fatal(
                    c"Representation inference: unsupported opcode %i (%s), node #%i\n.".as_ptr(),
                    rt::va!(Node::opcode(node) as i32, Operator::mnemonic(Node::op(node)), Node::id(node)),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn VisitNode_0(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        TickCounter::TickAndMaybeEnterSafepoint((*this).tick_counter_);
        if Self::lower::<0>() {
            // Kill non-effectful operations that have a None-type input and are thus
            // dead code. Otherwise we might end up lowering the operation in a way,
            // e.g. by replacing it with a constant, that cuts the dependency on a
            // deopting operation (the producer of the None type), possibly resulting
            // in a nonsense schedule.
            if Operator::EffectOutputCount(Node::op(node)) == 0
                && Operator::ControlOutputCount(Node::op(node)) == 0
                && Node::opcode(node) != IrOpcode::kDeadValue
                && Node::opcode(node) != IrOpcode::kStateValues
                && Node::opcode(node) != IrOpcode::kFrameState
                && Node::opcode(node) != IrOpcode::kPhi
            {
                rt::local!(dead_inputs, base_SmallVector_fb147<*mut Node, 2>);
                <base_SmallVector_fb147<*mut Node, 2>>::ctor::<{ base_kInlineSize_be768 }>(dead_inputs);
                let _dead_inputs = rt::guard(dead_inputs);
                let mut i: i32 = 0;
                while i < Operator::ValueInputCount(Node::op(node)) {
                    let input = Node::InputAt(node, i);
                    if Self::TypeOf(this, input).IsNone() {
                        <base_SmallVector_fb147<*mut Node, 2>>::base_push_back_T_935c9(dead_inputs, input);
                    }
                    i += 1;
                }
                if <base_SmallVector_fb147<*mut Node, 2>>::size(dead_inputs) > 0 {
                    let input_count = <base_SmallVector_fb147<*mut Node, 2>>::size(dead_inputs) as i32;
                    for i in 0..input_count {
                        Node::ReplaceInput(
                            node,
                            i,
                            *<base_SmallVector_fb147<*mut Node, 2>>::op_index(dead_inputs, i as usize),
                        );
                    }
                    Node::TrimInputCount(node, input_count);
                    Self::ChangeOp(
                        this,
                        node,
                        CommonOperatorBuilder::DeadValue(
                            Self::common(this),
                            RepresentationSelector_NodeInfo::representation(Self::GetInfo(this, node)),
                            input_count,
                        ),
                    );
                    RepresentationSelector_NodeInfo::set_feedback_type(Self::GetInfo(this, node), Type::None_());
                    return;
                }
            } else {
                // If any of the node's inputs is Type::None(), we turn it into an
                // Unreachable, but keep all value inputs.
                rt::local!(dead_inputs, base_SmallVector_fb147<*mut Node, 2>);
                <base_SmallVector_fb147<*mut Node, 2>>::ctor::<{ base_kInlineSize_be768 }>(dead_inputs);
                let _dead_inputs_2 = rt::guard(dead_inputs);
                if Operator::ValueOutputCount(Node::op(node)) > 0
                    && Operator::ControlOutputCount(Node::op(node)) == 0
                    && Node::opcode(node) != IrOpcode::kPhi
                    && Node::opcode(node) != IrOpcode::kDeadValue
                    && Node::opcode(node) != IrOpcode::kStateValues
                    && Node::opcode(node) != IrOpcode::kFrameState
                {
                    let mut i: i32 = 0;
                    while i < Operator::ValueInputCount(Node::op(node)) {
                        let input = Node::InputAt(node, i);
                        if Self::TypeOf(this, input).IsNone() {
                            <base_SmallVector_fb147<*mut Node, 2>>::base_push_back_T_935c9(dead_inputs, input);
                        }
                        i += 1;
                    }
                    let dead_input_count = <base_SmallVector_fb147<*mut Node, 2>>::size(dead_inputs) as i32;
                    if dead_input_count > 0 {
                        // This node is already unreachable, so handle it depending on
                        // control edge.
                        if Operator::ControlInputCount(Node::op(node)) > 0 {
                            let effect_input = NodeProperties::GetEffectInput(node, 0);
                            let control_input = NodeProperties::GetControlInput(node, 0);
                            let unreachable = TFGraph::NewNode_Node_ptr_Node_ptr(
                                Self::graph(this),
                                CommonOperatorBuilder::Unreachable(Self::common(this)),
                                effect_input,
                                control_input,
                            );
                            ReplaceEffectControlUses(node, unreachable, control_input);
                            // Now turn this node into a DeadValue.
                            for i in 0..dead_input_count {
                                Node::ReplaceInput(
                                    node,
                                    i,
                                    *<base_SmallVector_fb147<*mut Node, 2>>::op_index(dead_inputs, i as usize),
                                );
                            }
                            Node::TrimInputCount(node, dead_input_count);
                            Self::ChangeOp(
                                this,
                                node,
                                CommonOperatorBuilder::DeadValue(
                                    Self::common(this),
                                    RepresentationSelector_NodeInfo::representation(Self::GetInfo(this, node)),
                                    dead_input_count,
                                ),
                            );
                            return;
                        }
                    }
                }
            }
        }
        // Unconditionally eliminate unused pure nodes (only relevant if there's
        // a pure operation in between two effectful ones, where the last one
        // is unused).
        // Note: We must not do this for constants, as they are cached and we
        // would thus kill the cached {node} during lowering (i.e. replace all
        // uses with Dead), but at that point some node lowering might have
        // already taken the constant {node} from the cache (while it was not
        // yet killed) and we would afterwards replace that use with Dead as well.
        if Operator::ValueInputCount(Node::op(node)) > 0
            && Operator::HasProperty(Node::op(node), Operator::kPure)
            && truncation.IsUnused()
        {
            Self::VisitUnused_0(this, node, UseInfo::None_());
            return;
        }
        let on_1 = Node::opcode(node);
        match on_1 {
            // ------------------------------------------------------------------
            // Common operators.
            // ------------------------------------------------------------------
            IrOpcode::kStart => {
                // We use Start as a terminator for the frame state chain, so even
                // tho Start doesn't really produce a value, we have to say Tagged
                // here, otherwise the input conversion will fail.
                Self::VisitLeaf_0(this, node, machine_representation::kTagged);
            }
            IrOpcode::kParameter => {
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::None_(),
                    Linkage::GetParameterType(Self::linkage(this), ParameterIndexOf(Node::op(node))).representation(),
                    Type::Any(),
                );
            }
            IrOpcode::kInt32Constant => {
                Self::SetOutput_0(this, node, machine_representation::kWord32, Type::Any());
                if Self::verification_enabled(this) {
                    // During lowering, SimplifiedLowering generates Int32Constants which
                    // need to be treated differently by the verifier than the
                    // Int32Constants introduced explicitly in machine graphs. To be able
                    // to distinguish them, we record those that are being visited here
                    // because they were generated before SimplifiedLowering.
                    if Self::propagate::<0>() {
                        SimplifiedLoweringVerifier::RecordMachineUsesOfConstant(
                            (*this).verifier_,
                            node,
                            Node::uses(node),
                        );
                    }
                }
            }
            IrOpcode::kInt64Constant => {
                Self::VisitLeaf_0(this, node, machine_representation::kWord64);
            }
            IrOpcode::kExternalConstant => {
                Self::VisitLeaf_0(this, node, MachineType::PointerRepresentation());
            }
            IrOpcode::kNumberConstant => {
                let value = *OpParameter::<f64, OpEqualTo_f64, OpHash_f64>(Node::op(node));
                let mut value_as_int: i32 = 0;
                if DoubleToSmiInteger(value, &raw mut value_as_int) {
                    Self::VisitLeaf_0(this, node, machine_representation::kTaggedSigned);
                    if Self::lower::<0>() {
                        let smi = base_bit_cast_T_144_2b5b3::<Tagged_Smi, isize>(&Smi::FromInt(value_as_int));
                        let constant = Self::InsertTypeOverrideForVerifier(
                            this,
                            &NodeProperties::GetType(node),
                            MachineGraph::IntPtrConstant(
                                SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                smi,
                            ),
                        );
                        Self::DeferReplacement(this, node, constant);
                    }
                    return;
                }
                Self::VisitLeaf_0(this, node, machine_representation::kTagged);
            }
            IrOpcode::kHeapConstant => {
                Self::VisitLeaf_0(this, node, machine_representation::kTaggedPointer);
            }
            IrOpcode::kTrustedHeapConstant => {
                Self::VisitLeaf_0(this, node, machine_representation::kTaggedPointer);
            }
            IrOpcode::kPointerConstant => {
                Self::VisitLeaf_0(this, node, MachineType::PointerRepresentation());
                if Self::lower::<0>() {
                    let value = *OpParameter::<isize, compiler_OpEqualTo_686cf<isize>, compiler_OpHash_b52b5<isize>>(
                        Node::op(node),
                    );
                    Self::DeferReplacement(
                        this,
                        node,
                        MachineGraph::IntPtrConstant(SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph, value),
                    );
                }
            }
            IrOpcode::kBranch => {
                let p = BranchParametersOf(Node::op(node));
                if (*p).semantics() == branch_semantics::kMachine {
                    // If this is a machine branch, the condition is a machine operator,
                    // so we enter machine branch here.
                    Self::ProcessInput_0(this, node, 0, UseInfo::Any());
                } else {
                    Self::ProcessInput_0(this, node, 0, UseInfo::Bool());
                    if Self::lower::<0>() {
                        Self::ChangeOp(
                            this,
                            node,
                            CommonOperatorBuilder::Branch(Self::common(this), (*p).hint(), branch_semantics::kMachine),
                        );
                    }
                }
                Self::EnqueueInput_0(this, node, NodeProperties::FirstControlIndex(node), UseInfo::None_());
            }
            IrOpcode::kSwitch => {
                Self::ProcessInput_0(this, node, 0, UseInfo::TruncatingWord32());
                Self::EnqueueInput_0(this, node, NodeProperties::FirstControlIndex(node), UseInfo::None_());
            }
            IrOpcode::kSelect => {
                let p = SelectParametersOf(Node::op(node));
                if (*p).semantics() == branch_semantics::kMachine {
                    // If this is a machine select, all inputs are machine operators.
                    Self::ProcessInput_0(this, node, 0, UseInfo::Any());
                    Self::ProcessInput_0(this, node, 1, UseInfo::Any());
                    Self::ProcessInput_0(this, node, 2, UseInfo::Any());
                    Self::SetOutput_0(this, node, (*p).representation(), Type::Any());
                } else {
                    Self::VisitSelect_0(this, node, truncation, lowering);
                }
            }
            IrOpcode::kPhi => {
                Self::VisitPhi_0(this, node, truncation, lowering);
            }
            IrOpcode::kCall => {
                Self::VisitCall_0(this, node, lowering);
            }
            IrOpcode::kAssert => {
                let p = AssertParametersOf(Node::op(node));
                if AssertParameters::semantics(p) == branch_semantics::kMachine {
                    // If this is a machine condition already, we don't need to do
                    // anything.
                    Self::ProcessInput_0(this, node, 0, UseInfo::Any());
                } else {
                    Self::ProcessInput_0(this, node, 0, UseInfo::Bool());
                    if Self::lower::<0>() {
                        Self::ChangeOp(
                            this,
                            node,
                            CommonOperatorBuilder::Assert(
                                Self::common(this),
                                branch_semantics::kMachine,
                                AssertParameters::condition_string(p),
                                AssertParameters::file(p),
                                AssertParameters::line(p),
                            ),
                        );
                    }
                }
                Self::EnqueueInput_0(this, node, NodeProperties::FirstControlIndex(node), UseInfo::None_());
            }
            // ------------------------------------------------------------------
            // JavaScript operators.
            // ------------------------------------------------------------------
            IrOpcode::kJSToNumber | IrOpcode::kJSToNumberConvertBigInt | IrOpcode::kJSToNumeric => {
                Self::VisitInputs_0(this, node);
                // TODO(bmeurer): Optimize somewhat based on input type?
                if truncation.IsUsedAsWord32() && !truncation.check_safe_integer() {
                    Self::SetOutput_0(this, node, machine_representation::kWord32, Type::Any());
                    if Self::lower::<0>() {
                        SimplifiedLowering::DoJSToNumberOrNumericTruncatesToWord32(lowering, node, this);
                    }
                } else if truncation.TruncatesOddballAndBigIntToNumber() {
                    Self::SetOutput_0(this, node, machine_representation::kFloat64, Type::Any());
                    if Self::lower::<0>() {
                        SimplifiedLowering::DoJSToNumberOrNumericTruncatesToFloat64(lowering, node, this);
                    }
                } else {
                    Self::SetOutput_0(this, node, machine_representation::kTagged, Type::Any());
                }
            }
            IrOpcode::kJSToBigInt | IrOpcode::kJSToBigIntConvertNumber => {
                Self::VisitInputs_0(this, node);
                Self::SetOutput_0(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            // ------------------------------------------------------------------
            // Simplified operators.
            // ------------------------------------------------------------------
            IrOpcode::kToBoolean => {
                if truncation.IsUsedAsBool() {
                    Self::ProcessInput_0(this, node, 0, UseInfo::Bool());
                    Self::SetOutput_0(this, node, machine_representation::kBit, Type::Any());
                    if Self::lower::<0>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    Self::VisitInputs_0(this, node);
                    Self::SetOutput_0(this, node, machine_representation::kTaggedPointer, Type::Any());
                }
            }
            IrOpcode::kBooleanNot => {
                if Self::lower::<0>() {
                    let input_info = Self::GetInfo(this, Node::InputAt(node, 0));
                    if RepresentationSelector_NodeInfo::representation(input_info) == machine_representation::kBit {
                        // BooleanNot(x: kRepBit) => Word32Equal(x, #0)
                        Node::AppendInput(
                            node,
                            MachineGraph::zone((*this).jsgraph_ as *const MachineGraph),
                            MachineGraph::Int32Constant((*this).jsgraph_ as *mut MachineGraph, 0),
                        );
                        Self::ChangeOp(
                            this,
                            node,
                            MachineOperatorBuilder::Word32Equal(SimplifiedLowering::machine(lowering)),
                        );
                    } else if CanBeTaggedPointer(RepresentationSelector_NodeInfo::representation(input_info)) {
                        // BooleanNot(x: kRepTagged) => TaggedEqual(x, #false)
                        Node::AppendInput(
                            node,
                            MachineGraph::zone((*this).jsgraph_ as *const MachineGraph),
                            JSGraph::FalseConstant((*this).jsgraph_).to_Node_ptr(),
                        );
                        Self::ChangeOp(
                            this,
                            node,
                            MachineOperatorBuilder::TaggedEqual(SimplifiedLowering::machine(lowering)),
                        );
                    } else {
                        Self::DeferReplacement(
                            this,
                            node,
                            MachineGraph::Int32Constant(SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph, 0),
                        );
                    }
                } else {
                    // No input representation requirement; adapt during lowering.
                    Self::ProcessInput_0(this, node, 0, UseInfo::AnyTruncatingToBool());
                    Self::SetOutput_0(this, node, machine_representation::kBit, Type::Any());
                }
            }
            IrOpcode::kNumberEqual => {
                let lhs_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let rhs_type = Self::TypeOf(this, Node::InputAt(node, 1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass kIdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                // For equality we also handle the case that one side is non-zero, in
                // which case we allow to truncate NaN to 0 on the other side.
                if (Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZero())
                    && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZero()))
                    || (Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZeroOrNaN())
                        && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZeroOrNaN())
                        && Self::OneInputCannotBe(this, node, (*(*this).type_cache_).kZeroish))
                {
                    // => unsigned Int32Cmp
                    Self::VisitBinop_0(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::ChangeOp(this, node, Self::Uint32Op(this, node));
                    }
                    return;
                }
                if (Type::Is(&raw const lhs_type, Type::Signed32OrMinusZero())
                    && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZero()))
                    || (Type::Is(&raw const lhs_type, Type::Signed32OrMinusZeroOrNaN())
                        && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZeroOrNaN())
                        && Self::OneInputCannotBe(this, node, (*(*this).type_cache_).kZeroish))
                {
                    // => signed Int32Cmp
                    Self::VisitBinop_0(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::ChangeOp(this, node, Self::Int32Op(this, node));
                    }
                    return;
                }
                if Type::Is(&raw const lhs_type, Type::Boolean()) && Type::Is(&raw const rhs_type, Type::Boolean()) {
                    Self::VisitBinop_0(this, node, UseInfo::Bool(), machine_representation::kBit, Type::Any());
                    if Self::lower::<0>() {
                        Self::ChangeOp(
                            this,
                            node,
                            MachineOperatorBuilder::Word32Equal(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                // => Float64Cmp
                Self::VisitBinop_0(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kIdentifyZeros),
                    machine_representation::kBit,
                    Type::Any(),
                );
                if Self::lower::<0>() {
                    Self::ChangeOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberLessThan | IrOpcode::kNumberLessThanOrEqual => {
                let lhs_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let rhs_type = Self::TypeOf(this, Node::InputAt(node, 1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass kIdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                if Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZero())
                    && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZero())
                {
                    // => unsigned Int32Cmp
                    Self::VisitBinop_0(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::ChangeOp(this, node, Self::Uint32Op(this, node));
                    }
                } else if Type::Is(&raw const lhs_type, Type::Signed32OrMinusZero())
                    && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZero())
                {
                    // => signed Int32Cmp
                    Self::VisitBinop_0(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::ChangeOp(this, node, Self::Int32Op(this, node));
                    }
                } else {
                    // => Float64Cmp
                    Self::VisitBinop_0(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kIdentifyZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::ChangeOp(this, node, Self::Float64Op(this, node));
                    }
                }
            }
            IrOpcode::kSpeculativeSmallIntegerAdd | IrOpcode::kSpeculativeSmallIntegerSubtract => {
                Self::VisitSpeculativeSmallIntegerAdditiveOp_0(this, node, truncation, lowering);
            }
            IrOpcode::kSpeculativeAdditiveSafeIntegerAdd
            | IrOpcode::kSpeculativeAdditiveSafeIntegerSubtract
            | IrOpcode::kSpeculativeNumberAdd
            | IrOpcode::kSpeculativeNumberSubtract => {
                Self::VisitSpeculativeAdditiveOp_0(this, node, truncation, lowering);
            }
            IrOpcode::kSpeculativeNumberLessThan
            | IrOpcode::kSpeculativeNumberLessThanOrEqual
            | IrOpcode::kSpeculativeNumberEqual => {
                let lhs_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let rhs_type = Self::TypeOf(this, Node::InputAt(node, 1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass kIdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                if Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZero())
                    && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZero())
                {
                    // => unsigned Int32Cmp
                    Self::VisitBinop_0(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::ChangeToPureOp(this, node, Self::Uint32Op(this, node));
                    }
                    return;
                } else if Type::Is(&raw const lhs_type, Type::Signed32OrMinusZero())
                    && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZero())
                {
                    // => signed Int32Cmp
                    Self::VisitBinop_0(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                    }
                    return;
                } else if Type::Is(&raw const lhs_type, Type::Boolean())
                    && Type::Is(&raw const rhs_type, Type::Boolean())
                {
                    Self::VisitBinop_0(this, node, UseInfo::Bool(), machine_representation::kBit, Type::Any());
                    if Self::lower::<0>() {
                        Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                    }
                    return;
                }
                // Try to use type feedback.
                let hint = NumberOperationHintOf(Node::op(node));
                match hint {
                    number_operation_hint::kSignedSmall => {
                        if Self::propagate::<0>() {
                            Self::VisitBinop_0(
                                this,
                                node,
                                CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
                                machine_representation::kBit,
                                Type::Any(),
                            );
                        } else if Self::retype::<0>() {
                            Self::SetOutput_0(this, node, machine_representation::kBit, Type::Any());
                        } else {
                            let lhs = Node::InputAt(node, 0);
                            let rhs = Node::InputAt(node, 1);
                            if Self::IsNodeRepresentationTagged(this, lhs)
                                && Self::IsNodeRepresentationTagged(this, rhs)
                            {
                                Self::VisitBinop_0(
                                    this,
                                    node,
                                    UseInfo::CheckedSignedSmallAsTaggedSigned(FeedbackSource::new(), kIdentifyZeros),
                                    machine_representation::kBit,
                                    Type::Any(),
                                );
                                Self::ChangeToPureOp(
                                    this,
                                    node,
                                    RepresentationChanger::TaggedSignedOperatorFor(
                                        (*this).changer_,
                                        Node::opcode(node),
                                    ),
                                );
                            } else {
                                Self::VisitBinop_0(
                                    this,
                                    node,
                                    CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
                                    machine_representation::kBit,
                                    Type::Any(),
                                );
                                Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                            }
                        }
                        return;
                    }
                    number_operation_hint::kSignedSmallInputs | number_operation_hint::kAdditiveSafeInteger => {
                        // This doesn't make sense for compare operations.
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    number_operation_hint::kNumberOrOddball
                    | number_operation_hint::kNumberOrBoolean
                    | number_operation_hint::kNumber => {
                        if hint == number_operation_hint::kNumberOrOddball {
                            // Abstract and strict equality don't perform ToNumber conversions
                            // on Oddballs, so make sure we don't accidentially sneak in a
                            // hint with Oddball feedback here.
                        }
                        Self::VisitBinop_0(
                            this,
                            node,
                            CheckedUseInfoAsFloat64FromHint(hint, &FeedbackSource::new(), kIdentifyZeros),
                            machine_representation::kBit,
                            Type::Any(),
                        );
                        if Self::lower::<0>() {
                            Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                        }
                        return;
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            IrOpcode::kNumberAdd | IrOpcode::kNumberSubtract => {
                if Type::Is(
                    &Self::TypeOf(this, Node::InputAt(node, 0)),
                    (*(*this).type_cache_).kAdditiveSafeIntegerOrMinusZero,
                ) && Type::Is(
                    &Self::TypeOf(this, Node::InputAt(node, 1)),
                    (*(*this).type_cache_).kAdditiveSafeIntegerOrMinusZero,
                ) && (Type::Is(&Self::TypeOf(this, node), Type::Signed32())
                    || Type::Is(&Self::TypeOf(this, node), Type::Unsigned32())
                    || truncation.IsUsedAsWord32())
                {
                    // => Int32Add/Sub
                    Self::VisitWord32TruncatingBinop_0(this, node);
                    if Self::lower::<0>() {
                        Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                    }
                } else if MachineOperatorBuilder::Is64(MachineGraph::machine((*this).jsgraph_ as *const MachineGraph))
                    && Self::BothInputsAre(this, node, (*(*this).type_cache_).kSafeInteger)
                    && Type::Is(&Self::GetUpperBound(this, node), (*(*this).type_cache_).kSafeInteger)
                {
                    // => Int64Add/Sub
                    Self::VisitInt64Binop_0(this, node);
                    if Self::lower::<0>() {
                        Self::ChangeToPureOp(this, node, Self::Int64Op(this, node));
                    }
                } else {
                    // => Float64Add/Sub
                    Self::VisitFloat64Binop_0(this, node);
                    if Self::lower::<0>() {
                        Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                    }
                }
            }
            IrOpcode::kSpeculativeNumberMultiply => {
                if Self::BothInputsAre(this, node, Type::Integral32())
                    && (Type::Is(&NodeProperties::GetType(node), Type::Signed32())
                        || Type::Is(&NodeProperties::GetType(node), Type::Unsigned32())
                        || (truncation.IsUsedAsWord32()
                            && Type::Is(
                                &NodeProperties::GetType(node),
                                (*(*this).type_cache_).kSafeIntegerOrMinusZero,
                            )))
                {
                    // Multiply reduces to Int32Mul if the inputs are integers, and
                    // (a) the output is either known to be Signed32, or
                    // (b) the output is known to be Unsigned32, or
                    // (c) the uses are truncating and the result is in the safe
                    //     integer range.
                    Self::VisitWord32TruncatingBinop_0(this, node);
                    if Self::lower::<0>() {
                        Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                    }
                    return;
                }
                // Try to use type feedback.
                let hint = NumberOperationHintOf(Node::op(node));
                let input0_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let input1_type = Self::TypeOf(this, Node::InputAt(node, 1));
                // Handle the case when no int32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if Self::BothInputsAre(this, node, Type::Signed32()) {
                    // If both inputs and feedback are int32, use the overflow op.
                    if hint == number_operation_hint::kSignedSmall {
                        Self::VisitForCheckedInt32Mul_0(
                            this,
                            node,
                            truncation,
                            input0_type,
                            input1_type,
                            UseInfo::TruncatingWord32(),
                        );
                        return;
                    }
                }
                if hint == number_operation_hint::kSignedSmall {
                    Self::VisitForCheckedInt32Mul_0(
                        this,
                        node,
                        truncation,
                        input0_type,
                        input1_type,
                        CheckedUseInfoAsWord32FromHint(hint, kDistinguishZeros, &FeedbackSource::new()),
                    );
                    return;
                }
                // Checked float64 x float64 => float64
                Self::VisitBinop_0(
                    this,
                    node,
                    UseInfo::CheckedNumberOrOddballAsFloat64(kDistinguishZeros, FeedbackSource::new()),
                    machine_representation::kFloat64,
                    Type::Number(),
                );
                if Self::lower::<0>() {
                    Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberMultiply => {
                if Type::Is(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::Integral32())
                    && Type::Is(&Self::TypeOf(this, Node::InputAt(node, 1)), Type::Integral32())
                    && (Type::Is(&Self::TypeOf(this, node), Type::Signed32())
                        || Type::Is(&Self::TypeOf(this, node), Type::Unsigned32())
                        || (truncation.IsUsedAsWord32()
                            && Type::Is(&Self::TypeOf(this, node), (*(*this).type_cache_).kSafeIntegerOrMinusZero)))
                {
                    // Multiply reduces to Int32Mul if the inputs are integers, and
                    // (a) the output is either known to be Signed32, or
                    // (b) the output is known to be Unsigned32, or
                    // (c) the uses are truncating and the result is in the safe
                    //     integer range.
                    Self::VisitWord32TruncatingBinop_0(this, node);
                    if Self::lower::<0>() {
                        Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                    }
                    return;
                }
                // Number x Number => Float64Mul
                Self::VisitFloat64Binop_0(this, node);
                if Self::lower::<0>() {
                    Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kSpeculativeNumberDivide => {
                // Int32Div/Uint32Div silently return 0 for div-by-zero (instead of
                // producing ±Infinity/NaN). That is fine for a plain word32
                // truncation, but NOT when the caller requested a safe-integer
                // check: such a caller expects to see the non-integer result so it
                // can deopt. Gate the integer shortcut on !check_safe_integer() when
                // the trigger is the truncation alone.
                if Self::BothInputsAreUnsigned32(this, node)
                    && truncation.IsUsedAsWord32()
                    && !truncation.check_safe_integer()
                {
                    // => unsigned Uint32Div
                    Self::VisitWord32TruncatingBinop_0(this, node);
                    if Self::lower::<0>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Uint32Div(lowering, node));
                    }
                    return;
                }
                if Self::BothInputsAreSigned32(this, node) {
                    if Type::Is(&NodeProperties::GetType(node), Type::Signed32()) {
                        // => signed Int32Div
                        Self::VisitWord32TruncatingBinop_0(this, node);
                        if Self::lower::<0>() {
                            Self::DeferReplacement(this, node, SimplifiedLowering::Int32Div(lowering, node));
                        }
                        return;
                    }
                    if truncation.IsUsedAsWord32() && !truncation.check_safe_integer() {
                        // => signed Int32Div
                        Self::VisitWord32TruncatingBinop_0(this, node);
                        if Self::lower::<0>() {
                            Self::DeferReplacement(this, node, SimplifiedLowering::Int32Div(lowering, node));
                        }
                        return;
                    }
                }
                // Try to use type feedback.
                let hint = NumberOperationHintOf(Node::op(node));
                // Handle the case when no uint32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if Self::BothInputsAreUnsigned32(this, node) {
                    if hint == number_operation_hint::kSignedSmall {
                        Self::VisitBinop_0(
                            this,
                            node,
                            UseInfo::TruncatingWord32(),
                            machine_representation::kWord32,
                            Type::Unsigned32(),
                        );
                        if Self::lower::<0>() {
                            Self::ChangeToUint32OverflowOp(this, node);
                        }
                        return;
                    }
                }
                // Handle the case when no int32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if Self::BothInputsAreSigned32(this, node) {
                    // If both the inputs the feedback are int32, use the overflow op.
                    if hint == number_operation_hint::kSignedSmall {
                        Self::VisitBinop_0(
                            this,
                            node,
                            UseInfo::TruncatingWord32(),
                            machine_representation::kWord32,
                            Type::Signed32(),
                        );
                        if Self::lower::<0>() {
                            Self::ChangeToInt32OverflowOp(this, node);
                        }
                        return;
                    }
                }
                if hint == number_operation_hint::kSignedSmall || hint == number_operation_hint::kSignedSmallInputs {
                    // If the result is truncated, we only need to check the inputs.
                    if truncation.IsUsedAsWord32() && !truncation.check_safe_integer() {
                        Self::VisitBinop_0(
                            this,
                            node,
                            CheckedUseInfoAsWord32FromHint(hint, kDistinguishZeros, &FeedbackSource::new()),
                            machine_representation::kWord32,
                            Type::Any(),
                        );
                        if Self::lower::<0>() {
                            Self::ReplaceWithValueNode(this, node, SimplifiedLowering::Int32Div(lowering, node));
                        }
                        return;
                    } else if hint != number_operation_hint::kSignedSmallInputs {
                        Self::VisitBinop_0(
                            this,
                            node,
                            CheckedUseInfoAsWord32FromHint(hint, kDistinguishZeros, &FeedbackSource::new()),
                            machine_representation::kWord32,
                            Type::Signed32(),
                        );
                        if Self::lower::<0>() {
                            Self::ChangeToInt32OverflowOp(this, node);
                        }
                        return;
                    }
                }
                // default case => Float64Div
                Self::VisitBinop_0(
                    this,
                    node,
                    UseInfo::CheckedNumberOrOddballAsFloat64(kDistinguishZeros, FeedbackSource::new()),
                    machine_representation::kFloat64,
                    Type::Number(),
                );
                if Self::lower::<0>() {
                    Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberDivide => {
                // See SpeculativeNumberDivide: Int32Div/Uint32Div map div-by-zero to
                // 0, losing ±Infinity/NaN, which is only acceptable for a plain
                // word32 truncation — not when a safe-integer check is required.
                if Type::Is(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::Unsigned32())
                    && Type::Is(&Self::TypeOf(this, Node::InputAt(node, 1)), Type::Unsigned32())
                    && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                        || Type::Is(&Self::TypeOf(this, node), Type::Unsigned32()))
                {
                    // => unsigned Uint32Div
                    Self::VisitWord32TruncatingBinop_0(this, node);
                    if Self::lower::<0>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Uint32Div(lowering, node));
                    }
                    return;
                }
                if Type::Is(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::Signed32())
                    && Type::Is(&Self::TypeOf(this, Node::InputAt(node, 1)), Type::Signed32())
                    && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                        || Type::Is(&Self::TypeOf(this, node), Type::Signed32()))
                {
                    // => signed Int32Div
                    Self::VisitWord32TruncatingBinop_0(this, node);
                    if Self::lower::<0>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Int32Div(lowering, node));
                    }
                    return;
                }
                // Number x Number => Float64Div
                Self::VisitFloat64Binop_0(this, node);
                if Self::lower::<0>() {
                    Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kUnsigned32Divide => {
                rt::check!(
                    Type::Is(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::Unsigned32()),
                    V8_Fatal,
                    c"TypeOf(node->InputAt(0)).Is(Type::Unsigned32())"
                );
                rt::check!(
                    Type::Is(&Self::TypeOf(this, Node::InputAt(node, 1)), Type::Unsigned32()),
                    V8_Fatal,
                    c"TypeOf(node->InputAt(1)).Is(Type::Unsigned32())"
                );
                // => unsigned Uint32Div
                Self::VisitWord32TruncatingBinop_0(this, node);
                if Self::lower::<0>() {
                    Self::DeferReplacement(this, node, SimplifiedLowering::Uint32Div(lowering, node));
                }
            }
            IrOpcode::kSpeculativeNumberModulus => {
                Self::VisitSpeculativeNumberModulus_0(this, node, truncation, lowering);
            }
            IrOpcode::kNumberModulus => {
                let lhs_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let rhs_type = Self::TypeOf(this, Node::InputAt(node, 1));
                // Int32Mod/Uint32Mod silently return 0 for mod-by-zero. That is fine
                // for a plain word32 truncation (NaN | 0 == 0), but NOT when the
                // caller requested a safe-integer check: such a caller expects to see
                // NaN so it can deopt. Gate the integer shortcut on
                // !check_safe_integer() when the trigger is the truncation alone.
                if Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZeroOrNaN())
                    && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZeroOrNaN())
                    && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                        || Type::Is(&Self::TypeOf(this, node), Type::Unsigned32()))
                {
                    // => unsigned Uint32Mod
                    Self::VisitWord32TruncatingBinop_0(this, node);
                    if Self::lower::<0>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Uint32Mod(lowering, node));
                    }
                    return;
                }
                if Type::Is(&raw const lhs_type, Type::Signed32OrMinusZeroOrNaN())
                    && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZeroOrNaN())
                    && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                        || Type::Is(&Self::TypeOf(this, node), Type::Signed32())
                        || (truncation.IdentifiesZeroAndMinusZero()
                            && Type::Is(&Self::TypeOf(this, node), Type::Signed32OrMinusZero())))
                {
                    // => signed Int32Mod
                    Self::VisitWord32TruncatingBinop_0(this, node);
                    if Self::lower::<0>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Int32Mod(lowering, node));
                    }
                    return;
                }
                // => Float64Mod
                // For the left hand side we just propagate the identify zeros
                // mode of the {truncation}; and for modulus the sign of the
                // right hand side doesn't matter anyways, so in particular there's
                // no observable difference between a 0 and a -0 then.
                let lhs_use = UseInfo::TruncatingFloat64(truncation.identify_zeros());
                let rhs_use = UseInfo::TruncatingFloat64(kIdentifyZeros);
                Self::VisitBinop_0_UseInfo(this, node, lhs_use, rhs_use, machine_representation::kFloat64, Type::Any());
                if Self::lower::<0>() {
                    Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberBitwiseOr | IrOpcode::kNumberBitwiseXor | IrOpcode::kNumberBitwiseAnd => {
                Self::VisitWord32TruncatingBinop_0(this, node);
                if Self::lower::<0>() {
                    Self::ChangeOp(this, node, Self::Int32Op(this, node));
                }
            }
            IrOpcode::kSpeculativeNumberBitwiseOr
            | IrOpcode::kSpeculativeNumberBitwiseXor
            | IrOpcode::kSpeculativeNumberBitwiseAnd => {
                Self::VisitSpeculativeInt32Binop_0(this, node);
                if Self::lower::<0>() {
                    Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                }
            }
            IrOpcode::kNumberShiftLeft => {
                let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                Self::VisitBinop_0_UseInfo(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<0>() {
                    Self::MaskShiftOperand(this, node, rhs_type);
                    Self::ChangeToPureOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Shl(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kSpeculativeNumberShiftLeft => {
                if Self::BothInputsAre(this, node, Type::NumberOrOddball()) {
                    let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                    Self::VisitBinop_0_UseInfo(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::MaskShiftOperand(this, node, rhs_type);
                        Self::ChangeToPureOp(
                            this,
                            node,
                            MachineOperatorBuilder::Word32Shl(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                let hint = NumberOperationHintOf(Node::op(node));
                let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                Self::VisitBinop_0(
                    this,
                    node,
                    CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
                    machine_representation::kWord32,
                    Type::Signed32(),
                );
                if Self::lower::<0>() {
                    Self::MaskShiftOperand(this, node, rhs_type);
                    Self::ChangeToPureOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Shl(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kNumberShiftRight => {
                let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                Self::VisitBinop_0_UseInfo(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<0>() {
                    Self::MaskShiftOperand(this, node, rhs_type);
                    Self::ChangeToPureOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Sar(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kSpeculativeNumberShiftRight => {
                if Self::BothInputsAre(this, node, Type::NumberOrOddball()) {
                    let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                    Self::VisitBinop_0_UseInfo(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::MaskShiftOperand(this, node, rhs_type);
                        Self::ChangeToPureOp(
                            this,
                            node,
                            MachineOperatorBuilder::Word32Sar(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                let hint = NumberOperationHintOf(Node::op(node));
                let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                Self::VisitBinop_0(
                    this,
                    node,
                    CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
                    machine_representation::kWord32,
                    Type::Signed32(),
                );
                if Self::lower::<0>() {
                    Self::MaskShiftOperand(this, node, rhs_type);
                    Self::ChangeToPureOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Sar(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kNumberShiftRightLogical => {
                let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                Self::VisitBinop_0_UseInfo(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<0>() {
                    Self::MaskShiftOperand(this, node, rhs_type);
                    Self::ChangeToPureOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Shr(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kSpeculativeNumberShiftRightLogical => {
                let hint = NumberOperationHintOf(Node::op(node));
                let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                if Type::Is(&raw const rhs_type, (*(*this).type_cache_).kZeroish)
                    && hint == number_operation_hint::kSignedSmall
                    && !truncation.IsUsedAsWord32()
                {
                    // The SignedSmall or Signed32 feedback means that the results that we
                    // have seen so far were of type Unsigned31.  We speculate that this
                    // will continue to hold.  Moreover, since the RHS is 0, the result
                    // will just be the (converted) LHS.
                    Self::VisitBinop_0(
                        this,
                        node,
                        CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
                        machine_representation::kWord32,
                        Type::Unsigned31(),
                    );
                    if Self::lower::<0>() {
                        Node::RemoveInput(node, 1);
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::CheckedUint32ToInt32(
                                Self::simplified(this),
                                &FeedbackSource::new(),
                            ),
                        );
                    }
                    return;
                }
                if Self::BothInputsAre(this, node, Type::NumberOrOddball()) {
                    Self::VisitBinop_0_UseInfo(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::MaskShiftOperand(this, node, rhs_type);
                        Self::ChangeToPureOp(
                            this,
                            node,
                            MachineOperatorBuilder::Word32Shr(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                Self::VisitBinop_0(
                    this,
                    node,
                    CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
                    machine_representation::kWord32,
                    Type::Unsigned32(),
                );
                if Self::lower::<0>() {
                    Self::MaskShiftOperand(this, node, rhs_type);
                    Self::ChangeToPureOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Shr(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kNumberAbs => {
                // NumberAbs maps both 0 and -0 to 0, so we can generally
                // pass the kIdentifyZeros truncation to its input, and
                // choose to ignore minus zero in all cases.
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::Unsigned32OrMinusZero()) {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Type::Intersect(input_type, Type::Unsigned32(), Self::zone(this)),
                                Node::InputAt(node, 0),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, Type::Signed32OrMinusZero()) {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Type::Intersect(input_type, Type::Unsigned32(), Self::zone(this)),
                                SimplifiedLowering::Int32Abs(lowering, node),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, (*(*this).type_cache_).kPositiveIntegerOrNaN) {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kIdentifyZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kIdentifyZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::ChangeOp(this, node, Self::Float64Op(this, node));
                    }
                }
            }
            IrOpcode::kNumberClz32 => {
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<0>() {
                    Self::ChangeOp(this, node, Self::Uint32Op(this, node));
                }
            }
            IrOpcode::kNumberImul => {
                Self::VisitBinop_0_UseInfo(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<0>() {
                    Self::ChangeOp(this, node, Self::Uint32Op(this, node));
                }
            }
            IrOpcode::kNumberFround => {
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kFloat32,
                    Type::Any(),
                );
                if Self::lower::<0>() {
                    Self::ChangeOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberMax => {
                // It is safe to use the feedback types for left and right hand side
                // here, since we can only narrow those types and thus we can only
                // promise a more specific truncation.
                // For NumberMax we generally propagate whether the truncation
                // identifies zeros to the inputs, and we choose to ignore minus
                // zero in those cases.
                let lhs_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let rhs_type = Self::TypeOf(this, Node::InputAt(node, 1));
                if (Type::Is(&raw const lhs_type, Type::Unsigned32())
                    && Type::Is(&raw const rhs_type, Type::Unsigned32()))
                    || (Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZero())
                        && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZero())
                        && truncation.IdentifiesZeroAndMinusZero())
                {
                    Self::VisitWord32TruncatingBinop_0(this, node);
                    if Self::lower::<0>() {
                        SimplifiedLowering::DoMax(
                            lowering,
                            node,
                            MachineOperatorBuilder::Uint32LessThan(SimplifiedLowering::machine(lowering)),
                            machine_representation::kWord32,
                        );
                    }
                } else if (Type::Is(&raw const lhs_type, Type::Signed32())
                    && Type::Is(&raw const rhs_type, Type::Signed32()))
                    || (Type::Is(&raw const lhs_type, Type::Signed32OrMinusZero())
                        && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZero())
                        && truncation.IdentifiesZeroAndMinusZero())
                {
                    Self::VisitWord32TruncatingBinop_0(this, node);
                    if Self::lower::<0>() {
                        SimplifiedLowering::DoMax(
                            lowering,
                            node,
                            MachineOperatorBuilder::Int32LessThan(SimplifiedLowering::machine(lowering)),
                            machine_representation::kWord32,
                        );
                    }
                } else if MachineOperatorBuilder::Is64(MachineGraph::machine((*this).jsgraph_ as *const MachineGraph))
                    && Type::Is(&raw const lhs_type, (*(*this).type_cache_).kSafeInteger)
                    && Type::Is(&raw const rhs_type, (*(*this).type_cache_).kSafeInteger)
                {
                    Self::VisitInt64Binop_0(this, node);
                    if Self::lower::<0>() {
                        SimplifiedLowering::DoMax(
                            lowering,
                            node,
                            MachineOperatorBuilder::Int64LessThan(SimplifiedLowering::machine(lowering)),
                            machine_representation::kWord64,
                        );
                    }
                } else {
                    Self::VisitBinop_0(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(truncation.identify_zeros()),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        // If the right hand side is not NaN, and the left hand side
                        // is not NaN (or -0 if the difference between the zeros is
                        // observed), we can do a simple floating point comparison here.
                        if Type::Is(
                            &raw const lhs_type,
                            if truncation.IdentifiesZeroAndMinusZero() {
                                Type::OrderedNumber()
                            } else {
                                Type::PlainNumber()
                            },
                        ) && Type::Is(&raw const rhs_type, Type::OrderedNumber())
                        {
                            SimplifiedLowering::DoMax(
                                lowering,
                                node,
                                MachineOperatorBuilder::Float64LessThan(SimplifiedLowering::machine(lowering)),
                                machine_representation::kFloat64,
                            );
                        } else {
                            Self::ChangeOp(this, node, Self::Float64Op(this, node));
                        }
                    }
                }
            }
            IrOpcode::kNumberMin => {
                // It is safe to use the feedback types for left and right hand side
                // here, since we can only narrow those types and thus we can only
                // promise a more specific truncation.
                // For NumberMin we generally propagate whether the truncation
                // identifies zeros to the inputs, and we choose to ignore minus
                // zero in those cases.
                let lhs_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let rhs_type = Self::TypeOf(this, Node::InputAt(node, 1));
                if (Type::Is(&raw const lhs_type, Type::Unsigned32())
                    && Type::Is(&raw const rhs_type, Type::Unsigned32()))
                    || (Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZero())
                        && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZero())
                        && truncation.IdentifiesZeroAndMinusZero())
                {
                    Self::VisitWord32TruncatingBinop_0(this, node);
                    if Self::lower::<0>() {
                        SimplifiedLowering::DoMin(
                            lowering,
                            node,
                            MachineOperatorBuilder::Uint32LessThan(SimplifiedLowering::machine(lowering)),
                            machine_representation::kWord32,
                        );
                    }
                } else if (Type::Is(&raw const lhs_type, Type::Signed32())
                    && Type::Is(&raw const rhs_type, Type::Signed32()))
                    || (Type::Is(&raw const lhs_type, Type::Signed32OrMinusZero())
                        && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZero())
                        && truncation.IdentifiesZeroAndMinusZero())
                {
                    Self::VisitWord32TruncatingBinop_0(this, node);
                    if Self::lower::<0>() {
                        SimplifiedLowering::DoMin(
                            lowering,
                            node,
                            MachineOperatorBuilder::Int32LessThan(SimplifiedLowering::machine(lowering)),
                            machine_representation::kWord32,
                        );
                    }
                } else if MachineOperatorBuilder::Is64(MachineGraph::machine((*this).jsgraph_ as *const MachineGraph))
                    && Type::Is(&raw const lhs_type, (*(*this).type_cache_).kSafeInteger)
                    && Type::Is(&raw const rhs_type, (*(*this).type_cache_).kSafeInteger)
                {
                    Self::VisitInt64Binop_0(this, node);
                    if Self::lower::<0>() {
                        SimplifiedLowering::DoMin(
                            lowering,
                            node,
                            MachineOperatorBuilder::Int64LessThan(SimplifiedLowering::machine(lowering)),
                            machine_representation::kWord64,
                        );
                    }
                } else {
                    Self::VisitBinop_0(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(truncation.identify_zeros()),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        // If the left hand side is not NaN, and the right hand side
                        // is not NaN (or -0 if the difference between the zeros is
                        // observed), we can do a simple floating point comparison here.
                        if Type::Is(&raw const lhs_type, Type::OrderedNumber())
                            && Type::Is(
                                &raw const rhs_type,
                                if truncation.IdentifiesZeroAndMinusZero() {
                                    Type::OrderedNumber()
                                } else {
                                    Type::PlainNumber()
                                },
                            )
                        {
                            SimplifiedLowering::DoMin(
                                lowering,
                                node,
                                MachineOperatorBuilder::Float64LessThanOrEqual(SimplifiedLowering::machine(lowering)),
                                machine_representation::kFloat64,
                            );
                        } else {
                            Self::ChangeOp(this, node, Self::Float64Op(this, node));
                        }
                    }
                }
            }
            IrOpcode::kSpeculativeNumberPow => {
                // Checked float64 ** float64 => float64
                Self::VisitBinop_0(
                    this,
                    node,
                    UseInfo::CheckedNumberOrOddballAsFloat64(kDistinguishZeros, FeedbackSource::new()),
                    machine_representation::kFloat64,
                    Type::Number(),
                );
                if Self::lower::<0>() {
                    Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberAtan2 | IrOpcode::kNumberPow => {
                Self::VisitBinop_0(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kFloat64,
                    Type::Any(),
                );
                if Self::lower::<0>() {
                    Self::ChangeOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberCeil | IrOpcode::kNumberFloor | IrOpcode::kNumberRound | IrOpcode::kNumberTrunc => {
                // For NumberCeil, NumberFloor, NumberRound and NumberTrunc we propagate
                // the zero identification part of the truncation, and we turn them into
                // no-ops if we figure out (late) that their input is already an
                // integer, NaN or -0.
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(truncation.identify_zeros()),
                    machine_representation::kFloat64,
                    Type::Any(),
                );
                if Self::lower::<0>() {
                    if Type::Is(&raw const input_type, (*(*this).type_cache_).kIntegerOrMinusZeroOrNaN) {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    } else if Node::opcode(node) == IrOpcode::kNumberRound {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Float64Round(lowering, node));
                    } else {
                        Self::ChangeOp(this, node, Self::Float64Op(this, node));
                    }
                }
            }
            IrOpcode::kSpeculativeBigIntAsIntN | IrOpcode::kSpeculativeBigIntAsUintN => {
                let is_asuintn = Node::opcode(node) == IrOpcode::kSpeculativeBigIntAsUintN;
                let p = *SpeculativeBigIntAsNParametersOf(Node::op(node));
                Self::ProcessInput_0(
                    this,
                    node,
                    0,
                    UseInfo::CheckedBigIntTruncatingWord64(*SpeculativeBigIntAsNParameters::feedback(&raw const p)),
                );
                Self::SetOutput_0(
                    this,
                    node,
                    machine_representation::kWord64,
                    if is_asuintn { Type::UnsignedBigInt64() } else { Type::SignedBigInt64() },
                );
                if Self::lower::<0>() {
                    if SpeculativeBigIntAsNParameters::bits(&raw const p) == 0 {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Type::UnsignedBigInt63(),
                                MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, 0),
                            ),
                        );
                    } else if SpeculativeBigIntAsNParameters::bits(&raw const p) == 64 {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &if is_asuintn { Type::UnsignedBigInt64() } else { Type::SignedBigInt64() },
                                Node::InputAt(node, 0),
                            ),
                        );
                    } else if is_asuintn {
                        let mask = 1u64
                            .wrapping_shl(SpeculativeBigIntAsNParameters::bits(&raw const p) as u32)
                            .wrapping_sub(1) as usize;
                        Self::ChangeUnaryToPureBinaryOp(
                            this,
                            node,
                            MachineOperatorBuilder::Word64And(SimplifiedLowering::machine(lowering)),
                            1,
                            MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, mask as isize),
                        );
                    } else {
                        // We truncate the value to N bits, but to correctly interpret
                        // negative values, we have to fill the top (64-N) bits with the
                        // sign. This is done by shifting the value left and then back
                        // with an arithmetic right shift. E.g. for {value} =
                        // 0..0'0001'1101 (29n) and N = 3: {shifted} is 1010'0000'0..0
                        // after left shift by 61 bits, {unshifted} is 1..1'1111'1101
                        // after arithmetic right shift by 61. This is the 64 bit
                        // representation of -3 we expect for the signed 3 bit integer
                        // 101.
                        let shift = 64i32.wrapping_sub(SpeculativeBigIntAsNParameters::bits(&raw const p)) as usize;
                        let value = Node::InputAt(node, 0);
                        let shifted = TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            MachineOperatorBuilder::Word64Shl(SimplifiedLowering::machine(lowering)),
                            value,
                            MachineGraph::Uint64Constant((*this).jsgraph_ as *mut MachineGraph, shift),
                        );
                        let unshifted = TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            MachineOperatorBuilder::Word64Sar(SimplifiedLowering::machine(lowering)),
                            shifted,
                            MachineGraph::Uint64Constant((*this).jsgraph_ as *mut MachineGraph, shift),
                        );
                        Self::ReplaceWithPureNode(this, node, unshifted);
                    }
                }
            }
            IrOpcode::kNumberAcos
            | IrOpcode::kNumberAcosh
            | IrOpcode::kNumberAsin
            | IrOpcode::kNumberAsinh
            | IrOpcode::kNumberAtan
            | IrOpcode::kNumberAtanh
            | IrOpcode::kNumberCos
            | IrOpcode::kNumberCosh
            | IrOpcode::kNumberExp
            | IrOpcode::kNumberExpm1
            | IrOpcode::kNumberLog
            | IrOpcode::kNumberLog1p
            | IrOpcode::kNumberLog2
            | IrOpcode::kNumberLog10
            | IrOpcode::kNumberCbrt
            | IrOpcode::kNumberSin
            | IrOpcode::kNumberSinh
            | IrOpcode::kNumberTan
            | IrOpcode::kNumberTanh => {
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kFloat64,
                    Type::Any(),
                );
                if Self::lower::<0>() {
                    Self::ChangeOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberSign => {
                if Self::InputIs(this, node, Type::Signed32()) {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Int32Sign(lowering, node));
                    }
                } else {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Float64Sign(lowering, node));
                    }
                }
            }
            IrOpcode::kNumberSilenceNaN => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::OrderedNumber()) {
                    // No need to silence anything if the input cannot be NaN.
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    let mode = SilenceNanModeOf(Node::op(node));
                    if mode == silence_nan_mode::kPreserveUndefined
                        && Type::Maybe(&raw const input_type, Type::Undefined())
                    {
                        Self::VisitUnop_0(
                            this,
                            node,
                            UseInfo::TruncatingFloat64OrUndefined(kDistinguishZeros),
                            machine_representation::kFloat64,
                            Type::Any(),
                        );
                        // We preserve NumberSilenceNaN here and lower in graph builder.
                    } else {
                        Self::VisitUnop_0(
                            this,
                            node,
                            UseInfo::TruncatingFloat64(kDistinguishZeros),
                            machine_representation::kFloat64,
                            Type::Any(),
                        );
                        if Self::lower::<0>() {
                            Self::ChangeOp(this, node, Self::Float64Op(this, node));
                        }
                    }
                }
            }
            IrOpcode::kNumberSqrt => {
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kFloat64,
                    Type::Any(),
                );
                if Self::lower::<0>() {
                    Self::ChangeOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberToBoolean => {
                // For NumberToBoolean we don't care whether the input is 0 or
                // -0, since both of them are mapped to false anyways, so we
                // can generally pass kIdentifyZeros truncation.
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::Integral32OrMinusZeroOrNaN()) {
                    // 0, -0 and NaN all map to false, so we can safely truncate
                    // all of them to zero here.
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        SimplifiedLowering::DoIntegral32ToBit(lowering, node);
                    }
                } else if Type::Is(&raw const input_type, Type::OrderedNumber()) {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kIdentifyZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        SimplifiedLowering::DoOrderedNumberToBit(lowering, node);
                    }
                } else {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kIdentifyZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        SimplifiedLowering::DoNumberToBit(lowering, node);
                    }
                }
            }
            IrOpcode::kNumberToInt32 => {
                // Just change representation if necessary.
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<0>() {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kNumberToString => {
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kNumberToUint32 => {
                // Just change representation if necessary.
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<0>() {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kNumberToUint8Clamped => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, (*(*this).type_cache_).kUint8OrMinusZeroOrNaN) {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else if Type::Is(&raw const input_type, Type::Unsigned32OrMinusZeroOrNaN()) {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        SimplifiedLowering::DoUnsigned32ToUint8Clamped(lowering, node);
                    }
                } else if Type::Is(&raw const input_type, Type::Signed32OrMinusZeroOrNaN()) {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        SimplifiedLowering::DoSigned32ToUint8Clamped(lowering, node);
                    }
                } else if Type::Is(&raw const input_type, (*(*this).type_cache_).kIntegerOrMinusZeroOrNaN) {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        SimplifiedLowering::DoIntegerToUint8Clamped(lowering, node);
                    }
                } else {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        SimplifiedLowering::DoNumberToUint8Clamped(lowering, node);
                    }
                }
            }
            IrOpcode::kIntegral32OrMinusZeroToBigInt => {
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::Word64(kIdentifyZeros),
                    machine_representation::kWord64,
                    Type::Any(),
                );
                if Self::lower::<0>() {
                    Self::DeferReplacement(
                        this,
                        node,
                        Self::InsertTypeOverrideForVerifier(
                            this,
                            &NodeProperties::GetType(node),
                            Node::InputAt(node, 0),
                        ),
                    );
                }
            }
            IrOpcode::kReferenceEqual => {
                Self::VisitBinop_0(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
                if Self::lower::<0>() {
                    Self::ChangeOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Equal(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kSameValueNumbersOnly => {
                Self::VisitBinop_0(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kSameValue => {
                if truncation.IsUnused() {
                    Self::VisitUnused_0(this, node, UseInfo::None_());
                    return;
                }
                if Self::BothInputsAre(this, node, Type::Number()) {
                    Self::VisitBinop_0(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::NumberSameValue(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::VisitBinop_0(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                }
            }
            IrOpcode::kTypeOf => {
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kNewConsString => {
                Self::ProcessInput_0(this, node, 0, UseInfo::TruncatingWord32()); // length
                Self::ProcessInput_0(this, node, 1, UseInfo::AnyTagged()); // first
                Self::ProcessInput_0(this, node, 2, UseInfo::AnyTagged()); // second
                Self::SetOutput_0(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kSpeculativeBigIntAdd
            | IrOpcode::kSpeculativeBigIntSubtract
            | IrOpcode::kSpeculativeBigIntMultiply
            | IrOpcode::kSpeculativeBigIntDivide
            | IrOpcode::kSpeculativeBigIntModulus
            | IrOpcode::kSpeculativeBigIntBitwiseAnd
            | IrOpcode::kSpeculativeBigIntBitwiseOr
            | IrOpcode::kSpeculativeBigIntBitwiseXor
            | IrOpcode::kSpeculativeBigIntShiftLeft
            | IrOpcode::kSpeculativeBigIntShiftRight => {
                'case: {
                    'case2: {
                        'case3: {
                            match on_1 {
                                IrOpcode::kSpeculativeBigIntAdd
                                | IrOpcode::kSpeculativeBigIntSubtract
                                | IrOpcode::kSpeculativeBigIntMultiply => {}
                                IrOpcode::kSpeculativeBigIntDivide | IrOpcode::kSpeculativeBigIntModulus => {
                                    break 'case3;
                                }
                                IrOpcode::kSpeculativeBigIntBitwiseAnd
                                | IrOpcode::kSpeculativeBigIntBitwiseOr
                                | IrOpcode::kSpeculativeBigIntBitwiseXor => break 'case2,
                                _ => break 'case,
                            }
                            if truncation.IsUnused() && Self::BothInputsAre(this, node, Type::BigInt()) {
                                Self::VisitUnused_0(this, node, UseInfo::None_());
                                return;
                            }
                            if Is64() && truncation.IsUsedAsWord64() {
                                Self::VisitBinop_0(
                                    this,
                                    node,
                                    UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                                    machine_representation::kWord64,
                                    Type::Any(),
                                );
                                if Self::lower::<0>() {
                                    Self::ChangeToPureOp(this, node, Self::Int64Op(this, node));
                                }
                                return;
                            }
                            let hint = BigIntOperationHintOf(Node::op(node));
                            match hint {
                                big_int_operation_hint::kBigInt64 => {
                                    Self::VisitBinop_0(
                                        this,
                                        node,
                                        UseInfo::CheckedBigInt64AsWord64(FeedbackSource::new()),
                                        machine_representation::kWord64,
                                        Type::SignedBigInt64(),
                                    );
                                    if Self::lower::<0>() {
                                        Self::ChangeOp(this, node, Self::Int64OverflowOp(this, node));
                                    }
                                    return;
                                }
                                big_int_operation_hint::kBigInt => {
                                    Self::VisitBinop_0(
                                        this,
                                        node,
                                        UseInfo::CheckedBigIntAsTaggedPointer(FeedbackSource::new()),
                                        machine_representation::kTaggedPointer,
                                        Type::Any(),
                                    );
                                    if Self::lower::<0>() {
                                        Self::ChangeOp(this, node, Self::BigIntOp(this, node));
                                    }
                                    return;
                                }
                                _ => {}
                            }
                        }
                        if truncation.IsUnused() && Self::BothInputsAre(this, node, Type::BigInt()) {
                            Self::VisitUnused_0(this, node, UseInfo::None_());
                            return;
                        }
                        let hint = BigIntOperationHintOf(Node::op(node));
                        match hint {
                            big_int_operation_hint::kBigInt64 => {
                                Self::VisitBinop_0(
                                    this,
                                    node,
                                    UseInfo::CheckedBigInt64AsWord64(FeedbackSource::new()),
                                    machine_representation::kWord64,
                                    Type::SignedBigInt64(),
                                );
                                if Self::lower::<0>() {
                                    Self::ChangeOp(this, node, Self::Int64OverflowOp(this, node));
                                }
                                return;
                            }
                            big_int_operation_hint::kBigInt => {
                                Self::VisitBinop_0(
                                    this,
                                    node,
                                    UseInfo::CheckedBigIntAsTaggedPointer(FeedbackSource::new()),
                                    machine_representation::kTaggedPointer,
                                    Type::Any(),
                                );
                                if Self::lower::<0>() {
                                    Self::ChangeOp(this, node, Self::BigIntOp(this, node));
                                }
                                return;
                            }
                            _ => {}
                        }
                    }
                    if truncation.IsUnused() && Self::BothInputsAre(this, node, Type::BigInt()) {
                        Self::VisitUnused_0(this, node, UseInfo::None_());
                        return;
                    }
                    if Is64() && truncation.IsUsedAsWord64() {
                        Self::VisitBinop_0(
                            this,
                            node,
                            UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                            machine_representation::kWord64,
                            Type::Any(),
                        );
                        if Self::lower::<0>() {
                            Self::ChangeToPureOp(this, node, Self::Int64Op(this, node));
                        }
                        return;
                    }
                    let hint = BigIntOperationHintOf(Node::op(node));
                    match hint {
                        big_int_operation_hint::kBigInt64 => {
                            Self::VisitBinop_0(
                                this,
                                node,
                                UseInfo::CheckedBigInt64AsWord64(FeedbackSource::new()),
                                machine_representation::kWord64,
                                Type::SignedBigInt64(),
                            );
                            if Self::lower::<0>() {
                                Self::ChangeToPureOp(this, node, Self::Int64Op(this, node));
                            }
                            return;
                        }
                        big_int_operation_hint::kBigInt => {
                            Self::VisitBinop_0(
                                this,
                                node,
                                UseInfo::CheckedBigIntAsTaggedPointer(FeedbackSource::new()),
                                machine_representation::kTaggedPointer,
                                Type::Any(),
                            );
                            if Self::lower::<0>() {
                                Self::ChangeOp(this, node, Self::BigIntOp(this, node));
                            }
                            return;
                        }
                        _ => {}
                    }
                }
                if truncation.IsUnused() && Self::BothInputsAre(this, node, Type::BigInt()) {
                    Self::VisitUnused_0(this, node, UseInfo::None_());
                    return;
                }
                if Is64() && Self::TryOptimizeBigInt64Shift_0(this, node, truncation, lowering) {
                    return;
                }
                Self::VisitBinop_0(
                    this,
                    node,
                    UseInfo::CheckedBigIntAsTaggedPointer(FeedbackSource::new()),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
                if Self::lower::<0>() {
                    Self::ChangeOp(this, node, Self::BigIntOp(this, node));
                }
            }
            IrOpcode::kSpeculativeBigIntEqual
            | IrOpcode::kSpeculativeBigIntLessThan
            | IrOpcode::kSpeculativeBigIntLessThanOrEqual
            | IrOpcode::kSpeculativeBigIntNegate => {
                if matches!(
                    on_1,
                    IrOpcode::kSpeculativeBigIntEqual
                        | IrOpcode::kSpeculativeBigIntLessThan
                        | IrOpcode::kSpeculativeBigIntLessThanOrEqual
                ) {
                    // Loose equality can throw a TypeError when failing to cast an object
                    // operand to primitive.
                    if truncation.IsUnused() && Self::BothInputsAre(this, node, Type::BigInt()) {
                        Self::VisitUnused_0(this, node, UseInfo::None_());
                        return;
                    }
                    let hint = BigIntOperationHintOf(Node::op(node));
                    match hint {
                        big_int_operation_hint::kBigInt64 => {
                            Self::VisitBinop_0(
                                this,
                                node,
                                UseInfo::CheckedBigInt64AsWord64(FeedbackSource::new()),
                                machine_representation::kBit,
                                Type::Any(),
                            );
                            if Self::lower::<0>() {
                                Self::ChangeToPureOp(this, node, Self::Int64Op(this, node));
                            }
                            return;
                        }
                        big_int_operation_hint::kBigInt => {
                            Self::VisitBinop_0(
                                this,
                                node,
                                UseInfo::CheckedBigIntAsTaggedPointer(FeedbackSource::new()),
                                machine_representation::kTaggedPointer,
                                Type::Any(),
                            );
                            if Self::lower::<0>() {
                                Self::ChangeToPureOp(this, node, Self::BigIntOp(this, node));
                            }
                            return;
                        }
                        _ => {}
                    }
                }
                // NOTE: If truncation is Unused, we still need to preserve at least the
                // BigInt type check (see http://crbug.com/1431713 for some details).
                // We can use the standard lowering to word64 operations and have
                // following phases remove the unused truncation and subtraction
                // operations.
                if Is64() && truncation.IsUsedAsWord64() {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                        machine_representation::kWord64,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::ChangeUnaryToPureBinaryOp(
                            this,
                            node,
                            MachineOperatorBuilder::Int64Sub(SimplifiedLowering::machine(lowering)),
                            0,
                            MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, 0),
                        );
                    }
                } else {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::CheckedBigIntAsTaggedPointer(FeedbackSource::new()),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::ChangeToPureOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::BigIntNegate(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                }
            }
            IrOpcode::kStringConcat => {
                // TODO(turbofan): We currently depend on having this first length input
                // to make sure that the overflow check is properly scheduled before the
                // actual string concatenation. We should also use the length to pass it
                // to the builtin or decide in optimized code how to construct the
                // resulting string (i.e. cons string or sequential string).
                Self::ProcessInput_0(this, node, 0, UseInfo::TaggedSigned()); // length
                Self::ProcessInput_0(this, node, 1, UseInfo::AnyTagged()); // first
                Self::ProcessInput_0(this, node, 2, UseInfo::AnyTagged()); // second
                Self::SetOutput_0(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kStringEqual
            | IrOpcode::kStringLessThan
            | IrOpcode::kStringLessThanOrEqual
            | IrOpcode::kStringOrOddballStrictEqual => {
                Self::VisitBinop_0(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kStringCharCodeAt => {
                Self::VisitBinop_0_UseInfo(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    UseInfo::Word(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
            }
            IrOpcode::kStringCodePointAt => {
                Self::VisitBinop_0_UseInfo(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    UseInfo::Word(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
            }
            IrOpcode::kStringFromSingleCharCode => {
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kStringFromSingleCodePoint => {
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kStringFromCodePointAt => {
                Self::VisitBinop_0_UseInfo(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    UseInfo::Word(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kStringIndexOf => {
                Self::ProcessInput_0(this, node, 0, UseInfo::AnyTagged());
                Self::ProcessInput_0(this, node, 1, UseInfo::AnyTagged());
                Self::ProcessInput_0(this, node, 2, UseInfo::TaggedSigned());
                Self::SetOutput_0(this, node, machine_representation::kTaggedSigned, Type::Any());
            }
            IrOpcode::kStringLength | IrOpcode::kStringWrapperLength => {
                Self::VisitUnop_0(this, node, UseInfo::TaggedPointer(), machine_representation::kWord32, Type::Any());
            }
            IrOpcode::kTypedArrayLength => {
                Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), MachineType::PointerRepresentation(), Type::Any());
            }
            IrOpcode::kStringSubstring => {
                Self::ProcessInput_0(this, node, 0, UseInfo::AnyTagged());
                Self::ProcessInput_0(this, node, 1, UseInfo::TruncatingWord32());
                Self::ProcessInput_0(this, node, 2, UseInfo::TruncatingWord32());
                Self::ProcessRemainingInputs_0(this, node, 3);
                Self::SetOutput_0(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kStringToLowerCaseIntl | IrOpcode::kStringToUpperCaseIntl => {
                Self::ProcessInput_0(this, node, 0, UseInfo::AnyTagged());
                Self::ProcessInput_0(this, node, 1, UseInfo::TaggedPointer());
                Self::ProcessInput_0(this, node, 2, UseInfo::TaggedPointer());
                Self::ProcessRemainingInputs_0(this, node, 3);
                Self::SetOutput_0(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kStringLocaleCompareIntl => {
                Self::ProcessInput_0(this, node, 0, UseInfo::AnyTagged()); // localeCompareFn
                Self::ProcessInput_0(this, node, 1, UseInfo::AnyTagged()); // left
                Self::ProcessInput_0(this, node, 2, UseInfo::AnyTagged()); // right
                Self::ProcessInput_0(this, node, 3, UseInfo::AnyTagged()); // locales
                Self::ProcessInput_0(this, node, 4, UseInfo::TaggedPointer()); // context
                Self::ProcessInput_0(this, node, 5, UseInfo::TaggedPointer()); // frame_state
                Self::ProcessRemainingInputs_0(this, node, 6);
                Self::SetOutput_0(this, node, machine_representation::kTaggedSigned, Type::Any());
            }
            IrOpcode::kCheckBounds => {
                Self::VisitCheckBounds_0(this, node, lowering);
            }
            IrOpcode::kCheckHeapObject => {
                if Self::InputCannotBe(this, node, Type::SignedSmall()) {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                } else {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::CheckedHeapObjectAsTaggedPointer(FeedbackSource::new()),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                }
                if Self::lower::<0>() {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kCheckIf => {
                Self::ProcessInput_0(this, node, 0, UseInfo::Bool());
                Self::ProcessRemainingInputs_0(this, node, 1);
                Self::SetOutput_0(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kCheckInternalizedString => {
                Self::VisitCheck_0(this, node, Type::InternalizedString(), lowering);
            }
            IrOpcode::kCheckNumber => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::Number()) {
                    Self::VisitNoop_0(this, node, truncation, Type::Any());
                } else {
                    Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                }
            }
            IrOpcode::kCheckNumberOrUndefined => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let output_type = Type::Intersect(input_type, Type::NumberOrUndefined(), Self::zone(this));
                if Type::Is(&raw const input_type, Type::NumberOrUndefined()) {
                    if truncation.IsUnused() {
                        Self::VisitUnused_0(this, node, UseInfo::None_());
                    } else if truncation.TruncatesBooleanAndNullAndBigIntToNumber() {
                        Self::VisitUnop_0(
                            this,
                            node,
                            UseInfo::TruncatingFloat64OrUndefined(truncation.identify_zeros()),
                            machine_representation::kFloat64,
                            output_type,
                        );
                        if Self::lower::<0>() {
                            Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                        }
                    } else {
                        Self::VisitNoop_0(this, node, truncation, output_type);
                    }
                } else {
                    Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, output_type);
                }
            }
            IrOpcode::kCheckNumberFitsInt32 => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::Signed32()) {
                    Self::VisitNoop_0(this, node, truncation, Type::Any());
                } else {
                    Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                }
            }
            IrOpcode::kCheckReceiver => {
                Self::VisitCheck_0(this, node, Type::Receiver(), lowering);
            }
            IrOpcode::kCheckReceiverOrNullOrUndefined => {
                Self::VisitCheck_0(this, node, Type::ReceiverOrNullOrUndefined(), lowering);
            }
            IrOpcode::kCheckSmi => {
                let params = CheckParametersOf(Node::op(node));
                if SmiValuesAre32Bits() && truncation.IsUsedAsWord32() {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::CheckedSignedSmallAsWord32(kDistinguishZeros, *CheckParameters::feedback(params)),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                } else {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::CheckedSignedSmallAsTaggedSigned(
                            *CheckParameters::feedback(params),
                            kDistinguishZeros,
                        ),
                        machine_representation::kTaggedSigned,
                        Type::Any(),
                    );
                }
                if Self::lower::<0>() {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kCheckString => {
                let params = CheckParametersOf(Node::op(node));
                if Self::InputIs(this, node, Type::String_()) {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::CheckedHeapObjectAsTaggedPointer(*CheckParameters::feedback(params)),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                }
            }
            IrOpcode::kCheckStringOrStringWrapper => {
                let params = CheckParametersOf(Node::op(node));
                if Self::InputIs(this, node, Type::StringOrStringWrapper()) {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::CheckedHeapObjectAsTaggedPointer(*CheckParameters::feedback(params)),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                }
            }
            IrOpcode::kCheckStringOrOddball => {
                let params = CheckParametersOf(Node::op(node));
                if Self::InputIs(this, node, Type::StringOrOddball()) {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::CheckedHeapObjectAsTaggedPointer(*CheckParameters::feedback(params)),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                }
            }
            IrOpcode::kCheckSymbol => {
                Self::VisitCheck_0(this, node, Type::Symbol(), lowering);
            }
            IrOpcode::kAllocate => {
                Self::ProcessInput_0(this, node, 0, UseInfo::Word());
                Self::ProcessRemainingInputs_0(this, node, 1);
                Self::SetOutput_0(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kLoadFramePointer => {
                Self::SetOutput_0(this, node, MachineType::PointerRepresentation(), Type::Any());
            }
            IrOpcode::kLoadStackPointer => {
                Self::SetOutput_0(this, node, MachineType::PointerRepresentation(), Type::Any());
            }
            IrOpcode::kSetStackPointer => {
                Self::SetOutput_0(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kLoadMessage => {
                if truncation.IsUnused() {
                    Self::VisitUnused_0(this, node, UseInfo::None_());
                    return;
                }
                Self::VisitUnop_0(this, node, UseInfo::Word(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kStoreMessage => {
                Self::ProcessInput_0(this, node, 0, UseInfo::Word());
                Self::ProcessInput_0(this, node, 1, UseInfo::AnyTagged());
                Self::ProcessRemainingInputs_0(this, node, 2);
                Self::SetOutput_0(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kLoadFieldByIndex => {
                if truncation.IsUnused() {
                    Self::VisitUnused_0(this, node, UseInfo::None_());
                    return;
                }
                Self::VisitBinop_0_UseInfo(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    UseInfo::TruncatingWord32(),
                    machine_representation::kTagged,
                    Type::Any(),
                );
            }
            IrOpcode::kLoadDictionaryField => {
                Self::ProcessInput_0(this, node, 0, UseInfo::AnyTagged()); // lookup start object
                Self::ProcessInput_0(this, node, 1, UseInfo::AnyTagged()); // receiver
                Self::ProcessInput_0(this, node, 2, UseInfo::AnyTagged()); // context
                Self::ProcessInput_0(this, node, 3, UseInfo::AnyTagged()); // frame state
                Self::ProcessRemainingInputs_0(this, node, 4); // effect and control
                Self::SetOutput_0(this, node, machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kLoadField => {
                if truncation.IsUnused() {
                    Self::VisitUnused_0(this, node, UseInfo::None_());
                    return;
                }
                let mut access = *FieldAccessOf(Node::op(node));
                let representation = access.machine_type.representation();
                Self::VisitUnop_0(this, node, UseInfoForBasePointer(&raw const access), representation, Type::Any());
            }
            IrOpcode::kStoreField => {
                let mut access = *FieldAccessOf(Node::op(node));
                let value_node = Node::InputAt(node, 1);
                let input_info = Self::GetInfo(this, value_node);
                let mut field_representation = access.machine_type.representation();
                // Convert to Smi if possible, such that we can avoid a write barrier.
                if field_representation == machine_representation::kTagged
                    && Type::Is(&Self::TypeOf(this, value_node), Type::SignedSmall())
                {
                    field_representation = machine_representation::kTaggedSigned;
                }
                let write_barrier_kind = Self::WriteBarrierKindFor_i32(
                    this,
                    access.base_is_tagged,
                    field_representation,
                    access.offset,
                    access.type_,
                    RepresentationSelector_NodeInfo::representation(input_info),
                    value_node,
                );
                Self::ProcessInput_0(this, node, 0, UseInfoForBasePointer(&raw const access));
                Self::ProcessInput_0(
                    this,
                    node,
                    1,
                    TruncatingUseInfoFromRepresentation(field_representation, &Type::Any()),
                );
                Self::ProcessRemainingInputs_0(this, node, 2);
                Self::SetOutput_0(this, node, machine_representation::kNone, Type::Any());
                if Self::lower::<0>() {
                    if write_barrier_kind < access.write_barrier_kind {
                        access.write_barrier_kind = write_barrier_kind;
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::StoreField(
                                JSGraph::simplified((*this).jsgraph_),
                                &raw const access,
                                true,
                            ),
                        );
                    }
                }
            }
            IrOpcode::kLoadElement => {
                if truncation.IsUnused() {
                    Self::VisitUnused_0(this, node, UseInfo::None_());
                    return;
                }
                let mut access = *ElementAccessOf(Node::op(node));
                Self::VisitBinop_0_UseInfo(
                    this,
                    node,
                    UseInfoForBasePointer_ElementAccess_ref(&raw const access),
                    UseInfo::Word(),
                    access.machine_type.representation(),
                    Type::Any(),
                );
            }
            IrOpcode::kLoadStackArgument => {
                if truncation.IsUnused() {
                    Self::VisitUnused_0(this, node, UseInfo::None_());
                    return;
                }
                Self::VisitBinop_0(this, node, UseInfo::Word(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kStoreElement => {
                let mut access = *ElementAccessOf(Node::op(node));
                let value_node = Node::InputAt(node, 2);
                let input_info = Self::GetInfo(this, value_node);
                let mut element_representation = access.machine_type.representation();
                // Convert to Smi if possible, such that we can avoid a write barrier.
                if element_representation == machine_representation::kTagged
                    && Type::Is(&Self::TypeOf(this, value_node), Type::SignedSmall())
                {
                    element_representation = machine_representation::kTaggedSigned;
                }
                let write_barrier_kind = Self::WriteBarrierKindFor(
                    this,
                    access.base_is_tagged,
                    element_representation,
                    access.type_,
                    RepresentationSelector_NodeInfo::representation(input_info),
                    value_node,
                );
                Self::ProcessInput_0(this, node, 0, UseInfoForBasePointer_ElementAccess_ref(&raw const access)); // base
                Self::ProcessInput_0(this, node, 1, UseInfo::Word()); // index
                Self::ProcessInput_0(
                    this,
                    node,
                    2,
                    TruncatingUseInfoFromRepresentation(element_representation, &raw const access.type_),
                ); // value
                Self::ProcessRemainingInputs_0(this, node, 3);
                Self::SetOutput_0(this, node, machine_representation::kNone, Type::Any());
                if Self::lower::<0>() {
                    if write_barrier_kind < access.write_barrier_kind {
                        access.write_barrier_kind = write_barrier_kind;
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::StoreElement(
                                JSGraph::simplified((*this).jsgraph_),
                                &raw const access,
                            ),
                        );
                    }
                }
            }
            IrOpcode::kNumberIsFloat64Hole => {
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kBit,
                    Type::Any(),
                );
            }
            IrOpcode::kTransitionAndStoreElement => {
                let value_type = Self::TypeOf(this, Node::InputAt(node, 2));
                Self::ProcessInput_0(this, node, 0, UseInfo::AnyTagged()); // array
                Self::ProcessInput_0(this, node, 1, UseInfo::Word()); // index
                if Type::Is(&raw const value_type, Type::SignedSmall()) {
                    Self::ProcessInput_0(this, node, 2, UseInfo::TruncatingWord32()); // value
                    if Self::lower::<0>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::StoreSignedSmallElement(Self::simplified(this)),
                        );
                    }
                } else if Type::Is(&raw const value_type, Type::Number()) {
                    Self::ProcessInput_0(this, node, 2, UseInfo::TruncatingFloat64(kDistinguishZeros)); // value
                    if Self::lower::<0>() {
                        let double_map = DoubleMapParameterOf(Node::op(node));
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::TransitionAndStoreNumberElement(
                                Self::simplified(this),
                                double_map,
                            ),
                        );
                    }
                } else if Type::Is(&raw const value_type, Type::NonNumber()) {
                    Self::ProcessInput_0(this, node, 2, UseInfo::AnyTagged()); // value
                    if Self::lower::<0>() {
                        let fast_map = FastMapParameterOf(Node::op(node));
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::TransitionAndStoreNonNumberElement(
                                Self::simplified(this),
                                fast_map,
                                value_type,
                            ),
                        );
                    }
                } else {
                    Self::ProcessInput_0(this, node, 2, UseInfo::AnyTagged()); // value
                }
                Self::ProcessRemainingInputs_0(this, node, 3);
                Self::SetOutput_0(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kLoadTypedElement => {
                let rep = MachineRepresentationFromArrayType(ExternalArrayTypeOf(Node::op(node)));
                Self::ProcessInput_0(this, node, 0, UseInfo::AnyTagged()); // buffer
                Self::ProcessInput_0(this, node, 1, UseInfo::AnyTagged()); // base pointer
                Self::ProcessInput_0(this, node, 2, UseInfo::Word()); // external pointer
                Self::ProcessInput_0(this, node, 3, UseInfo::Word()); // index
                Self::ProcessRemainingInputs_0(this, node, 4);
                Self::SetOutput_0(this, node, rep, Type::Any());
            }
            IrOpcode::kLoadDataViewElement => {
                let rep = MachineRepresentationFromArrayType(ExternalArrayTypeOf(Node::op(node)));
                Self::ProcessInput_0(this, node, 0, UseInfo::AnyTagged()); // object
                Self::ProcessInput_0(this, node, 1, UseInfo::Word()); // base
                Self::ProcessInput_0(this, node, 2, UseInfo::Word()); // index
                Self::ProcessInput_0(this, node, 3, UseInfo::Bool()); // little-endian
                Self::ProcessRemainingInputs_0(this, node, 4);
                Self::SetOutput_0(this, node, rep, Type::Any());
            }
            IrOpcode::kStoreTypedElement => {
                let rep = MachineRepresentationFromArrayType(ExternalArrayTypeOf(Node::op(node)));
                Self::ProcessInput_0(this, node, 0, UseInfo::AnyTagged()); // buffer
                Self::ProcessInput_0(this, node, 1, UseInfo::AnyTagged()); // base pointer
                Self::ProcessInput_0(this, node, 2, UseInfo::Word()); // external pointer
                Self::ProcessInput_0(this, node, 3, UseInfo::Word()); // index
                Self::ProcessInput_0(this, node, 4, TruncatingUseInfoFromRepresentation(rep, &Type::Any())); // value
                Self::ProcessRemainingInputs_0(this, node, 5);
                Self::SetOutput_0(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kStoreDataViewElement => {
                let rep = MachineRepresentationFromArrayType(ExternalArrayTypeOf(Node::op(node)));
                Self::ProcessInput_0(this, node, 0, UseInfo::AnyTagged()); // object
                Self::ProcessInput_0(this, node, 1, UseInfo::Word()); // base
                Self::ProcessInput_0(this, node, 2, UseInfo::Word()); // index
                Self::ProcessInput_0(this, node, 3, TruncatingUseInfoFromRepresentation(rep, &Type::Any())); // value
                Self::ProcessInput_0(this, node, 4, UseInfo::Bool()); // little-endian
                Self::ProcessRemainingInputs_0(this, node, 5);
                Self::SetOutput_0(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kConvertReceiver => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                Self::ProcessInput_0(this, node, 0, UseInfo::AnyTagged()); // object
                Self::ProcessInput_0(this, node, 1, UseInfo::AnyTagged()); // native_context
                Self::ProcessInput_0(this, node, 2, UseInfo::AnyTagged()); // global_proxy
                Self::ProcessRemainingInputs_0(this, node, 3);
                Self::SetOutput_0(this, node, machine_representation::kTaggedPointer, Type::Any());
                if Self::lower::<0>() {
                    // Try to optimize the {node} based on the input type.
                    if Type::Is(&raw const input_type, Type::Receiver()) {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    } else if Type::Is(&raw const input_type, Type::NullOrUndefined()) {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 2));
                    } else if !Type::Maybe(&raw const input_type, Type::NullOrUndefined()) {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::ConvertReceiver(
                                SimplifiedLowering::simplified(lowering),
                                convert_receiver_mode::kNotNullOrUndefined,
                            ),
                        );
                    }
                }
            }
            IrOpcode::kPlainPrimitiveToNumber => {
                if Self::InputIs(this, node, Type::Boolean()) {
                    Self::VisitUnop_0(this, node, UseInfo::Bool(), machine_representation::kWord32, Type::Any());
                    if Self::lower::<0>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertSemanticsHintForVerifier(this, Node::op(node), Node::InputAt(node, 0)),
                        );
                    }
                } else if Self::InputIs(this, node, Type::String_()) {
                    Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                    if Self::lower::<0>() {
                        Self::ChangeOp(this, node, SimplifiedOperatorBuilder::StringToNumber(Self::simplified(this)));
                    }
                } else if truncation.IsUsedAsWord32() && !truncation.check_safe_integer() {
                    if Self::InputIs(this, node, Type::NumberOrOddball()) {
                        Self::VisitUnop_0(
                            this,
                            node,
                            UseInfo::TruncatingWord32(),
                            machine_representation::kWord32,
                            Type::Any(),
                        );
                        if Self::lower::<0>() {
                            Self::DeferReplacement(
                                this,
                                node,
                                Self::InsertSemanticsHintForVerifier(this, Node::op(node), Node::InputAt(node, 0)),
                            );
                        }
                    } else {
                        Self::VisitUnop_0(
                            this,
                            node,
                            UseInfo::AnyTagged(),
                            machine_representation::kWord32,
                            Type::Any(),
                        );
                        if Self::lower::<0>() {
                            Self::ChangeOp(
                                this,
                                node,
                                SimplifiedOperatorBuilder::PlainPrimitiveToWord32(Self::simplified(this)),
                            );
                        }
                    }
                } else if truncation.TruncatesOddballAndBigIntToNumber() {
                    if Self::InputIs(this, node, Type::NumberOrOddball()) {
                        Self::VisitUnop_0(
                            this,
                            node,
                            UseInfo::TruncatingFloat64(kDistinguishZeros),
                            machine_representation::kFloat64,
                            Type::Any(),
                        );
                        if Self::lower::<0>() {
                            Self::DeferReplacement(
                                this,
                                node,
                                Self::InsertSemanticsHintForVerifier(this, Node::op(node), Node::InputAt(node, 0)),
                            );
                        }
                    } else {
                        Self::VisitUnop_0(
                            this,
                            node,
                            UseInfo::AnyTagged(),
                            machine_representation::kFloat64,
                            Type::Any(),
                        );
                        if Self::lower::<0>() {
                            Self::ChangeOp(
                                this,
                                node,
                                SimplifiedOperatorBuilder::PlainPrimitiveToFloat64(Self::simplified(this)),
                            );
                        }
                    }
                } else {
                    Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                }
            }
            IrOpcode::kSpeculativeToNumber => {
                let p = NumberOperationParametersOf(Node::op(node));
                match NumberOperationParameters::hint(p) {
                    number_operation_hint::kSignedSmall | number_operation_hint::kSignedSmallInputs => {
                        Self::VisitUnop_0(
                            this,
                            node,
                            CheckedUseInfoAsWord32FromHint(
                                NumberOperationParameters::hint(p),
                                kDistinguishZeros,
                                NumberOperationParameters::feedback(p),
                            ),
                            machine_representation::kWord32,
                            Type::Signed32(),
                        );
                    }
                    number_operation_hint::kAdditiveSafeInteger
                    | number_operation_hint::kNumber
                    | number_operation_hint::kNumberOrBoolean
                    | number_operation_hint::kNumberOrOddball => {
                        Self::VisitUnop_0(
                            this,
                            node,
                            CheckedUseInfoAsFloat64FromHint(
                                NumberOperationParameters::hint(p),
                                NumberOperationParameters::feedback(p),
                                kDistinguishZeros,
                            ),
                            machine_representation::kFloat64,
                            Type::Any(),
                        );
                    }
                    _ => {}
                }
                if Self::lower::<0>() {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kSpeculativeToBigInt => {
                if truncation.IsUnused() && Self::InputIs(this, node, Type::BigInt()) {
                    Self::VisitUnused_0(this, node, UseInfo::None_());
                    return;
                }
                if Is64() && truncation.IsUsedAsWord64() {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                        machine_representation::kWord64,
                        Type::Any(),
                    );
                } else {
                    let p = BigIntOperationParametersOf(Node::op(node));
                    match BigIntOperationParameters::hint(p) {
                        big_int_operation_hint::kBigInt64 => {
                            Self::VisitUnop_0(
                                this,
                                node,
                                UseInfo::CheckedBigInt64AsWord64(*BigIntOperationParameters::feedback(p)),
                                machine_representation::kWord64,
                                Type::Any(),
                            );
                        }
                        big_int_operation_hint::kBigInt => {
                            Self::VisitUnop_0(
                                this,
                                node,
                                UseInfo::CheckedBigIntAsTaggedPointer(*BigIntOperationParameters::feedback(p)),
                                machine_representation::kTaggedPointer,
                                Type::Any(),
                            );
                        }
                        _ => {}
                    }
                }
                if Self::lower::<0>() {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kObjectIsArrayBufferView => {
                // TODO(turbofan): Introduce a Type::ArrayBufferView?
                Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
            }
            IrOpcode::kObjectIsBigInt => {
                Self::VisitObjectIs_0(this, node, Type::BigInt(), lowering);
            }
            IrOpcode::kObjectIsCallable => {
                Self::VisitObjectIs_0(this, node, Type::Callable(), lowering);
            }
            IrOpcode::kObjectIsConstructor => {
                // TODO(turbofan): Introduce a Type::Constructor?
                Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
            }
            IrOpcode::kObjectIsDetectableCallable => {
                Self::VisitObjectIs_0(this, node, Type::DetectableCallable(), lowering);
            }
            IrOpcode::kObjectIsFiniteNumber => {
                let input_type = Self::GetUpperBound(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, (*(*this).type_cache_).kSafeInteger) {
                    Self::VisitUnop_0(this, node, UseInfo::None_(), machine_representation::kBit, Type::Any());
                    if Self::lower::<0>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::Maybe(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_0(this, node, UseInfo::Any(), machine_representation::kBit, Type::Any());
                    if Self::lower::<0>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::NumberIsFinite(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
                }
            }
            IrOpcode::kNumberIsFinite => {
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kBit,
                    Type::Any(),
                );
            }
            IrOpcode::kObjectIsSafeInteger => {
                let input_type = Self::GetUpperBound(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, (*(*this).type_cache_).kSafeInteger) {
                    Self::VisitUnop_0(this, node, UseInfo::None_(), machine_representation::kBit, Type::Any());
                    if Self::lower::<0>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::Maybe(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_0(this, node, UseInfo::Any(), machine_representation::kBit, Type::Any());
                    if Self::lower::<0>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::NumberIsSafeInteger(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
                }
            }
            IrOpcode::kNumberIsSafeInteger => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            IrOpcode::kObjectIsInteger => {
                let input_type = Self::GetUpperBound(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, (*(*this).type_cache_).kSafeInteger) {
                    Self::VisitUnop_0(this, node, UseInfo::None_(), machine_representation::kBit, Type::Any());
                    if Self::lower::<0>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::Maybe(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_0(this, node, UseInfo::Any(), machine_representation::kBit, Type::Any());
                    if Self::lower::<0>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::NumberIsInteger(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
                }
            }
            IrOpcode::kNumberIsInteger => {
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kBit,
                    Type::Any(),
                );
            }
            IrOpcode::kObjectIsMinusZero => {
                let input_type = Self::GetUpperBound(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::MinusZero()) {
                    Self::VisitUnop_0(this, node, UseInfo::None_(), machine_representation::kBit, Type::Any());
                    if Self::lower::<0>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::Maybe(&raw const input_type, Type::MinusZero()) {
                    Self::VisitUnop_0(this, node, UseInfo::Any(), machine_representation::kBit, Type::Any());
                    if Self::lower::<0>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::NumberIsMinusZero(Self::simplified(this)),
                        );
                    }
                } else {
                    Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
                }
            }
            IrOpcode::kObjectIsNaN => {
                let input_type = Self::GetUpperBound(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::NaN()) {
                    Self::VisitUnop_0(this, node, UseInfo::None_(), machine_representation::kBit, Type::Any());
                    if Self::lower::<0>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::Maybe(&raw const input_type, Type::NaN()) {
                    Self::VisitUnop_0(this, node, UseInfo::Any(), machine_representation::kBit, Type::Any());
                    if Self::lower::<0>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::ChangeOp(this, node, SimplifiedOperatorBuilder::NumberIsNaN(Self::simplified(this)));
                    }
                } else {
                    Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
                }
            }
            IrOpcode::kNumberIsNaN => {
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kBit,
                    Type::Any(),
                );
            }
            IrOpcode::kObjectIsNonCallable => {
                Self::VisitObjectIs_0(this, node, Type::NonCallable(), lowering);
            }
            IrOpcode::kObjectIsNumber => {
                Self::VisitObjectIs_0(this, node, Type::Number(), lowering);
            }
            IrOpcode::kObjectIsReceiver => {
                Self::VisitObjectIs_0(this, node, Type::Receiver(), lowering);
            }
            IrOpcode::kObjectIsSmi => {
                // TODO(turbofan): Optimize based on input representation.
                Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
            }
            IrOpcode::kObjectIsString => {
                Self::VisitObjectIs_0(this, node, Type::String_(), lowering);
            }
            IrOpcode::kObjectIsSymbol => {
                Self::VisitObjectIs_0(this, node, Type::Symbol(), lowering);
            }
            IrOpcode::kObjectIsUndetectable => {
                Self::VisitObjectIs_0(this, node, Type::Undetectable(), lowering);
            }
            IrOpcode::kArgumentsLength | IrOpcode::kRestLength => {
                Self::SetOutput_0(this, node, machine_representation::kTaggedSigned, Type::Any());
            }
            IrOpcode::kNewDoubleElements | IrOpcode::kNewSmiOrObjectElements => {
                Self::VisitUnop_0(this, node, UseInfo::Word(), machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kNewArgumentsElements => {
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::TaggedSigned(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kCheckFloat64Hole => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let mode = CheckFloat64HoleParameters::mode(CheckFloat64HoleParametersOf(Node::op(node)));
                if mode == check_float64_hole_mode::kAllowReturnHole {
                    // If {mode} is allow-return-hole _and_ the {truncation}
                    // identifies NaN and undefined, we can just pass along
                    // the {truncation} and completely wipe the {node}.
                    if truncation.IsUnused() {
                        Self::VisitUnused_0(this, node, UseInfo::None_());
                        return;
                    }
                    if truncation.TruncatesOddballAndBigIntToNumber() {
                        Self::VisitUnop_0(
                            this,
                            node,
                            UseInfo::TruncatingFloat64(kDistinguishZeros),
                            machine_representation::kFloat64,
                            Type::Any(),
                        );
                        if Self::lower::<0>() {
                            Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                        }
                        return;
                    }
                }
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::new(
                        machine_representation::kFloat64,
                        Truncation::Any(kDistinguishZeros, false),
                        type_check_kind::kNone,
                        FeedbackSource::new(),
                    ),
                    machine_representation::kFloat64,
                    Type::Number(),
                );
                if Self::lower::<0>() && Type::Is(&raw const input_type, Type::Number()) {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kChangeFloat64HoleToTagged => {
                // If the {truncation} identifies NaN and undefined, we can just pass
                // along the {truncation} and completely wipe the {node}.
                if truncation.IsUnused() {
                    Self::VisitUnused_0(this, node, UseInfo::None_());
                    return;
                }
                if truncation.TruncatesOddballAndBigIntToNumber() {
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                    return;
                }
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::new(
                        machine_representation::kFloat64,
                        Truncation::Any(kDistinguishZeros, false),
                        type_check_kind::kNone,
                        FeedbackSource::new(),
                    ),
                    machine_representation::kTagged,
                    Type::Any(),
                );
            }
            IrOpcode::kChangeFloat64OrUndefinedOrHoleToTagged => {
                // TODO(nicohartmann): Consider using truncation.
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::new(
                        machine_representation::kFloat64,
                        Truncation::BooleanAndNullAndBigIntToNumber(kDistinguishZeros),
                        type_check_kind::kNone,
                        FeedbackSource::new(),
                    ),
                    machine_representation::kTagged,
                    Type::Any(),
                );
            }
            IrOpcode::kCheckNotTaggedHole => {
                Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kCheckClosure => {
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::CheckedHeapObjectAsTaggedPointer(FeedbackSource::new()),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kConvertTaggedHoleToUndefined => {
                if Self::InputIs(this, node, Type::NumberOrHole())
                    && truncation.IsUsedAsWord32()
                    && !truncation.check_safe_integer()
                {
                    // Propagate the Word32 truncation.
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else if Self::InputIs(this, node, Type::NumberOrHole())
                    && truncation.TruncatesOddballAndBigIntToNumber()
                {
                    // Propagate the Float64 truncation.
                    Self::VisitUnop_0(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else if Self::InputIs(this, node, Type::NumberOrUndefinedOrHole())
                    && truncation.TruncatesBooleanAndNullAndBigIntToNumber()
                {
                    Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                } else if Self::InputIs(this, node, Type::NonInternal()) {
                    Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                    if Self::lower::<0>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    // TODO(turbofan): Add a (Tagged) truncation that identifies hole
                    // and undefined, i.e. for a[i] === obj cases.
                    Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                }
            }
            IrOpcode::kCheckEqualsSymbol | IrOpcode::kCheckEqualsInternalizedString => {
                Self::VisitBinop_0(this, node, UseInfo::AnyTagged(), machine_representation::kNone, Type::Any());
            }
            IrOpcode::kMapGuard => {
                // Eliminate MapGuard nodes here.
                Self::VisitUnused_0(this, node, UseInfo::None_());
            }
            IrOpcode::kCheckMaps => {
                let p = CheckMapsParametersOf(Node::op(node));
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::CheckedHeapObjectAsTaggedPointer(*CheckMapsParameters::feedback(p)),
                    machine_representation::kNone,
                    Type::Any(),
                );
            }
            IrOpcode::kCheckHomomorphic => {
                let p = CheckHomomorphicParametersOf(Node::op(node));
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::CheckedHeapObjectAsTaggedPointer(*CheckHomomorphicParameters::feedback(p)),
                    machine_representation::kNone,
                    Type::Any(),
                );
            }
            IrOpcode::kTransitionElementsKind => {
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::CheckedHeapObjectAsTaggedPointer(FeedbackSource::new()),
                    machine_representation::kNone,
                    Type::Any(),
                );
            }
            IrOpcode::kTransitionElementsKindOrCheckMap => {
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::CheckedHeapObjectAsTaggedPointer(FeedbackSource::new()),
                    machine_representation::kNone,
                    Type::Any(),
                );
            }
            IrOpcode::kCompareMaps => {
                Self::VisitUnop_0(
                    this,
                    node,
                    UseInfo::CheckedHeapObjectAsTaggedPointer(FeedbackSource::new()),
                    machine_representation::kBit,
                    Type::Any(),
                );
            }
            IrOpcode::kEnsureWritableFastElements => {
                Self::VisitBinop_0(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kMaybeGrowFastElements => {
                Self::ProcessInput_0(this, node, 0, UseInfo::AnyTagged()); // object
                Self::ProcessInput_0(this, node, 1, UseInfo::AnyTagged()); // elements
                Self::ProcessInput_0(this, node, 2, UseInfo::TruncatingWord32()); // index
                Self::ProcessInput_0(this, node, 3, UseInfo::TruncatingWord32()); // length
                Self::ProcessRemainingInputs_0(this, node, 4);
                Self::SetOutput_0(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kDateNow => {
                Self::VisitInputs_0(this, node);
                Self::SetOutput_0(this, node, machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kDoubleArrayMax => {
                Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kDoubleArrayMin => {
                Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kFrameState => {
                Self::VisitFrameState_0(this, FrameState::new(node));
            }
            IrOpcode::kStateValues => {
                Self::VisitStateValues_0(this, node);
            }
            IrOpcode::kObjectState => {
                Self::VisitObjectState_0(this, node);
            }
            IrOpcode::kObjectId => {
                Self::SetOutput_0(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kTypeGuard => {
                if truncation.IsUnused() {
                    Self::VisitUnused_0(this, node, UseInfo::None_());
                    return;
                }
                // We just get rid of the sigma here, choosing the best representation
                // for the sigma's type.
                let type_ = Self::TypeOf(this, node);
                let representation = Self::GetOutputInfoForPhi(this, type_, truncation);
                // Here we pretend that the input has the sigma's type for the
                // conversion.
                let use_ = UseInfo::new(representation, truncation, type_check_kind::kNone, FeedbackSource::new());
                if Self::propagate::<0>() {
                    Self::EnqueueInput_0(this, node, 0, use_);
                } else if Self::lower::<0>() {
                    Self::ConvertInput(this, node, 0, use_, type_);
                }
                Self::ProcessRemainingInputs_0(this, node, 1);
                Self::SetOutput_0(this, node, representation, Type::Any());
            }
            IrOpcode::kFinishRegion => {
                Self::VisitInputs_0(this, node);
                // Assume the output is tagged pointer.
                Self::SetOutput_0(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kReturn => {
                Self::VisitReturn_0(this, node);
                // Assume the output is tagged.
                Self::SetOutput_0(this, node, machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kFindOrderedHashMapEntry => {
                let key_type = Self::TypeOf(this, Node::InputAt(node, 1));
                if Type::Is(&raw const key_type, Type::Signed32OrMinusZero()) {
                    Self::VisitBinop_0_UseInfo(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        UseInfo::TruncatingWord32(),
                        MachineType::PointerRepresentation(),
                        Type::Any(),
                    );
                    if Self::lower::<0>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::FindOrderedHashMapEntryForInt32Key(
                                SimplifiedLowering::simplified(lowering),
                            ),
                        );
                    }
                } else {
                    Self::VisitBinop_0(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        machine_representation::kTaggedSigned,
                        Type::Any(),
                    );
                }
            }
            IrOpcode::kFindOrderedHashSetEntry => {
                Self::VisitBinop_0(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    machine_representation::kTaggedSigned,
                    Type::Any(),
                );
            }
            IrOpcode::kWeakCollectionGet => {
                Self::VisitBinop_0(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kFastApiCall => {
                Self::VisitFastApiCall_0(this, node, lowering);
            }
            // Operators with all inputs tagged and no or tagged output have uniform
            // handling.
            IrOpcode::kEnd
            | IrOpcode::kIfSuccess
            | IrOpcode::kIfException
            | IrOpcode::kIfTrue
            | IrOpcode::kIfFalse
            | IrOpcode::kIfValue
            | IrOpcode::kIfDefault
            | IrOpcode::kDeoptimize
            | IrOpcode::kEffectPhi
            | IrOpcode::kTerminate
            | IrOpcode::kCheckpoint
            | IrOpcode::kLoop
            | IrOpcode::kMerge
            | IrOpcode::kThrow
            | IrOpcode::kBeginRegion
            | IrOpcode::kProjection
            | IrOpcode::kOsrValue
            | IrOpcode::kArgumentsElementsState
            | IrOpcode::kArgumentsLengthState
            | IrOpcode::kUnreachable
            | IrOpcode::kRuntimeAbort
            | IrOpcode::kJSEqual
            | IrOpcode::kJSStrictEqual
            | IrOpcode::kJSLessThan
            | IrOpcode::kJSGreaterThan
            | IrOpcode::kJSLessThanOrEqual
            | IrOpcode::kJSGreaterThanOrEqual
            | IrOpcode::kJSBitwiseOr
            | IrOpcode::kJSBitwiseXor
            | IrOpcode::kJSBitwiseAnd
            | IrOpcode::kJSShiftLeft
            | IrOpcode::kJSShiftRight
            | IrOpcode::kJSShiftRightLogical
            | IrOpcode::kJSAdd
            | IrOpcode::kJSSubtract
            | IrOpcode::kJSMultiply
            | IrOpcode::kJSDivide
            | IrOpcode::kJSModulus
            | IrOpcode::kJSExponentiate
            | IrOpcode::kJSHasInPrototypeChain
            | IrOpcode::kJSInstanceOf
            | IrOpcode::kJSOrdinaryHasInstance
            | IrOpcode::kJSCloneObject
            | IrOpcode::kJSCreate
            | IrOpcode::kJSCreateArguments
            | IrOpcode::kJSCreateArray
            | IrOpcode::kJSCreateArrayFromIterable
            | IrOpcode::kJSCreateArrayIterator
            | IrOpcode::kJSCreateAsyncFunctionObject
            | IrOpcode::kJSCreateBoundFunction
            | IrOpcode::kJSCreateClosure
            | IrOpcode::kJSCreateCollectionIterator
            | IrOpcode::kJSCreateEmptyLiteralArray
            | IrOpcode::kJSCreateEmptyLiteralObject
            | IrOpcode::kJSCreateGeneratorObject
            | IrOpcode::kJSCreateIterResultObject
            | IrOpcode::kJSCreateKeyValueArray
            | IrOpcode::kJSCreateLiteralArray
            | IrOpcode::kJSCreateLiteralObject
            | IrOpcode::kJSCreateLiteralRegExp
            | IrOpcode::kJSCreateObject
            | IrOpcode::kJSCreateStringWrapper
            | IrOpcode::kJSCreatePromise
            | IrOpcode::kJSCreateStringIterator
            | IrOpcode::kJSCreateTypedArray
            | IrOpcode::kJSGetTemplateObject
            | IrOpcode::kJSLoadProperty
            | IrOpcode::kJSLoadNamed
            | IrOpcode::kJSLoadNamedFromSuper
            | IrOpcode::kJSLoadGlobal
            | IrOpcode::kJSSetKeyedProperty
            | IrOpcode::kJSDefineKeyedOwnProperty
            | IrOpcode::kJSSetNamedProperty
            | IrOpcode::kJSSetPrototypeProperties
            | IrOpcode::kJSDefineNamedOwnProperty
            | IrOpcode::kJSStoreGlobal
            | IrOpcode::kJSDefineKeyedOwnPropertyInLiteral
            | IrOpcode::kJSStoreInArrayLiteral
            | IrOpcode::kJSDeleteProperty
            | IrOpcode::kJSHasProperty
            | IrOpcode::kJSGetSuperConstructor
            | IrOpcode::kJSFindNonDefaultConstructorOrConstruct
            | IrOpcode::kJSHasContextExtension
            | IrOpcode::kJSLoadContextNoCell
            | IrOpcode::kJSLoadContext
            | IrOpcode::kJSStoreContextNoCell
            | IrOpcode::kJSStoreContext
            | IrOpcode::kJSCreateFunctionContext
            | IrOpcode::kJSCreateCatchContext
            | IrOpcode::kJSCreateWithContext
            | IrOpcode::kJSCreateBlockContext
            | IrOpcode::kJSCall
            | IrOpcode::kJSCallForwardVarargs
            | IrOpcode::kJSCallWithArrayLike
            | IrOpcode::kJSCallWithSpread
            | IrOpcode::kJSWasmCall
            | IrOpcode::kJSConstructForwardVarargs
            | IrOpcode::kJSConstructForwardAllArgs
            | IrOpcode::kJSConstruct
            | IrOpcode::kJSConstructWithArrayLike
            | IrOpcode::kJSConstructWithSpread
            | IrOpcode::kJSAsyncFunctionAwait
            | IrOpcode::kJSAsyncFunctionEnter
            | IrOpcode::kJSAsyncFunctionReject
            | IrOpcode::kJSAsyncFunctionResolve
            | IrOpcode::kJSCallRuntime
            | IrOpcode::kJSDetachContextCell
            | IrOpcode::kJSForInEnumerate
            | IrOpcode::kJSForInNext
            | IrOpcode::kJSForInPrepare
            | IrOpcode::kJSGetIterator
            | IrOpcode::kJSForOfNext
            | IrOpcode::kJSLoadMessage
            | IrOpcode::kJSStoreMessage
            | IrOpcode::kJSLoadModule
            | IrOpcode::kJSStoreModule
            | IrOpcode::kJSGetImportMeta
            | IrOpcode::kJSGeneratorStore
            | IrOpcode::kJSGeneratorRestoreContinuation
            | IrOpcode::kJSGeneratorRestoreContextNoCell
            | IrOpcode::kJSGeneratorRestoreRegister
            | IrOpcode::kJSGeneratorRestoreInputOrDebugPos
            | IrOpcode::kJSFulfillPromise
            | IrOpcode::kJSPerformPromiseThen
            | IrOpcode::kJSPromiseResolve
            | IrOpcode::kJSRejectPromise
            | IrOpcode::kJSResolvePromise
            | IrOpcode::kJSStackCheck
            | IrOpcode::kJSObjectIsArray
            | IrOpcode::kJSRegExpTest
            | IrOpcode::kJSDebugger
            | IrOpcode::kJSBitwiseNot
            | IrOpcode::kJSDecrement
            | IrOpcode::kJSIncrement
            | IrOpcode::kJSNegate
            | IrOpcode::kJSToLength
            | IrOpcode::kJSToName
            | IrOpcode::kJSToObject
            | IrOpcode::kJSToString
            | IrOpcode::kJSParseInt => {
                if Node::opcode(node) == IrOpcode::kJSWasmCall {
                    Self::VisitJSWasmCall_0(this, node, lowering);
                    return;
                }
                Self::VisitInputs_0(this, node);
                // Assume the output is tagged.
                Self::SetOutput_0(this, node, machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kDeadValue => {
                Self::ProcessInput_0(this, node, 0, UseInfo::Any());
                Self::SetOutput_0(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kMemoryBarrier => {
                Self::SetOutput_0(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kMajorGCForCompilerTesting => {
                Self::ProcessRemainingInputs_0(this, node, 0);
                Self::SetOutput_0(this, node, machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kStaticAssert => {
                Self::VisitUnop_0(this, node, UseInfo::Bool(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kAssertType => {
                Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kVerifyType => {
                let inputType = Self::TypeOf(this, Node::InputAt(node, 0));
                Self::VisitUnop_0(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, inputType);
                if Self::lower::<0>() {
                    if Type::CanBeAsserted(&raw const inputType) {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::AssertType(Self::simplified(this), inputType),
                        );
                    } else {
                        if !(*v8_flags.p()).fuzzing.to_bool() {
                            rt::fatal!(V8_Fatal, c"%%VerifyType: unsupported type");
                        }
                        Self::DisconnectFromEffectAndControl(this, node);
                    }
                }
            }
            IrOpcode::kCheckTurboshaftTypeOf => {
                let info = Self::GetInfo(this, Node::InputAt(node, 0));
                let input_rep = RepresentationSelector_NodeInfo::representation(info);
                Self::ProcessInput_0(
                    this,
                    node,
                    0,
                    UseInfo::new(input_rep, Truncation::None_(), type_check_kind::kNone, FeedbackSource::new()),
                );
                Self::ProcessInput_0(this, node, 1, UseInfo::Any());
                Self::SetOutput_0(this, node, input_rep, Type::Any());
            }
            IrOpcode::kDebugBreak => {}
            // Nodes from machine graphs.
            IrOpcode::kEnterMachineGraph => {
                let use_info = *OpParameter::<UseInfo, compiler_OpEqualTo_686cf<UseInfo>, compiler_OpHash_b52b5<UseInfo>>(
                    Node::op(node),
                );
                Self::ProcessInput_0(this, node, 0, use_info);
                Self::SetOutput_0(this, node, UseInfo::representation(&raw const use_info), Type::Any());
                if Self::lower::<0>() {
                    Self::DeferReplacement(
                        this,
                        node,
                        Self::InsertTypeOverrideForVerifier(this, &Type::Machine(), Node::InputAt(node, 0)),
                    );
                }
            }
            IrOpcode::kExitMachineGraph => {
                Self::ProcessInput_0(this, node, 0, UseInfo::Any());
                let p = ExitMachineGraphParametersOf(Node::op(node));
                Self::SetOutput_0(
                    this,
                    node,
                    (*p).output_representation(),
                    *ExitMachineGraphParameters::output_type(p),
                );
                if Self::lower::<0>() {
                    Self::DeferReplacement(
                        this,
                        node,
                        Self::InsertTypeOverrideForVerifier(
                            this,
                            ExitMachineGraphParameters::output_type(p),
                            Node::InputAt(node, 0),
                        ),
                    );
                }
            }
            IrOpcode::kInt32Add
            | IrOpcode::kInt32LessThanOrEqual
            | IrOpcode::kInt32Sub
            | IrOpcode::kUint32LessThan
            | IrOpcode::kUint32LessThanOrEqual
            | IrOpcode::kUint64LessThan
            | IrOpcode::kUint64LessThanOrEqual
            | IrOpcode::kUint32Div
            | IrOpcode::kWord32And
            | IrOpcode::kWord32Equal
            | IrOpcode::kWord32Or
            | IrOpcode::kWord32Shl
            | IrOpcode::kWord32Shr => {
                let mut i: i32 = 0;
                while i < Node::InputCount(node) {
                    Self::ProcessInput_0(this, node, i, UseInfo::Any());
                    i += 1;
                }
                Self::SetOutput_0(this, node, machine_representation::kWord32, Type::Any());
            }
            IrOpcode::kInt64Add
            | IrOpcode::kInt64Sub
            | IrOpcode::kUint64Div
            | IrOpcode::kWord64And
            | IrOpcode::kWord64Shl
            | IrOpcode::kWord64Shr
            | IrOpcode::kChangeUint32ToUint64 => {
                let mut i: i32 = 0;
                while i < Node::InputCount(node) {
                    Self::ProcessInput_0(this, node, i, UseInfo::Any());
                    i += 1;
                }
                Self::SetOutput_0(this, node, machine_representation::kWord64, Type::Any());
            }
            IrOpcode::kLoad => {
                let mut i: i32 = 0;
                while i < Node::InputCount(node) {
                    Self::ProcessInput_0(this, node, i, UseInfo::Any());
                    i += 1;
                }
                Self::SetOutput_0(this, node, LoadRepresentationOf(Node::op(node)).representation(), Type::Any());
            }
            IrOpcode::kGetContinuationPreservedEmbedderData => {
                Self::SetOutput_0(this, node, machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kSetContinuationPreservedEmbedderData => {
                Self::ProcessInput_0(this, node, 0, UseInfo::AnyTagged());
                Self::SetOutput_0(this, node, machine_representation::kNone, Type::Any());
            }
            _ => {
                V8_Fatal(
                    c"Representation inference: unsupported opcode %i (%s), node #%i\n.".as_ptr(),
                    rt::va!(Node::opcode(node) as i32, Operator::mnemonic(Node::op(node)), Node::id(node)),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn VisitNode_1(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        TickCounter::TickAndMaybeEnterSafepoint((*this).tick_counter_);
        if Self::lower::<1>() {
            // Kill non-effectful operations that have a None-type input and are thus
            // dead code. Otherwise we might end up lowering the operation in a way,
            // e.g. by replacing it with a constant, that cuts the dependency on a
            // deopting operation (the producer of the None type), possibly resulting
            // in a nonsense schedule.
            if Operator::EffectOutputCount(Node::op(node)) == 0
                && Operator::ControlOutputCount(Node::op(node)) == 0
                && Node::opcode(node) != IrOpcode::kDeadValue
                && Node::opcode(node) != IrOpcode::kStateValues
                && Node::opcode(node) != IrOpcode::kFrameState
                && Node::opcode(node) != IrOpcode::kPhi
            {
                rt::local!(dead_inputs, base_SmallVector_fb147<*mut Node, 2>);
                <base_SmallVector_fb147<*mut Node, 2>>::ctor::<{ base_kInlineSize_be768 }>(dead_inputs);
                let _dead_inputs = rt::guard(dead_inputs);
                let mut i: i32 = 0;
                while i < Operator::ValueInputCount(Node::op(node)) {
                    let input = Node::InputAt(node, i);
                    if Self::TypeOf(this, input).IsNone() {
                        <base_SmallVector_fb147<*mut Node, 2>>::base_push_back_T_935c9(dead_inputs, input);
                    }
                    i += 1;
                }
                if <base_SmallVector_fb147<*mut Node, 2>>::size(dead_inputs) > 0 {
                    let input_count = <base_SmallVector_fb147<*mut Node, 2>>::size(dead_inputs) as i32;
                    for i in 0..input_count {
                        Node::ReplaceInput(
                            node,
                            i,
                            *<base_SmallVector_fb147<*mut Node, 2>>::op_index(dead_inputs, i as usize),
                        );
                    }
                    Node::TrimInputCount(node, input_count);
                    Self::ChangeOp(
                        this,
                        node,
                        CommonOperatorBuilder::DeadValue(
                            Self::common(this),
                            RepresentationSelector_NodeInfo::representation(Self::GetInfo(this, node)),
                            input_count,
                        ),
                    );
                    RepresentationSelector_NodeInfo::set_feedback_type(Self::GetInfo(this, node), Type::None_());
                    return;
                }
            } else {
                // If any of the node's inputs is Type::None(), we turn it into an
                // Unreachable, but keep all value inputs.
                rt::local!(dead_inputs, base_SmallVector_fb147<*mut Node, 2>);
                <base_SmallVector_fb147<*mut Node, 2>>::ctor::<{ base_kInlineSize_be768 }>(dead_inputs);
                let _dead_inputs_2 = rt::guard(dead_inputs);
                if Operator::ValueOutputCount(Node::op(node)) > 0
                    && Operator::ControlOutputCount(Node::op(node)) == 0
                    && Node::opcode(node) != IrOpcode::kPhi
                    && Node::opcode(node) != IrOpcode::kDeadValue
                    && Node::opcode(node) != IrOpcode::kStateValues
                    && Node::opcode(node) != IrOpcode::kFrameState
                {
                    let mut i: i32 = 0;
                    while i < Operator::ValueInputCount(Node::op(node)) {
                        let input = Node::InputAt(node, i);
                        if Self::TypeOf(this, input).IsNone() {
                            <base_SmallVector_fb147<*mut Node, 2>>::base_push_back_T_935c9(dead_inputs, input);
                        }
                        i += 1;
                    }
                    let dead_input_count = <base_SmallVector_fb147<*mut Node, 2>>::size(dead_inputs) as i32;
                    if dead_input_count > 0 {
                        // This node is already unreachable, so handle it depending on
                        // control edge.
                        if Operator::ControlInputCount(Node::op(node)) > 0 {
                            let effect_input = NodeProperties::GetEffectInput(node, 0);
                            let control_input = NodeProperties::GetControlInput(node, 0);
                            let unreachable = TFGraph::NewNode_Node_ptr_Node_ptr(
                                Self::graph(this),
                                CommonOperatorBuilder::Unreachable(Self::common(this)),
                                effect_input,
                                control_input,
                            );
                            ReplaceEffectControlUses(node, unreachable, control_input);
                            // Now turn this node into a DeadValue.
                            for i in 0..dead_input_count {
                                Node::ReplaceInput(
                                    node,
                                    i,
                                    *<base_SmallVector_fb147<*mut Node, 2>>::op_index(dead_inputs, i as usize),
                                );
                            }
                            Node::TrimInputCount(node, dead_input_count);
                            Self::ChangeOp(
                                this,
                                node,
                                CommonOperatorBuilder::DeadValue(
                                    Self::common(this),
                                    RepresentationSelector_NodeInfo::representation(Self::GetInfo(this, node)),
                                    dead_input_count,
                                ),
                            );
                            return;
                        }
                    }
                }
            }
        }
        // Unconditionally eliminate unused pure nodes (only relevant if there's
        // a pure operation in between two effectful ones, where the last one
        // is unused).
        // Note: We must not do this for constants, as they are cached and we
        // would thus kill the cached {node} during lowering (i.e. replace all
        // uses with Dead), but at that point some node lowering might have
        // already taken the constant {node} from the cache (while it was not
        // yet killed) and we would afterwards replace that use with Dead as well.
        if Operator::ValueInputCount(Node::op(node)) > 0
            && Operator::HasProperty(Node::op(node), Operator::kPure)
            && truncation.IsUnused()
        {
            Self::VisitUnused_1(this, node, UseInfo::None_());
            return;
        }
        let on_1 = Node::opcode(node);
        match on_1 {
            // ------------------------------------------------------------------
            // Common operators.
            // ------------------------------------------------------------------
            IrOpcode::kStart => {
                // We use Start as a terminator for the frame state chain, so even
                // tho Start doesn't really produce a value, we have to say Tagged
                // here, otherwise the input conversion will fail.
                Self::VisitLeaf_1(this, node, machine_representation::kTagged);
            }
            IrOpcode::kParameter => {
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::None_(),
                    Linkage::GetParameterType(Self::linkage(this), ParameterIndexOf(Node::op(node))).representation(),
                    Type::Any(),
                );
            }
            IrOpcode::kInt32Constant => {
                Self::SetOutput_1(this, node, machine_representation::kWord32, Type::Any());
                if Self::verification_enabled(this) {
                    // During lowering, SimplifiedLowering generates Int32Constants which
                    // need to be treated differently by the verifier than the
                    // Int32Constants introduced explicitly in machine graphs. To be able
                    // to distinguish them, we record those that are being visited here
                    // because they were generated before SimplifiedLowering.
                    if Self::propagate::<1>() {
                        SimplifiedLoweringVerifier::RecordMachineUsesOfConstant(
                            (*this).verifier_,
                            node,
                            Node::uses(node),
                        );
                    }
                }
            }
            IrOpcode::kInt64Constant => {
                Self::VisitLeaf_1(this, node, machine_representation::kWord64);
            }
            IrOpcode::kExternalConstant => {
                Self::VisitLeaf_1(this, node, MachineType::PointerRepresentation());
            }
            IrOpcode::kNumberConstant => {
                let value = *OpParameter::<f64, OpEqualTo_f64, OpHash_f64>(Node::op(node));
                let mut value_as_int: i32 = 0;
                if DoubleToSmiInteger(value, &raw mut value_as_int) {
                    Self::VisitLeaf_1(this, node, machine_representation::kTaggedSigned);
                    if Self::lower::<1>() {
                        let smi = base_bit_cast_T_144_2b5b3::<Tagged_Smi, isize>(&Smi::FromInt(value_as_int));
                        let constant = Self::InsertTypeOverrideForVerifier(
                            this,
                            &NodeProperties::GetType(node),
                            MachineGraph::IntPtrConstant(
                                SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                smi,
                            ),
                        );
                        Self::DeferReplacement(this, node, constant);
                    }
                    return;
                }
                Self::VisitLeaf_1(this, node, machine_representation::kTagged);
            }
            IrOpcode::kHeapConstant => {
                Self::VisitLeaf_1(this, node, machine_representation::kTaggedPointer);
            }
            IrOpcode::kTrustedHeapConstant => {
                Self::VisitLeaf_1(this, node, machine_representation::kTaggedPointer);
            }
            IrOpcode::kPointerConstant => {
                Self::VisitLeaf_1(this, node, MachineType::PointerRepresentation());
                if Self::lower::<1>() {
                    let value = *OpParameter::<isize, compiler_OpEqualTo_686cf<isize>, compiler_OpHash_b52b5<isize>>(
                        Node::op(node),
                    );
                    Self::DeferReplacement(
                        this,
                        node,
                        MachineGraph::IntPtrConstant(SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph, value),
                    );
                }
            }
            IrOpcode::kBranch => {
                let p = BranchParametersOf(Node::op(node));
                if (*p).semantics() == branch_semantics::kMachine {
                    // If this is a machine branch, the condition is a machine operator,
                    // so we enter machine branch here.
                    Self::ProcessInput_1(this, node, 0, UseInfo::Any());
                } else {
                    Self::ProcessInput_1(this, node, 0, UseInfo::Bool());
                    if Self::lower::<1>() {
                        Self::ChangeOp(
                            this,
                            node,
                            CommonOperatorBuilder::Branch(Self::common(this), (*p).hint(), branch_semantics::kMachine),
                        );
                    }
                }
                Self::EnqueueInput(this, node, NodeProperties::FirstControlIndex(node), UseInfo::None_());
            }
            IrOpcode::kSwitch => {
                Self::ProcessInput_1(this, node, 0, UseInfo::TruncatingWord32());
                Self::EnqueueInput(this, node, NodeProperties::FirstControlIndex(node), UseInfo::None_());
            }
            IrOpcode::kSelect => {
                let p = SelectParametersOf(Node::op(node));
                if (*p).semantics() == branch_semantics::kMachine {
                    // If this is a machine select, all inputs are machine operators.
                    Self::ProcessInput_1(this, node, 0, UseInfo::Any());
                    Self::ProcessInput_1(this, node, 1, UseInfo::Any());
                    Self::ProcessInput_1(this, node, 2, UseInfo::Any());
                    Self::SetOutput_1(this, node, (*p).representation(), Type::Any());
                } else {
                    Self::VisitSelect_1(this, node, truncation, lowering);
                }
            }
            IrOpcode::kPhi => {
                Self::VisitPhi_1(this, node, truncation, lowering);
            }
            IrOpcode::kCall => {
                Self::VisitCall_1(this, node, lowering);
            }
            IrOpcode::kAssert => {
                let p = AssertParametersOf(Node::op(node));
                if AssertParameters::semantics(p) == branch_semantics::kMachine {
                    // If this is a machine condition already, we don't need to do
                    // anything.
                    Self::ProcessInput_1(this, node, 0, UseInfo::Any());
                } else {
                    Self::ProcessInput_1(this, node, 0, UseInfo::Bool());
                    if Self::lower::<1>() {
                        Self::ChangeOp(
                            this,
                            node,
                            CommonOperatorBuilder::Assert(
                                Self::common(this),
                                branch_semantics::kMachine,
                                AssertParameters::condition_string(p),
                                AssertParameters::file(p),
                                AssertParameters::line(p),
                            ),
                        );
                    }
                }
                Self::EnqueueInput(this, node, NodeProperties::FirstControlIndex(node), UseInfo::None_());
            }
            // ------------------------------------------------------------------
            // JavaScript operators.
            // ------------------------------------------------------------------
            IrOpcode::kJSToNumber | IrOpcode::kJSToNumberConvertBigInt | IrOpcode::kJSToNumeric => {
                // TODO(bmeurer): Optimize somewhat based on input type?
                if truncation.IsUsedAsWord32() && !truncation.check_safe_integer() {
                    Self::SetOutput_1(this, node, machine_representation::kWord32, Type::Any());
                    if Self::lower::<1>() {
                        SimplifiedLowering::DoJSToNumberOrNumericTruncatesToWord32(lowering, node, this);
                    }
                } else if truncation.TruncatesOddballAndBigIntToNumber() {
                    Self::SetOutput_1(this, node, machine_representation::kFloat64, Type::Any());
                    if Self::lower::<1>() {
                        SimplifiedLowering::DoJSToNumberOrNumericTruncatesToFloat64(lowering, node, this);
                    }
                } else {
                    Self::SetOutput_1(this, node, machine_representation::kTagged, Type::Any());
                }
            }
            IrOpcode::kJSToBigInt | IrOpcode::kJSToBigIntConvertNumber => {
                Self::SetOutput_1(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            // ------------------------------------------------------------------
            // Simplified operators.
            // ------------------------------------------------------------------
            IrOpcode::kToBoolean => {
                if truncation.IsUsedAsBool() {
                    Self::ProcessInput_1(this, node, 0, UseInfo::Bool());
                    Self::SetOutput_1(this, node, machine_representation::kBit, Type::Any());
                    if Self::lower::<1>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    Self::SetOutput_1(this, node, machine_representation::kTaggedPointer, Type::Any());
                }
            }
            IrOpcode::kBooleanNot => {
                if Self::lower::<1>() {
                    let input_info = Self::GetInfo(this, Node::InputAt(node, 0));
                    if RepresentationSelector_NodeInfo::representation(input_info) == machine_representation::kBit {
                        // BooleanNot(x: kRepBit) => Word32Equal(x, #0)
                        Node::AppendInput(
                            node,
                            MachineGraph::zone((*this).jsgraph_ as *const MachineGraph),
                            MachineGraph::Int32Constant((*this).jsgraph_ as *mut MachineGraph, 0),
                        );
                        Self::ChangeOp(
                            this,
                            node,
                            MachineOperatorBuilder::Word32Equal(SimplifiedLowering::machine(lowering)),
                        );
                    } else if CanBeTaggedPointer(RepresentationSelector_NodeInfo::representation(input_info)) {
                        // BooleanNot(x: kRepTagged) => TaggedEqual(x, #false)
                        Node::AppendInput(
                            node,
                            MachineGraph::zone((*this).jsgraph_ as *const MachineGraph),
                            JSGraph::FalseConstant((*this).jsgraph_).to_Node_ptr(),
                        );
                        Self::ChangeOp(
                            this,
                            node,
                            MachineOperatorBuilder::TaggedEqual(SimplifiedLowering::machine(lowering)),
                        );
                    } else {
                        Self::DeferReplacement(
                            this,
                            node,
                            MachineGraph::Int32Constant(SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph, 0),
                        );
                    }
                } else {
                    // No input representation requirement; adapt during lowering.
                    Self::ProcessInput_1(this, node, 0, UseInfo::AnyTruncatingToBool());
                    Self::SetOutput_1(this, node, machine_representation::kBit, Type::Any());
                }
            }
            IrOpcode::kNumberEqual => {
                let lhs_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let rhs_type = Self::TypeOf(this, Node::InputAt(node, 1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass kIdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                // For equality we also handle the case that one side is non-zero, in
                // which case we allow to truncate NaN to 0 on the other side.
                if (Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZero())
                    && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZero()))
                    || (Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZeroOrNaN())
                        && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZeroOrNaN())
                        && Self::OneInputCannotBe(this, node, (*(*this).type_cache_).kZeroish))
                {
                    // => unsigned Int32Cmp
                    Self::VisitBinop_1(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::ChangeOp(this, node, Self::Uint32Op(this, node));
                    }
                    return;
                }
                if (Type::Is(&raw const lhs_type, Type::Signed32OrMinusZero())
                    && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZero()))
                    || (Type::Is(&raw const lhs_type, Type::Signed32OrMinusZeroOrNaN())
                        && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZeroOrNaN())
                        && Self::OneInputCannotBe(this, node, (*(*this).type_cache_).kZeroish))
                {
                    // => signed Int32Cmp
                    Self::VisitBinop_1(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::ChangeOp(this, node, Self::Int32Op(this, node));
                    }
                    return;
                }
                if Type::Is(&raw const lhs_type, Type::Boolean()) && Type::Is(&raw const rhs_type, Type::Boolean()) {
                    Self::VisitBinop_1(this, node, UseInfo::Bool(), machine_representation::kBit, Type::Any());
                    if Self::lower::<1>() {
                        Self::ChangeOp(
                            this,
                            node,
                            MachineOperatorBuilder::Word32Equal(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                // => Float64Cmp
                Self::VisitBinop_1(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kIdentifyZeros),
                    machine_representation::kBit,
                    Type::Any(),
                );
                if Self::lower::<1>() {
                    Self::ChangeOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberLessThan | IrOpcode::kNumberLessThanOrEqual => {
                let lhs_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let rhs_type = Self::TypeOf(this, Node::InputAt(node, 1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass kIdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                if Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZero())
                    && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZero())
                {
                    // => unsigned Int32Cmp
                    Self::VisitBinop_1(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::ChangeOp(this, node, Self::Uint32Op(this, node));
                    }
                } else if Type::Is(&raw const lhs_type, Type::Signed32OrMinusZero())
                    && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZero())
                {
                    // => signed Int32Cmp
                    Self::VisitBinop_1(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::ChangeOp(this, node, Self::Int32Op(this, node));
                    }
                } else {
                    // => Float64Cmp
                    Self::VisitBinop_1(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kIdentifyZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::ChangeOp(this, node, Self::Float64Op(this, node));
                    }
                }
            }
            IrOpcode::kSpeculativeSmallIntegerAdd | IrOpcode::kSpeculativeSmallIntegerSubtract => {
                Self::VisitSpeculativeSmallIntegerAdditiveOp_1(this, node, truncation, lowering);
            }
            IrOpcode::kSpeculativeAdditiveSafeIntegerAdd
            | IrOpcode::kSpeculativeAdditiveSafeIntegerSubtract
            | IrOpcode::kSpeculativeNumberAdd
            | IrOpcode::kSpeculativeNumberSubtract => {
                Self::VisitSpeculativeAdditiveOp_1(this, node, truncation, lowering);
            }
            IrOpcode::kSpeculativeNumberLessThan
            | IrOpcode::kSpeculativeNumberLessThanOrEqual
            | IrOpcode::kSpeculativeNumberEqual => {
                let lhs_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let rhs_type = Self::TypeOf(this, Node::InputAt(node, 1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass kIdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                if Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZero())
                    && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZero())
                {
                    // => unsigned Int32Cmp
                    Self::VisitBinop_1(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::ChangeToPureOp(this, node, Self::Uint32Op(this, node));
                    }
                    return;
                } else if Type::Is(&raw const lhs_type, Type::Signed32OrMinusZero())
                    && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZero())
                {
                    // => signed Int32Cmp
                    Self::VisitBinop_1(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                    }
                    return;
                } else if Type::Is(&raw const lhs_type, Type::Boolean())
                    && Type::Is(&raw const rhs_type, Type::Boolean())
                {
                    Self::VisitBinop_1(this, node, UseInfo::Bool(), machine_representation::kBit, Type::Any());
                    if Self::lower::<1>() {
                        Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                    }
                    return;
                }
                // Try to use type feedback.
                let hint = NumberOperationHintOf(Node::op(node));
                match hint {
                    number_operation_hint::kSignedSmall => {
                        if Self::propagate::<1>() {
                            Self::VisitBinop_1(
                                this,
                                node,
                                CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
                                machine_representation::kBit,
                                Type::Any(),
                            );
                        } else if Self::retype::<1>() {
                            Self::SetOutput_1(this, node, machine_representation::kBit, Type::Any());
                        } else {
                            let lhs = Node::InputAt(node, 0);
                            let rhs = Node::InputAt(node, 1);
                            if Self::IsNodeRepresentationTagged(this, lhs)
                                && Self::IsNodeRepresentationTagged(this, rhs)
                            {
                                Self::VisitBinop_1(
                                    this,
                                    node,
                                    UseInfo::CheckedSignedSmallAsTaggedSigned(FeedbackSource::new(), kIdentifyZeros),
                                    machine_representation::kBit,
                                    Type::Any(),
                                );
                                Self::ChangeToPureOp(
                                    this,
                                    node,
                                    RepresentationChanger::TaggedSignedOperatorFor(
                                        (*this).changer_,
                                        Node::opcode(node),
                                    ),
                                );
                            } else {
                                Self::VisitBinop_1(
                                    this,
                                    node,
                                    CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
                                    machine_representation::kBit,
                                    Type::Any(),
                                );
                                Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                            }
                        }
                        return;
                    }
                    number_operation_hint::kSignedSmallInputs | number_operation_hint::kAdditiveSafeInteger => {
                        // This doesn't make sense for compare operations.
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    number_operation_hint::kNumberOrOddball
                    | number_operation_hint::kNumberOrBoolean
                    | number_operation_hint::kNumber => {
                        if hint == number_operation_hint::kNumberOrOddball {
                            // Abstract and strict equality don't perform ToNumber conversions
                            // on Oddballs, so make sure we don't accidentially sneak in a
                            // hint with Oddball feedback here.
                        }
                        Self::VisitBinop_1(
                            this,
                            node,
                            CheckedUseInfoAsFloat64FromHint(hint, &FeedbackSource::new(), kIdentifyZeros),
                            machine_representation::kBit,
                            Type::Any(),
                        );
                        if Self::lower::<1>() {
                            Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                        }
                        return;
                    }
                    _ => {}
                }
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            IrOpcode::kNumberAdd | IrOpcode::kNumberSubtract => {
                if Type::Is(
                    &Self::TypeOf(this, Node::InputAt(node, 0)),
                    (*(*this).type_cache_).kAdditiveSafeIntegerOrMinusZero,
                ) && Type::Is(
                    &Self::TypeOf(this, Node::InputAt(node, 1)),
                    (*(*this).type_cache_).kAdditiveSafeIntegerOrMinusZero,
                ) && (Type::Is(&Self::TypeOf(this, node), Type::Signed32())
                    || Type::Is(&Self::TypeOf(this, node), Type::Unsigned32())
                    || truncation.IsUsedAsWord32())
                {
                    // => Int32Add/Sub
                    Self::VisitWord32TruncatingBinop_1(this, node);
                    if Self::lower::<1>() {
                        Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                    }
                } else if MachineOperatorBuilder::Is64(MachineGraph::machine((*this).jsgraph_ as *const MachineGraph))
                    && Self::BothInputsAre(this, node, (*(*this).type_cache_).kSafeInteger)
                    && Type::Is(&Self::GetUpperBound(this, node), (*(*this).type_cache_).kSafeInteger)
                {
                    // => Int64Add/Sub
                    Self::VisitInt64Binop_1(this, node);
                    if Self::lower::<1>() {
                        Self::ChangeToPureOp(this, node, Self::Int64Op(this, node));
                    }
                } else {
                    // => Float64Add/Sub
                    Self::VisitFloat64Binop_1(this, node);
                    if Self::lower::<1>() {
                        Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                    }
                }
            }
            IrOpcode::kSpeculativeNumberMultiply => {
                if Self::BothInputsAre(this, node, Type::Integral32())
                    && (Type::Is(&NodeProperties::GetType(node), Type::Signed32())
                        || Type::Is(&NodeProperties::GetType(node), Type::Unsigned32())
                        || (truncation.IsUsedAsWord32()
                            && Type::Is(
                                &NodeProperties::GetType(node),
                                (*(*this).type_cache_).kSafeIntegerOrMinusZero,
                            )))
                {
                    // Multiply reduces to Int32Mul if the inputs are integers, and
                    // (a) the output is either known to be Signed32, or
                    // (b) the output is known to be Unsigned32, or
                    // (c) the uses are truncating and the result is in the safe
                    //     integer range.
                    Self::VisitWord32TruncatingBinop_1(this, node);
                    if Self::lower::<1>() {
                        Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                    }
                    return;
                }
                // Try to use type feedback.
                let hint = NumberOperationHintOf(Node::op(node));
                let input0_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let input1_type = Self::TypeOf(this, Node::InputAt(node, 1));
                // Handle the case when no int32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if Self::BothInputsAre(this, node, Type::Signed32()) {
                    // If both inputs and feedback are int32, use the overflow op.
                    if hint == number_operation_hint::kSignedSmall {
                        Self::VisitForCheckedInt32Mul_1(
                            this,
                            node,
                            truncation,
                            input0_type,
                            input1_type,
                            UseInfo::TruncatingWord32(),
                        );
                        return;
                    }
                }
                if hint == number_operation_hint::kSignedSmall {
                    Self::VisitForCheckedInt32Mul_1(
                        this,
                        node,
                        truncation,
                        input0_type,
                        input1_type,
                        CheckedUseInfoAsWord32FromHint(hint, kDistinguishZeros, &FeedbackSource::new()),
                    );
                    return;
                }
                // Checked float64 x float64 => float64
                Self::VisitBinop_1(
                    this,
                    node,
                    UseInfo::CheckedNumberOrOddballAsFloat64(kDistinguishZeros, FeedbackSource::new()),
                    machine_representation::kFloat64,
                    Type::Number(),
                );
                if Self::lower::<1>() {
                    Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberMultiply => {
                if Type::Is(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::Integral32())
                    && Type::Is(&Self::TypeOf(this, Node::InputAt(node, 1)), Type::Integral32())
                    && (Type::Is(&Self::TypeOf(this, node), Type::Signed32())
                        || Type::Is(&Self::TypeOf(this, node), Type::Unsigned32())
                        || (truncation.IsUsedAsWord32()
                            && Type::Is(&Self::TypeOf(this, node), (*(*this).type_cache_).kSafeIntegerOrMinusZero)))
                {
                    // Multiply reduces to Int32Mul if the inputs are integers, and
                    // (a) the output is either known to be Signed32, or
                    // (b) the output is known to be Unsigned32, or
                    // (c) the uses are truncating and the result is in the safe
                    //     integer range.
                    Self::VisitWord32TruncatingBinop_1(this, node);
                    if Self::lower::<1>() {
                        Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                    }
                    return;
                }
                // Number x Number => Float64Mul
                Self::VisitFloat64Binop_1(this, node);
                if Self::lower::<1>() {
                    Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kSpeculativeNumberDivide => {
                // Int32Div/Uint32Div silently return 0 for div-by-zero (instead of
                // producing ±Infinity/NaN). That is fine for a plain word32
                // truncation, but NOT when the caller requested a safe-integer
                // check: such a caller expects to see the non-integer result so it
                // can deopt. Gate the integer shortcut on !check_safe_integer() when
                // the trigger is the truncation alone.
                if Self::BothInputsAreUnsigned32(this, node)
                    && truncation.IsUsedAsWord32()
                    && !truncation.check_safe_integer()
                {
                    // => unsigned Uint32Div
                    Self::VisitWord32TruncatingBinop_1(this, node);
                    if Self::lower::<1>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Uint32Div(lowering, node));
                    }
                    return;
                }
                if Self::BothInputsAreSigned32(this, node) {
                    if Type::Is(&NodeProperties::GetType(node), Type::Signed32()) {
                        // => signed Int32Div
                        Self::VisitWord32TruncatingBinop_1(this, node);
                        if Self::lower::<1>() {
                            Self::DeferReplacement(this, node, SimplifiedLowering::Int32Div(lowering, node));
                        }
                        return;
                    }
                    if truncation.IsUsedAsWord32() && !truncation.check_safe_integer() {
                        // => signed Int32Div
                        Self::VisitWord32TruncatingBinop_1(this, node);
                        if Self::lower::<1>() {
                            Self::DeferReplacement(this, node, SimplifiedLowering::Int32Div(lowering, node));
                        }
                        return;
                    }
                }
                // Try to use type feedback.
                let hint = NumberOperationHintOf(Node::op(node));
                // Handle the case when no uint32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if Self::BothInputsAreUnsigned32(this, node) {
                    if hint == number_operation_hint::kSignedSmall {
                        Self::VisitBinop_1(
                            this,
                            node,
                            UseInfo::TruncatingWord32(),
                            machine_representation::kWord32,
                            Type::Unsigned32(),
                        );
                        if Self::lower::<1>() {
                            Self::ChangeToUint32OverflowOp(this, node);
                        }
                        return;
                    }
                }
                // Handle the case when no int32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if Self::BothInputsAreSigned32(this, node) {
                    // If both the inputs the feedback are int32, use the overflow op.
                    if hint == number_operation_hint::kSignedSmall {
                        Self::VisitBinop_1(
                            this,
                            node,
                            UseInfo::TruncatingWord32(),
                            machine_representation::kWord32,
                            Type::Signed32(),
                        );
                        if Self::lower::<1>() {
                            Self::ChangeToInt32OverflowOp(this, node);
                        }
                        return;
                    }
                }
                if hint == number_operation_hint::kSignedSmall || hint == number_operation_hint::kSignedSmallInputs {
                    // If the result is truncated, we only need to check the inputs.
                    if truncation.IsUsedAsWord32() && !truncation.check_safe_integer() {
                        Self::VisitBinop_1(
                            this,
                            node,
                            CheckedUseInfoAsWord32FromHint(hint, kDistinguishZeros, &FeedbackSource::new()),
                            machine_representation::kWord32,
                            Type::Any(),
                        );
                        if Self::lower::<1>() {
                            Self::ReplaceWithValueNode(this, node, SimplifiedLowering::Int32Div(lowering, node));
                        }
                        return;
                    } else if hint != number_operation_hint::kSignedSmallInputs {
                        Self::VisitBinop_1(
                            this,
                            node,
                            CheckedUseInfoAsWord32FromHint(hint, kDistinguishZeros, &FeedbackSource::new()),
                            machine_representation::kWord32,
                            Type::Signed32(),
                        );
                        if Self::lower::<1>() {
                            Self::ChangeToInt32OverflowOp(this, node);
                        }
                        return;
                    }
                }
                // default case => Float64Div
                Self::VisitBinop_1(
                    this,
                    node,
                    UseInfo::CheckedNumberOrOddballAsFloat64(kDistinguishZeros, FeedbackSource::new()),
                    machine_representation::kFloat64,
                    Type::Number(),
                );
                if Self::lower::<1>() {
                    Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberDivide => {
                // See SpeculativeNumberDivide: Int32Div/Uint32Div map div-by-zero to
                // 0, losing ±Infinity/NaN, which is only acceptable for a plain
                // word32 truncation — not when a safe-integer check is required.
                if Type::Is(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::Unsigned32())
                    && Type::Is(&Self::TypeOf(this, Node::InputAt(node, 1)), Type::Unsigned32())
                    && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                        || Type::Is(&Self::TypeOf(this, node), Type::Unsigned32()))
                {
                    // => unsigned Uint32Div
                    Self::VisitWord32TruncatingBinop_1(this, node);
                    if Self::lower::<1>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Uint32Div(lowering, node));
                    }
                    return;
                }
                if Type::Is(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::Signed32())
                    && Type::Is(&Self::TypeOf(this, Node::InputAt(node, 1)), Type::Signed32())
                    && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                        || Type::Is(&Self::TypeOf(this, node), Type::Signed32()))
                {
                    // => signed Int32Div
                    Self::VisitWord32TruncatingBinop_1(this, node);
                    if Self::lower::<1>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Int32Div(lowering, node));
                    }
                    return;
                }
                // Number x Number => Float64Div
                Self::VisitFloat64Binop_1(this, node);
                if Self::lower::<1>() {
                    Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kUnsigned32Divide => {
                rt::check!(
                    Type::Is(&Self::TypeOf(this, Node::InputAt(node, 0)), Type::Unsigned32()),
                    V8_Fatal,
                    c"TypeOf(node->InputAt(0)).Is(Type::Unsigned32())"
                );
                rt::check!(
                    Type::Is(&Self::TypeOf(this, Node::InputAt(node, 1)), Type::Unsigned32()),
                    V8_Fatal,
                    c"TypeOf(node->InputAt(1)).Is(Type::Unsigned32())"
                );
                // => unsigned Uint32Div
                Self::VisitWord32TruncatingBinop_1(this, node);
                if Self::lower::<1>() {
                    Self::DeferReplacement(this, node, SimplifiedLowering::Uint32Div(lowering, node));
                }
            }
            IrOpcode::kSpeculativeNumberModulus => {
                Self::VisitSpeculativeNumberModulus_1(this, node, truncation, lowering);
            }
            IrOpcode::kNumberModulus => {
                let lhs_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let rhs_type = Self::TypeOf(this, Node::InputAt(node, 1));
                // Int32Mod/Uint32Mod silently return 0 for mod-by-zero. That is fine
                // for a plain word32 truncation (NaN | 0 == 0), but NOT when the
                // caller requested a safe-integer check: such a caller expects to see
                // NaN so it can deopt. Gate the integer shortcut on
                // !check_safe_integer() when the trigger is the truncation alone.
                if Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZeroOrNaN())
                    && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZeroOrNaN())
                    && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                        || Type::Is(&Self::TypeOf(this, node), Type::Unsigned32()))
                {
                    // => unsigned Uint32Mod
                    Self::VisitWord32TruncatingBinop_1(this, node);
                    if Self::lower::<1>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Uint32Mod(lowering, node));
                    }
                    return;
                }
                if Type::Is(&raw const lhs_type, Type::Signed32OrMinusZeroOrNaN())
                    && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZeroOrNaN())
                    && ((truncation.IsUsedAsWord32() && !truncation.check_safe_integer())
                        || Type::Is(&Self::TypeOf(this, node), Type::Signed32())
                        || (truncation.IdentifiesZeroAndMinusZero()
                            && Type::Is(&Self::TypeOf(this, node), Type::Signed32OrMinusZero())))
                {
                    // => signed Int32Mod
                    Self::VisitWord32TruncatingBinop_1(this, node);
                    if Self::lower::<1>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Int32Mod(lowering, node));
                    }
                    return;
                }
                // => Float64Mod
                // For the left hand side we just propagate the identify zeros
                // mode of the {truncation}; and for modulus the sign of the
                // right hand side doesn't matter anyways, so in particular there's
                // no observable difference between a 0 and a -0 then.
                let lhs_use = UseInfo::TruncatingFloat64(truncation.identify_zeros());
                let rhs_use = UseInfo::TruncatingFloat64(kIdentifyZeros);
                Self::VisitBinop_1_UseInfo(this, node, lhs_use, rhs_use, machine_representation::kFloat64, Type::Any());
                if Self::lower::<1>() {
                    Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberBitwiseOr | IrOpcode::kNumberBitwiseXor | IrOpcode::kNumberBitwiseAnd => {
                Self::VisitWord32TruncatingBinop_1(this, node);
                if Self::lower::<1>() {
                    Self::ChangeOp(this, node, Self::Int32Op(this, node));
                }
            }
            IrOpcode::kSpeculativeNumberBitwiseOr
            | IrOpcode::kSpeculativeNumberBitwiseXor
            | IrOpcode::kSpeculativeNumberBitwiseAnd => {
                Self::VisitSpeculativeInt32Binop_1(this, node);
                if Self::lower::<1>() {
                    Self::ChangeToPureOp(this, node, Self::Int32Op(this, node));
                }
            }
            IrOpcode::kNumberShiftLeft => {
                let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                Self::VisitBinop_1_UseInfo(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<1>() {
                    Self::MaskShiftOperand(this, node, rhs_type);
                    Self::ChangeToPureOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Shl(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kSpeculativeNumberShiftLeft => {
                if Self::BothInputsAre(this, node, Type::NumberOrOddball()) {
                    let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                    Self::VisitBinop_1_UseInfo(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::MaskShiftOperand(this, node, rhs_type);
                        Self::ChangeToPureOp(
                            this,
                            node,
                            MachineOperatorBuilder::Word32Shl(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                let hint = NumberOperationHintOf(Node::op(node));
                let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                Self::VisitBinop_1(
                    this,
                    node,
                    CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
                    machine_representation::kWord32,
                    Type::Signed32(),
                );
                if Self::lower::<1>() {
                    Self::MaskShiftOperand(this, node, rhs_type);
                    Self::ChangeToPureOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Shl(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kNumberShiftRight => {
                let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                Self::VisitBinop_1_UseInfo(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<1>() {
                    Self::MaskShiftOperand(this, node, rhs_type);
                    Self::ChangeToPureOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Sar(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kSpeculativeNumberShiftRight => {
                if Self::BothInputsAre(this, node, Type::NumberOrOddball()) {
                    let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                    Self::VisitBinop_1_UseInfo(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::MaskShiftOperand(this, node, rhs_type);
                        Self::ChangeToPureOp(
                            this,
                            node,
                            MachineOperatorBuilder::Word32Sar(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                let hint = NumberOperationHintOf(Node::op(node));
                let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                Self::VisitBinop_1(
                    this,
                    node,
                    CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
                    machine_representation::kWord32,
                    Type::Signed32(),
                );
                if Self::lower::<1>() {
                    Self::MaskShiftOperand(this, node, rhs_type);
                    Self::ChangeToPureOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Sar(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kNumberShiftRightLogical => {
                let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                Self::VisitBinop_1_UseInfo(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<1>() {
                    Self::MaskShiftOperand(this, node, rhs_type);
                    Self::ChangeToPureOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Shr(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kSpeculativeNumberShiftRightLogical => {
                let hint = NumberOperationHintOf(Node::op(node));
                let rhs_type = Self::GetUpperBound(this, Node::InputAt(node, 1));
                if Type::Is(&raw const rhs_type, (*(*this).type_cache_).kZeroish)
                    && hint == number_operation_hint::kSignedSmall
                    && !truncation.IsUsedAsWord32()
                {
                    // The SignedSmall or Signed32 feedback means that the results that we
                    // have seen so far were of type Unsigned31.  We speculate that this
                    // will continue to hold.  Moreover, since the RHS is 0, the result
                    // will just be the (converted) LHS.
                    Self::VisitBinop_1(
                        this,
                        node,
                        CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
                        machine_representation::kWord32,
                        Type::Unsigned31(),
                    );
                    if Self::lower::<1>() {
                        Node::RemoveInput(node, 1);
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::CheckedUint32ToInt32(
                                Self::simplified(this),
                                &FeedbackSource::new(),
                            ),
                        );
                    }
                    return;
                }
                if Self::BothInputsAre(this, node, Type::NumberOrOddball()) {
                    Self::VisitBinop_1_UseInfo(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::MaskShiftOperand(this, node, rhs_type);
                        Self::ChangeToPureOp(
                            this,
                            node,
                            MachineOperatorBuilder::Word32Shr(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                Self::VisitBinop_1(
                    this,
                    node,
                    CheckedUseInfoAsWord32FromHint(hint, kIdentifyZeros, &FeedbackSource::new()),
                    machine_representation::kWord32,
                    Type::Unsigned32(),
                );
                if Self::lower::<1>() {
                    Self::MaskShiftOperand(this, node, rhs_type);
                    Self::ChangeToPureOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Shr(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kNumberAbs => {
                // NumberAbs maps both 0 and -0 to 0, so we can generally
                // pass the kIdentifyZeros truncation to its input, and
                // choose to ignore minus zero in all cases.
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::Unsigned32OrMinusZero()) {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Type::Intersect(input_type, Type::Unsigned32(), Self::zone(this)),
                                Node::InputAt(node, 0),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, Type::Signed32OrMinusZero()) {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Type::Intersect(input_type, Type::Unsigned32(), Self::zone(this)),
                                SimplifiedLowering::Int32Abs(lowering, node),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, (*(*this).type_cache_).kPositiveIntegerOrNaN) {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kIdentifyZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kIdentifyZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::ChangeOp(this, node, Self::Float64Op(this, node));
                    }
                }
            }
            IrOpcode::kNumberClz32 => {
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<1>() {
                    Self::ChangeOp(this, node, Self::Uint32Op(this, node));
                }
            }
            IrOpcode::kNumberImul => {
                Self::VisitBinop_1_UseInfo(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<1>() {
                    Self::ChangeOp(this, node, Self::Uint32Op(this, node));
                }
            }
            IrOpcode::kNumberFround => {
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kFloat32,
                    Type::Any(),
                );
                if Self::lower::<1>() {
                    Self::ChangeOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberMax => {
                // It is safe to use the feedback types for left and right hand side
                // here, since we can only narrow those types and thus we can only
                // promise a more specific truncation.
                // For NumberMax we generally propagate whether the truncation
                // identifies zeros to the inputs, and we choose to ignore minus
                // zero in those cases.
                let lhs_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let rhs_type = Self::TypeOf(this, Node::InputAt(node, 1));
                if (Type::Is(&raw const lhs_type, Type::Unsigned32())
                    && Type::Is(&raw const rhs_type, Type::Unsigned32()))
                    || (Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZero())
                        && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZero())
                        && truncation.IdentifiesZeroAndMinusZero())
                {
                    Self::VisitWord32TruncatingBinop_1(this, node);
                    if Self::lower::<1>() {
                        SimplifiedLowering::DoMax(
                            lowering,
                            node,
                            MachineOperatorBuilder::Uint32LessThan(SimplifiedLowering::machine(lowering)),
                            machine_representation::kWord32,
                        );
                    }
                } else if (Type::Is(&raw const lhs_type, Type::Signed32())
                    && Type::Is(&raw const rhs_type, Type::Signed32()))
                    || (Type::Is(&raw const lhs_type, Type::Signed32OrMinusZero())
                        && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZero())
                        && truncation.IdentifiesZeroAndMinusZero())
                {
                    Self::VisitWord32TruncatingBinop_1(this, node);
                    if Self::lower::<1>() {
                        SimplifiedLowering::DoMax(
                            lowering,
                            node,
                            MachineOperatorBuilder::Int32LessThan(SimplifiedLowering::machine(lowering)),
                            machine_representation::kWord32,
                        );
                    }
                } else if MachineOperatorBuilder::Is64(MachineGraph::machine((*this).jsgraph_ as *const MachineGraph))
                    && Type::Is(&raw const lhs_type, (*(*this).type_cache_).kSafeInteger)
                    && Type::Is(&raw const rhs_type, (*(*this).type_cache_).kSafeInteger)
                {
                    Self::VisitInt64Binop_1(this, node);
                    if Self::lower::<1>() {
                        SimplifiedLowering::DoMax(
                            lowering,
                            node,
                            MachineOperatorBuilder::Int64LessThan(SimplifiedLowering::machine(lowering)),
                            machine_representation::kWord64,
                        );
                    }
                } else {
                    Self::VisitBinop_1(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(truncation.identify_zeros()),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        // If the right hand side is not NaN, and the left hand side
                        // is not NaN (or -0 if the difference between the zeros is
                        // observed), we can do a simple floating point comparison here.
                        if Type::Is(
                            &raw const lhs_type,
                            if truncation.IdentifiesZeroAndMinusZero() {
                                Type::OrderedNumber()
                            } else {
                                Type::PlainNumber()
                            },
                        ) && Type::Is(&raw const rhs_type, Type::OrderedNumber())
                        {
                            SimplifiedLowering::DoMax(
                                lowering,
                                node,
                                MachineOperatorBuilder::Float64LessThan(SimplifiedLowering::machine(lowering)),
                                machine_representation::kFloat64,
                            );
                        } else {
                            Self::ChangeOp(this, node, Self::Float64Op(this, node));
                        }
                    }
                }
            }
            IrOpcode::kNumberMin => {
                // It is safe to use the feedback types for left and right hand side
                // here, since we can only narrow those types and thus we can only
                // promise a more specific truncation.
                // For NumberMin we generally propagate whether the truncation
                // identifies zeros to the inputs, and we choose to ignore minus
                // zero in those cases.
                let lhs_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let rhs_type = Self::TypeOf(this, Node::InputAt(node, 1));
                if (Type::Is(&raw const lhs_type, Type::Unsigned32())
                    && Type::Is(&raw const rhs_type, Type::Unsigned32()))
                    || (Type::Is(&raw const lhs_type, Type::Unsigned32OrMinusZero())
                        && Type::Is(&raw const rhs_type, Type::Unsigned32OrMinusZero())
                        && truncation.IdentifiesZeroAndMinusZero())
                {
                    Self::VisitWord32TruncatingBinop_1(this, node);
                    if Self::lower::<1>() {
                        SimplifiedLowering::DoMin(
                            lowering,
                            node,
                            MachineOperatorBuilder::Uint32LessThan(SimplifiedLowering::machine(lowering)),
                            machine_representation::kWord32,
                        );
                    }
                } else if (Type::Is(&raw const lhs_type, Type::Signed32())
                    && Type::Is(&raw const rhs_type, Type::Signed32()))
                    || (Type::Is(&raw const lhs_type, Type::Signed32OrMinusZero())
                        && Type::Is(&raw const rhs_type, Type::Signed32OrMinusZero())
                        && truncation.IdentifiesZeroAndMinusZero())
                {
                    Self::VisitWord32TruncatingBinop_1(this, node);
                    if Self::lower::<1>() {
                        SimplifiedLowering::DoMin(
                            lowering,
                            node,
                            MachineOperatorBuilder::Int32LessThan(SimplifiedLowering::machine(lowering)),
                            machine_representation::kWord32,
                        );
                    }
                } else if MachineOperatorBuilder::Is64(MachineGraph::machine((*this).jsgraph_ as *const MachineGraph))
                    && Type::Is(&raw const lhs_type, (*(*this).type_cache_).kSafeInteger)
                    && Type::Is(&raw const rhs_type, (*(*this).type_cache_).kSafeInteger)
                {
                    Self::VisitInt64Binop_1(this, node);
                    if Self::lower::<1>() {
                        SimplifiedLowering::DoMin(
                            lowering,
                            node,
                            MachineOperatorBuilder::Int64LessThan(SimplifiedLowering::machine(lowering)),
                            machine_representation::kWord64,
                        );
                    }
                } else {
                    Self::VisitBinop_1(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(truncation.identify_zeros()),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        // If the left hand side is not NaN, and the right hand side
                        // is not NaN (or -0 if the difference between the zeros is
                        // observed), we can do a simple floating point comparison here.
                        if Type::Is(&raw const lhs_type, Type::OrderedNumber())
                            && Type::Is(
                                &raw const rhs_type,
                                if truncation.IdentifiesZeroAndMinusZero() {
                                    Type::OrderedNumber()
                                } else {
                                    Type::PlainNumber()
                                },
                            )
                        {
                            SimplifiedLowering::DoMin(
                                lowering,
                                node,
                                MachineOperatorBuilder::Float64LessThanOrEqual(SimplifiedLowering::machine(lowering)),
                                machine_representation::kFloat64,
                            );
                        } else {
                            Self::ChangeOp(this, node, Self::Float64Op(this, node));
                        }
                    }
                }
            }
            IrOpcode::kSpeculativeNumberPow => {
                // Checked float64 ** float64 => float64
                Self::VisitBinop_1(
                    this,
                    node,
                    UseInfo::CheckedNumberOrOddballAsFloat64(kDistinguishZeros, FeedbackSource::new()),
                    machine_representation::kFloat64,
                    Type::Number(),
                );
                if Self::lower::<1>() {
                    Self::ChangeToPureOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberAtan2 | IrOpcode::kNumberPow => {
                Self::VisitBinop_1(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kFloat64,
                    Type::Any(),
                );
                if Self::lower::<1>() {
                    Self::ChangeOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberCeil | IrOpcode::kNumberFloor | IrOpcode::kNumberRound | IrOpcode::kNumberTrunc => {
                // For NumberCeil, NumberFloor, NumberRound and NumberTrunc we propagate
                // the zero identification part of the truncation, and we turn them into
                // no-ops if we figure out (late) that their input is already an
                // integer, NaN or -0.
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(truncation.identify_zeros()),
                    machine_representation::kFloat64,
                    Type::Any(),
                );
                if Self::lower::<1>() {
                    if Type::Is(&raw const input_type, (*(*this).type_cache_).kIntegerOrMinusZeroOrNaN) {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    } else if Node::opcode(node) == IrOpcode::kNumberRound {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Float64Round(lowering, node));
                    } else {
                        Self::ChangeOp(this, node, Self::Float64Op(this, node));
                    }
                }
            }
            IrOpcode::kSpeculativeBigIntAsIntN | IrOpcode::kSpeculativeBigIntAsUintN => {
                let is_asuintn = Node::opcode(node) == IrOpcode::kSpeculativeBigIntAsUintN;
                let p = *SpeculativeBigIntAsNParametersOf(Node::op(node));
                Self::ProcessInput_1(
                    this,
                    node,
                    0,
                    UseInfo::CheckedBigIntTruncatingWord64(*SpeculativeBigIntAsNParameters::feedback(&raw const p)),
                );
                Self::SetOutput_1(
                    this,
                    node,
                    machine_representation::kWord64,
                    if is_asuintn { Type::UnsignedBigInt64() } else { Type::SignedBigInt64() },
                );
                if Self::lower::<1>() {
                    if SpeculativeBigIntAsNParameters::bits(&raw const p) == 0 {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Type::UnsignedBigInt63(),
                                MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, 0),
                            ),
                        );
                    } else if SpeculativeBigIntAsNParameters::bits(&raw const p) == 64 {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &if is_asuintn { Type::UnsignedBigInt64() } else { Type::SignedBigInt64() },
                                Node::InputAt(node, 0),
                            ),
                        );
                    } else if is_asuintn {
                        let mask = 1u64
                            .wrapping_shl(SpeculativeBigIntAsNParameters::bits(&raw const p) as u32)
                            .wrapping_sub(1) as usize;
                        Self::ChangeUnaryToPureBinaryOp(
                            this,
                            node,
                            MachineOperatorBuilder::Word64And(SimplifiedLowering::machine(lowering)),
                            1,
                            MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, mask as isize),
                        );
                    } else {
                        // We truncate the value to N bits, but to correctly interpret
                        // negative values, we have to fill the top (64-N) bits with the
                        // sign. This is done by shifting the value left and then back
                        // with an arithmetic right shift. E.g. for {value} =
                        // 0..0'0001'1101 (29n) and N = 3: {shifted} is 1010'0000'0..0
                        // after left shift by 61 bits, {unshifted} is 1..1'1111'1101
                        // after arithmetic right shift by 61. This is the 64 bit
                        // representation of -3 we expect for the signed 3 bit integer
                        // 101.
                        let shift = 64i32.wrapping_sub(SpeculativeBigIntAsNParameters::bits(&raw const p)) as usize;
                        let value = Node::InputAt(node, 0);
                        let shifted = TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            MachineOperatorBuilder::Word64Shl(SimplifiedLowering::machine(lowering)),
                            value,
                            MachineGraph::Uint64Constant((*this).jsgraph_ as *mut MachineGraph, shift),
                        );
                        let unshifted = TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            MachineOperatorBuilder::Word64Sar(SimplifiedLowering::machine(lowering)),
                            shifted,
                            MachineGraph::Uint64Constant((*this).jsgraph_ as *mut MachineGraph, shift),
                        );
                        Self::ReplaceWithPureNode(this, node, unshifted);
                    }
                }
            }
            IrOpcode::kNumberAcos
            | IrOpcode::kNumberAcosh
            | IrOpcode::kNumberAsin
            | IrOpcode::kNumberAsinh
            | IrOpcode::kNumberAtan
            | IrOpcode::kNumberAtanh
            | IrOpcode::kNumberCos
            | IrOpcode::kNumberCosh
            | IrOpcode::kNumberExp
            | IrOpcode::kNumberExpm1
            | IrOpcode::kNumberLog
            | IrOpcode::kNumberLog1p
            | IrOpcode::kNumberLog2
            | IrOpcode::kNumberLog10
            | IrOpcode::kNumberCbrt
            | IrOpcode::kNumberSin
            | IrOpcode::kNumberSinh
            | IrOpcode::kNumberTan
            | IrOpcode::kNumberTanh => {
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kFloat64,
                    Type::Any(),
                );
                if Self::lower::<1>() {
                    Self::ChangeOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberSign => {
                if Self::InputIs(this, node, Type::Signed32()) {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Int32Sign(lowering, node));
                    }
                } else {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::DeferReplacement(this, node, SimplifiedLowering::Float64Sign(lowering, node));
                    }
                }
            }
            IrOpcode::kNumberSilenceNaN => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::OrderedNumber()) {
                    // No need to silence anything if the input cannot be NaN.
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    let mode = SilenceNanModeOf(Node::op(node));
                    if mode == silence_nan_mode::kPreserveUndefined
                        && Type::Maybe(&raw const input_type, Type::Undefined())
                    {
                        Self::VisitUnop_1(
                            this,
                            node,
                            UseInfo::TruncatingFloat64OrUndefined(kDistinguishZeros),
                            machine_representation::kFloat64,
                            Type::Any(),
                        );
                        // We preserve NumberSilenceNaN here and lower in graph builder.
                    } else {
                        Self::VisitUnop_1(
                            this,
                            node,
                            UseInfo::TruncatingFloat64(kDistinguishZeros),
                            machine_representation::kFloat64,
                            Type::Any(),
                        );
                        if Self::lower::<1>() {
                            Self::ChangeOp(this, node, Self::Float64Op(this, node));
                        }
                    }
                }
            }
            IrOpcode::kNumberSqrt => {
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kFloat64,
                    Type::Any(),
                );
                if Self::lower::<1>() {
                    Self::ChangeOp(this, node, Self::Float64Op(this, node));
                }
            }
            IrOpcode::kNumberToBoolean => {
                // For NumberToBoolean we don't care whether the input is 0 or
                // -0, since both of them are mapped to false anyways, so we
                // can generally pass kIdentifyZeros truncation.
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::Integral32OrMinusZeroOrNaN()) {
                    // 0, -0 and NaN all map to false, so we can safely truncate
                    // all of them to zero here.
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        SimplifiedLowering::DoIntegral32ToBit(lowering, node);
                    }
                } else if Type::Is(&raw const input_type, Type::OrderedNumber()) {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kIdentifyZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        SimplifiedLowering::DoOrderedNumberToBit(lowering, node);
                    }
                } else {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kIdentifyZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        SimplifiedLowering::DoNumberToBit(lowering, node);
                    }
                }
            }
            IrOpcode::kNumberToInt32 => {
                // Just change representation if necessary.
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<1>() {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kNumberToString => {
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kNumberToUint32 => {
                // Just change representation if necessary.
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
                if Self::lower::<1>() {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kNumberToUint8Clamped => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, (*(*this).type_cache_).kUint8OrMinusZeroOrNaN) {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else if Type::Is(&raw const input_type, Type::Unsigned32OrMinusZeroOrNaN()) {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        SimplifiedLowering::DoUnsigned32ToUint8Clamped(lowering, node);
                    }
                } else if Type::Is(&raw const input_type, Type::Signed32OrMinusZeroOrNaN()) {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        SimplifiedLowering::DoSigned32ToUint8Clamped(lowering, node);
                    }
                } else if Type::Is(&raw const input_type, (*(*this).type_cache_).kIntegerOrMinusZeroOrNaN) {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        SimplifiedLowering::DoIntegerToUint8Clamped(lowering, node);
                    }
                } else {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        SimplifiedLowering::DoNumberToUint8Clamped(lowering, node);
                    }
                }
            }
            IrOpcode::kIntegral32OrMinusZeroToBigInt => {
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::Word64(kIdentifyZeros),
                    machine_representation::kWord64,
                    Type::Any(),
                );
                if Self::lower::<1>() {
                    Self::DeferReplacement(
                        this,
                        node,
                        Self::InsertTypeOverrideForVerifier(
                            this,
                            &NodeProperties::GetType(node),
                            Node::InputAt(node, 0),
                        ),
                    );
                }
            }
            IrOpcode::kReferenceEqual => {
                Self::VisitBinop_1(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
                if Self::lower::<1>() {
                    Self::ChangeOp(
                        this,
                        node,
                        MachineOperatorBuilder::Word32Equal(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcode::kSameValueNumbersOnly => {
                Self::VisitBinop_1(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kSameValue => {
                if truncation.IsUnused() {
                    Self::VisitUnused_1(this, node, UseInfo::None_());
                    return;
                }
                if Self::BothInputsAre(this, node, Type::Number()) {
                    Self::VisitBinop_1(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::NumberSameValue(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::VisitBinop_1(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                }
            }
            IrOpcode::kTypeOf => {
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kNewConsString => {
                Self::ProcessInput_1(this, node, 0, UseInfo::TruncatingWord32()); // length
                Self::ProcessInput_1(this, node, 1, UseInfo::AnyTagged()); // first
                Self::ProcessInput_1(this, node, 2, UseInfo::AnyTagged()); // second
                Self::SetOutput_1(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kSpeculativeBigIntAdd
            | IrOpcode::kSpeculativeBigIntSubtract
            | IrOpcode::kSpeculativeBigIntMultiply
            | IrOpcode::kSpeculativeBigIntDivide
            | IrOpcode::kSpeculativeBigIntModulus
            | IrOpcode::kSpeculativeBigIntBitwiseAnd
            | IrOpcode::kSpeculativeBigIntBitwiseOr
            | IrOpcode::kSpeculativeBigIntBitwiseXor
            | IrOpcode::kSpeculativeBigIntShiftLeft
            | IrOpcode::kSpeculativeBigIntShiftRight => {
                'case: {
                    'case2: {
                        'case3: {
                            match on_1 {
                                IrOpcode::kSpeculativeBigIntAdd
                                | IrOpcode::kSpeculativeBigIntSubtract
                                | IrOpcode::kSpeculativeBigIntMultiply => {}
                                IrOpcode::kSpeculativeBigIntDivide | IrOpcode::kSpeculativeBigIntModulus => {
                                    break 'case3;
                                }
                                IrOpcode::kSpeculativeBigIntBitwiseAnd
                                | IrOpcode::kSpeculativeBigIntBitwiseOr
                                | IrOpcode::kSpeculativeBigIntBitwiseXor => break 'case2,
                                _ => break 'case,
                            }
                            if truncation.IsUnused() && Self::BothInputsAre(this, node, Type::BigInt()) {
                                Self::VisitUnused_1(this, node, UseInfo::None_());
                                return;
                            }
                            if Is64() && truncation.IsUsedAsWord64() {
                                Self::VisitBinop_1(
                                    this,
                                    node,
                                    UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                                    machine_representation::kWord64,
                                    Type::Any(),
                                );
                                if Self::lower::<1>() {
                                    Self::ChangeToPureOp(this, node, Self::Int64Op(this, node));
                                }
                                return;
                            }
                            let hint = BigIntOperationHintOf(Node::op(node));
                            match hint {
                                big_int_operation_hint::kBigInt64 => {
                                    Self::VisitBinop_1(
                                        this,
                                        node,
                                        UseInfo::CheckedBigInt64AsWord64(FeedbackSource::new()),
                                        machine_representation::kWord64,
                                        Type::SignedBigInt64(),
                                    );
                                    if Self::lower::<1>() {
                                        Self::ChangeOp(this, node, Self::Int64OverflowOp(this, node));
                                    }
                                    return;
                                }
                                big_int_operation_hint::kBigInt => {
                                    Self::VisitBinop_1(
                                        this,
                                        node,
                                        UseInfo::CheckedBigIntAsTaggedPointer(FeedbackSource::new()),
                                        machine_representation::kTaggedPointer,
                                        Type::Any(),
                                    );
                                    if Self::lower::<1>() {
                                        Self::ChangeOp(this, node, Self::BigIntOp(this, node));
                                    }
                                    return;
                                }
                                _ => {}
                            }
                        }
                        if truncation.IsUnused() && Self::BothInputsAre(this, node, Type::BigInt()) {
                            Self::VisitUnused_1(this, node, UseInfo::None_());
                            return;
                        }
                        let hint = BigIntOperationHintOf(Node::op(node));
                        match hint {
                            big_int_operation_hint::kBigInt64 => {
                                Self::VisitBinop_1(
                                    this,
                                    node,
                                    UseInfo::CheckedBigInt64AsWord64(FeedbackSource::new()),
                                    machine_representation::kWord64,
                                    Type::SignedBigInt64(),
                                );
                                if Self::lower::<1>() {
                                    Self::ChangeOp(this, node, Self::Int64OverflowOp(this, node));
                                }
                                return;
                            }
                            big_int_operation_hint::kBigInt => {
                                Self::VisitBinop_1(
                                    this,
                                    node,
                                    UseInfo::CheckedBigIntAsTaggedPointer(FeedbackSource::new()),
                                    machine_representation::kTaggedPointer,
                                    Type::Any(),
                                );
                                if Self::lower::<1>() {
                                    Self::ChangeOp(this, node, Self::BigIntOp(this, node));
                                }
                                return;
                            }
                            _ => {}
                        }
                    }
                    if truncation.IsUnused() && Self::BothInputsAre(this, node, Type::BigInt()) {
                        Self::VisitUnused_1(this, node, UseInfo::None_());
                        return;
                    }
                    if Is64() && truncation.IsUsedAsWord64() {
                        Self::VisitBinop_1(
                            this,
                            node,
                            UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                            machine_representation::kWord64,
                            Type::Any(),
                        );
                        if Self::lower::<1>() {
                            Self::ChangeToPureOp(this, node, Self::Int64Op(this, node));
                        }
                        return;
                    }
                    let hint = BigIntOperationHintOf(Node::op(node));
                    match hint {
                        big_int_operation_hint::kBigInt64 => {
                            Self::VisitBinop_1(
                                this,
                                node,
                                UseInfo::CheckedBigInt64AsWord64(FeedbackSource::new()),
                                machine_representation::kWord64,
                                Type::SignedBigInt64(),
                            );
                            if Self::lower::<1>() {
                                Self::ChangeToPureOp(this, node, Self::Int64Op(this, node));
                            }
                            return;
                        }
                        big_int_operation_hint::kBigInt => {
                            Self::VisitBinop_1(
                                this,
                                node,
                                UseInfo::CheckedBigIntAsTaggedPointer(FeedbackSource::new()),
                                machine_representation::kTaggedPointer,
                                Type::Any(),
                            );
                            if Self::lower::<1>() {
                                Self::ChangeOp(this, node, Self::BigIntOp(this, node));
                            }
                            return;
                        }
                        _ => {}
                    }
                }
                if truncation.IsUnused() && Self::BothInputsAre(this, node, Type::BigInt()) {
                    Self::VisitUnused_1(this, node, UseInfo::None_());
                    return;
                }
                if Is64() && Self::TryOptimizeBigInt64Shift_1(this, node, truncation, lowering) {
                    return;
                }
                Self::VisitBinop_1(
                    this,
                    node,
                    UseInfo::CheckedBigIntAsTaggedPointer(FeedbackSource::new()),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
                if Self::lower::<1>() {
                    Self::ChangeOp(this, node, Self::BigIntOp(this, node));
                }
            }
            IrOpcode::kSpeculativeBigIntEqual
            | IrOpcode::kSpeculativeBigIntLessThan
            | IrOpcode::kSpeculativeBigIntLessThanOrEqual
            | IrOpcode::kSpeculativeBigIntNegate => {
                if matches!(
                    on_1,
                    IrOpcode::kSpeculativeBigIntEqual
                        | IrOpcode::kSpeculativeBigIntLessThan
                        | IrOpcode::kSpeculativeBigIntLessThanOrEqual
                ) {
                    // Loose equality can throw a TypeError when failing to cast an object
                    // operand to primitive.
                    if truncation.IsUnused() && Self::BothInputsAre(this, node, Type::BigInt()) {
                        Self::VisitUnused_1(this, node, UseInfo::None_());
                        return;
                    }
                    let hint = BigIntOperationHintOf(Node::op(node));
                    match hint {
                        big_int_operation_hint::kBigInt64 => {
                            Self::VisitBinop_1(
                                this,
                                node,
                                UseInfo::CheckedBigInt64AsWord64(FeedbackSource::new()),
                                machine_representation::kBit,
                                Type::Any(),
                            );
                            if Self::lower::<1>() {
                                Self::ChangeToPureOp(this, node, Self::Int64Op(this, node));
                            }
                            return;
                        }
                        big_int_operation_hint::kBigInt => {
                            Self::VisitBinop_1(
                                this,
                                node,
                                UseInfo::CheckedBigIntAsTaggedPointer(FeedbackSource::new()),
                                machine_representation::kTaggedPointer,
                                Type::Any(),
                            );
                            if Self::lower::<1>() {
                                Self::ChangeToPureOp(this, node, Self::BigIntOp(this, node));
                            }
                            return;
                        }
                        _ => {}
                    }
                }
                // NOTE: If truncation is Unused, we still need to preserve at least the
                // BigInt type check (see http://crbug.com/1431713 for some details).
                // We can use the standard lowering to word64 operations and have
                // following phases remove the unused truncation and subtraction
                // operations.
                if Is64() && truncation.IsUsedAsWord64() {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                        machine_representation::kWord64,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::ChangeUnaryToPureBinaryOp(
                            this,
                            node,
                            MachineOperatorBuilder::Int64Sub(SimplifiedLowering::machine(lowering)),
                            0,
                            MachineGraph::Int64Constant((*this).jsgraph_ as *mut MachineGraph, 0),
                        );
                    }
                } else {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::CheckedBigIntAsTaggedPointer(FeedbackSource::new()),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::ChangeToPureOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::BigIntNegate(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                }
            }
            IrOpcode::kStringConcat => {
                // TODO(turbofan): We currently depend on having this first length input
                // to make sure that the overflow check is properly scheduled before the
                // actual string concatenation. We should also use the length to pass it
                // to the builtin or decide in optimized code how to construct the
                // resulting string (i.e. cons string or sequential string).
                Self::ProcessInput_1(this, node, 0, UseInfo::TaggedSigned()); // length
                Self::ProcessInput_1(this, node, 1, UseInfo::AnyTagged()); // first
                Self::ProcessInput_1(this, node, 2, UseInfo::AnyTagged()); // second
                Self::SetOutput_1(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kStringEqual
            | IrOpcode::kStringLessThan
            | IrOpcode::kStringLessThanOrEqual
            | IrOpcode::kStringOrOddballStrictEqual => {
                Self::VisitBinop_1(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kStringCharCodeAt => {
                Self::VisitBinop_1_UseInfo(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    UseInfo::Word(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
            }
            IrOpcode::kStringCodePointAt => {
                Self::VisitBinop_1_UseInfo(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    UseInfo::Word(),
                    machine_representation::kWord32,
                    Type::Any(),
                );
            }
            IrOpcode::kStringFromSingleCharCode => {
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kStringFromSingleCodePoint => {
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::TruncatingWord32(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kStringFromCodePointAt => {
                Self::VisitBinop_1_UseInfo(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    UseInfo::Word(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kStringIndexOf => {
                Self::ProcessInput_1(this, node, 0, UseInfo::AnyTagged());
                Self::ProcessInput_1(this, node, 1, UseInfo::AnyTagged());
                Self::ProcessInput_1(this, node, 2, UseInfo::TaggedSigned());
                Self::SetOutput_1(this, node, machine_representation::kTaggedSigned, Type::Any());
            }
            IrOpcode::kStringLength | IrOpcode::kStringWrapperLength => {
                Self::VisitUnop_1(this, node, UseInfo::TaggedPointer(), machine_representation::kWord32, Type::Any());
            }
            IrOpcode::kTypedArrayLength => {
                Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), MachineType::PointerRepresentation(), Type::Any());
            }
            IrOpcode::kStringSubstring => {
                Self::ProcessInput_1(this, node, 0, UseInfo::AnyTagged());
                Self::ProcessInput_1(this, node, 1, UseInfo::TruncatingWord32());
                Self::ProcessInput_1(this, node, 2, UseInfo::TruncatingWord32());
                Self::SetOutput_1(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kStringToLowerCaseIntl | IrOpcode::kStringToUpperCaseIntl => {
                Self::ProcessInput_1(this, node, 0, UseInfo::AnyTagged());
                Self::ProcessInput_1(this, node, 1, UseInfo::TaggedPointer());
                Self::ProcessInput_1(this, node, 2, UseInfo::TaggedPointer());
                Self::SetOutput_1(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kStringLocaleCompareIntl => {
                Self::ProcessInput_1(this, node, 0, UseInfo::AnyTagged()); // localeCompareFn
                Self::ProcessInput_1(this, node, 1, UseInfo::AnyTagged()); // left
                Self::ProcessInput_1(this, node, 2, UseInfo::AnyTagged()); // right
                Self::ProcessInput_1(this, node, 3, UseInfo::AnyTagged()); // locales
                Self::ProcessInput_1(this, node, 4, UseInfo::TaggedPointer()); // context
                Self::ProcessInput_1(this, node, 5, UseInfo::TaggedPointer()); // frame_state
                Self::SetOutput_1(this, node, machine_representation::kTaggedSigned, Type::Any());
            }
            IrOpcode::kCheckBounds => {
                Self::VisitCheckBounds_1(this, node, lowering);
            }
            IrOpcode::kCheckHeapObject => {
                if Self::InputCannotBe(this, node, Type::SignedSmall()) {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                } else {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::CheckedHeapObjectAsTaggedPointer(FeedbackSource::new()),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                }
                if Self::lower::<1>() {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kCheckIf => {
                Self::ProcessInput_1(this, node, 0, UseInfo::Bool());
                Self::SetOutput_1(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kCheckInternalizedString => {
                Self::VisitCheck_1(this, node, Type::InternalizedString(), lowering);
            }
            IrOpcode::kCheckNumber => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::Number()) {
                    Self::VisitNoop_1(this, node, truncation, Type::Any());
                } else {
                    Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                }
            }
            IrOpcode::kCheckNumberOrUndefined => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let output_type = Type::Intersect(input_type, Type::NumberOrUndefined(), Self::zone(this));
                if Type::Is(&raw const input_type, Type::NumberOrUndefined()) {
                    if truncation.IsUnused() {
                        Self::VisitUnused_1(this, node, UseInfo::None_());
                    } else if truncation.TruncatesBooleanAndNullAndBigIntToNumber() {
                        Self::VisitUnop_1(
                            this,
                            node,
                            UseInfo::TruncatingFloat64OrUndefined(truncation.identify_zeros()),
                            machine_representation::kFloat64,
                            output_type,
                        );
                        if Self::lower::<1>() {
                            Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                        }
                    } else {
                        Self::VisitNoop_1(this, node, truncation, output_type);
                    }
                } else {
                    Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, output_type);
                }
            }
            IrOpcode::kCheckNumberFitsInt32 => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::Signed32()) {
                    Self::VisitNoop_1(this, node, truncation, Type::Any());
                } else {
                    Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                }
            }
            IrOpcode::kCheckReceiver => {
                Self::VisitCheck_1(this, node, Type::Receiver(), lowering);
            }
            IrOpcode::kCheckReceiverOrNullOrUndefined => {
                Self::VisitCheck_1(this, node, Type::ReceiverOrNullOrUndefined(), lowering);
            }
            IrOpcode::kCheckSmi => {
                let params = CheckParametersOf(Node::op(node));
                if SmiValuesAre32Bits() && truncation.IsUsedAsWord32() {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::CheckedSignedSmallAsWord32(kDistinguishZeros, *CheckParameters::feedback(params)),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                } else {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::CheckedSignedSmallAsTaggedSigned(
                            *CheckParameters::feedback(params),
                            kDistinguishZeros,
                        ),
                        machine_representation::kTaggedSigned,
                        Type::Any(),
                    );
                }
                if Self::lower::<1>() {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kCheckString => {
                let params = CheckParametersOf(Node::op(node));
                if Self::InputIs(this, node, Type::String_()) {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::CheckedHeapObjectAsTaggedPointer(*CheckParameters::feedback(params)),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                }
            }
            IrOpcode::kCheckStringOrStringWrapper => {
                let params = CheckParametersOf(Node::op(node));
                if Self::InputIs(this, node, Type::StringOrStringWrapper()) {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::CheckedHeapObjectAsTaggedPointer(*CheckParameters::feedback(params)),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                }
            }
            IrOpcode::kCheckStringOrOddball => {
                let params = CheckParametersOf(Node::op(node));
                if Self::InputIs(this, node, Type::StringOrOddball()) {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::CheckedHeapObjectAsTaggedPointer(*CheckParameters::feedback(params)),
                        machine_representation::kTaggedPointer,
                        Type::Any(),
                    );
                }
            }
            IrOpcode::kCheckSymbol => {
                Self::VisitCheck_1(this, node, Type::Symbol(), lowering);
            }
            IrOpcode::kAllocate => {
                Self::ProcessInput_1(this, node, 0, UseInfo::Word());
                Self::SetOutput_1(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kLoadFramePointer => {
                Self::SetOutput_1(this, node, MachineType::PointerRepresentation(), Type::Any());
            }
            IrOpcode::kLoadStackPointer => {
                Self::SetOutput_1(this, node, MachineType::PointerRepresentation(), Type::Any());
            }
            IrOpcode::kSetStackPointer => {
                Self::SetOutput_1(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kLoadMessage => {
                if truncation.IsUnused() {
                    Self::VisitUnused_1(this, node, UseInfo::None_());
                    return;
                }
                Self::VisitUnop_1(this, node, UseInfo::Word(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kStoreMessage => {
                Self::ProcessInput_1(this, node, 0, UseInfo::Word());
                Self::ProcessInput_1(this, node, 1, UseInfo::AnyTagged());
                Self::SetOutput_1(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kLoadFieldByIndex => {
                if truncation.IsUnused() {
                    Self::VisitUnused_1(this, node, UseInfo::None_());
                    return;
                }
                Self::VisitBinop_1_UseInfo(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    UseInfo::TruncatingWord32(),
                    machine_representation::kTagged,
                    Type::Any(),
                );
            }
            IrOpcode::kLoadDictionaryField => {
                Self::ProcessInput_1(this, node, 0, UseInfo::AnyTagged()); // lookup start object
                Self::ProcessInput_1(this, node, 1, UseInfo::AnyTagged()); // receiver
                Self::ProcessInput_1(this, node, 2, UseInfo::AnyTagged()); // context
                Self::ProcessInput_1(this, node, 3, UseInfo::AnyTagged()); // frame state
                Self::SetOutput_1(this, node, machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kLoadField => {
                if truncation.IsUnused() {
                    Self::VisitUnused_1(this, node, UseInfo::None_());
                    return;
                }
                let mut access = *FieldAccessOf(Node::op(node));
                let representation = access.machine_type.representation();
                Self::VisitUnop_1(this, node, UseInfoForBasePointer(&raw const access), representation, Type::Any());
            }
            IrOpcode::kStoreField => {
                let mut access = *FieldAccessOf(Node::op(node));
                let value_node = Node::InputAt(node, 1);
                let input_info = Self::GetInfo(this, value_node);
                let mut field_representation = access.machine_type.representation();
                // Convert to Smi if possible, such that we can avoid a write barrier.
                if field_representation == machine_representation::kTagged
                    && Type::Is(&Self::TypeOf(this, value_node), Type::SignedSmall())
                {
                    field_representation = machine_representation::kTaggedSigned;
                }
                let write_barrier_kind = Self::WriteBarrierKindFor_i32(
                    this,
                    access.base_is_tagged,
                    field_representation,
                    access.offset,
                    access.type_,
                    RepresentationSelector_NodeInfo::representation(input_info),
                    value_node,
                );
                Self::ProcessInput_1(this, node, 0, UseInfoForBasePointer(&raw const access));
                Self::ProcessInput_1(
                    this,
                    node,
                    1,
                    TruncatingUseInfoFromRepresentation(field_representation, &Type::Any()),
                );
                Self::SetOutput_1(this, node, machine_representation::kNone, Type::Any());
                if Self::lower::<1>() {
                    if write_barrier_kind < access.write_barrier_kind {
                        access.write_barrier_kind = write_barrier_kind;
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::StoreField(
                                JSGraph::simplified((*this).jsgraph_),
                                &raw const access,
                                true,
                            ),
                        );
                    }
                }
            }
            IrOpcode::kLoadElement => {
                if truncation.IsUnused() {
                    Self::VisitUnused_1(this, node, UseInfo::None_());
                    return;
                }
                let mut access = *ElementAccessOf(Node::op(node));
                Self::VisitBinop_1_UseInfo(
                    this,
                    node,
                    UseInfoForBasePointer_ElementAccess_ref(&raw const access),
                    UseInfo::Word(),
                    access.machine_type.representation(),
                    Type::Any(),
                );
            }
            IrOpcode::kLoadStackArgument => {
                if truncation.IsUnused() {
                    Self::VisitUnused_1(this, node, UseInfo::None_());
                    return;
                }
                Self::VisitBinop_1(this, node, UseInfo::Word(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kStoreElement => {
                let mut access = *ElementAccessOf(Node::op(node));
                let value_node = Node::InputAt(node, 2);
                let input_info = Self::GetInfo(this, value_node);
                let mut element_representation = access.machine_type.representation();
                // Convert to Smi if possible, such that we can avoid a write barrier.
                if element_representation == machine_representation::kTagged
                    && Type::Is(&Self::TypeOf(this, value_node), Type::SignedSmall())
                {
                    element_representation = machine_representation::kTaggedSigned;
                }
                let write_barrier_kind = Self::WriteBarrierKindFor(
                    this,
                    access.base_is_tagged,
                    element_representation,
                    access.type_,
                    RepresentationSelector_NodeInfo::representation(input_info),
                    value_node,
                );
                Self::ProcessInput_1(this, node, 0, UseInfoForBasePointer_ElementAccess_ref(&raw const access)); // base
                Self::ProcessInput_1(this, node, 1, UseInfo::Word()); // index
                Self::ProcessInput_1(
                    this,
                    node,
                    2,
                    TruncatingUseInfoFromRepresentation(element_representation, &raw const access.type_),
                ); // value
                Self::SetOutput_1(this, node, machine_representation::kNone, Type::Any());
                if Self::lower::<1>() {
                    if write_barrier_kind < access.write_barrier_kind {
                        access.write_barrier_kind = write_barrier_kind;
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::StoreElement(
                                JSGraph::simplified((*this).jsgraph_),
                                &raw const access,
                            ),
                        );
                    }
                }
            }
            IrOpcode::kNumberIsFloat64Hole => {
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kBit,
                    Type::Any(),
                );
            }
            IrOpcode::kTransitionAndStoreElement => {
                let value_type = Self::TypeOf(this, Node::InputAt(node, 2));
                Self::ProcessInput_1(this, node, 0, UseInfo::AnyTagged()); // array
                Self::ProcessInput_1(this, node, 1, UseInfo::Word()); // index
                if Type::Is(&raw const value_type, Type::SignedSmall()) {
                    Self::ProcessInput_1(this, node, 2, UseInfo::TruncatingWord32()); // value
                    if Self::lower::<1>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::StoreSignedSmallElement(Self::simplified(this)),
                        );
                    }
                } else if Type::Is(&raw const value_type, Type::Number()) {
                    Self::ProcessInput_1(this, node, 2, UseInfo::TruncatingFloat64(kDistinguishZeros)); // value
                    if Self::lower::<1>() {
                        let double_map = DoubleMapParameterOf(Node::op(node));
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::TransitionAndStoreNumberElement(
                                Self::simplified(this),
                                double_map,
                            ),
                        );
                    }
                } else if Type::Is(&raw const value_type, Type::NonNumber()) {
                    Self::ProcessInput_1(this, node, 2, UseInfo::AnyTagged()); // value
                    if Self::lower::<1>() {
                        let fast_map = FastMapParameterOf(Node::op(node));
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::TransitionAndStoreNonNumberElement(
                                Self::simplified(this),
                                fast_map,
                                value_type,
                            ),
                        );
                    }
                } else {
                    Self::ProcessInput_1(this, node, 2, UseInfo::AnyTagged()); // value
                }
                Self::SetOutput_1(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kLoadTypedElement => {
                let rep = MachineRepresentationFromArrayType(ExternalArrayTypeOf(Node::op(node)));
                Self::ProcessInput_1(this, node, 0, UseInfo::AnyTagged()); // buffer
                Self::ProcessInput_1(this, node, 1, UseInfo::AnyTagged()); // base pointer
                Self::ProcessInput_1(this, node, 2, UseInfo::Word()); // external pointer
                Self::ProcessInput_1(this, node, 3, UseInfo::Word()); // index
                Self::SetOutput_1(this, node, rep, Type::Any());
            }
            IrOpcode::kLoadDataViewElement => {
                let rep = MachineRepresentationFromArrayType(ExternalArrayTypeOf(Node::op(node)));
                Self::ProcessInput_1(this, node, 0, UseInfo::AnyTagged()); // object
                Self::ProcessInput_1(this, node, 1, UseInfo::Word()); // base
                Self::ProcessInput_1(this, node, 2, UseInfo::Word()); // index
                Self::ProcessInput_1(this, node, 3, UseInfo::Bool()); // little-endian
                Self::SetOutput_1(this, node, rep, Type::Any());
            }
            IrOpcode::kStoreTypedElement => {
                let rep = MachineRepresentationFromArrayType(ExternalArrayTypeOf(Node::op(node)));
                Self::ProcessInput_1(this, node, 0, UseInfo::AnyTagged()); // buffer
                Self::ProcessInput_1(this, node, 1, UseInfo::AnyTagged()); // base pointer
                Self::ProcessInput_1(this, node, 2, UseInfo::Word()); // external pointer
                Self::ProcessInput_1(this, node, 3, UseInfo::Word()); // index
                Self::ProcessInput_1(this, node, 4, TruncatingUseInfoFromRepresentation(rep, &Type::Any())); // value
                Self::SetOutput_1(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kStoreDataViewElement => {
                let rep = MachineRepresentationFromArrayType(ExternalArrayTypeOf(Node::op(node)));
                Self::ProcessInput_1(this, node, 0, UseInfo::AnyTagged()); // object
                Self::ProcessInput_1(this, node, 1, UseInfo::Word()); // base
                Self::ProcessInput_1(this, node, 2, UseInfo::Word()); // index
                Self::ProcessInput_1(this, node, 3, TruncatingUseInfoFromRepresentation(rep, &Type::Any())); // value
                Self::ProcessInput_1(this, node, 4, UseInfo::Bool()); // little-endian
                Self::SetOutput_1(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kConvertReceiver => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                Self::ProcessInput_1(this, node, 0, UseInfo::AnyTagged()); // object
                Self::ProcessInput_1(this, node, 1, UseInfo::AnyTagged()); // native_context
                Self::ProcessInput_1(this, node, 2, UseInfo::AnyTagged()); // global_proxy
                Self::SetOutput_1(this, node, machine_representation::kTaggedPointer, Type::Any());
                if Self::lower::<1>() {
                    // Try to optimize the {node} based on the input type.
                    if Type::Is(&raw const input_type, Type::Receiver()) {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    } else if Type::Is(&raw const input_type, Type::NullOrUndefined()) {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 2));
                    } else if !Type::Maybe(&raw const input_type, Type::NullOrUndefined()) {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::ConvertReceiver(
                                SimplifiedLowering::simplified(lowering),
                                convert_receiver_mode::kNotNullOrUndefined,
                            ),
                        );
                    }
                }
            }
            IrOpcode::kPlainPrimitiveToNumber => {
                if Self::InputIs(this, node, Type::Boolean()) {
                    Self::VisitUnop_1(this, node, UseInfo::Bool(), machine_representation::kWord32, Type::Any());
                    if Self::lower::<1>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertSemanticsHintForVerifier(this, Node::op(node), Node::InputAt(node, 0)),
                        );
                    }
                } else if Self::InputIs(this, node, Type::String_()) {
                    Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                    if Self::lower::<1>() {
                        Self::ChangeOp(this, node, SimplifiedOperatorBuilder::StringToNumber(Self::simplified(this)));
                    }
                } else if truncation.IsUsedAsWord32() && !truncation.check_safe_integer() {
                    if Self::InputIs(this, node, Type::NumberOrOddball()) {
                        Self::VisitUnop_1(
                            this,
                            node,
                            UseInfo::TruncatingWord32(),
                            machine_representation::kWord32,
                            Type::Any(),
                        );
                        if Self::lower::<1>() {
                            Self::DeferReplacement(
                                this,
                                node,
                                Self::InsertSemanticsHintForVerifier(this, Node::op(node), Node::InputAt(node, 0)),
                            );
                        }
                    } else {
                        Self::VisitUnop_1(
                            this,
                            node,
                            UseInfo::AnyTagged(),
                            machine_representation::kWord32,
                            Type::Any(),
                        );
                        if Self::lower::<1>() {
                            Self::ChangeOp(
                                this,
                                node,
                                SimplifiedOperatorBuilder::PlainPrimitiveToWord32(Self::simplified(this)),
                            );
                        }
                    }
                } else if truncation.TruncatesOddballAndBigIntToNumber() {
                    if Self::InputIs(this, node, Type::NumberOrOddball()) {
                        Self::VisitUnop_1(
                            this,
                            node,
                            UseInfo::TruncatingFloat64(kDistinguishZeros),
                            machine_representation::kFloat64,
                            Type::Any(),
                        );
                        if Self::lower::<1>() {
                            Self::DeferReplacement(
                                this,
                                node,
                                Self::InsertSemanticsHintForVerifier(this, Node::op(node), Node::InputAt(node, 0)),
                            );
                        }
                    } else {
                        Self::VisitUnop_1(
                            this,
                            node,
                            UseInfo::AnyTagged(),
                            machine_representation::kFloat64,
                            Type::Any(),
                        );
                        if Self::lower::<1>() {
                            Self::ChangeOp(
                                this,
                                node,
                                SimplifiedOperatorBuilder::PlainPrimitiveToFloat64(Self::simplified(this)),
                            );
                        }
                    }
                } else {
                    Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                }
            }
            IrOpcode::kSpeculativeToNumber => {
                let p = NumberOperationParametersOf(Node::op(node));
                match NumberOperationParameters::hint(p) {
                    number_operation_hint::kSignedSmall | number_operation_hint::kSignedSmallInputs => {
                        Self::VisitUnop_1(
                            this,
                            node,
                            CheckedUseInfoAsWord32FromHint(
                                NumberOperationParameters::hint(p),
                                kDistinguishZeros,
                                NumberOperationParameters::feedback(p),
                            ),
                            machine_representation::kWord32,
                            Type::Signed32(),
                        );
                    }
                    number_operation_hint::kAdditiveSafeInteger
                    | number_operation_hint::kNumber
                    | number_operation_hint::kNumberOrBoolean
                    | number_operation_hint::kNumberOrOddball => {
                        Self::VisitUnop_1(
                            this,
                            node,
                            CheckedUseInfoAsFloat64FromHint(
                                NumberOperationParameters::hint(p),
                                NumberOperationParameters::feedback(p),
                                kDistinguishZeros,
                            ),
                            machine_representation::kFloat64,
                            Type::Any(),
                        );
                    }
                    _ => {}
                }
                if Self::lower::<1>() {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kSpeculativeToBigInt => {
                if truncation.IsUnused() && Self::InputIs(this, node, Type::BigInt()) {
                    Self::VisitUnused_1(this, node, UseInfo::None_());
                    return;
                }
                if Is64() && truncation.IsUsedAsWord64() {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::CheckedBigIntTruncatingWord64(FeedbackSource::new()),
                        machine_representation::kWord64,
                        Type::Any(),
                    );
                } else {
                    let p = BigIntOperationParametersOf(Node::op(node));
                    match BigIntOperationParameters::hint(p) {
                        big_int_operation_hint::kBigInt64 => {
                            Self::VisitUnop_1(
                                this,
                                node,
                                UseInfo::CheckedBigInt64AsWord64(*BigIntOperationParameters::feedback(p)),
                                machine_representation::kWord64,
                                Type::Any(),
                            );
                        }
                        big_int_operation_hint::kBigInt => {
                            Self::VisitUnop_1(
                                this,
                                node,
                                UseInfo::CheckedBigIntAsTaggedPointer(*BigIntOperationParameters::feedback(p)),
                                machine_representation::kTaggedPointer,
                                Type::Any(),
                            );
                        }
                        _ => {}
                    }
                }
                if Self::lower::<1>() {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kObjectIsArrayBufferView => {
                // TODO(turbofan): Introduce a Type::ArrayBufferView?
                Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
            }
            IrOpcode::kObjectIsBigInt => {
                Self::VisitObjectIs_1(this, node, Type::BigInt(), lowering);
            }
            IrOpcode::kObjectIsCallable => {
                Self::VisitObjectIs_1(this, node, Type::Callable(), lowering);
            }
            IrOpcode::kObjectIsConstructor => {
                // TODO(turbofan): Introduce a Type::Constructor?
                Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
            }
            IrOpcode::kObjectIsDetectableCallable => {
                Self::VisitObjectIs_1(this, node, Type::DetectableCallable(), lowering);
            }
            IrOpcode::kObjectIsFiniteNumber => {
                let input_type = Self::GetUpperBound(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, (*(*this).type_cache_).kSafeInteger) {
                    Self::VisitUnop_1(this, node, UseInfo::None_(), machine_representation::kBit, Type::Any());
                    if Self::lower::<1>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::Maybe(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_1(this, node, UseInfo::Any(), machine_representation::kBit, Type::Any());
                    if Self::lower::<1>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::NumberIsFinite(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
                }
            }
            IrOpcode::kNumberIsFinite => {
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kBit,
                    Type::Any(),
                );
            }
            IrOpcode::kObjectIsSafeInteger => {
                let input_type = Self::GetUpperBound(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, (*(*this).type_cache_).kSafeInteger) {
                    Self::VisitUnop_1(this, node, UseInfo::None_(), machine_representation::kBit, Type::Any());
                    if Self::lower::<1>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::Maybe(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_1(this, node, UseInfo::Any(), machine_representation::kBit, Type::Any());
                    if Self::lower::<1>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::NumberIsSafeInteger(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
                }
            }
            IrOpcode::kNumberIsSafeInteger => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            IrOpcode::kObjectIsInteger => {
                let input_type = Self::GetUpperBound(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, (*(*this).type_cache_).kSafeInteger) {
                    Self::VisitUnop_1(this, node, UseInfo::None_(), machine_representation::kBit, Type::Any());
                    if Self::lower::<1>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::Maybe(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_1(this, node, UseInfo::Any(), machine_representation::kBit, Type::Any());
                    if Self::lower::<1>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::NumberIsInteger(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
                }
            }
            IrOpcode::kNumberIsInteger => {
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kBit,
                    Type::Any(),
                );
            }
            IrOpcode::kObjectIsMinusZero => {
                let input_type = Self::GetUpperBound(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::MinusZero()) {
                    Self::VisitUnop_1(this, node, UseInfo::None_(), machine_representation::kBit, Type::Any());
                    if Self::lower::<1>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::Maybe(&raw const input_type, Type::MinusZero()) {
                    Self::VisitUnop_1(this, node, UseInfo::Any(), machine_representation::kBit, Type::Any());
                    if Self::lower::<1>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::NumberIsMinusZero(Self::simplified(this)),
                        );
                    }
                } else {
                    Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
                }
            }
            IrOpcode::kObjectIsNaN => {
                let input_type = Self::GetUpperBound(this, Node::InputAt(node, 0));
                if Type::Is(&raw const input_type, Type::NaN()) {
                    Self::VisitUnop_1(this, node, UseInfo::None_(), machine_representation::kBit, Type::Any());
                    if Self::lower::<1>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::Maybe(&raw const input_type, Type::NaN()) {
                    Self::VisitUnop_1(this, node, UseInfo::Any(), machine_representation::kBit, Type::Any());
                    if Self::lower::<1>() {
                        Self::DeferReplacement(
                            this,
                            node,
                            Self::InsertTypeOverrideForVerifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::Int32Constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::Is(&raw const input_type, Type::Number()) {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kBit,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::ChangeOp(this, node, SimplifiedOperatorBuilder::NumberIsNaN(Self::simplified(this)));
                    }
                } else {
                    Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
                }
            }
            IrOpcode::kNumberIsNaN => {
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::TruncatingFloat64(kDistinguishZeros),
                    machine_representation::kBit,
                    Type::Any(),
                );
            }
            IrOpcode::kObjectIsNonCallable => {
                Self::VisitObjectIs_1(this, node, Type::NonCallable(), lowering);
            }
            IrOpcode::kObjectIsNumber => {
                Self::VisitObjectIs_1(this, node, Type::Number(), lowering);
            }
            IrOpcode::kObjectIsReceiver => {
                Self::VisitObjectIs_1(this, node, Type::Receiver(), lowering);
            }
            IrOpcode::kObjectIsSmi => {
                // TODO(turbofan): Optimize based on input representation.
                Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kBit, Type::Any());
            }
            IrOpcode::kObjectIsString => {
                Self::VisitObjectIs_1(this, node, Type::String_(), lowering);
            }
            IrOpcode::kObjectIsSymbol => {
                Self::VisitObjectIs_1(this, node, Type::Symbol(), lowering);
            }
            IrOpcode::kObjectIsUndetectable => {
                Self::VisitObjectIs_1(this, node, Type::Undetectable(), lowering);
            }
            IrOpcode::kArgumentsLength | IrOpcode::kRestLength => {
                Self::SetOutput_1(this, node, machine_representation::kTaggedSigned, Type::Any());
            }
            IrOpcode::kNewDoubleElements | IrOpcode::kNewSmiOrObjectElements => {
                Self::VisitUnop_1(this, node, UseInfo::Word(), machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kNewArgumentsElements => {
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::TaggedSigned(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kCheckFloat64Hole => {
                let input_type = Self::TypeOf(this, Node::InputAt(node, 0));
                let mode = CheckFloat64HoleParameters::mode(CheckFloat64HoleParametersOf(Node::op(node)));
                if mode == check_float64_hole_mode::kAllowReturnHole {
                    // If {mode} is allow-return-hole _and_ the {truncation}
                    // identifies NaN and undefined, we can just pass along
                    // the {truncation} and completely wipe the {node}.
                    if truncation.IsUnused() {
                        Self::VisitUnused_1(this, node, UseInfo::None_());
                        return;
                    }
                    if truncation.TruncatesOddballAndBigIntToNumber() {
                        Self::VisitUnop_1(
                            this,
                            node,
                            UseInfo::TruncatingFloat64(kDistinguishZeros),
                            machine_representation::kFloat64,
                            Type::Any(),
                        );
                        if Self::lower::<1>() {
                            Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                        }
                        return;
                    }
                }
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::new(
                        machine_representation::kFloat64,
                        Truncation::Any(kDistinguishZeros, false),
                        type_check_kind::kNone,
                        FeedbackSource::new(),
                    ),
                    machine_representation::kFloat64,
                    Type::Number(),
                );
                if Self::lower::<1>() && Type::Is(&raw const input_type, Type::Number()) {
                    Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                }
            }
            IrOpcode::kChangeFloat64HoleToTagged => {
                // If the {truncation} identifies NaN and undefined, we can just pass
                // along the {truncation} and completely wipe the {node}.
                if truncation.IsUnused() {
                    Self::VisitUnused_1(this, node, UseInfo::None_());
                    return;
                }
                if truncation.TruncatesOddballAndBigIntToNumber() {
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                    return;
                }
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::new(
                        machine_representation::kFloat64,
                        Truncation::Any(kDistinguishZeros, false),
                        type_check_kind::kNone,
                        FeedbackSource::new(),
                    ),
                    machine_representation::kTagged,
                    Type::Any(),
                );
            }
            IrOpcode::kChangeFloat64OrUndefinedOrHoleToTagged => {
                // TODO(nicohartmann): Consider using truncation.
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::new(
                        machine_representation::kFloat64,
                        Truncation::BooleanAndNullAndBigIntToNumber(kDistinguishZeros),
                        type_check_kind::kNone,
                        FeedbackSource::new(),
                    ),
                    machine_representation::kTagged,
                    Type::Any(),
                );
            }
            IrOpcode::kCheckNotTaggedHole => {
                Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kCheckClosure => {
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::CheckedHeapObjectAsTaggedPointer(FeedbackSource::new()),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kConvertTaggedHoleToUndefined => {
                if Self::InputIs(this, node, Type::NumberOrHole())
                    && truncation.IsUsedAsWord32()
                    && !truncation.check_safe_integer()
                {
                    // Propagate the Word32 truncation.
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingWord32(),
                        machine_representation::kWord32,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else if Self::InputIs(this, node, Type::NumberOrHole())
                    && truncation.TruncatesOddballAndBigIntToNumber()
                {
                    // Propagate the Float64 truncation.
                    Self::VisitUnop_1(
                        this,
                        node,
                        UseInfo::TruncatingFloat64(kDistinguishZeros),
                        machine_representation::kFloat64,
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else if Self::InputIs(this, node, Type::NumberOrUndefinedOrHole())
                    && truncation.TruncatesBooleanAndNullAndBigIntToNumber()
                {
                    Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                } else if Self::InputIs(this, node, Type::NonInternal()) {
                    Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                    if Self::lower::<1>() {
                        Self::DeferReplacement(this, node, Node::InputAt(node, 0));
                    }
                } else {
                    // TODO(turbofan): Add a (Tagged) truncation that identifies hole
                    // and undefined, i.e. for a[i] === obj cases.
                    Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
                }
            }
            IrOpcode::kCheckEqualsSymbol | IrOpcode::kCheckEqualsInternalizedString => {
                Self::VisitBinop_1(this, node, UseInfo::AnyTagged(), machine_representation::kNone, Type::Any());
            }
            IrOpcode::kMapGuard => {
                // Eliminate MapGuard nodes here.
                Self::VisitUnused_1(this, node, UseInfo::None_());
            }
            IrOpcode::kCheckMaps => {
                let p = CheckMapsParametersOf(Node::op(node));
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::CheckedHeapObjectAsTaggedPointer(*CheckMapsParameters::feedback(p)),
                    machine_representation::kNone,
                    Type::Any(),
                );
            }
            IrOpcode::kCheckHomomorphic => {
                let p = CheckHomomorphicParametersOf(Node::op(node));
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::CheckedHeapObjectAsTaggedPointer(*CheckHomomorphicParameters::feedback(p)),
                    machine_representation::kNone,
                    Type::Any(),
                );
            }
            IrOpcode::kTransitionElementsKind => {
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::CheckedHeapObjectAsTaggedPointer(FeedbackSource::new()),
                    machine_representation::kNone,
                    Type::Any(),
                );
            }
            IrOpcode::kTransitionElementsKindOrCheckMap => {
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::CheckedHeapObjectAsTaggedPointer(FeedbackSource::new()),
                    machine_representation::kNone,
                    Type::Any(),
                );
            }
            IrOpcode::kCompareMaps => {
                Self::VisitUnop_1(
                    this,
                    node,
                    UseInfo::CheckedHeapObjectAsTaggedPointer(FeedbackSource::new()),
                    machine_representation::kBit,
                    Type::Any(),
                );
            }
            IrOpcode::kEnsureWritableFastElements => {
                Self::VisitBinop_1(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    machine_representation::kTaggedPointer,
                    Type::Any(),
                );
            }
            IrOpcode::kMaybeGrowFastElements => {
                Self::ProcessInput_1(this, node, 0, UseInfo::AnyTagged()); // object
                Self::ProcessInput_1(this, node, 1, UseInfo::AnyTagged()); // elements
                Self::ProcessInput_1(this, node, 2, UseInfo::TruncatingWord32()); // index
                Self::ProcessInput_1(this, node, 3, UseInfo::TruncatingWord32()); // length
                Self::SetOutput_1(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kDateNow => {
                Self::SetOutput_1(this, node, machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kDoubleArrayMax => {
                Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kDoubleArrayMin => {
                Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kFrameState => {
                Self::VisitFrameState_1(this, FrameState::new(node));
            }
            IrOpcode::kStateValues => {
                Self::VisitStateValues_1(this, node);
            }
            IrOpcode::kObjectState => {
                Self::VisitObjectState_1(this, node);
            }
            IrOpcode::kObjectId => {
                Self::SetOutput_1(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kTypeGuard => {
                if truncation.IsUnused() {
                    Self::VisitUnused_1(this, node, UseInfo::None_());
                    return;
                }
                // We just get rid of the sigma here, choosing the best representation
                // for the sigma's type.
                let type_ = Self::TypeOf(this, node);
                let representation = Self::GetOutputInfoForPhi(this, type_, truncation);
                // Here we pretend that the input has the sigma's type for the
                // conversion.
                let use_ = UseInfo::new(representation, truncation, type_check_kind::kNone, FeedbackSource::new());
                if !Self::propagate::<1>() {
                    if Self::lower::<1>() {
                        Self::ConvertInput(this, node, 0, use_, type_);
                    }
                }
                Self::SetOutput_1(this, node, representation, Type::Any());
            }
            IrOpcode::kFinishRegion => {
                // Assume the output is tagged pointer.
                Self::SetOutput_1(this, node, machine_representation::kTaggedPointer, Type::Any());
            }
            IrOpcode::kReturn => {
                Self::VisitReturn_1(this, node);
                // Assume the output is tagged.
                Self::SetOutput_1(this, node, machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kFindOrderedHashMapEntry => {
                let key_type = Self::TypeOf(this, Node::InputAt(node, 1));
                if Type::Is(&raw const key_type, Type::Signed32OrMinusZero()) {
                    Self::VisitBinop_1_UseInfo(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        UseInfo::TruncatingWord32(),
                        MachineType::PointerRepresentation(),
                        Type::Any(),
                    );
                    if Self::lower::<1>() {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::FindOrderedHashMapEntryForInt32Key(
                                SimplifiedLowering::simplified(lowering),
                            ),
                        );
                    }
                } else {
                    Self::VisitBinop_1(
                        this,
                        node,
                        UseInfo::AnyTagged(),
                        machine_representation::kTaggedSigned,
                        Type::Any(),
                    );
                }
            }
            IrOpcode::kFindOrderedHashSetEntry => {
                Self::VisitBinop_1(
                    this,
                    node,
                    UseInfo::AnyTagged(),
                    machine_representation::kTaggedSigned,
                    Type::Any(),
                );
            }
            IrOpcode::kWeakCollectionGet => {
                Self::VisitBinop_1(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kFastApiCall => {
                Self::VisitFastApiCall_1(this, node, lowering);
            }
            // Operators with all inputs tagged and no or tagged output have uniform
            // handling.
            IrOpcode::kEnd
            | IrOpcode::kIfSuccess
            | IrOpcode::kIfException
            | IrOpcode::kIfTrue
            | IrOpcode::kIfFalse
            | IrOpcode::kIfValue
            | IrOpcode::kIfDefault
            | IrOpcode::kDeoptimize
            | IrOpcode::kEffectPhi
            | IrOpcode::kTerminate
            | IrOpcode::kCheckpoint
            | IrOpcode::kLoop
            | IrOpcode::kMerge
            | IrOpcode::kThrow
            | IrOpcode::kBeginRegion
            | IrOpcode::kProjection
            | IrOpcode::kOsrValue
            | IrOpcode::kArgumentsElementsState
            | IrOpcode::kArgumentsLengthState
            | IrOpcode::kUnreachable
            | IrOpcode::kRuntimeAbort
            | IrOpcode::kJSEqual
            | IrOpcode::kJSStrictEqual
            | IrOpcode::kJSLessThan
            | IrOpcode::kJSGreaterThan
            | IrOpcode::kJSLessThanOrEqual
            | IrOpcode::kJSGreaterThanOrEqual
            | IrOpcode::kJSBitwiseOr
            | IrOpcode::kJSBitwiseXor
            | IrOpcode::kJSBitwiseAnd
            | IrOpcode::kJSShiftLeft
            | IrOpcode::kJSShiftRight
            | IrOpcode::kJSShiftRightLogical
            | IrOpcode::kJSAdd
            | IrOpcode::kJSSubtract
            | IrOpcode::kJSMultiply
            | IrOpcode::kJSDivide
            | IrOpcode::kJSModulus
            | IrOpcode::kJSExponentiate
            | IrOpcode::kJSHasInPrototypeChain
            | IrOpcode::kJSInstanceOf
            | IrOpcode::kJSOrdinaryHasInstance
            | IrOpcode::kJSCloneObject
            | IrOpcode::kJSCreate
            | IrOpcode::kJSCreateArguments
            | IrOpcode::kJSCreateArray
            | IrOpcode::kJSCreateArrayFromIterable
            | IrOpcode::kJSCreateArrayIterator
            | IrOpcode::kJSCreateAsyncFunctionObject
            | IrOpcode::kJSCreateBoundFunction
            | IrOpcode::kJSCreateClosure
            | IrOpcode::kJSCreateCollectionIterator
            | IrOpcode::kJSCreateEmptyLiteralArray
            | IrOpcode::kJSCreateEmptyLiteralObject
            | IrOpcode::kJSCreateGeneratorObject
            | IrOpcode::kJSCreateIterResultObject
            | IrOpcode::kJSCreateKeyValueArray
            | IrOpcode::kJSCreateLiteralArray
            | IrOpcode::kJSCreateLiteralObject
            | IrOpcode::kJSCreateLiteralRegExp
            | IrOpcode::kJSCreateObject
            | IrOpcode::kJSCreateStringWrapper
            | IrOpcode::kJSCreatePromise
            | IrOpcode::kJSCreateStringIterator
            | IrOpcode::kJSCreateTypedArray
            | IrOpcode::kJSGetTemplateObject
            | IrOpcode::kJSLoadProperty
            | IrOpcode::kJSLoadNamed
            | IrOpcode::kJSLoadNamedFromSuper
            | IrOpcode::kJSLoadGlobal
            | IrOpcode::kJSSetKeyedProperty
            | IrOpcode::kJSDefineKeyedOwnProperty
            | IrOpcode::kJSSetNamedProperty
            | IrOpcode::kJSSetPrototypeProperties
            | IrOpcode::kJSDefineNamedOwnProperty
            | IrOpcode::kJSStoreGlobal
            | IrOpcode::kJSDefineKeyedOwnPropertyInLiteral
            | IrOpcode::kJSStoreInArrayLiteral
            | IrOpcode::kJSDeleteProperty
            | IrOpcode::kJSHasProperty
            | IrOpcode::kJSGetSuperConstructor
            | IrOpcode::kJSFindNonDefaultConstructorOrConstruct
            | IrOpcode::kJSHasContextExtension
            | IrOpcode::kJSLoadContextNoCell
            | IrOpcode::kJSLoadContext
            | IrOpcode::kJSStoreContextNoCell
            | IrOpcode::kJSStoreContext
            | IrOpcode::kJSCreateFunctionContext
            | IrOpcode::kJSCreateCatchContext
            | IrOpcode::kJSCreateWithContext
            | IrOpcode::kJSCreateBlockContext
            | IrOpcode::kJSCall
            | IrOpcode::kJSCallForwardVarargs
            | IrOpcode::kJSCallWithArrayLike
            | IrOpcode::kJSCallWithSpread
            | IrOpcode::kJSWasmCall
            | IrOpcode::kJSConstructForwardVarargs
            | IrOpcode::kJSConstructForwardAllArgs
            | IrOpcode::kJSConstruct
            | IrOpcode::kJSConstructWithArrayLike
            | IrOpcode::kJSConstructWithSpread
            | IrOpcode::kJSAsyncFunctionAwait
            | IrOpcode::kJSAsyncFunctionEnter
            | IrOpcode::kJSAsyncFunctionReject
            | IrOpcode::kJSAsyncFunctionResolve
            | IrOpcode::kJSCallRuntime
            | IrOpcode::kJSDetachContextCell
            | IrOpcode::kJSForInEnumerate
            | IrOpcode::kJSForInNext
            | IrOpcode::kJSForInPrepare
            | IrOpcode::kJSGetIterator
            | IrOpcode::kJSForOfNext
            | IrOpcode::kJSLoadMessage
            | IrOpcode::kJSStoreMessage
            | IrOpcode::kJSLoadModule
            | IrOpcode::kJSStoreModule
            | IrOpcode::kJSGetImportMeta
            | IrOpcode::kJSGeneratorStore
            | IrOpcode::kJSGeneratorRestoreContinuation
            | IrOpcode::kJSGeneratorRestoreContextNoCell
            | IrOpcode::kJSGeneratorRestoreRegister
            | IrOpcode::kJSGeneratorRestoreInputOrDebugPos
            | IrOpcode::kJSFulfillPromise
            | IrOpcode::kJSPerformPromiseThen
            | IrOpcode::kJSPromiseResolve
            | IrOpcode::kJSRejectPromise
            | IrOpcode::kJSResolvePromise
            | IrOpcode::kJSStackCheck
            | IrOpcode::kJSObjectIsArray
            | IrOpcode::kJSRegExpTest
            | IrOpcode::kJSDebugger
            | IrOpcode::kJSBitwiseNot
            | IrOpcode::kJSDecrement
            | IrOpcode::kJSIncrement
            | IrOpcode::kJSNegate
            | IrOpcode::kJSToLength
            | IrOpcode::kJSToName
            | IrOpcode::kJSToObject
            | IrOpcode::kJSToString
            | IrOpcode::kJSParseInt => {
                if Node::opcode(node) == IrOpcode::kJSWasmCall {
                    Self::VisitJSWasmCall_1(this, node, lowering);
                    return;
                }
                // Assume the output is tagged.
                Self::SetOutput_1(this, node, machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kDeadValue => {
                Self::ProcessInput_1(this, node, 0, UseInfo::Any());
                Self::SetOutput_1(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kMemoryBarrier => {
                Self::SetOutput_1(this, node, machine_representation::kNone, Type::Any());
            }
            IrOpcode::kMajorGCForCompilerTesting => {
                Self::SetOutput_1(this, node, machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kStaticAssert => {
                Self::VisitUnop_1(this, node, UseInfo::Bool(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kAssertType => {
                Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kVerifyType => {
                let inputType = Self::TypeOf(this, Node::InputAt(node, 0));
                Self::VisitUnop_1(this, node, UseInfo::AnyTagged(), machine_representation::kTagged, inputType);
                if Self::lower::<1>() {
                    if Type::CanBeAsserted(&raw const inputType) {
                        Self::ChangeOp(
                            this,
                            node,
                            SimplifiedOperatorBuilder::AssertType(Self::simplified(this), inputType),
                        );
                    } else {
                        if !(*v8_flags.p()).fuzzing.to_bool() {
                            rt::fatal!(V8_Fatal, c"%%VerifyType: unsupported type");
                        }
                        Self::DisconnectFromEffectAndControl(this, node);
                    }
                }
            }
            IrOpcode::kCheckTurboshaftTypeOf => {
                let info = Self::GetInfo(this, Node::InputAt(node, 0));
                let input_rep = RepresentationSelector_NodeInfo::representation(info);
                Self::ProcessInput_1(
                    this,
                    node,
                    0,
                    UseInfo::new(input_rep, Truncation::None_(), type_check_kind::kNone, FeedbackSource::new()),
                );
                Self::ProcessInput_1(this, node, 1, UseInfo::Any());
                Self::SetOutput_1(this, node, input_rep, Type::Any());
            }
            IrOpcode::kDebugBreak => {}
            // Nodes from machine graphs.
            IrOpcode::kEnterMachineGraph => {
                let use_info = *OpParameter::<UseInfo, compiler_OpEqualTo_686cf<UseInfo>, compiler_OpHash_b52b5<UseInfo>>(
                    Node::op(node),
                );
                Self::ProcessInput_1(this, node, 0, use_info);
                Self::SetOutput_1(this, node, UseInfo::representation(&raw const use_info), Type::Any());
                if Self::lower::<1>() {
                    Self::DeferReplacement(
                        this,
                        node,
                        Self::InsertTypeOverrideForVerifier(this, &Type::Machine(), Node::InputAt(node, 0)),
                    );
                }
            }
            IrOpcode::kExitMachineGraph => {
                Self::ProcessInput_1(this, node, 0, UseInfo::Any());
                let p = ExitMachineGraphParametersOf(Node::op(node));
                Self::SetOutput_1(
                    this,
                    node,
                    (*p).output_representation(),
                    *ExitMachineGraphParameters::output_type(p),
                );
                if Self::lower::<1>() {
                    Self::DeferReplacement(
                        this,
                        node,
                        Self::InsertTypeOverrideForVerifier(
                            this,
                            ExitMachineGraphParameters::output_type(p),
                            Node::InputAt(node, 0),
                        ),
                    );
                }
            }
            IrOpcode::kInt32Add
            | IrOpcode::kInt32LessThanOrEqual
            | IrOpcode::kInt32Sub
            | IrOpcode::kUint32LessThan
            | IrOpcode::kUint32LessThanOrEqual
            | IrOpcode::kUint64LessThan
            | IrOpcode::kUint64LessThanOrEqual
            | IrOpcode::kUint32Div
            | IrOpcode::kWord32And
            | IrOpcode::kWord32Equal
            | IrOpcode::kWord32Or
            | IrOpcode::kWord32Shl
            | IrOpcode::kWord32Shr => {
                let mut i: i32 = 0;
                while i < Node::InputCount(node) {
                    Self::ProcessInput_1(this, node, i, UseInfo::Any());
                    i += 1;
                }
                Self::SetOutput_1(this, node, machine_representation::kWord32, Type::Any());
            }
            IrOpcode::kInt64Add
            | IrOpcode::kInt64Sub
            | IrOpcode::kUint64Div
            | IrOpcode::kWord64And
            | IrOpcode::kWord64Shl
            | IrOpcode::kWord64Shr
            | IrOpcode::kChangeUint32ToUint64 => {
                let mut i: i32 = 0;
                while i < Node::InputCount(node) {
                    Self::ProcessInput_1(this, node, i, UseInfo::Any());
                    i += 1;
                }
                Self::SetOutput_1(this, node, machine_representation::kWord64, Type::Any());
            }
            IrOpcode::kLoad => {
                let mut i: i32 = 0;
                while i < Node::InputCount(node) {
                    Self::ProcessInput_1(this, node, i, UseInfo::Any());
                    i += 1;
                }
                Self::SetOutput_1(this, node, LoadRepresentationOf(Node::op(node)).representation(), Type::Any());
            }
            IrOpcode::kGetContinuationPreservedEmbedderData => {
                Self::SetOutput_1(this, node, machine_representation::kTagged, Type::Any());
            }
            IrOpcode::kSetContinuationPreservedEmbedderData => {
                Self::ProcessInput_1(this, node, 0, UseInfo::AnyTagged());
                Self::SetOutput_1(this, node, machine_representation::kNone, Type::Any());
            }
            _ => {
                V8_Fatal(
                    c"Representation inference: unsupported opcode %i (%s), node #%i\n.".as_ptr(),
                    rt::va!(Node::opcode(node) as i32, Operator::mnemonic(Node::op(node)), Node::id(node)),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn DisconnectFromEffectAndControl(this: *mut Self, node: *mut Node) {
        if Operator::EffectInputCount(Node::op(node)) == 1 {
            let control: *mut Node = if Operator::ControlInputCount(Node::op(node)) == 1 {
                NodeProperties::GetControlInput(node, 0)
            } else {
                std::ptr::null_mut::<Node>()
            };
            let effect = NodeProperties::GetEffectInput(node, 0);
            ReplaceEffectControlUses(node, effect, control);
        }
    }

    #[inline]
    pub unsafe fn DeferReplacement(this: *mut Self, node: *mut Node, replacement: *mut Node) {
        if FlagValues::trace_representation.to_bool() {
            PrintF(
                c"defer replacement #%d:%s with #%d:%s\n".as_ptr(),
                rt::va!(
                    Node::id(node),
                    Operator::mnemonic(Node::op(node)),
                    Node::id(replacement),
                    Operator::mnemonic(Node::op(replacement))
                ),
            );
        }
        Self::DisconnectFromEffectAndControl(this, node);
        Node::NullAllInputs(node); // Node is now dead.
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut (*this).replacements_, &raw const node);
        ZoneVector::<*mut Node>::internal_push_back_T_8c5cf(&raw mut (*this).replacements_, &raw const replacement);
        Self::NotifyNodeReplaced(this, node, replacement);
    }

    #[inline]
    pub unsafe fn InsertTypeOverrideForVerifier(this: *mut Self, type_: *const Type, mut node: *mut Node) -> *mut Node {
        if Self::verification_enabled(this) {
            node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::SLVerifierHint(
                    Self::common(this),
                    std::ptr::null::<Operator>(),
                    &__Cr_optional_15d95::<Type>::__Cr_new_T_389_124fd(*type_),
                ),
                node,
            );
            SimplifiedLoweringVerifier::RecordHint((*this).verifier_, node);
        }
        node
    }

    #[inline]
    pub unsafe fn InsertUnconditionalDeopt(
        this: *mut Self,
        node: *mut Node,
        reason: DeoptimizeReason,
        feedback: *const FeedbackSource,
    ) -> *mut Node {
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            MachineGraph::graph((*this).jsgraph_ as *const MachineGraph),
            SimplifiedOperatorBuilder::CheckIf(Self::simplified(this), reason, feedback),
            MachineGraph::Int32Constant((*this).jsgraph_ as *mut MachineGraph, 0),
            effect,
            control,
        );
        effect = TFGraph::NewNode_Node_ptr_Node_ptr(
            MachineGraph::graph((*this).jsgraph_ as *const MachineGraph),
            CommonOperatorBuilder::Unreachable(MachineGraph::common((*this).jsgraph_ as *const MachineGraph)),
            effect,
            control,
        );
        let unreachable = effect;
        NodeProperties::ReplaceEffectInput(node, effect, 0);
        unreachable
    }

    #[inline]
    pub unsafe fn InsertSemanticsHintForVerifier(
        this: *mut Self,
        semantics: *const Operator,
        mut node: *mut Node,
    ) -> *mut Node {
        if Self::verification_enabled(this) {
            node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::SLVerifierHint(
                    Self::common(this),
                    semantics,
                    &__Cr_optional_15d95::<Type>::__Cr_new_0c043(),
                ),
                node,
            );
            SimplifiedLoweringVerifier::RecordHint((*this).verifier_, node);
        }
        node
    }

    #[inline]
    pub unsafe fn ChangeOp(this: *mut Self, node: *mut Node, new_op: *const Operator) {
        NodeProperties::ChangeOp(node, new_op);
        if !(*this).observe_node_manager_.is_null() {
            ObserveNodeManager::OnNodeChanged(
                (*this).observe_node_manager_,
                *kSimplifiedLoweringReducerName.p(),
                node,
                node,
            );
        }
    }

    #[inline]
    pub unsafe fn NotifyNodeReplaced(this: *mut Self, node: *mut Node, replacement: *mut Node) {
        if !(*this).observe_node_manager_.is_null() {
            ObserveNodeManager::OnNodeChanged(
                (*this).observe_node_manager_,
                *kSimplifiedLoweringReducerName.p(),
                node,
                replacement,
            );
        }
    }

    #[inline]
    pub unsafe fn true_type(this: *const Self) -> Type { (*this).singleton_true_ }

    #[inline]
    pub unsafe fn false_type(this: *const Self) -> Type { (*this).singleton_false_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationSelector_NodeState {
    pub node: *mut Node,
    pub input_index: i32,
}

impl RepresentationSelector {
    #[inline]
    pub unsafe fn GetInfo(this: *mut Self, node: *mut Node) -> *mut RepresentationSelector_NodeInfo {
        ZoneVector::<RepresentationSelector_NodeInfo>::op_index(&raw mut (*this).info_, Node::id(node) as usize)
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn graph_zone(this: *mut Self) -> *mut Zone {
        MachineGraph::zone((*this).jsgraph_ as *const MachineGraph)
    }

    #[inline]
    pub unsafe fn linkage(this: *mut Self) -> *mut Linkage { (*this).linkage_ }

    // Template specializations

    /// Enqueue {use_node}'s {index} input if the {use_info} contains new information
    /// for that input node.
    pub unsafe fn EnqueueInput_0(this: *mut Self, use_node: *mut Node, index: i32, use_info: UseInfo) {
        let node = Node::InputAt(use_node, index);
        let info = Self::GetInfo(this, node);
        if RepresentationSelector_NodeInfo::unvisited(info) {
            RepresentationSelector_NodeInfo::AddUse(info, use_info);
            if FlagValues::trace_representation.to_bool() {
                PrintF(
                    c"  initial #%i: %s\n".as_ptr(),
                    rt::va!(
                        Node::id(node),
                        Truncation::description(&RepresentationSelector_NodeInfo::truncation(info))
                    ),
                );
            }
            return;
        }
        if FlagValues::trace_representation.to_bool() {
            PrintF(
                c"   queue #%i?: %s\n".as_ptr(),
                rt::va!(Node::id(node), Truncation::description(&RepresentationSelector_NodeInfo::truncation(info))),
            );
        }
        if RepresentationSelector_NodeInfo::AddUse(info, use_info) {
            // New usage information for the node is available.
            if !RepresentationSelector_NodeInfo::queued(info) {
                queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_T_64019(
                    &raw mut (*this).revisit_queue_.base,
                    &raw const node,
                );
                RepresentationSelector_NodeInfo::set_queued(info);
                if FlagValues::trace_representation.to_bool() {
                    PrintF(
                        c"   added: %s\n".as_ptr(),
                        rt::va!(Truncation::description(&RepresentationSelector_NodeInfo::truncation(info))),
                    );
                }
            } else if FlagValues::trace_representation.to_bool() {
                PrintF(
                    c" inqueue: %s\n".as_ptr(),
                    rt::va!(Truncation::description(&RepresentationSelector_NodeInfo::truncation(info))),
                );
            }
        }
    }

    pub unsafe fn SetOutput_0(
        this: *mut Self,
        node: *mut Node,
        representation: MachineRepresentation,
        restriction_type: Type,
    ) {
        let info = Self::GetInfo(this, node);
        RepresentationSelector_NodeInfo::set_restriction_type(info, restriction_type);
    }

    pub unsafe fn SetOutput_1(
        this: *mut Self,
        node: *mut Node,
        representation: MachineRepresentation,
        restriction_type: Type,
    ) {
        let info = Self::GetInfo(this, node);
        NodeProperties::GetTypeOrAny(node);
        RepresentationSelector_NodeInfo::set_output(info, representation);
    }

    pub unsafe fn SetOutput_2(
        this: *mut Self,
        node: *mut Node,
        representation: MachineRepresentation,
        restriction_type: Type,
    ) {
        NodeProperties::GetTypeOrAny(node);
    }

    pub unsafe fn ProcessInput_0(this: *mut Self, node: *mut Node, index: i32, use_: UseInfo) {
        Self::EnqueueInput_0(this, node, index, use_);
    }

    pub unsafe fn ProcessInput_1(this: *mut Self, node: *mut Node, index: i32, use_: UseInfo) {}

    pub unsafe fn ProcessInput_2(this: *mut Self, node: *mut Node, index: i32, use_: UseInfo) {
        Self::ConvertInput(this, node, index, use_, Type::Invalid());
    }

    pub unsafe fn ProcessRemainingInputs_0(this: *mut Self, node: *mut Node, index: i32) {
        // Enqueue other inputs (effects, control).
        let mut i = index.max(NodeProperties::FirstEffectIndex(node));
        while i < Node::InputCount(node) {
            Self::EnqueueInput_0(this, node, i, UseInfo::None_());
            i += 1;
        }
    }

    /// The default, most general visitation case. For {node}, process all value,
    /// context, frame state, effect, and control inputs, assuming that value
    /// inputs should have {kRepTagged} representation and can observe all output
    /// values {kTypeAny}.
    pub unsafe fn VisitInputs_0(this: *mut Self, node: *mut Node) {
        let first_effect_index = NodeProperties::FirstEffectIndex(node);
        // Visit value, context and frame state inputs as tagged.
        for i in 0..first_effect_index {
            Self::ProcessInput_0(this, node, i, UseInfo::AnyTagged());
        }
        // Only enqueue other inputs (effects, control).
        let mut i = first_effect_index;
        while i < Node::InputCount(node) {
            Self::EnqueueInput_0(this, node, i, UseInfo::None_());
            i += 1;
        }
    }

    pub unsafe fn VisitInputs_2(this: *mut Self, node: *mut Node) {
        let first_effect_index = NodeProperties::FirstEffectIndex(node);
        // Visit value, context and frame state inputs as tagged.
        for i in 0..first_effect_index {
            Self::ProcessInput_2(this, node, i, UseInfo::AnyTagged());
        }
    }

    pub unsafe fn InsertUnreachableIfNecessary_2(this: *mut Self, node: *mut Node) {
        let control: *mut Node = if Operator::ControlOutputCount(Node::op(node)) > 0 {
            NodeProperties::FindSuccessfulControlProjection(node)
        } else if Operator::ControlInputCount(Node::op(node)) > 0 {
            NodeProperties::GetControlInput(node, 0)
        } else {
            // Without a control edge, we cannot insert an unreachable node.
            return;
        };
        // If the node is effectful and it produces an impossible value, then we
        // insert Unreachable node after it.
        if Operator::ValueOutputCount(Node::op(node)) > 0
            && Operator::EffectOutputCount(Node::op(node)) > 0
            && Node::opcode(node) != IrOpcode::kUnreachable
            && Self::TypeOf(this, node).IsNone()
        {
            let unreachable = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Unreachable(Self::common(this)),
                node,
                control,
            );
            // Insert unreachable node and replace all the effect uses of the {node}
            // with the new unreachable node.
            let range_1 = Node::use_edges(node);
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.end();
            while begin_1.op_ne(end_1) {
                'next: {
                    let mut edge = begin_1.op_deref();
                    if !NodeProperties::IsEffectEdge(edge) {
                        break 'next;
                    }
                    // Make sure to not overwrite the unreachable node's input. That would
                    // create a cycle.
                    if edge.from() == unreachable {
                        break 'next;
                    }
                    // Avoid messing up the exceptional path.
                    if Node::opcode(edge.from()) == IrOpcode::kIfException {
                        break 'next;
                    }
                    Edge::UpdateTo(&raw mut edge, unreachable);
                }
                Node_UseEdges_iterator::op_inc(&raw mut begin_1);
            }
        }
    }
}

impl SimplifiedLowering {
    pub unsafe fn ctor(
        this: *mut Self,
        jsgraph: *mut JSGraph,
        broker: *mut JSHeapBroker,
        zone: *mut Zone,
        source_positions: *mut SourcePositionTable,
        node_origins: *mut NodeOriginTable,
        tick_counter: *mut TickCounter,
        linkage: *mut Linkage,
        info: *mut OptimizedCompilationInfo,
        observe_node_manager: *mut ObserveNodeManager,
    ) {
        (*this).jsgraph_ = jsgraph;
        (*this).broker_ = broker;
        (*this).zone_ = zone;
        (*this).type_cache_ = TypeCache::Get();
        (*this).to_number_code_ = SetOncePointer::<Node, *mut Node>::internal_new_4c5be();
        (*this).to_number_convert_big_int_code_ = SetOncePointer::<Node, *mut Node>::internal_new_4c5be();
        (*this).to_numeric_code_ = SetOncePointer::<Node, *mut Node>::internal_new_4c5be();
        (*this).to_number_operator_ = <SetOncePointer<Operator>>::internal_new_1aefd();
        (*this).to_number_convert_big_int_operator_ = <SetOncePointer<Operator>>::internal_new_1aefd();
        (*this).to_numeric_operator_ = <SetOncePointer<Operator>>::internal_new_1aefd();
        (*this).source_positions_ = source_positions;
        (*this).node_origins_ = node_origins;
        (*this).tick_counter_ = tick_counter;
        (*this).linkage_ = linkage;
        (*this).info_ = info;
        (*this).observe_node_manager_ = observe_node_manager;
    }

    pub unsafe fn LowerAllNodes(this: *mut Self) {
        let mut verifier: *mut SimplifiedLoweringVerifier = std::ptr::null_mut::<SimplifiedLoweringVerifier>();
        if (*v8_flags.p()).verify_simplified_lowering.to_bool() {
            verifier = Zone::New_SimplifiedLoweringVerifier((*this).zone_, (*this).zone_, Self::graph(this));
        }
        rt::local!(changer, RepresentationChanger);
        RepresentationChanger::ctor(changer, Self::jsgraph(this), (*this).broker_, verifier);
        rt::local!(selector, RepresentationSelector);
        RepresentationSelector::ctor(
            selector,
            Self::jsgraph(this),
            (*this).broker_,
            (*this).zone_,
            changer,
            (*this).source_positions_,
            (*this).node_origins_,
            (*this).tick_counter_,
            (*this).linkage_,
            (*this).observe_node_manager_,
            verifier,
        );
        let _selector = rt::guard(selector);
        RepresentationSelector::Run(selector, this);
    }

    pub unsafe fn DoJSToNumberOrNumericTruncatesToFloat64(
        this: *mut Self,
        node: *mut Node,
        selector: *mut RepresentationSelector,
    ) {
        let mut value = Node::InputAt(node, 0);
        let context = Node::InputAt(node, 1);
        let frame_state = Node::InputAt(node, 2);
        let mut effect = Node::InputAt(node, 3);
        let mut control = Node::InputAt(node, 4);
        let check0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsSmi(Self::simplified(this)),
            value,
        );
        let branch0 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kMachine),
            check0,
            control,
        );
        let if_true0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch0,
        );
        let etrue0 = effect;
        let mut vtrue0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ChangeTaggedSignedToInt32(Self::simplified(this)),
            value,
        );
        vtrue0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            MachineOperatorBuilder::ChangeInt32ToFloat64(Self::machine(this)),
            vtrue0,
        );
        let mut if_false0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch0,
        );
        let mut efalse0 = effect;
        let op: *const Operator = if Node::opcode(node) == IrOpcode::kJSToNumber {
            if Node::opcode(node) == IrOpcode::kJSToNumberConvertBigInt {
                Self::ToNumberConvertBigIntOperator(this)
            } else {
                Self::ToNumberOperator(this)
            }
        } else {
            Self::ToNumericOperator(this)
        };
        let code: *mut Node = if Node::opcode(node) == IrOpcode::kJSToNumber {
            Self::ToNumberCode(this)
        } else if Node::opcode(node) == IrOpcode::kJSToNumberConvertBigInt {
            Self::ToNumberConvertBigIntCode(this)
        } else {
            Self::ToNumericCode(this)
        };
        if_false0 = TFGraph::NewNode_Node_ptr_8d33(
            Self::graph(this),
            op,
            code,
            value,
            context,
            frame_state,
            efalse0,
            if_false0,
        );
        efalse0 = if_false0;
        let mut vfalse0 = efalse0;
        // Update potential {IfException} uses of {node} to point to the above
        // stub call node instead.
        let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::IsExceptionalCall(node, &raw mut on_exception) {
            NodeProperties::ReplaceControlInput(on_exception, vfalse0, 0);
            NodeProperties::ReplaceEffectInput(on_exception, efalse0, 0);
            if_false0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfSuccess(Self::common(this)),
                vfalse0,
            );
        }
        let check1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsSmi(Self::simplified(this)),
            vfalse0,
        );
        let branch1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kMachine),
            check1,
            if_false0,
        );
        let if_true1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch1,
        );
        let etrue1 = efalse0;
        let mut vtrue1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ChangeTaggedSignedToInt32(Self::simplified(this)),
            vfalse0,
        );
        vtrue1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            MachineOperatorBuilder::ChangeInt32ToFloat64(Self::machine(this)),
            vtrue1,
        );
        let if_false1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch1,
        );
        let mut efalse1 = efalse0;
        efalse1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForHeapNumberValue()),
            efalse0,
            efalse1,
            if_false1,
        );
        let vfalse1 = efalse1;
        if_false0 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Merge(Self::common(this), 2),
            if_true1,
            if_false1,
        );
        efalse0 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
            etrue1,
            efalse1,
            if_false0,
        );
        vfalse0 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kFloat64, 2),
            vtrue1,
            vfalse1,
            if_false0,
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Merge(Self::common(this), 2),
            if_true0,
            if_false0,
        );
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
            etrue0,
            efalse0,
            control,
        );
        value = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kFloat64, 2),
            vtrue0,
            vfalse0,
            control,
        );
        // Replace effect and control uses appropriately.
        let range_1 = Node::use_edges(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let mut edge = begin_1.op_deref();
            if NodeProperties::IsControlEdge(edge) {
                if Node::opcode(edge.from()) == IrOpcode::kIfSuccess {
                    Node::ReplaceUses(edge.from(), control);
                    Node::Kill(edge.from());
                } else {
                    Edge::UpdateTo(&raw mut edge, control);
                }
            } else if NodeProperties::IsEffectEdge(edge) {
                Edge::UpdateTo(&raw mut edge, effect);
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        RepresentationSelector::DeferReplacement(selector, node, value);
    }

    pub unsafe fn DoJSToNumberOrNumericTruncatesToWord32(
        this: *mut Self,
        node: *mut Node,
        selector: *mut RepresentationSelector,
    ) {
        let mut value = Node::InputAt(node, 0);
        let context = Node::InputAt(node, 1);
        let frame_state = Node::InputAt(node, 2);
        let mut effect = Node::InputAt(node, 3);
        let mut control = Node::InputAt(node, 4);
        let check0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsSmi(Self::simplified(this)),
            value,
        );
        let branch0 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kMachine),
            check0,
            control,
        );
        let if_true0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch0,
        );
        let etrue0 = effect;
        let vtrue0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ChangeTaggedSignedToInt32(Self::simplified(this)),
            value,
        );
        let mut if_false0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch0,
        );
        let mut efalse0 = effect;
        let op: *const Operator = if Node::opcode(node) == IrOpcode::kJSToNumber {
            if Node::opcode(node) == IrOpcode::kJSToNumberConvertBigInt {
                Self::ToNumberConvertBigIntOperator(this)
            } else {
                Self::ToNumberOperator(this)
            }
        } else {
            Self::ToNumericOperator(this)
        };
        let code: *mut Node = if Node::opcode(node) == IrOpcode::kJSToNumber {
            Self::ToNumberCode(this)
        } else if Node::opcode(node) == IrOpcode::kJSToNumberConvertBigInt {
            Self::ToNumberConvertBigIntCode(this)
        } else {
            Self::ToNumericCode(this)
        };
        if_false0 = TFGraph::NewNode_Node_ptr_8d33(
            Self::graph(this),
            op,
            code,
            value,
            context,
            frame_state,
            efalse0,
            if_false0,
        );
        efalse0 = if_false0;
        let mut vfalse0 = efalse0;
        // Update potential {IfException} uses of {node} to point to the above
        // stub call node instead.
        let mut on_exception: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::IsExceptionalCall(node, &raw mut on_exception) {
            NodeProperties::ReplaceControlInput(on_exception, vfalse0, 0);
            NodeProperties::ReplaceEffectInput(on_exception, efalse0, 0);
            if_false0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::IfSuccess(Self::common(this)),
                vfalse0,
            );
        }
        let check1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ObjectIsSmi(Self::simplified(this)),
            vfalse0,
        );
        let branch1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kMachine),
            check1,
            if_false0,
        );
        let if_true1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch1,
        );
        let etrue1 = efalse0;
        let vtrue1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            SimplifiedOperatorBuilder::ChangeTaggedSignedToInt32(Self::simplified(this)),
            vfalse0,
        );
        let if_false1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch1,
        );
        let mut efalse1 = efalse0;
        efalse1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), &AccessBuilder::ForHeapNumberValue()),
            efalse0,
            efalse1,
            if_false1,
        );
        let mut vfalse1 = efalse1;
        vfalse1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            MachineOperatorBuilder::TruncateFloat64ToWord32(Self::machine(this)),
            vfalse1,
        );
        if_false0 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Merge(Self::common(this), 2),
            if_true1,
            if_false1,
        );
        efalse0 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
            etrue1,
            efalse1,
            if_false0,
        );
        vfalse0 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kWord32, 2),
            vtrue1,
            vfalse1,
            if_false0,
        );
        control = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Merge(Self::common(this), 2),
            if_true0,
            if_false0,
        );
        effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::EffectPhi(Self::common(this), 2),
            etrue0,
            efalse0,
            control,
        );
        value = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kWord32, 2),
            vtrue0,
            vfalse0,
            control,
        );
        // Replace effect and control uses appropriately.
        let range_1 = Node::use_edges(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let mut edge = begin_1.op_deref();
            if NodeProperties::IsControlEdge(edge) {
                if Node::opcode(edge.from()) == IrOpcode::kIfSuccess {
                    Node::ReplaceUses(edge.from(), control);
                    Node::Kill(edge.from());
                } else {
                    Edge::UpdateTo(&raw mut edge, control);
                }
            } else if NodeProperties::IsEffectEdge(edge) {
                Edge::UpdateTo(&raw mut edge, effect);
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        RepresentationSelector::DeferReplacement(selector, node, value);
    }

    pub unsafe fn Float64Round(this: *mut Self, node: *mut Node) -> *mut Node {
        let one = MachineGraph::Float64Constant(Self::jsgraph(this) as *mut MachineGraph, 1.0);
        let one_half = MachineGraph::Float64Constant(Self::jsgraph(this) as *mut MachineGraph, 0.5);
        let input = Node::InputAt(node, 0);
        // Round up towards Infinity, and adjust if the difference exceeds 0.5.
        let result = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            MachineOperatorBuilder::Float64RoundUp(Self::machine(this)).placeholder(),
            Node::InputAt(node, 0),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Select(
                Self::common(this),
                machine_representation::kFloat64,
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64LessThanOrEqual(Self::machine(this)),
                TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    MachineOperatorBuilder::Float64Sub(Self::machine(this)),
                    result,
                    one_half,
                ),
                input,
            ),
            result,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64Sub(Self::machine(this)),
                result,
                one,
            ),
        )
    }

    pub unsafe fn Float64Sign(this: *mut Self, node: *mut Node) -> *mut Node {
        let minus_one = MachineGraph::Float64Constant(Self::jsgraph(this) as *mut MachineGraph, -1.0);
        let zero = MachineGraph::Float64Constant(Self::jsgraph(this) as *mut MachineGraph, 0.0);
        let one = MachineGraph::Float64Constant(Self::jsgraph(this) as *mut MachineGraph, 1.0);
        let input = Node::InputAt(node, 0);
        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Select(
                Self::common(this),
                machine_representation::kFloat64,
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64LessThan(Self::machine(this)),
                input,
                zero,
            ),
            minus_one,
            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Select(
                    Self::common(this),
                    machine_representation::kFloat64,
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    MachineOperatorBuilder::Float64LessThan(Self::machine(this)),
                    zero,
                    input,
                ),
                one,
                input,
            ),
        )
    }

    pub unsafe fn Int32Abs(this: *mut Self, node: *mut Node) -> *mut Node {
        let input = Node::InputAt(node, 0);
        // Generate case for absolute integer value.
        //
        //    let sign = input >> 31 in
        //    (input ^ sign) - sign

        let sign = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Word32Sar(Self::machine(this)),
            input,
            MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, 31),
        );
        TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int32Sub(Self::machine(this)),
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Word32Xor(Self::machine(this)),
                input,
                sign,
            ),
            sign,
        )
    }

    pub unsafe fn Int32Div(this: *mut Self, node: *mut Node) -> *mut Node {
        rt::local!(m, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
        let zero = MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, 0);
        let minus_one = MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, -1);
        let lhs = (*Int32BinopMatcher::left(m)).base.base.node();
        let rhs = (*Int32BinopMatcher::right(m)).base.base.node();
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &-1) {
            return TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Int32Sub(Self::machine(this)),
                zero,
                lhs,
            );
        } else if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &0) {
            return zero;
        } else if MachineOperatorBuilder::Int32DivIsSafe(Self::machine(this))
            || (*Int32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3()
        {
            return TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Int32Div(Self::machine(this)),
                lhs,
                rhs,
                TFGraph::start(Self::graph(this)),
            );
        }
        // General case for signed integer division.
        //
        //    if 0 < rhs then
        //      lhs / rhs
        //    else
        //      if rhs < -1 then
        //        lhs / rhs
        //      else if rhs == 0 then
        //        0
        //      else
        //        0 - lhs
        //
        // Note: We do not use the Diamond helper class here, because it really hurts
        // readability with nested diamonds.
        let merge_op = CommonOperatorBuilder::Merge(Self::common(this), 2);
        let phi_op = CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kWord32, 2);
        let check0 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int32LessThan(Self::machine(this)),
            zero,
            rhs,
        );
        let branch0 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kMachine),
            check0,
            TFGraph::start(Self::graph(this)),
        );
        let if_true0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch0,
        );
        let true0 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int32Div(Self::machine(this)),
            lhs,
            rhs,
            if_true0,
        );
        let mut if_false0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch0,
        );
        let check1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int32LessThan(Self::machine(this)),
            rhs,
            minus_one,
        );
        let branch1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kMachine),
            check1,
            if_false0,
        );
        let if_true1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch1,
        );
        let true1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int32Div(Self::machine(this)),
            lhs,
            rhs,
            if_true1,
        );
        let mut if_false1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch1,
        );
        let check2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Word32Equal(Self::machine(this)),
            rhs,
            zero,
        );
        let branch2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kMachine),
            check2,
            if_false1,
        );
        let if_true2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch2,
        );
        let true2 = zero;
        let if_false2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch2,
        );
        let false2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int32Sub(Self::machine(this)),
            zero,
            lhs,
        );
        if_false1 = TFGraph::NewNode_Node_ptr_Node_ptr(Self::graph(this), merge_op, if_true2, if_false2);
        let false1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(Self::graph(this), phi_op, true2, false2, if_false1);
        if_false0 = TFGraph::NewNode_Node_ptr_Node_ptr(Self::graph(this), merge_op, if_true1, if_false1);
        let false0 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(Self::graph(this), phi_op, true1, false1, if_false0);
        let merge0 = TFGraph::NewNode_Node_ptr_Node_ptr(Self::graph(this), merge_op, if_true0, if_false0);
        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(Self::graph(this), phi_op, true0, false0, merge0)
    }

    pub unsafe fn Int32Mod(this: *mut Self, node: *mut Node) -> *mut Node {
        rt::local!(m, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
        let zero = MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, 0);
        let minus_one = MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, -1);
        let lhs = (*Int32BinopMatcher::left(m)).base.base.node();
        let rhs = (*Int32BinopMatcher::right(m)).base.base.node();
        if IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &-1)
            || IntMatcher::<i32, 27>::Is(Int32BinopMatcher::right(m), &0)
        {
            return zero;
        } else if (*Int32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3() {
            return TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Int32Mod(Self::machine(this)),
                lhs,
                rhs,
                TFGraph::start(Self::graph(this)),
            );
        }
        // General case for signed integer modulus, with optimization for (unknown)
        // power of 2 right hand side.
        //
        //   if 0 < rhs then
        //     msk = rhs - 1
        //     if rhs & msk != 0 then
        //       lhs % rhs
        //     else
        //       if lhs < 0 then
        //         -(-lhs & msk)
        //       else
        //         lhs & msk
        //   else
        //     if rhs < -1 then
        //       lhs % rhs
        //     else
        //       zero
        //
        // Note: We do not use the Diamond helper class here, because it really hurts
        // readability with nested diamonds.
        let merge_op = CommonOperatorBuilder::Merge(Self::common(this), 2);
        let phi_op = CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kWord32, 2);
        let check0 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int32LessThan(Self::machine(this)),
            zero,
            rhs,
        );
        let branch0 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kMachine),
            check0,
            TFGraph::start(Self::graph(this)),
        );
        let mut if_true0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch0,
        );
        let msk = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int32Add(Self::machine(this)),
            rhs,
            minus_one,
        );
        let check1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Word32And(Self::machine(this)),
            rhs,
            msk,
        );
        let branch1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kMachine),
            check1,
            if_true0,
        );
        let if_true1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch1,
        );
        let true1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int32Mod(Self::machine(this)),
            lhs,
            rhs,
            if_true1,
        );
        let mut if_false1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch1,
        );
        let check2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int32LessThan(Self::machine(this)),
            lhs,
            zero,
        );
        let branch2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kFalse, branch_semantics::kMachine),
            check2,
            if_false1,
        );
        let if_true2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch2,
        );
        let true2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int32Sub(Self::machine(this)),
            zero,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Word32And(Self::machine(this)),
                TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    MachineOperatorBuilder::Int32Sub(Self::machine(this)),
                    zero,
                    lhs,
                ),
                msk,
            ),
        );
        let if_false2 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch2,
        );
        let false2 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Word32And(Self::machine(this)),
            lhs,
            msk,
        );
        if_false1 = TFGraph::NewNode_Node_ptr_Node_ptr(Self::graph(this), merge_op, if_true2, if_false2);
        let false1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(Self::graph(this), phi_op, true2, false2, if_false1);
        if_true0 = TFGraph::NewNode_Node_ptr_Node_ptr(Self::graph(this), merge_op, if_true1, if_false1);
        let true0 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(Self::graph(this), phi_op, true1, false1, if_true0);
        let mut if_false0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch0,
        );
        let check1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int32LessThan(Self::machine(this)),
            rhs,
            minus_one,
        );
        let branch1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kTrue, branch_semantics::kMachine),
            check1,
            if_false0,
        );
        let if_true1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch1,
        );
        let true1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int32Mod(Self::machine(this)),
            lhs,
            rhs,
            if_true1,
        );
        let mut if_false1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch1,
        );
        let false1 = zero;
        if_false0 = TFGraph::NewNode_Node_ptr_Node_ptr(Self::graph(this), merge_op, if_true1, if_false1);
        let false0 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(Self::graph(this), phi_op, true1, false1, if_false0);
        let merge0 = TFGraph::NewNode_Node_ptr_Node_ptr(Self::graph(this), merge_op, if_true0, if_false0);
        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(Self::graph(this), phi_op, true0, false0, merge0)
    }

    pub unsafe fn Int32Sign(this: *mut Self, node: *mut Node) -> *mut Node {
        let minus_one = MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, -1);
        let zero = MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, 0);
        let one = MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, 1);
        let input = Node::InputAt(node, 0);
        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Select(
                Self::common(this),
                machine_representation::kWord32,
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Int32LessThan(Self::machine(this)),
                input,
                zero,
            ),
            minus_one,
            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Select(
                    Self::common(this),
                    machine_representation::kWord32,
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    MachineOperatorBuilder::Int32LessThan(Self::machine(this)),
                    zero,
                    input,
                ),
                one,
                zero,
            ),
        )
    }

    pub unsafe fn Uint32Div(this: *mut Self, node: *mut Node) -> *mut Node {
        rt::local!(m, Uint32BinopMatcher);
        Uint32BinopMatcher::compiler_ctor_Node_ptr_09780(m, node);
        let zero = MachineGraph::Uint32Constant(Self::jsgraph(this) as *mut MachineGraph, 0);
        let lhs = (*Uint32BinopMatcher::left(m)).base.base.node();
        let rhs = (*Uint32BinopMatcher::right(m)).base.base.node();
        if IntMatcher::<u32, 27>::Is_u32_ref(Uint32BinopMatcher::right(m), &0) {
            return zero;
        } else if MachineOperatorBuilder::Uint32DivIsSafe(Self::machine(this))
            || (*Uint32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3()
        {
            return TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Uint32Div(Self::machine(this)),
                lhs,
                rhs,
                TFGraph::start(Self::graph(this)),
            );
        }
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Word32Equal(Self::machine(this)),
            rhs,
            zero,
        );
        let mut d =
            Diamond::new(Self::graph(this), Self::common(this), check, branch_hint::kFalse, branch_semantics::kMachine);
        let div = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Uint32Div(Self::machine(this)),
            lhs,
            rhs,
            d.if_false,
        );
        Diamond::Phi(&raw mut d, machine_representation::kWord32, zero, div)
    }

    pub unsafe fn Uint32Mod(this: *mut Self, node: *mut Node) -> *mut Node {
        rt::local!(m, Uint32BinopMatcher);
        Uint32BinopMatcher::compiler_ctor_Node_ptr_09780(m, node);
        let minus_one = MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, -1);
        let zero = MachineGraph::Uint32Constant(Self::jsgraph(this) as *mut MachineGraph, 0);
        let lhs = (*Uint32BinopMatcher::left(m)).base.base.node();
        let rhs = (*Uint32BinopMatcher::right(m)).base.base.node();
        if IntMatcher::<u32, 27>::Is_u32_ref(Uint32BinopMatcher::right(m), &0) {
            return zero;
        } else if (*Uint32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3() {
            return TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Uint32Mod(Self::machine(this)),
                lhs,
                rhs,
                TFGraph::start(Self::graph(this)),
            );
        }
        // General case for unsigned integer modulus, with optimization for (unknown)
        // power of 2 right hand side.
        //
        //   if rhs == 0 then
        //     zero
        //   else
        //     msk = rhs - 1
        //     if rhs & msk != 0 then
        //       lhs % rhs
        //     else
        //       lhs & msk
        //
        // Note: We do not use the Diamond helper class here, because it really hurts
        // readability with nested diamonds.
        let merge_op = CommonOperatorBuilder::Merge(Self::common(this), 2);
        let phi_op = CommonOperatorBuilder::Phi(Self::common(this), machine_representation::kWord32, 2);
        let check0 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Word32Equal(Self::machine(this)),
            rhs,
            zero,
        );
        let branch0 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kFalse, branch_semantics::kMachine),
            check0,
            TFGraph::start(Self::graph(this)),
        );
        let if_true0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch0,
        );
        let true0 = zero;
        let mut if_false0 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch0,
        );
        let msk = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Int32Add(Self::machine(this)),
            rhs,
            minus_one,
        );
        let check1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Word32And(Self::machine(this)),
            rhs,
            msk,
        );
        let branch1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Branch(Self::common(this), branch_hint::kNone, branch_semantics::kMachine),
            check1,
            if_false0,
        );
        let if_true1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfTrue(Self::common(this)),
            branch1,
        );
        let true1 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Uint32Mod(Self::machine(this)),
            lhs,
            rhs,
            if_true1,
        );
        let if_false1 = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
            Self::graph(this),
            CommonOperatorBuilder::IfFalse(Self::common(this)),
            branch1,
        );
        let false1 = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            MachineOperatorBuilder::Word32And(Self::machine(this)),
            lhs,
            msk,
        );
        if_false0 = TFGraph::NewNode_Node_ptr_Node_ptr(Self::graph(this), merge_op, if_true1, if_false1);
        let false0 = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(Self::graph(this), phi_op, true1, false1, if_false0);
        let merge0 = TFGraph::NewNode_Node_ptr_Node_ptr(Self::graph(this), merge_op, if_true0, if_false0);
        TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(Self::graph(this), phi_op, true0, false0, merge0)
    }

    pub unsafe fn DoMax(this: *mut Self, node: *mut Node, op: *const Operator, rep: MachineRepresentation) {
        let lhs = Node::InputAt(node, 0);
        let rhs = Node::InputAt(node, 1);
        Node::ReplaceInput(node, 0, TFGraph::NewNode_Node_ptr_Node_ptr(Self::graph(this), op, lhs, rhs));
        Node::AppendInput(node, TFGraph::zone(Self::graph(this)), lhs);
        Self::ChangeOp(
            this,
            node,
            CommonOperatorBuilder::Select(Self::common(this), rep, branch_hint::kNone, branch_semantics::kUnspecified),
        );
    }

    pub unsafe fn DoMin(this: *mut Self, node: *mut Node, op: *const Operator, rep: MachineRepresentation) {
        let lhs = Node::InputAt(node, 0);
        let rhs = Node::InputAt(node, 1);
        Node::InsertInput(
            node,
            TFGraph::zone(Self::graph(this)),
            0,
            TFGraph::NewNode_Node_ptr_Node_ptr(Self::graph(this), op, lhs, rhs),
        );
        Self::ChangeOp(
            this,
            node,
            CommonOperatorBuilder::Select(Self::common(this), rep, branch_hint::kNone, branch_semantics::kUnspecified),
        );
    }

    pub unsafe fn DoIntegral32ToBit(this: *mut Self, node: *mut Node) {
        let input = Node::InputAt(node, 0);
        let zero = MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, 0);
        let op = MachineOperatorBuilder::Word32Equal(Self::machine(this));
        Node::ReplaceInput(node, 0, TFGraph::NewNode_Node_ptr_Node_ptr(Self::graph(this), op, input, zero));
        Node::AppendInput(node, TFGraph::zone(Self::graph(this)), zero);
        Self::ChangeOp(this, node, op);
    }

    pub unsafe fn DoOrderedNumberToBit(this: *mut Self, node: *mut Node) {
        let input = Node::InputAt(node, 0);
        Node::ReplaceInput(
            node,
            0,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64Equal(Self::machine(this)),
                input,
                MachineGraph::Float64Constant(Self::jsgraph(this) as *mut MachineGraph, 0.0),
            ),
        );
        Node::AppendInput(
            node,
            TFGraph::zone(Self::graph(this)),
            MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, 0),
        );
        Self::ChangeOp(this, node, MachineOperatorBuilder::Word32Equal(Self::machine(this)));
    }

    pub unsafe fn DoNumberToBit(this: *mut Self, node: *mut Node) {
        let input = Node::InputAt(node, 0);
        Node::ReplaceInput(node, 0, MachineGraph::Float64Constant(Self::jsgraph(this) as *mut MachineGraph, 0.0));
        Node::AppendInput(
            node,
            TFGraph::zone(Self::graph(this)),
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::Float64Abs(Self::machine(this)),
                input,
            ),
        );
        Self::ChangeOp(this, node, MachineOperatorBuilder::Float64LessThan(Self::machine(this)));
    }

    pub unsafe fn DoIntegerToUint8Clamped(this: *mut Self, node: *mut Node) {
        let input = Node::InputAt(node, 0);
        let min = MachineGraph::Float64Constant(Self::jsgraph(this) as *mut MachineGraph, 0.0);
        let max = MachineGraph::Float64Constant(Self::jsgraph(this) as *mut MachineGraph, 255.0);
        Node::ReplaceInput(
            node,
            0,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Float64LessThan(Self::machine(this)),
                min,
                input,
            ),
        );
        Node::AppendInput(
            node,
            TFGraph::zone(Self::graph(this)),
            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Select(
                    Self::common(this),
                    machine_representation::kFloat64,
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    MachineOperatorBuilder::Float64LessThan(Self::machine(this)),
                    input,
                    max,
                ),
                input,
                max,
            ),
        );
        Node::AppendInput(node, TFGraph::zone(Self::graph(this)), min);
        Self::ChangeOp(
            this,
            node,
            CommonOperatorBuilder::Select(
                Self::common(this),
                machine_representation::kFloat64,
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
        );
    }

    pub unsafe fn DoNumberToUint8Clamped(this: *mut Self, node: *mut Node) {
        let input = Node::InputAt(node, 0);
        let min = MachineGraph::Float64Constant(Self::jsgraph(this) as *mut MachineGraph, 0.0);
        let max = MachineGraph::Float64Constant(Self::jsgraph(this) as *mut MachineGraph, 255.0);
        Node::ReplaceInput(
            node,
            0,
            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Select(
                    Self::common(this),
                    machine_representation::kFloat64,
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    MachineOperatorBuilder::Float64LessThan(Self::machine(this)),
                    min,
                    input,
                ),
                TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Select(
                        Self::common(this),
                        machine_representation::kFloat64,
                        branch_hint::kNone,
                        branch_semantics::kUnspecified,
                    ),
                    TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        MachineOperatorBuilder::Float64LessThan(Self::machine(this)),
                        input,
                        max,
                    ),
                    input,
                    max,
                ),
                min,
            ),
        );
        Self::ChangeOp(this, node, MachineOperatorBuilder::Float64RoundTiesEven(Self::machine(this)).placeholder());
    }

    pub unsafe fn DoSigned32ToUint8Clamped(this: *mut Self, node: *mut Node) {
        let input = Node::InputAt(node, 0);
        let min = MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, 0);
        let max = MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, 255);
        Node::ReplaceInput(
            node,
            0,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Int32LessThanOrEqual(Self::machine(this)),
                input,
                max,
            ),
        );
        Node::AppendInput(
            node,
            TFGraph::zone(Self::graph(this)),
            TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Select(
                    Self::common(this),
                    machine_representation::kWord32,
                    branch_hint::kNone,
                    branch_semantics::kUnspecified,
                ),
                TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    MachineOperatorBuilder::Int32LessThan(Self::machine(this)),
                    input,
                    min,
                ),
                min,
                input,
            ),
        );
        Node::AppendInput(node, TFGraph::zone(Self::graph(this)), max);
        Self::ChangeOp(
            this,
            node,
            CommonOperatorBuilder::Select(
                Self::common(this),
                machine_representation::kWord32,
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
        );
    }

    pub unsafe fn DoUnsigned32ToUint8Clamped(this: *mut Self, node: *mut Node) {
        let input = Node::InputAt(node, 0);
        let max = MachineGraph::Uint32Constant(Self::jsgraph(this) as *mut MachineGraph, 255);
        Node::ReplaceInput(
            node,
            0,
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Uint32LessThanOrEqual(Self::machine(this)),
                input,
                max,
            ),
        );
        Node::AppendInput(node, TFGraph::zone(Self::graph(this)), input);
        Node::AppendInput(node, TFGraph::zone(Self::graph(this)), max);
        Self::ChangeOp(
            this,
            node,
            CommonOperatorBuilder::Select(
                Self::common(this),
                machine_representation::kWord32,
                branch_hint::kNone,
                branch_semantics::kUnspecified,
            ),
        );
    }

    pub unsafe fn ToNumberCode(this: *mut Self) -> *mut Node {
        if !(*this).to_number_code_.internal_is_set_const_c61d0() {
            let callable = Builtins::CallableFor(Self::isolate(this), builtin::ToNumber);
            SetOncePointer::<Node, *mut Node>::set(
                &raw mut (*this).to_number_code_,
                JSGraph::HeapConstantNoHole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::new_T_172::<Code>(callable.code()),
                ),
            );
        }
        (*this).to_number_code_.get()
    }

    pub unsafe fn ToNumberConvertBigIntCode(this: *mut Self) -> *mut Node {
        if !(*this).to_number_convert_big_int_code_.internal_is_set_const_c61d0() {
            let callable = Builtins::CallableFor(Self::isolate(this), builtin::ToNumberConvertBigInt);
            SetOncePointer::<Node, *mut Node>::set(
                &raw mut (*this).to_number_convert_big_int_code_,
                JSGraph::HeapConstantNoHole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::new_T_172::<Code>(callable.code()),
                ),
            );
        }
        (*this).to_number_convert_big_int_code_.get()
    }

    pub unsafe fn ToNumericCode(this: *mut Self) -> *mut Node {
        if !(*this).to_numeric_code_.internal_is_set_const_c61d0() {
            let callable = Builtins::CallableFor(Self::isolate(this), builtin::ToNumeric);
            SetOncePointer::<Node, *mut Node>::set(
                &raw mut (*this).to_numeric_code_,
                JSGraph::HeapConstantNoHole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::new_T_172::<Code>(callable.code()),
                ),
            );
        }
        (*this).to_numeric_code_.get()
    }

    pub unsafe fn ToNumberOperator(this: *mut Self) -> *const Operator {
        if !(*this).to_number_operator_.internal_is_set_const_6db27() {
            let callable = Builtins::CallableFor(Self::isolate(this), builtin::ToNumber);
            let flags = <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState);
            let call_descriptor = Linkage::GetStubCallDescriptor(
                TFGraph::zone(Self::graph(this)),
                &callable.descriptor(),
                callable.descriptor().GetStackParameterCount(),
                flags,
                <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
                stub_call_mode::kCallCodeObject,
            );
            <SetOncePointer<Operator>>::set(
                &raw mut (*this).to_number_operator_,
                CommonOperatorBuilder::Call(Self::common(this), call_descriptor),
            );
        }
        (*this).to_number_operator_.get()
    }

    pub unsafe fn ToNumberConvertBigIntOperator(this: *mut Self) -> *const Operator {
        if !(*this).to_number_convert_big_int_operator_.internal_is_set_const_6db27() {
            let callable = Builtins::CallableFor(Self::isolate(this), builtin::ToNumberConvertBigInt);
            let flags = <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState);
            let call_descriptor = Linkage::GetStubCallDescriptor(
                TFGraph::zone(Self::graph(this)),
                &callable.descriptor(),
                callable.descriptor().GetStackParameterCount(),
                flags,
                <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
                stub_call_mode::kCallCodeObject,
            );
            <SetOncePointer<Operator>>::set(
                &raw mut (*this).to_number_convert_big_int_operator_,
                CommonOperatorBuilder::Call(Self::common(this), call_descriptor),
            );
        }
        (*this).to_number_convert_big_int_operator_.get()
    }

    pub unsafe fn ToNumericOperator(this: *mut Self) -> *const Operator {
        if !(*this).to_numeric_operator_.internal_is_set_const_6db27() {
            let callable = Builtins::CallableFor(Self::isolate(this), builtin::ToNumeric);
            let flags = <Flags<u32>>::base_new_T_a7beb(CallDescriptor::kNeedsFrameState);
            let call_descriptor = Linkage::GetStubCallDescriptor(
                TFGraph::zone(Self::graph(this)),
                &callable.descriptor(),
                callable.descriptor().GetStackParameterCount(),
                flags,
                <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
                stub_call_mode::kCallCodeObject,
            );
            <SetOncePointer<Operator>>::set(
                &raw mut (*this).to_numeric_operator_,
                CommonOperatorBuilder::Call(Self::common(this), call_descriptor),
            );
        }
        (*this).to_numeric_operator_.get()
    }

    pub unsafe fn ChangeOp(this: *mut Self, node: *mut Node, new_op: *const Operator) {
        NodeProperties::ChangeOp(node, new_op);
        if !(*this).observe_node_manager_.is_null() {
            ObserveNodeManager::OnNodeChanged(
                (*this).observe_node_manager_,
                *kSimplifiedLoweringReducerName.p(),
                node,
                node,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLowering {
    pub jsgraph_: *mut JSGraph,
    pub broker_: *mut JSHeapBroker,
    pub zone_: *mut Zone,
    pub type_cache_: *const TypeCache,
    pub to_number_code_: SetOncePointer<Node, *mut Node>,
    pub to_number_convert_big_int_code_: SetOncePointer<Node, *mut Node>,
    pub to_numeric_code_: SetOncePointer<Node, *mut Node>,
    pub to_number_operator_: SetOncePointer<Operator>,
    pub to_number_convert_big_int_operator_: SetOncePointer<Operator>,
    pub to_numeric_operator_: SetOncePointer<Operator>,
    /// TODO(danno): SimplifiedLowering shouldn't know anything about the source
    /// positions table, but must for now since there currently is no other way to
    /// pass down source position information to nodes created during
    /// lowering. Once this phase becomes a vanilla reducer, it should get source
    /// position information via the SourcePositionWrapper like all other reducers.
    pub source_positions_: *mut SourcePositionTable,
    pub node_origins_: *mut NodeOriginTable,
    pub tick_counter_: *mut TickCounter,
    pub linkage_: *mut Linkage,
    pub info_: *mut OptimizedCompilationInfo,
    pub observe_node_manager_: *mut ObserveNodeManager,
}

impl SimplifiedLowering {
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { JSGraph::isolate((*this).jsgraph_) }

    #[inline]
    pub unsafe fn jsgraph(this: *mut Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)
    }

    #[inline]
    pub unsafe fn machine(this: *mut Self) -> *mut MachineOperatorBuilder {
        MachineGraph::machine(Self::jsgraph(this) as *const MachineGraph)
    }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified(Self::jsgraph(this))
    }
}
