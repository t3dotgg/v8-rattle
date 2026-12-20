// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/simplified-lowering.cc, src/compiler/simplified-lowering.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_fast_api_calls::{
    CFunctionInfo, CTypeInfo, Int64Representation, c_type_info_flags, c_type_info_type,
};
use crate::include::v8_internal::{is64, smi_values_are32_bits};
use crate::include::v8_maybe::New;
use crate::lib::functional::less;
use crate::lib::ios::ios_base;
use crate::lib::iterator::{ne_2, reverse_iterator};
use crate::lib::map::{
    LazySynthThreeWayComparatorNodeVector_2, MapIteratorNodeVector_2, MapNodeVector_2, MapValueCompareNodeVectorVoid,
    eq,
};
use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::queue::queue;
use crate::lib::stack::stack;
use crate::lib::unordered_map::{UnorderedMapNodeVector, __hash_map_const_iterator, eq_hash_const_iterator};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::flags::{BytecodeGraphBuilderFlags, Flags, bitand_4};
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_eq, fatal, unreachable, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::small_vector::SmallVector;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::machine_type::{
    MachineRepresentation, MachineSemantic, MachineType, can_be_tagged_pointer, can_be_trusted_pointer, is_any_tagged,
    machine_repr_to_string,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::signature::Signature;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::{
    BranchHint, ConvertReceiverMode, EXTERNAL_BIGINT64_ARRAY, EXTERNAL_BIG_UINT64_ARRAY, EXTERNAL_FLOAT16_ARRAY,
    EXTERNAL_FLOAT32_ARRAY, EXTERNAL_FLOAT64_ARRAY, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY, EXTERNAL_INT8_ARRAY,
    EXTERNAL_UINT16_ARRAY, EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY, EXTERNAL_UINT8_CLAMPED_ARRAY,
    ExternalArrayType, MAX_INT, MIN_INT, SilenceNanMode, StubCallMode,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{
    AssertParameters, BranchSemantics, CommonOperatorBuilder, ExitMachineGraphParameters, FrameState, SparseInputMask,
    assert_parameters_of, branch_parameters_of, call_descriptor_of, exit_machine_graph_parameters_of, object_id_of,
    parameter_index_of, phi_representation_of, select_parameters_of, sparse_input_mask_of,
};
use crate::src::compiler::compiler_source_position_table::{SourcePositionTable, SourcePositionTableScope};
use crate::src::compiler::diamond::Diamond;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{FrameStateInfo, FrameStateType};
use crate::src::compiler::globals::{BaseTaggedness, CheckForMinusZeroMode};
use crate::src::compiler::heap_refs::{BigIntRef, ObjectRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded};
use crate::src::compiler::js_operator::{JSCallOrConstructNode, JSWasmCallNode, JSWasmCallParameters};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, load_representation_of};
use crate::src::compiler::node::{Edge, InputsConstIterator, Node, UseEdgesIterator, UsesConstIterator};
use crate::src::compiler::node_matchers::{
    Int32BinopMatcher, Int32Matcher, NumberMatcher, Uint32BinopMatcher, Uint32Matcher, ValueMatcher,
};
use crate::src::compiler::node_observer::ObserveNodeManager;
use crate::src::compiler::node_origin_table::{NodeOriginTable, NodeOriginTableScope};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operation_typer::OperationTyper;
use crate::src::compiler::operator::{
    OpEqualTo, OpEqualToF64, OpHash, OpHashF64, Operator, OperatorProperty, op_parameter, print_operator,
};
use crate::src::compiler::representation_change::RepresentationChanger;
use crate::src::compiler::simplified_lowering_verifier::SimplifiedLoweringVerifier;
use crate::src::compiler::simplified_operator::{
    BigIntOperationHint, BigIntOperationParameters, CheckBoundsParameters, CheckFloat64HoleMode,
    CheckFloat64HoleParameters, CheckHomomorphicParameters, CheckMapsParameters, CheckParameters, ElementAccess,
    FastApiCallNode, FastApiCallParameters, FieldAccess, NumberOperationHint, NumberOperationParameters,
    SimplifiedOperatorBuilder, SpeculativeBigIntAsNParameters, bigint_operation_hint_of,
    bigint_operation_parameters_of, check_bounds_flag, check_bounds_parameters_of, check_float64_hole_parameters_of,
    check_homomorphic_parameters_of, check_maps_parameters_of, check_parameters_of, double_map_parameter_of,
    element_access_of, external_array_type_of, fast_api_call_parameters_of, fast_map_parameter_of, field_access_of,
    number_operation_hint_of, number_operation_parameters_of, silence_nan_mode_of,
    speculative_bigint_as_n_parameters_of,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_graph_visualizer::{JSONGraphWriter, TurboJsonFile};
use crate::src::compiler::turbofan_types::{HeapConstantType, Type, print_type};
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::{IdentifyZeros, Truncation, TypeCheckKind, UseInfo};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::small_vector::INLINE_SIZE_2;
use crate::src::copies::lib::ostream::endl;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle;
use crate::src::numbers::conversions::{double_to_smi_integer, is_smi_double};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::{SetOncePointer, printf};
use crate::src::wasm::canonical_types::{TypeCanonicalizer, get_type_canonicalizer};
use crate::src::wasm::value_type::{CanonicalValueType, ValueKind};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{NodeDeque, NodeVector, ZoneDeque, ZoneMap, ZoneQueue, ZoneStack, ZoneVector};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLowering {
    pub jsgraph: *mut JSGraph,
    pub broker: *mut JSHeapBroker,
    pub zone: *mut Zone,
    pub type_cache: *const TypeCache,
    pub to_number_code: SetOncePointer<Node, *mut Node>,
    pub to_number_convert_big_int_code: SetOncePointer<Node, *mut Node>,
    pub to_numeric_code: SetOncePointer<Node, *mut Node>,
    pub to_number_operator: SetOncePointer<Operator>,
    pub to_number_convert_big_int_operator: SetOncePointer<Operator>,
    pub to_numeric_operator: SetOncePointer<Operator>,
    /// TODO(danno): SimplifiedLowering shouldn't know anything about the source
    /// positions table, but must for now since there currently is no other way to
    /// pass down source position information to nodes created during
    /// lowering. Once this phase becomes a vanilla reducer, it should get source
    /// position information via the SourcePositionWrapper like all other reducers.
    pub source_positions: *mut SourcePositionTable,
    pub node_origins: *mut NodeOriginTable,
    pub tick_counter: *mut TickCounter,
    pub linkage: *mut Linkage,
    pub info: *mut OptimizedCompilationInfo,
    pub observe_node_manager: *mut ObserveNodeManager,
}

impl SimplifiedLowering {
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { JSGraph::isolate((*this).jsgraph) }

    #[inline]
    pub unsafe fn jsgraph(this: *mut Self) -> *mut JSGraph { (*this).jsgraph }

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

// Macro for outputting trace information from representation inference.
macro_rules! trace {
    ($a:expr, $a_2:expr, $a_3:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_REPRESENTATION.to_value() {
            crate::src::utils::utils::printf($a, rt::va!($a_2, $a_3));
        }
    };
    ($a:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_REPRESENTATION.to_value() {
            crate::src::utils::utils::printf($a, rt::va!());
        }
    };
}
pub(crate) use trace;

pub static SIMPLIFIED_LOWERING_REDUCER_NAME: rt::Global<*const i8> = rt::Global::new(c"SimplifiedLowering".as_ptr());

/// Representation selection and lowering of {Simplified} operators to machine
/// operators are interwined. We use a fixpoint calculation to compute both the
/// output representation and the best possible lowering for {Simplified} nodes.
/// Representation change insertion ensures that all values are in the correct
/// machine representation after this phase, as dictated by the machine
/// operators themselves.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// 1.) PROPAGATE: Traverse the graph from the end, pushing usage information
    ///     backwards from uses to definitions, around cycles in phis, according
    ///     to local rules for each operator.
    ///     During this phase, the usage information for a node determines the best
    ///     possible lowering for each operator so far, and that in turn determines
    ///     the output representation.
    ///     Therefore, to be correct, this phase must iterate to a fixpoint before
    ///     the next phase can begin.
    PROPAGATE,
    /// 2.) RETYPE: Propagate types from type feedback forwards.
    RETYPE,
    /// 3.) LOWER: perform lowering for all {Simplified} nodes by replacing some
    ///     operators for some nodes, expanding some nodes to multiple nodes, or
    ///     removing some (redundant) nodes.
    ///     During this phase, use the {RepresentationChanger} to insert
    ///     representation changes between uses that demand a particular
    ///     representation and nodes that produce a different representation.
    LOWER,
}

impl Phase {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::LOWER as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub unsafe fn machine_representation_from_array_type(array_type: ExternalArrayType) -> MachineRepresentation {
    match array_type {
        EXTERNAL_UINT8_ARRAY | EXTERNAL_UINT8_CLAMPED_ARRAY | EXTERNAL_INT8_ARRAY => {
            return MachineRepresentation::Word8;
        }
        EXTERNAL_UINT16_ARRAY | EXTERNAL_INT16_ARRAY => return MachineRepresentation::Word16,
        EXTERNAL_UINT32_ARRAY | EXTERNAL_INT32_ARRAY => return MachineRepresentation::Word32,
        EXTERNAL_FLOAT16_ARRAY => return MachineRepresentation::Float16RawBits,
        EXTERNAL_FLOAT32_ARRAY => return MachineRepresentation::Float32,
        EXTERNAL_FLOAT64_ARRAY => return MachineRepresentation::Float64,
        EXTERNAL_BIGINT64_ARRAY | EXTERNAL_BIG_UINT64_ARRAY => return MachineRepresentation::Word64,
        _ => {}
    }
    unreachable!()
}

pub unsafe fn checked_use_info_as_word32_from_hint(
    hint: NumberOperationHint,
    identify_zeros: IdentifyZeros,
    feedback: *const FeedbackSource,
) -> UseInfo {
    match hint {
        NumberOperationHint::SignedSmall | NumberOperationHint::SignedSmallInputs => {
            UseInfo::checked_signed_small_as_word32(identify_zeros, *feedback)
        }
        // DCHECK_EQ(identify_zeros, IdentifyZeros);
        NumberOperationHint::AdditiveSafeInteger | NumberOperationHint::Number => {
            UseInfo::checked_number_as_word32(*feedback)
        }
        NumberOperationHint::NumberOrBoolean => {
            // Not used currently.
            unreachable!()
        }
        // DCHECK_EQ(identify_zeros, IdentifyZeros);
        NumberOperationHint::NumberOrOddball => UseInfo::checked_number_or_oddball_as_word32(*feedback),
    }
}

pub unsafe fn checked_use_info_as_float64_from_hint(
    hint: NumberOperationHint,
    feedback: *const FeedbackSource,
    identify_zeros: IdentifyZeros,
) -> UseInfo {
    match hint {
        NumberOperationHint::SignedSmall | NumberOperationHint::SignedSmallInputs => {
            // Not used currently.
            unreachable!()
        }
        NumberOperationHint::AdditiveSafeInteger | NumberOperationHint::Number => {
            UseInfo::checked_number_as_float64(identify_zeros, *feedback)
        }
        NumberOperationHint::NumberOrBoolean => {
            UseInfo::checked_number_or_boolean_as_float64(identify_zeros, *feedback)
        }
        NumberOperationHint::NumberOrOddball => {
            UseInfo::checked_number_or_oddball_as_float64(identify_zeros, *feedback)
        }
    }
}

pub unsafe fn truncating_use_info_from_representation(rep: MachineRepresentation, type_hint: *const Type) -> UseInfo {
    match rep {
        MachineRepresentation::TaggedSigned => UseInfo::tagged_signed(),
        MachineRepresentation::TaggedPointer => UseInfo::tagged_pointer(),
        MachineRepresentation::Tagged | MachineRepresentation::TrustedPointer | MachineRepresentation::MapWord => {
            UseInfo::any_tagged()
        }
        MachineRepresentation::Float64 => {
            if Type::maybe(type_hint, Type::undefined()) {
                return UseInfo::truncating_float64_or_undefined(IdentifyZeros::DistinguishZeros);
            }
            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros)
        }
        MachineRepresentation::Float32 => UseInfo::float32(),
        MachineRepresentation::Float16RawBits => UseInfo::float16_raw_bits(),
        MachineRepresentation::Word8 | MachineRepresentation::Word16 | MachineRepresentation::Word32 => {
            UseInfo::truncating_word32()
        }
        MachineRepresentation::Word64 => UseInfo::truncating_word64(),
        MachineRepresentation::Bit => UseInfo::bool(),
        MachineRepresentation::CompressedPointer
        | MachineRepresentation::Compressed
        | MachineRepresentation::ProtectedPointer
        | MachineRepresentation::SandboxedPointer
        | MachineRepresentation::Float16
        | MachineRepresentation::Simd128
        | MachineRepresentation::Simd256
        | MachineRepresentation::None => unreachable!(),
    }
}

pub unsafe fn use_info_for_base_pointer(access: *const FieldAccess) -> UseInfo {
    if FieldAccess::tag(access) != 0 { UseInfo::any_tagged() } else { UseInfo::word() }
}

pub unsafe fn use_info_for_base_pointer_element_access(access: *const ElementAccess) -> UseInfo {
    if ElementAccess::tag(access) != 0 { UseInfo::any_tagged() } else { UseInfo::word() }
}

pub unsafe fn replace_effect_control_uses(node: *mut Node, effect: *mut Node, control: *mut Node) {
    let range = Node::use_edges(node);
    let mut begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let mut edge = begin.deref();
        if NodeProperties::is_control_edge(edge) {
            Edge::update_to(&raw mut edge, control);
        } else if NodeProperties::is_effect_edge(edge) {
            Edge::update_to(&raw mut edge, effect);
            // DCHECK(NodeProperties::is_value_edge(edge) || NodeProperties::is_context_edge(edge));
        }
        UseEdgesIterator::inc(&raw mut begin);
    }
}

pub unsafe fn can_overflow_signed32(
    op: *const Operator,
    mut left: Type,
    mut right: Type,
    type_cache: *const TypeCache,
    type_zone: *mut Zone,
) -> bool {
    // We assume the inputs are checked Signed32 (or known statically to be
    // Signed32). Technically, the inputs could also be minus zero, which we treat
    // as 0 for the purpose of this function.
    if Type::maybe(&raw const left, Type::minus_zero()) {
        left = Type::union_(left, (*type_cache).singleton_zero, type_zone);
    }
    if Type::maybe(&raw const right, Type::minus_zero()) {
        right = Type::union_(right, (*type_cache).singleton_zero, type_zone);
    }
    left = Type::intersect(left, Type::signed32(), type_zone);
    right = Type::intersect(right, Type::signed32(), type_zone);
    if left.is_none() || right.is_none() {
        return false;
    }
    match IrOpcodeValue::try_from_raw(Operator::opcode(op) as u32) {
        Some(IrOpcodeValue::SpeculativeSmallIntegerAdd) => {
            Type::max(&raw const left) + Type::max(&raw const right) > MAX_INT as f64
                || Type::min(&raw const left) + Type::min(&raw const right) < MIN_INT as f64
        }
        Some(IrOpcodeValue::SpeculativeSmallIntegerSubtract) => {
            Type::max(&raw const left) - Type::min(&raw const right) > MAX_INT as f64
                || Type::min(&raw const left) - Type::max(&raw const right) < MIN_INT as f64
        }
        _ => unreachable!(),
    }
}

pub unsafe fn is_some_positive_ordered_number(type_: Type) -> bool {
    Type::is(&raw const type_, Type::ordered_number()) && (type_.is_none() || Type::min(&raw const type_) > 0.0)
}

#[inline]
pub unsafe fn is_large_bigint(type_: Type) -> bool {
    Type::is(&raw const type_, Type::bigint())
        && !Type::is(&raw const type_, Type::signed_bigint64())
        && !Type::is(&raw const type_, Type::unsigned_bigint64())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONGraphWriterWithVerifierTypes {
    pub base: JSONGraphWriter,
    pub verifier: *mut SimplifiedLoweringVerifier,
}

impl JSONGraphWriterWithVerifierTypes {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        os: *mut ostream,
        graph: *const TFGraph,
        positions: *const SourcePositionTable,
        origins: *const NodeOriginTable,
        verifier: *mut SimplifiedLoweringVerifier,
    ) {
        JSONGraphWriter::construct(this as *mut JSONGraphWriter, os, graph, positions, origins);
        (*this).base.vptr = rt::table!(JSON_GRAPH_WRITER_WITH_VERIFIER_TYPES_VTABLE);
        (*this).verifier = verifier;
    }

    #[inline]
    pub unsafe fn get_type(this: *mut Self, node: *mut Node) -> optional<Type> {
        SimplifiedLoweringVerifier::get_type((*this).verifier, node)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONGraphWriterWithVerifierTypesVtable {
    pub get_type: unsafe fn(*mut JSONGraphWriterWithVerifierTypes, *mut Node) -> optional<Type>,
}

pub static JSON_GRAPH_WRITER_WITH_VERIFIER_TYPES_VTABLE: rt::Const<(
    rt::VTable<JSONGraphWriterWithVerifierTypesVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSONGraphWriterWithVerifierTypesVtable { get_type: JSONGraphWriterWithVerifierTypes::get_type },
},));

pub unsafe fn is_load_float16_array_element(node: *mut Node) -> bool {
    let opcode = Operator::opcode(Node::op(node));
    (opcode as i32 == IrOpcodeValue::LoadTypedElement as i32
        || opcode as i32 == IrOpcodeValue::LoadDataViewElement as i32)
        && external_array_type_of(Node::op(node)) == EXTERNAL_FLOAT16_ARRAY
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationSelector {
    pub jsgraph: *mut JSGraph,
    pub broker: *mut JSHeapBroker,
    /// Temporary zone.
    pub zone: *mut Zone,
    /// Map from node to its uses that might need to be revisited.
    pub might_need_revisit: ZoneMap<*mut Node, NodeVector, less<*mut Node>>,
    /// number of nodes in the graph
    pub count: usize,
    /// node id -> usage information
    pub info: ZoneVector<RepresentationSelectorNodeInfo>,
    /// replacements to be done after lowering
    pub replacements: NodeVector,
    /// for inserting representation changes
    pub changer: *mut RepresentationChanger,
    /// Queue for revisiting nodes.
    pub revisit_queue: ZoneQueue<*mut Node>,
    /// Order in which to traverse the nodes.
    pub traversal_nodes: NodeVector,
    /// TODO(danno): RepresentationSelector shouldn't know anything about the
    /// source positions table, but must for now since there currently is no other
    /// way to pass down source position information to nodes created during
    /// lowering. Once this phase becomes a vanilla reducer, it should get source
    /// position information via the SourcePositionWrapper like all other reducers.
    pub source_positions: *mut SourcePositionTable,
    pub node_origins: *mut NodeOriginTable,
    pub type_cache: *const TypeCache,
    /// helper for the feedback typer
    pub op_typer: OperationTyper,
    pub singleton_true: Type,
    pub singleton_false: Type,
    pub tick_counter: *mut TickCounter,
    pub linkage: *mut Linkage,
    pub observe_node_manager: *mut ObserveNodeManager,
    /// Used to verify output graph.
    pub verifier: *mut SimplifiedLoweringVerifier,
}

impl RepresentationSelector {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneQueue::destroy::<64, 64>(&raw mut (*this).revisit_queue);
        ZoneMap::destroy(&raw mut (*this).might_need_revisit);
    }
}

/// Information for each node tracked during the fixpoint.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationSelectorNodeInfo {
    pub state: NodeInfoState,
    /// Output representation.
    pub representation: MachineRepresentation,
    /// Information about uses.
    pub truncation: Truncation,
    pub weakened: bool,
    pub restriction_type: Type,
    pub feedback_type: Type,
}

/// Fields are ordered to avoid mixing byte and word size fields to minimize
/// padding.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NodeInfoState {
    Unvisited,
    Pushed,
    Visited,
    Queued,
}

impl RepresentationSelectorNodeInfo {
    /// Adds new use to the node. Returns true if something has changed
    /// and the node has to be requeued.
    #[inline]
    pub unsafe fn add_use(this: *mut Self, info: UseInfo) -> bool {
        let old_truncation = (*this).truncation;
        (*this).truncation = Truncation::generalize((*this).truncation, UseInfo::truncation(&raw const info));
        (*this).truncation.ne(old_truncation)
    }

    #[inline]
    pub unsafe fn set_queued(this: *mut Self) { (*this).state = NodeInfoState::Queued; }

    #[inline]
    pub unsafe fn set_visited(this: *mut Self) { (*this).state = NodeInfoState::Visited; }

    #[inline]
    pub unsafe fn set_pushed(this: *mut Self) { (*this).state = NodeInfoState::Pushed; }

    #[inline]
    pub unsafe fn reset_state(this: *mut Self) { (*this).state = NodeInfoState::Unvisited; }

    #[inline]
    pub unsafe fn visited(this: *const Self) -> bool { matches!((*this).state, NodeInfoState::Visited) }

    #[inline]
    pub unsafe fn queued(this: *const Self) -> bool { matches!((*this).state, NodeInfoState::Queued) }

    #[inline]
    pub unsafe fn pushed(this: *const Self) -> bool { matches!((*this).state, NodeInfoState::Pushed) }

    #[inline]
    pub unsafe fn unvisited(this: *const Self) -> bool { matches!((*this).state, NodeInfoState::Unvisited) }

    #[inline]
    pub unsafe fn truncation(this: *const Self) -> Truncation { (*this).truncation }

    #[inline]
    pub unsafe fn set_output(this: *mut Self, output: MachineRepresentation) { (*this).representation = output; }

    #[inline]
    pub unsafe fn representation(this: *const Self) -> MachineRepresentation { (*this).representation }

    /// Helpers for feedback typing.
    #[inline]
    pub unsafe fn set_feedback_type(this: *mut Self, type_: Type) { (*this).feedback_type = type_; }

    #[inline]
    pub unsafe fn feedback_type(this: *const Self) -> Type { (*this).feedback_type }

    #[inline]
    pub unsafe fn set_weakened(this: *mut Self) { (*this).weakened = true; }

    #[inline]
    pub unsafe fn weakened(this: *const Self) -> bool { (*this).weakened }

    #[inline]
    pub unsafe fn set_restriction_type(this: *mut Self, type_: Type) { (*this).restriction_type = type_; }

    #[inline]
    pub unsafe fn restriction_type(this: *const Self) -> Type { (*this).restriction_type }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationSelectorNodeState {
    pub node: *mut Node,
    pub input_index: i32,
}

impl RepresentationSelectorNodeInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            state: NodeInfoState::Unvisited,
            representation: MachineRepresentation::None,
            truncation: Truncation::none(),
            weakened: false,
            restriction_type: Type::any(),
            feedback_type: Type::new(),
        }
    }
}

impl RepresentationSelector {
    #[inline]
    pub unsafe fn construct(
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
        (*this).jsgraph = jsgraph;
        (*this).broker = broker;
        (*this).zone = zone;
        ZoneMap::construct(&raw mut (*this).might_need_revisit, zone);
        (*this).count = TFGraph::node_count(MachineGraph::graph(jsgraph as *const MachineGraph));
        (*this).info = ZoneVector::with_size((*this).count, zone);
        (*this).replacements = NodeVector::new(zone);
        (*this).changer = changer;
        (*this).revisit_queue = ZoneQueue::new(zone);
        (*this).traversal_nodes = NodeVector::new(zone);
        (*this).source_positions = source_positions;
        (*this).node_origins = node_origins;
        (*this).type_cache = TypeCache::get();
        OperationTyper::construct(&raw mut (*this).op_typer, broker, Self::graph_zone(this));
        (*this).singleton_true = Type::new();
        (*this).singleton_false = Type::new();
        (*this).tick_counter = tick_counter;
        (*this).linkage = linkage;
        (*this).observe_node_manager = observe_node_manager;
        (*this).verifier = verifier;
        (*this).singleton_true = Type::constant_js_heap_broker_object_ref(
            broker,
            JSHeapBroker::true_value(broker).base,
            Self::graph_zone(this),
        );
        (*this).singleton_false = Type::constant_js_heap_broker_object_ref(
            broker,
            JSHeapBroker::false_value(broker).base,
            Self::graph_zone(this),
        );
    }

    #[inline]
    pub unsafe fn verification_enabled(this: *const Self) -> bool { !(*this).verifier.is_null() }

    #[inline]
    pub unsafe fn reset_node_info_state(this: *mut Self) {
        // Clean up for the next phase.
        for info in rt::each(ZoneVector::begin_mut(&raw mut (*this).info), ZoneVector::end_mut(&raw mut (*this).info)) {
            RepresentationSelectorNodeInfo::reset_state(info);
        }
    }

    #[inline]
    pub unsafe fn type_of(this: *mut Self, node: *mut Node) -> Type {
        let type_ = RepresentationSelectorNodeInfo::feedback_type(Self::get_info(this, node));
        if type_.is_invalid() { NodeProperties::get_type(node) } else { type_ }
    }

    #[inline]
    pub unsafe fn feedback_type_of(this: *mut Self, node: *mut Node) -> Type {
        let type_ = RepresentationSelectorNodeInfo::feedback_type(Self::get_info(this, node));
        if type_.is_invalid() { Type::none() } else { type_ }
    }

    #[inline]
    pub unsafe fn type_phi(this: *mut Self, node: *mut Node) -> Type {
        let arity = Operator::value_input_count(Node::op(node));
        let mut type_ = Self::feedback_type_of(this, Node::input_at(node, 0));
        for i in 1..arity {
            type_ = OperationTyper::merge(
                &raw mut (*this).op_typer,
                type_,
                Self::feedback_type_of(this, Node::input_at(node, i)),
            );
        }
        type_
    }

    #[inline]
    pub unsafe fn type_select(this: *mut Self, node: *mut Node) -> Type {
        OperationTyper::merge(
            &raw mut (*this).op_typer,
            Self::feedback_type_of(this, Node::input_at(node, 1)),
            Self::feedback_type_of(this, Node::input_at(node, 2)),
        )
    }

    #[inline]
    pub unsafe fn update_feedback_type(this: *mut Self, node: *mut Node) -> bool {
        if Operator::value_output_count(Node::op(node)) == 0 {
            return false;
        }
        // DCHECK(NodeProperties::GetType(node).Is(Type::machine()));
        if (IrOpcode::is_machine_opcode(Node::opcode(node)) || IrOpcode::is_machine_constant_opcode(Node::opcode(node)))
            && !matches!(Node::opcode(node), IrOpcodeValue::LoadFramePointer)
        {}
        // For any non-phi node just wait until we get all inputs typed. We only
        // allow untyped inputs for phi nodes because phis are the only places
        // where cycles need to be broken.
        if !matches!(Node::opcode(node), IrOpcodeValue::Phi) {
            for i in 0..Operator::value_input_count(Node::op(node)) {
                if RepresentationSelectorNodeInfo::feedback_type(Self::get_info(this, Node::input_at(node, i)))
                    .is_invalid()
                {
                    return false;
                }
            }
        }
        let info = Self::get_info(this, node);
        let type_ = RepresentationSelectorNodeInfo::feedback_type(info);
        // We preload these values here to avoid increasing the binary size too
        // much, which happens if we inline the calls into the macros below.
        let mut input0_type = Type::new();
        if Node::input_count(node) > 0 {
            input0_type = Self::feedback_type_of(this, Node::input_at(node, 0));
        }
        let mut input1_type = Type::new();
        if Node::input_count(node) > 1 {
            input1_type = Self::feedback_type_of(this, Node::input_at(node, 1));
        }
        let mut new_type: Type;
        match Node::opcode(node) {
            IrOpcodeValue::NumberAdd => {
                new_type = OperationTyper::number_add(&raw mut (*this).op_typer, input0_type, input1_type);
            }
            IrOpcodeValue::NumberSubtract => {
                new_type = OperationTyper::number_subtract(&raw mut (*this).op_typer, input0_type, input1_type);
            }
            IrOpcodeValue::NumberMultiply => {
                new_type = OperationTyper::number_multiply(&raw mut (*this).op_typer, input0_type, input1_type);
            }
            IrOpcodeValue::NumberDivide => {
                new_type = OperationTyper::number_divide(&raw mut (*this).op_typer, input0_type, input1_type);
            }
            IrOpcodeValue::NumberModulus => {
                new_type = OperationTyper::number_modulus(&raw mut (*this).op_typer, input0_type, input1_type);
            }
            IrOpcodeValue::NumberBitwiseOr => {
                new_type = OperationTyper::number_bitwise_or(&raw mut (*this).op_typer, input0_type, input1_type);
            }
            IrOpcodeValue::NumberBitwiseXor => {
                new_type = OperationTyper::number_bitwise_xor(&raw mut (*this).op_typer, input0_type, input1_type);
            }
            IrOpcodeValue::NumberBitwiseAnd => {
                new_type = OperationTyper::number_bitwise_and(&raw mut (*this).op_typer, input0_type, input1_type);
            }
            IrOpcodeValue::NumberShiftLeft => {
                new_type = OperationTyper::number_shift_left(&raw mut (*this).op_typer, input0_type, input1_type);
            }
            IrOpcodeValue::NumberShiftRight => {
                new_type = OperationTyper::number_shift_right(&raw mut (*this).op_typer, input0_type, input1_type);
            }
            IrOpcodeValue::NumberShiftRightLogical => {
                new_type =
                    OperationTyper::number_shift_right_logical(&raw mut (*this).op_typer, input0_type, input1_type);
            }
            IrOpcodeValue::NumberAtan2 => {
                new_type = OperationTyper::number_atan2(&raw mut (*this).op_typer, input0_type, input1_type);
            }
            IrOpcodeValue::NumberImul => {
                new_type = OperationTyper::number_imul(&raw mut (*this).op_typer, input0_type, input1_type);
            }
            IrOpcodeValue::NumberMax => {
                new_type = OperationTyper::number_max(&raw mut (*this).op_typer, input0_type, input1_type);
            }
            IrOpcodeValue::NumberMin => {
                new_type = OperationTyper::number_min(&raw mut (*this).op_typer, input0_type, input1_type);
            }
            IrOpcodeValue::NumberPow => {
                new_type = OperationTyper::number_pow(&raw mut (*this).op_typer, input0_type, input1_type);
            }
            IrOpcodeValue::SameValue => {
                new_type = OperationTyper::same_value(&raw mut (*this).op_typer, input0_type, input1_type);
            }
            IrOpcodeValue::SpeculativeNumberAdd => {
                new_type = Type::intersect(
                    OperationTyper::speculative_number_add(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeNumberSubtract => {
                new_type = Type::intersect(
                    OperationTyper::speculative_number_subtract(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeNumberMultiply => {
                new_type = Type::intersect(
                    OperationTyper::speculative_number_multiply(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeNumberPow => {
                new_type = Type::intersect(
                    OperationTyper::speculative_number_pow(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeNumberDivide => {
                new_type = Type::intersect(
                    OperationTyper::speculative_number_divide(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeNumberModulus => {
                new_type = Type::intersect(
                    OperationTyper::speculative_number_modulus(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeNumberBitwiseAnd => {
                new_type = Type::intersect(
                    OperationTyper::speculative_number_bitwise_and(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeNumberBitwiseOr => {
                new_type = Type::intersect(
                    OperationTyper::speculative_number_bitwise_or(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeNumberBitwiseXor => {
                new_type = Type::intersect(
                    OperationTyper::speculative_number_bitwise_xor(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeNumberShiftLeft => {
                new_type = Type::intersect(
                    OperationTyper::speculative_number_shift_left(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeNumberShiftRight => {
                new_type = Type::intersect(
                    OperationTyper::speculative_number_shift_right(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeNumberShiftRightLogical => {
                new_type = Type::intersect(
                    OperationTyper::speculative_number_shift_right_logical(
                        &raw mut (*this).op_typer,
                        input0_type,
                        input1_type,
                    ),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd => {
                new_type = Type::intersect(
                    OperationTyper::speculative_additive_safe_integer_add(
                        &raw mut (*this).op_typer,
                        input0_type,
                        input1_type,
                    ),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract => {
                new_type = Type::intersect(
                    OperationTyper::speculative_additive_safe_integer_subtract(
                        &raw mut (*this).op_typer,
                        input0_type,
                        input1_type,
                    ),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeSmallIntegerAdd => {
                new_type = Type::intersect(
                    OperationTyper::speculative_small_integer_add(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeSmallIntegerSubtract => {
                new_type = Type::intersect(
                    OperationTyper::speculative_small_integer_subtract(
                        &raw mut (*this).op_typer,
                        input0_type,
                        input1_type,
                    ),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeBigIntAdd => {
                new_type = Type::intersect(
                    OperationTyper::speculative_bigint_add(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeBigIntSubtract => {
                new_type = Type::intersect(
                    OperationTyper::speculative_bigint_subtract(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeBigIntMultiply => {
                new_type = Type::intersect(
                    OperationTyper::speculative_bigint_multiply(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeBigIntDivide => {
                new_type = Type::intersect(
                    OperationTyper::speculative_bigint_divide(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeBigIntModulus => {
                new_type = Type::intersect(
                    OperationTyper::speculative_bigint_modulus(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeBigIntBitwiseAnd => {
                new_type = Type::intersect(
                    OperationTyper::speculative_bigint_bitwise_and(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeBigIntBitwiseOr => {
                new_type = Type::intersect(
                    OperationTyper::speculative_bigint_bitwise_or(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeBigIntBitwiseXor => {
                new_type = Type::intersect(
                    OperationTyper::speculative_bigint_bitwise_xor(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeBigIntShiftLeft => {
                new_type = Type::intersect(
                    OperationTyper::speculative_bigint_shift_left(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::SpeculativeBigIntShiftRight => {
                new_type = Type::intersect(
                    OperationTyper::speculative_bigint_shift_right(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::NumberAbs => {
                new_type = OperationTyper::number_abs(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberAcos => {
                new_type = OperationTyper::number_acos(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberAcosh => {
                new_type = OperationTyper::number_acosh(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberAsin => {
                new_type = OperationTyper::number_asin(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberAsinh => {
                new_type = OperationTyper::number_asinh(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberAtan => {
                new_type = OperationTyper::number_atan(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberAtanh => {
                new_type = OperationTyper::number_atanh(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberCbrt => {
                new_type = OperationTyper::number_cbrt(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberCeil => {
                new_type = OperationTyper::number_ceil(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberClz32 => {
                new_type = OperationTyper::number_clz32(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberCos => {
                new_type = OperationTyper::number_cos(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberCosh => {
                new_type = OperationTyper::number_cosh(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberExp => {
                new_type = OperationTyper::number_exp(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberExpm1 => {
                new_type = OperationTyper::number_expm1(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberFloor => {
                new_type = OperationTyper::number_floor(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberFround => {
                new_type = OperationTyper::number_fround(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberLog => {
                new_type = OperationTyper::number_log(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberLog1p => {
                new_type = OperationTyper::number_log1p(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberLog2 => {
                new_type = OperationTyper::number_log2(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberLog10 => {
                new_type = OperationTyper::number_log10(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberRound => {
                new_type = OperationTyper::number_round(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberSign => {
                new_type = OperationTyper::number_sign(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberSin => {
                new_type = OperationTyper::number_sin(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberSinh => {
                new_type = OperationTyper::number_sinh(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberSqrt => {
                new_type = OperationTyper::number_sqrt(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberTan => {
                new_type = OperationTyper::number_tan(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberTanh => {
                new_type = OperationTyper::number_tanh(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberTrunc => {
                new_type = OperationTyper::number_trunc(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberToBoolean => {
                new_type = OperationTyper::number_to_boolean(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberToInt32 => {
                new_type = OperationTyper::number_to_int32(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberToString => {
                new_type = OperationTyper::number_to_string(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberToUint32 => {
                new_type = OperationTyper::number_to_uint32(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberToUint8Clamped => {
                new_type = OperationTyper::number_to_uint8_clamped(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::Integral32OrMinusZeroToBigInt => {
                new_type = OperationTyper::integral32_or_minus_zero_to_bigint(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::NumberSilenceNaN => {
                new_type = OperationTyper::number_silence_nan(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::SpeculativeToNumber => {
                new_type = Type::intersect(
                    OperationTyper::speculative_to_number(&raw mut (*this).op_typer, input0_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::ConvertReceiver => {
                new_type = OperationTyper::convert_receiver(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::PlainPrimitiveToNumber => {
                new_type = OperationTyper::to_number(&raw mut (*this).op_typer, input0_type);
            }
            IrOpcodeValue::CheckBounds => {
                new_type = Type::intersect(
                    OperationTyper::check_bounds(&raw mut (*this).op_typer, input0_type, input1_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::CheckFloat64Hole => {
                new_type = Type::intersect(
                    OperationTyper::check_float64_hole(&raw mut (*this).op_typer, input0_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::CheckNumber => {
                new_type = Type::intersect(
                    OperationTyper::check_number(&raw mut (*this).op_typer, input0_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::CheckNumberOrUndefined => {
                new_type = Type::intersect(
                    OperationTyper::check_number_or_undefined(&raw mut (*this).op_typer, input0_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::CheckNumberFitsInt32 => {
                new_type = Type::intersect(
                    OperationTyper::check_number_fits_int32(&raw mut (*this).op_typer, input0_type),
                    RepresentationSelectorNodeInfo::restriction_type(info),
                    Self::graph_zone(this),
                );
            }
            IrOpcodeValue::Phi => {
                new_type = Self::type_phi(this, node);
                if !type_.is_invalid() {
                    new_type = Self::weaken(this, node, type_, new_type);
                }
            }
            IrOpcodeValue::ConvertTaggedHoleToUndefined => {
                new_type = OperationTyper::convert_tagged_hole_to_undefined(
                    &raw mut (*this).op_typer,
                    Self::feedback_type_of(this, Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::TypeGuard => {
                new_type = OperationTyper::type_type_guard(
                    &raw mut (*this).op_typer,
                    Node::op(node),
                    Self::feedback_type_of(this, Node::input_at(node, 0)),
                );
            }
            IrOpcodeValue::Select => {
                let p = select_parameters_of(Node::op(node));
                if matches!((*p).semantics(), BranchSemantics::Machine) {
                    if type_.is_invalid() {
                        RepresentationSelectorNodeInfo::set_feedback_type(
                            Self::get_info(this, node),
                            NodeProperties::get_type(node),
                        );
                        return true;
                    }
                    return false;
                }
                new_type = Self::type_select(this, node);
            }
            _ => {
                // Shortcut for operations that we do not handle.
                if type_.is_invalid() {
                    RepresentationSelectorNodeInfo::set_feedback_type(
                        Self::get_info(this, node),
                        NodeProperties::get_type(node),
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
        new_type = Type::intersect(Self::get_upper_bound(this, node), new_type, Self::graph_zone(this));
        if !type_.is_invalid() && Type::is(&raw const new_type, type_) {
            return false;
        }
        RepresentationSelectorNodeInfo::set_feedback_type(Self::get_info(this, node), new_type);
        if FlagValues::TRACE_REPRESENTATION.to_value() {
            Self::print_node_feedback_type(this, node);
        }
        true
    }

    #[inline]
    pub unsafe fn print_node_feedback_type(this: *mut Self, n: *mut Node) {
        rt::object!(os = StdoutStream::construct());
        print_str(
            print_operator(
                print_str(ostream::shl_u32(print_str(os as *mut ostream, c"#".as_ptr()), Node::id(n)), c":".as_ptr()),
                Node::op(n),
            ),
            c"(".as_ptr(),
        );
        let mut j: i32 = 0;
        let range = Node::inputs(n);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let is = j > 0;
            j = j.wrapping_add(1);
            if is {
                print_str(os as *mut ostream, c", ".as_ptr());
            }
            print_str(
                print_str(ostream::shl_u32(print_str(os as *mut ostream, c"#".as_ptr()), Node::id(i)), c":".as_ptr()),
                Operator::mnemonic(Node::op(i)),
            );
            InputsConstIterator::inc(&raw mut begin);
        }
        print_str(os as *mut ostream, c")".as_ptr());
        if NodeProperties::is_typed(n) {
            let static_type = NodeProperties::get_type(n);
            print_type(print_str(os as *mut ostream, c"  [Static type: ".as_ptr()), static_type);
            let feedback_type = RepresentationSelectorNodeInfo::feedback_type(Self::get_info(this, n));
            if !feedback_type.is_invalid() && feedback_type.ne(static_type) {
                print_type(print_str(os as *mut ostream, c", Feedback type: ".as_ptr()), feedback_type);
            }
            print_str(os as *mut ostream, c"]".as_ptr());
        }
        ostream::shl(os as *mut ostream, Some(endl));
    }

    #[inline]
    pub unsafe fn weaken(this: *mut Self, node: *mut Node, previous_type: Type, current_type: Type) -> Type {
        // If the types have nothing to do with integers, return the types.
        let integer = (*(*this).type_cache).integer;
        if !Type::maybe(&raw const previous_type, integer) {
            return current_type;
        }
        rt::dcheck!(Type::maybe(&raw const current_type, integer));
        let current_integer = Type::intersect(current_type, integer, Self::graph_zone(this));
        rt::dcheck!(!current_integer.is_none());
        let previous_integer = Type::intersect(previous_type, integer, Self::graph_zone(this));
        rt::dcheck!(!previous_integer.is_none());
        // Once we start weakening a node, we should always weaken.
        if !RepresentationSelectorNodeInfo::weakened(Self::get_info(this, node)) {
            // Only weaken if there is range involved; we should converge quickly
            // for all other types (the exception is a union of many constants,
            // but we currently do not increase the number of constants in unions).
            let previous = Type::get_range(&raw const previous_integer);
            let current = Type::get_range(&raw const current_integer);
            if current.is_invalid() || previous.is_invalid() {
                return current_type;
            }
            // Range is involved => we are weakening.
            RepresentationSelectorNodeInfo::set_weakened(Self::get_info(this, node));
        }
        Type::union_(
            current_type,
            OperationTyper::weaken_range(&raw mut (*this).op_typer, previous_integer, current_integer),
            Self::graph_zone(this),
        )
    }

    /// Generates a pre-order traversal of the nodes, starting with End.
    #[inline]
    pub unsafe fn generate_traversal(this: *mut Self) {
        // Reset previous state.
        Self::reset_node_info_state(this);
        NodeVector::clear(&raw mut (*this).traversal_nodes);
        (*this).count = TFGraph::node_count(Self::graph(this));
        ZoneVector::resize(&raw mut (*this).info, (*this).count);
        rt::scoped!(
            ZoneStack<RepresentationSelectorNodeState>,
            stack = ZoneStack::<RepresentationSelectorNodeState>::new((*this).zone)
        );
        stack::<RepresentationSelectorNodeState, ZoneDeque<RepresentationSelectorNodeState>>::push::<32>(
            &raw mut stack.base,
            &mut RepresentationSelectorNodeState { node: TFGraph::end(Self::graph(this)), input_index: 0 },
        );
        RepresentationSelectorNodeInfo::set_pushed(Self::get_info(this, TFGraph::end(Self::graph(this))));
        while !stack::<RepresentationSelectorNodeState, ZoneDeque<RepresentationSelectorNodeState>>::empty(
            &raw const stack.base,
        ) {
            let current = stack::top_mut_2::<32>(&raw mut stack.base);
            let node = (*current).node;
            // If there is an unvisited input, push it and continue with that node.
            let mut pushed_unvisited = false;
            while (*current).input_index < Node::input_count(node) {
                let input = Node::input_at(node, (*current).input_index);
                let input_info = Self::get_info(this, input);
                (*current).input_index = (*current).input_index.wrapping_add(1);
                if RepresentationSelectorNodeInfo::unvisited(input_info) {
                    RepresentationSelectorNodeInfo::set_pushed(input_info);
                    stack::<RepresentationSelectorNodeState, ZoneDeque<RepresentationSelectorNodeState>>::push::<32>(
                        &raw mut stack.base,
                        &mut RepresentationSelectorNodeState { node: input, input_index: 0 },
                    );
                    pushed_unvisited = true;
                    break;
                } else if RepresentationSelectorNodeInfo::pushed(input_info) {
                    // Optimization for the Retype phase.
                    // If we had already pushed (and not visited) an input, it means that
                    // the current node will be visited in the Retype phase before one of
                    // its inputs. If this happens, the current node might need to be
                    // revisited.
                    Self::mark_as_possible_revisit(this, node, input);
                }
            }
            if pushed_unvisited {
                continue;
            }
            stack::<RepresentationSelectorNodeState, ZoneDeque<RepresentationSelectorNodeState>>::pop::<32>(
                &raw mut stack.base,
            );
            let info = Self::get_info(this, node);
            RepresentationSelectorNodeInfo::set_visited(info);
            // Generate the traversal
            NodeVector::push_back_copy(&raw mut (*this).traversal_nodes, &raw const node);
        }
    }

    #[inline]
    pub unsafe fn push_node_to_revisit_if_visited(this: *mut Self, node: *mut Node) {
        let info = Self::get_info(this, node);
        if RepresentationSelectorNodeInfo::visited(info) {
            trace!(c" QUEUEING #%d: %s\n".as_ptr(), Node::id(node), Operator::mnemonic(Node::op(node)));
            RepresentationSelectorNodeInfo::set_queued(info);
            queue::<*mut Node, NodeDeque>::push_copy(&raw mut (*this).revisit_queue.base, &raw const node);
        }
    }

    /// Tries to update the feedback type of the node, as well as setting its
    /// machine representation (in visit_node). Returns true iff updating the
    /// feedback type is successful.
    #[inline]
    pub unsafe fn retype_node(this: *mut Self, node: *mut Node) -> bool {
        let info = Self::get_info(this, node);
        RepresentationSelectorNodeInfo::set_visited(info);
        let updated = Self::update_feedback_type(this, node);
        trace!(c" visit #%d: %s\n".as_ptr(), Node::id(node), Operator::mnemonic(Node::op(node)));
        Self::visit_node_retype(this, node, RepresentationSelectorNodeInfo::truncation(info), ptr::null_mut());
        if FlagValues::TRACE_REPRESENTATION.to_value() {
            printf(
                c"  ==> output %s\n".as_ptr(),
                rt::va!(machine_repr_to_string(RepresentationSelectorNodeInfo::representation(info))),
            );
        }
        updated
    }

    /// Visits the node and marks it as visited. Inside of visit_node, we might
    /// change the truncation of one of our inputs (see enqueue_input<PROPAGATE> for
    /// this). If we change the truncation of an already visited node, we will add
    /// it to the revisit queue.
    #[inline]
    pub unsafe fn propagate_truncation(this: *mut Self, node: *mut Node) {
        let info = Self::get_info(this, node);
        RepresentationSelectorNodeInfo::set_visited(info);
        if FlagValues::TRACE_REPRESENTATION.to_value() {
            printf(
                c" visit #%d: %s (trunc: %s)\n".as_ptr(),
                rt::va!(
                    Node::id(node),
                    Operator::mnemonic(Node::op(node)),
                    Truncation::description(&RepresentationSelectorNodeInfo::truncation(info))
                ),
            );
        }
        Self::visit_node_propagate(this, node, RepresentationSelectorNodeInfo::truncation(info), ptr::null_mut());
    }

    /// Backward propagation of truncations to a fixpoint.
    #[inline]
    pub unsafe fn run_propagate_phase(this: *mut Self) {
        trace!(c"--{Propagate phase}--\n".as_ptr());
        Self::reset_node_info_state(this);
        // DCHECK(revisit_queue.empty());
        // Process nodes in reverse post order, with End as the root.
        let range = reversed::<_, *mut *mut Node, _>(&raw mut (*this).traversal_nodes);
        let mut begin = range.begin();
        let end = range.end();
        while ne_2(begin, end) {
            let node = *begin.deref();
            Self::propagate_truncation(this, node);
            while !queue::<*mut Node, NodeDeque>::empty(&raw const (*this).revisit_queue.base) {
                let revisited_node = *queue::<*mut Node, NodeDeque>::front(&raw mut (*this).revisit_queue.base);
                queue::<*mut Node, NodeDeque>::pop::<64>(&raw mut (*this).revisit_queue.base);
                Self::propagate_truncation(this, revisited_node);
            }
            reverse_iterator::<*mut *mut Node>::inc_2(&raw mut begin);
        }
    }

    /// Forward propagation of types from type feedback to a fixpoint.
    #[inline]
    pub unsafe fn run_retype_phase(this: *mut Self) {
        trace!(c"--{Retype phase}--\n".as_ptr());
        Self::reset_node_info_state(this);
        // DCHECK(revisit_queue.empty());
        let mut it = NodeVector::cbegin(&raw const (*this).traversal_nodes);
        while it != NodeVector::cend(&raw const (*this).traversal_nodes) {
            'next: {
                let node = *it;
                if !Self::retype_node(this, node) {
                    break 'next;
                }
                let revisit_it =
                    MapNodeVector_2::find_mut_ptr(&raw mut (*this).might_need_revisit.base, &raw const node);
                if eq(revisit_it, MapNodeVector_2::end_mut(&raw mut (*this).might_need_revisit.base)) {
                    break 'next;
                }
                let range = &raw mut (*MapIteratorNodeVector_2::arrow(&raw const revisit_it)).second;
                for user in rt::values(NodeVector::begin_mut(range), NodeVector::end_mut(range)) {
                    Self::push_node_to_revisit_if_visited(this, user);
                }
                // Process the revisit queue.
                while !queue::<*mut Node, NodeDeque>::empty(&raw const (*this).revisit_queue.base) {
                    let revisit_node = *queue::<*mut Node, NodeDeque>::front(&raw mut (*this).revisit_queue.base);
                    queue::<*mut Node, NodeDeque>::pop::<64>(&raw mut (*this).revisit_queue.base);
                    if !Self::retype_node(this, revisit_node) {
                        continue;
                    }
                    // Here we need to check all uses since we can't easily know which
                    // nodes will need to be revisited due to having an input which was
                    // a revisited node.
                    let range_2 = Node::uses(revisit_node);
                    let mut begin = range_2.begin();
                    let end = range_2.end();
                    while begin.ne(end) {
                        let user = begin.deref();
                        Self::push_node_to_revisit_if_visited(this, user);
                        UsesConstIterator::inc(&raw mut begin);
                    }
                }
            }
            it = it.add(1);
        }
    }

    /// Lowering and change insertion phase.
    #[inline]
    pub unsafe fn run_lower_phase(this: *mut Self, lowering: *mut SimplifiedLowering) {
        trace!(c"--{Lower phase}--\n".as_ptr());
        let mut it = NodeVector::cbegin(&raw const (*this).traversal_nodes);
        while it != NodeVector::cend(&raw const (*this).traversal_nodes) {
            {
                let node = *it;
                let info = Self::get_info(this, node);
                trace!(c" visit #%d: %s\n".as_ptr(), Node::id(node), Operator::mnemonic(Node::op(node)));
                // Reuse {visit_node()} so the representation rules are in one place.
                let _scope = rt::scoped(SourcePositionTableScope::new(
                    (*this).source_positions,
                    SourcePositionTable::get_source_position((*this).source_positions, node),
                ));
                let _origin_scope =
                    rt::scoped(NodeOriginTableScope::new((*this).node_origins, c"simplified lowering".as_ptr(), node));
                Self::visit_node_lower(this, node, RepresentationSelectorNodeInfo::truncation(info), lowering);
            }
            it = it.add(1);
        }
        // Perform the final replacements.
        let mut i = NodeVector::begin_mut(&raw mut (*this).replacements);
        while i != NodeVector::end_mut(&raw mut (*this).replacements) {
            let node = *i;
            i = i.add(1);
            let replacement = *i;
            Node::replace_uses(node, replacement);
            Node::kill(node);
            // We also need to replace the node in the rest of the vector.
            let mut j = i.add(1);
            while j != NodeVector::end_mut(&raw mut (*this).replacements) {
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
    pub unsafe fn run_verify_phase(this: *mut Self, compilation_info: *mut OptimizedCompilationInfo) {
        rt::dcheck!(!(*this).verifier.is_null());
        trace!(c"--{Verify Phase}--\n".as_ptr());
        // Patch pending type overrides.
        let range = SimplifiedLoweringVerifier::machine_uses_of_constants((*this).verifier);
        let mut begin = UnorderedMapNodeVector::begin(range as *const UnorderedMapNodeVector);
        let end = UnorderedMapNodeVector::end(range as *const UnorderedMapNodeVector);
        while !eq_hash_const_iterator(begin, end) {
            let parts = begin.deref();
            let constant = &raw const (*parts).first;
            let uses = &raw const (*parts).second;
            let typed_constant = Self::insert_type_override_for_verifier(this, &Type::machine(), *constant);
            for use_ in rt::values(NodeVector::begin(uses), NodeVector::end(uses)) {
                let mut i: i32 = 0;
                while i < Node::input_count(use_) {
                    if Node::input_at(use_, i) == *constant {
                        Node::replace_input(use_, i, typed_constant);
                    }
                    i += 1;
                }
            }
            __hash_map_const_iterator::inc(&raw mut begin);
        }
        // Generate a new traversal containing all the new nodes created during
        // lowering.
        Self::generate_traversal(this);
        // Set node types to the refined types computed during retyping.
        for node in rt::values(
            NodeVector::begin_mut(&raw mut (*this).traversal_nodes),
            NodeVector::end_mut(&raw mut (*this).traversal_nodes),
        ) {
            let info = Self::get_info(this, node);
            if !RepresentationSelectorNodeInfo::feedback_type(info).is_invalid() {
                NodeProperties::set_type(node, RepresentationSelectorNodeInfo::feedback_type(info));
            }
        }
        // Print graph.
        if !compilation_info.is_null() && OptimizedCompilationInfo::trace_turbo_json(compilation_info) {
            rt::object!(scope = UnparkedScopeIfNeeded::construct((*this).broker, true));
            rt::object!(json_of = TurboJsonFile::construct(compilation_info, ios_base::APP));
            rt::local!(
                writer = JSONGraphWriter::construct(
                    json_of as *mut ostream,
                    Self::graph(this),
                    (*this).source_positions,
                    (*this).node_origins
                )
            );
            JSONGraphWriter::print_phase(writer, c"V8.TFSimplifiedLowering [after lower]".as_ptr());
        }
        // Verify all nodes.
        for node in rt::values(
            NodeVector::begin_mut(&raw mut (*this).traversal_nodes),
            NodeVector::end_mut(&raw mut (*this).traversal_nodes),
        ) {
            SimplifiedLoweringVerifier::visit_node((*this).verifier, node, &raw mut (*this).op_typer);
        }
        // Print graph.
        if !compilation_info.is_null() && OptimizedCompilationInfo::trace_turbo_json(compilation_info) {
            rt::object!(scope = UnparkedScopeIfNeeded::construct((*this).broker, true));
            rt::object!(json_of = TurboJsonFile::construct(compilation_info, ios_base::APP));
            rt::local!(
                writer = JSONGraphWriterWithVerifierTypes::construct(
                    json_of as *mut ostream,
                    Self::graph(this),
                    (*this).source_positions,
                    (*this).node_origins,
                    (*this).verifier
                )
            );
            JSONGraphWriter::print_phase(
                writer as *mut JSONGraphWriter,
                c"V8.TFSimplifiedLowering [after verify]".as_ptr(),
            );
        }
        // Eliminate all introduced hints.
        let range_2 = SimplifiedLoweringVerifier::inserted_hints((*this).verifier);
        for node in rt::values(NodeVector::begin(range_2), NodeVector::end(range_2)) {
            let input = Node::input_at(node, 0);
            Node::replace_uses(node, input);
            Node::kill(node);
        }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, lowering: *mut SimplifiedLowering) {
        Self::generate_traversal(this);
        Self::run_propagate_phase(this);
        Self::run_retype_phase(this);
        Self::run_lower_phase(this, lowering);
        if Self::verification_enabled(this) {
            Self::run_verify_phase(this, (*lowering).info);
        }
    }

    /// Just assert for Retype and Lower. Propagate specialized below.
    #[inline]
    pub unsafe fn enqueue_input(this: *mut Self, use_node: *mut Node, index: i32) {}

    #[inline]
    pub unsafe fn propagate<const T: u32>() -> bool { T == Phase::PROPAGATE as u32 }

    #[inline]
    pub unsafe fn retype<const T: u32>() -> bool { T == Phase::RETYPE as u32 }

    #[inline]
    pub unsafe fn lower<const T: u32>() -> bool { T == Phase::LOWER as u32 }

    /// Just assert for Retype and Lower. Propagate specialized below.
    #[inline]
    // DCHECK_GE(index, NodeProperties::past_value_index(node));
    // DCHECK_GE(index, NodeProperties::past_context_index(node));
    pub unsafe fn process_remaining_inputs(this: *mut Self, node: *mut Node, index: i32) {}

    #[inline]
    pub unsafe fn visit_return<const T: u32>(this: *mut Self, node: *mut Node)
    where
        Self: ProcessInput<T>,
    {
        let first_effect_index = NodeProperties::first_effect_index(node);
        // Visit integer slot count to pop
        <Self as ProcessInput<T>>::process_input(this, node, 0, UseInfo::truncating_word32());
        // Visit value, context and frame state inputs as tagged.
        for i in 1..first_effect_index {
            <Self as ProcessInput<T>>::process_input(this, node, i, UseInfo::any_tagged());
        }
        // Only enqueue other inputs (effects, control).
    }

    /// Helper for an unused node. If the operation still needs to guarantee valid
    /// inputs, it can propate its input {use}.
    #[inline]
    pub unsafe fn visit_unused<const T: u32>(this: *mut Self, node: *mut Node, use_: UseInfo)
    where
        Self: ProcessInput<T>,
    {
        let first_effect_index = NodeProperties::first_effect_index(node);
        for i in 0..first_effect_index {
            <Self as ProcessInput<T>>::process_input(this, node, i, use_);
        }
        if Self::lower::<T>() {
            trace!(c"disconnecting unused #%d:%s\n".as_ptr(), Node::id(node), Operator::mnemonic(Node::op(node)));
            Self::disconnect_from_effect_and_control(this, node);
            Node::null_all_inputs(node); // Node is now dead.
            Self::defer_replacement(
                this,
                node,
                TFGraph::new_node_2(Self::graph(this), CommonOperatorBuilder::plug(Self::common(this))),
            );
        }
    }

    /// Helper for no-op node.
    #[inline]
    pub unsafe fn visit_noop<const T: u32>(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        restriction_type: Type,
    ) where
        Self: VisitUnused<T> + VisitUnop<T>,
    {
        if truncation.is_unused() {
            <Self as VisitUnused<T>>::visit_unused(this, node, UseInfo::none());
            return;
        }
        let representation = Self::get_output_info_for_phi(this, Self::type_of(this, node), truncation);
        <Self as VisitUnop<T>>::visit_unop(
            this,
            node,
            UseInfo::new(representation, truncation, TypeCheckKind::None, FeedbackSource::new()),
            representation,
            restriction_type,
        );
        if Self::lower::<T>() {
            Self::defer_replacement(this, node, Node::input_at(node, 0));
        }
    }

    /// Helper for binops of the R x L -> O variety.
    #[inline]
    pub unsafe fn visit_binop_use_info<const T: u32>(
        this: *mut Self,
        node: *mut Node,
        left_use: UseInfo,
        right_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    ) where
        Self: ProcessInput<T> + SetOutput<T>,
    {
        // DCHECK_EQ(2, node->op()->value_input_count());
        <Self as ProcessInput<T>>::process_input(this, node, 0, left_use);
        <Self as ProcessInput<T>>::process_input(this, node, 1, right_use);
        <Self as SetOutput<T>>::set_output(this, node, output, restriction_type);
    }

    /// Helper for binops of the I x I -> O variety.
    #[inline]
    pub unsafe fn visit_binop<const T: u32>(
        this: *mut Self,
        node: *mut Node,
        input_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    ) where
        Self: VisitBinop<T>,
    {
        <Self as VisitBinop<T>>::visit_binop(this, node, input_use, input_use, output, restriction_type);
    }

    #[inline]
    pub unsafe fn visit_speculative_int32_binop<const T: u32>(this: *mut Self, node: *mut Node)
    where
        Self: VisitBinop<T>,
    {
        // DCHECK_EQ(2, node->op()->value_input_count());
        if Self::both_inputs_are(this, node, Type::number_or_oddball()) {
            Self::visit_binop::<T>(
                this,
                node,
                UseInfo::truncating_word32(),
                MachineRepresentation::Word32,
                Type::any(),
            );
            return;
        }
        let hint = number_operation_hint_of(Node::op(node));
        Self::visit_binop::<T>(
            this,
            node,
            checked_use_info_as_word32_from_hint(hint, IdentifyZeros::IdentifyZeros, &FeedbackSource::new()),
            MachineRepresentation::Word32,
            Type::any(),
        );
    }

    /// Helper for unops of the I -> O variety.
    #[inline]
    pub unsafe fn visit_unop<const T: u32>(
        this: *mut Self,
        node: *mut Node,
        input_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    ) where
        Self: ProcessInput<T> + SetOutput<T>,
    {
        // DCHECK_EQ(1, node->op()->value_input_count());
        <Self as ProcessInput<T>>::process_input(this, node, 0, input_use);
        <Self as SetOutput<T>>::set_output(this, node, output, restriction_type);
    }

    /// Helper for leaf nodes.
    #[inline]
    pub unsafe fn visit_leaf<const T: u32>(this: *mut Self, node: *mut Node, output: MachineRepresentation)
    where
        Self: SetOutput<T>,
    {
        // DCHECK_EQ(0, node->InputCount());
        <Self as SetOutput<T>>::set_output(this, node, output, Type::any());
    }

    // Helpers for specific types of binops.

    #[inline]
    pub unsafe fn visit_float64_binop<const T: u32>(this: *mut Self, node: *mut Node)
    where
        Self: VisitBinop<T>,
    {
        Self::visit_binop::<T>(
            this,
            node,
            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
            MachineRepresentation::Float64,
            Type::any(),
        );
    }

    #[inline]
    pub unsafe fn visit_int64_binop<const T: u32>(this: *mut Self, node: *mut Node)
    where
        Self: VisitBinop<T>,
    {
        Self::visit_binop::<T>(
            this,
            node,
            UseInfo::word64(IdentifyZeros::DistinguishZeros),
            MachineRepresentation::Word64,
            Type::any(),
        );
    }

    #[inline]
    pub unsafe fn visit_word32_truncating_binop<const T: u32>(this: *mut Self, node: *mut Node)
    where
        Self: VisitBinop<T>,
    {
        Self::visit_binop::<T>(this, node, UseInfo::truncating_word32(), MachineRepresentation::Word32, Type::any());
    }

    /// Helper for handling selects.
    #[inline]
    pub unsafe fn visit_select<const T: u32>(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) where
        Self: ProcessInput<T> + SetOutput<T>,
    {
        // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
        <Self as ProcessInput<T>>::process_input(this, node, 0, UseInfo::bool());
        let output = Self::get_output_info_for_phi(this, Self::type_of(this, node), truncation);
        <Self as SetOutput<T>>::set_output(this, node, output, Type::any());
        if Self::lower::<T>() {
            // Update the select operator.
            let p = *select_parameters_of(Node::op(node));
            if output != p.representation() {
                Self::change_op(
                    this,
                    node,
                    CommonOperatorBuilder::select(
                        SimplifiedLowering::common(lowering),
                        output,
                        p.hint(),
                        BranchSemantics::Unspecified,
                    ),
                );
            }
        }
        // Convert inputs to the output representation of this phi, pass the
        // truncation truncation along.
        let input_use = UseInfo::new(output, truncation, TypeCheckKind::None, FeedbackSource::new());
        <Self as ProcessInput<T>>::process_input(this, node, 1, input_use);
        <Self as ProcessInput<T>>::process_input(this, node, 2, input_use);
    }

    /// Helper for handling phis.
    #[inline]
    pub unsafe fn visit_phi<const T: u32>(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) where
        Self: SetOutput<T> + ProcessInput<T>,
    {
        // If we already have a non-tagged representation set in the Phi node, it
        // does come from subgraphs using machine operators we introduced early in
        // the pipeline. In this case, we just keep the representation.
        let mut output = phi_representation_of(Node::op(node));
        if matches!(output, MachineRepresentation::Tagged) {
            output = Self::get_output_info_for_phi(this, Self::type_of(this, node), truncation);
        }
        // Only set the output representation if not running with type
        // feedback. (Feedback typing will set the representation.)
        <Self as SetOutput<T>>::set_output(this, node, output, Type::any());
        let values = Operator::value_input_count(Node::op(node));
        if Self::lower::<T>() {
            // Update the phi operator.
            if output != phi_representation_of(Node::op(node)) {
                Self::change_op(
                    this,
                    node,
                    CommonOperatorBuilder::phi(SimplifiedLowering::common(lowering), output, values),
                );
            }
        }
        // Convert inputs to the output representation of this phi, pass the
        // truncation along.
        let input_use = UseInfo::new(output, truncation, TypeCheckKind::None, FeedbackSource::new());
        let mut i: i32 = 0;
        while i < Node::input_count(node) {
            <Self as ProcessInput<T>>::process_input(
                this,
                node,
                i,
                if i < values { input_use } else { UseInfo::none() },
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn visit_object_is<const T: u32>(
        this: *mut Self,
        node: *mut Node,
        type_: Type,
        lowering: *mut SimplifiedLowering,
    ) where
        Self: VisitUnop<T>,
    {
        let input_type = Self::type_of(this, Node::input_at(node, 0));
        if Type::is(&raw const input_type, type_) {
            <Self as VisitUnop<T>>::visit_unop(this, node, UseInfo::none(), MachineRepresentation::Bit, Type::any());
            if Self::lower::<T>() {
                Self::defer_replacement(
                    this,
                    node,
                    Self::insert_type_override_for_verifier(
                        this,
                        &Self::true_type(this),
                        MachineGraph::int32_constant(SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph, 1),
                    ),
                );
            }
        } else {
            <Self as VisitUnop<T>>::visit_unop(
                this,
                node,
                UseInfo::any_tagged(),
                MachineRepresentation::Bit,
                Type::any(),
            );
            if Self::lower::<T>() && !Type::maybe(&raw const input_type, type_) {
                Self::defer_replacement(
                    this,
                    node,
                    Self::insert_type_override_for_verifier(
                        this,
                        &Self::false_type(this),
                        MachineGraph::int32_constant(SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph, 0),
                    ),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn visit_check<const T: u32>(
        this: *mut Self,
        node: *mut Node,
        type_: Type,
        lowering: *mut SimplifiedLowering,
    ) where
        Self: VisitUnop<T>,
    {
        if Self::input_is(this, node, type_) {
            <Self as VisitUnop<T>>::visit_unop(
                this,
                node,
                UseInfo::any_tagged(),
                MachineRepresentation::TaggedPointer,
                Type::any(),
            );
            if Self::lower::<T>() {
                Self::defer_replacement(this, node, Node::input_at(node, 0));
            }
        } else {
            <Self as VisitUnop<T>>::visit_unop(
                this,
                node,
                UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                MachineRepresentation::TaggedPointer,
                Type::any(),
            );
        }
    }

    #[inline]
    pub unsafe fn visit_call<const T: u32>(this: *mut Self, node: *mut Node, lowering: *mut SimplifiedLowering)
    where
        Self: ProcessInput<T> + SetOutput<T>,
    {
        let call_descriptor = call_descriptor_of(Node::op(node));
        let params = CallDescriptor::parameter_count(call_descriptor) as i32;
        let value_input_count = Operator::value_input_count(Node::op(node));
        // DCHECK_GT(value_input_count, 0);
        // DCHECK_GE(value_input_count, params);
        // The target of the call.
        <Self as ProcessInput<T>>::process_input(this, node, 0, UseInfo::any());
        // For the parameters (indexes [1, ..., params]), propagate representation
        // information from call descriptor.
        let mut i: i32 = 1;
        while i <= params {
            <Self as ProcessInput<T>>::process_input(
                this,
                node,
                i,
                truncating_use_info_from_representation(
                    CallDescriptor::get_input_type(call_descriptor, i as usize).representation(),
                    &Type::any(),
                ),
            );
            i = i.wrapping_add(1);
        }
        // Rest of the value inputs.
        for i in params.wrapping_add(1)..value_input_count {
            <Self as ProcessInput<T>>::process_input(this, node, i, UseInfo::any_tagged());
        }
        // Effect and Control.
        if CallDescriptor::return_count(call_descriptor) > 0 {
            <Self as SetOutput<T>>::set_output(
                this,
                node,
                CallDescriptor::get_return_type(call_descriptor, 0).representation(),
                Type::any(),
            );
        } else {
            <Self as SetOutput<T>>::set_output(this, node, MachineRepresentation::Tagged, Type::any());
        }
    }

    #[inline]
    pub unsafe fn visit_state_values<const T: u32>(this: *mut Self, node: *mut Node)
    where
        Self: SetOutput<T>,
    {
        // If the state_values' first input is the receiver, it needs to be converted
        // to tagged, such that we don't need to allocate when computing stack
        // traces.
        // TODO(nicohartmann): This is only relevant for lazy frames, but there is
        // currently no easy way to tell if a frame is eager or lazy; fix.
        let mut first_input_is_receiver = false;
        let range = Node::uses(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            if matches!(Node::opcode(use_), IrOpcodeValue::FrameState) {
                let frame_state = FrameState::new(use_);
                match FrameStateInfo::type_(frame_state.frame_state_info()) {
                    FrameStateType::UnoptimizedFunction
                    | FrameStateType::JavaScriptBuiltinContinuation
                    | FrameStateType::JavaScriptBuiltinContinuationWithCatch => {
                        if Node::input_count(use_) > FrameState::FRAME_STATE_PARAMETERS_INPUT
                            && Node::input_at(use_, FrameState::FRAME_STATE_PARAMETERS_INPUT) == node
                        {
                            first_input_is_receiver = true;
                        }
                    }
                    _ => {}
                }
            }
            UsesConstIterator::inc(&raw mut begin);
        }
        if Self::propagate::<T>() {
            let mut i: i32 = 0;
            if first_input_is_receiver {
                i = i.wrapping_add(1);
            }
            while i < Node::input_count(node) {
                if is_large_bigint(Self::type_of(this, Node::input_at(node, i))) {
                    // BigInt64s are rematerialized in deoptimization. The other BigInts
                    // must be rematerialized before deoptimization. By propagating an
                    // any_tagged use, the RepresentationChanger is going to insert the
                    // necessary conversions.
                } else if is_load_float16_array_element(Node::input_at(node, i)) {
                    // Loads from Float16Arrays are raw bits as word16s but have the
                    // Number type, since not all archs have native float16
                    // representation. Rematerialize them as float64s in deoptimization.
                }
                i += 1;
            }
        } else if Self::lower::<T>() {
            let zone = MachineGraph::zone((*this).jsgraph as *const MachineGraph);
            let types = Zone::make(zone, ZoneVector::<MachineType>::with_size(Node::input_count(node) as usize, zone));
            let mut i: i32 = 0;
            if first_input_is_receiver {
                let receiver = Node::input_at(node, 0);
                Self::convert_input(this, node, 0, UseInfo::any_tagged(), Type::invalid());
                *ZoneVector::index_mut(types, i as usize) =
                    Self::deopt_machine_type_of(MachineRepresentation::Tagged, Self::type_of(this, receiver));
                i = i.wrapping_add(1);
            }
            while i < Node::input_count(node) {
                let input = Node::input_at(node, i);
                let mut input_rep = RepresentationSelectorNodeInfo::representation(Self::get_info(this, input));
                if is_large_bigint(Self::type_of(this, input)) {
                    Self::convert_input(this, node, i, UseInfo::any_tagged(), Type::invalid());
                } else if is_load_float16_array_element(input) {
                    Self::convert_input(this, node, i, UseInfo::float64(), Type::invalid());
                    input_rep = MachineRepresentation::Float64;
                }
                *ZoneVector::index_mut(types, i as usize) =
                    Self::deopt_machine_type_of(input_rep, Self::type_of(this, input));
                i += 1;
            }
            let mask = sparse_input_mask_of(Node::op(node));
            Self::change_op(this, node, CommonOperatorBuilder::typed_state_values(Self::common(this), types, mask));
        }
        <Self as SetOutput<T>>::set_output(this, node, MachineRepresentation::Tagged, Type::any());
    }

    #[inline]
    pub unsafe fn visit_frame_state<const T: u32>(this: *mut Self, node: FrameState)
    where
        Self: ProcessInput<T> + SetOutput<T>,
    {
        // DCHECK_EQ(5, node->op()->value_input_count());
        // DCHECK_EQ(1, OperatorProperties::get_frame_state_input_count(node->op()));
        // DCHECK_EQ(FrameState::kFrameStateInputCount, node->InputCount());
        <Self as ProcessInput<T>>::process_input(
            this,
            node.base.base.to_node_ptr(),
            FrameState::FRAME_STATE_PARAMETERS_INPUT,
            UseInfo::any_tagged(),
        );
        <Self as ProcessInput<T>>::process_input(
            this,
            node.base.base.to_node_ptr(),
            FrameState::FRAME_STATE_LOCALS_INPUT,
            UseInfo::any_tagged(),
        );
        // Accumulator is a special flower - we need to remember its type in
        // a singleton typed-state-values node (as if it was a singleton
        // state-values node).
        let mut accumulator = node.stack();
        if Self::propagate::<T>() {
            if !is_large_bigint(Self::type_of(this, accumulator)) {
                is_load_float16_array_element(accumulator);
            }
        } else if Self::lower::<T>() {
            let mut accumulator_rep = RepresentationSelectorNodeInfo::representation(Self::get_info(this, accumulator));
            let accumulator_type = Self::type_of(this, accumulator);
            if is_large_bigint(accumulator_type) {
                Self::convert_input(
                    this,
                    node.base.base.to_node_ptr(),
                    FrameState::FRAME_STATE_STACK_INPUT,
                    UseInfo::any_tagged(),
                    Type::invalid(),
                );
                accumulator = node.stack();
            } else if is_load_float16_array_element(accumulator) {
                Self::convert_input(
                    this,
                    node.base.base.to_node_ptr(),
                    FrameState::FRAME_STATE_STACK_INPUT,
                    UseInfo::float64(),
                    Type::invalid(),
                );
                accumulator = node.stack();
                accumulator_rep = MachineRepresentation::Float64;
            }
            let zone = MachineGraph::zone((*this).jsgraph as *const MachineGraph);
            if accumulator == JSGraph::optimized_out_constant((*this).jsgraph).to_node_ptr() {
                Node::replace_input(
                    node.base.base.arrow(),
                    FrameState::FRAME_STATE_STACK_INPUT,
                    JSGraph::single_dead_typed_state_values((*this).jsgraph).to_node_ptr(),
                );
            } else {
                let types = Zone::make(zone, ZoneVector::<MachineType>::with_size(1, zone));
                *ZoneVector::index_mut(types, 0) = Self::deopt_machine_type_of(accumulator_rep, accumulator_type);
                Node::replace_input(
                    node.base.base.arrow(),
                    FrameState::FRAME_STATE_STACK_INPUT,
                    TFGraph::new_node_with_node(
                        MachineGraph::graph((*this).jsgraph as *const MachineGraph),
                        CommonOperatorBuilder::typed_state_values(Self::common(this), types, SparseInputMask::dense()),
                        node.stack(),
                    ),
                );
            }
        }
        <Self as ProcessInput<T>>::process_input(
            this,
            node.base.base.to_node_ptr(),
            FrameState::FRAME_STATE_CONTEXT_INPUT,
            UseInfo::any_tagged(),
        );
        <Self as ProcessInput<T>>::process_input(
            this,
            node.base.base.to_node_ptr(),
            FrameState::FRAME_STATE_FUNCTION_INPUT,
            UseInfo::any_tagged(),
        );
        <Self as ProcessInput<T>>::process_input(
            this,
            node.base.base.to_node_ptr(),
            FrameState::FRAME_STATE_OUTER_STATE_INPUT,
            UseInfo::any_tagged(),
        );
        <Self as SetOutput<T>>::set_output(
            this,
            node.base.base.to_node_ptr(),
            MachineRepresentation::Tagged,
            Type::any(),
        );
    }

    #[inline]
    pub unsafe fn visit_object_state<const T: u32>(this: *mut Self, node: *mut Node)
    where
        Self: SetOutput<T>,
    {
        if Self::propagate::<T>() {
            let mut i: i32 = 0;
            while i < Node::input_count(node) {
                if !is_large_bigint(Self::type_of(this, Node::input_at(node, i))) {
                    is_load_float16_array_element(Node::input_at(node, i));
                }
                i += 1;
            }
        } else if Self::lower::<T>() {
            let zone = MachineGraph::zone((*this).jsgraph as *const MachineGraph);
            let types = Zone::make(zone, ZoneVector::<MachineType>::with_size(Node::input_count(node) as usize, zone));
            let mut i: i32 = 0;
            while i < Node::input_count(node) {
                let input = Node::input_at(node, i);
                let mut input_rep = RepresentationSelectorNodeInfo::representation(Self::get_info(this, input));
                if is_large_bigint(Self::type_of(this, input)) {
                    Self::convert_input(this, node, i, UseInfo::any_tagged(), Type::invalid());
                } else if is_load_float16_array_element(input) {
                    Self::convert_input(this, node, i, UseInfo::float64(), Type::invalid());
                    input_rep = MachineRepresentation::Float64;
                }
                *ZoneVector::index_mut(types, i as usize) =
                    Self::deopt_machine_type_of(input_rep, Self::type_of(this, input));
                i += 1;
            }
            Self::change_op(
                this,
                node,
                CommonOperatorBuilder::typed_object_state(Self::common(this), object_id_of(Node::op(node)), types),
            );
        }
        <Self as SetOutput<T>>::set_output(this, node, MachineRepresentation::Tagged, Type::any());
    }

    #[inline]
    pub unsafe fn visit_for_checked_int32_mul<const T: u32>(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        input0_type: Type,
        input1_type: Type,
        input_use: UseInfo,
    ) where
        Self: VisitBinop<T>,
    {
        // DCHECK_EQ(node->opcode(), IrOpcode::SpeculativeNumberMultiply);
        // A -0 input is impossible or will cause a deopt.
        // DCHECK(both_inputs_are(node, Type::signed32()) || !input_use.truncation().identifies_zero_and_minus_zero());
        let mut mz_mode = CheckForMinusZeroMode::CheckForMinusZero;
        let restriction: Type =
            if is_some_positive_ordered_number(input0_type) || is_some_positive_ordered_number(input1_type) {
                mz_mode = CheckForMinusZeroMode::DontCheckForMinusZero;
                Type::signed32()
            } else if truncation.identifies_zero_and_minus_zero() {
                mz_mode = CheckForMinusZeroMode::DontCheckForMinusZero;
                Type::signed32_or_minus_zero()
            } else {
                mz_mode = CheckForMinusZeroMode::CheckForMinusZero;
                Type::signed32()
            };
        Self::visit_binop::<T>(this, node, input_use, MachineRepresentation::Word32, restriction);
        if Self::lower::<T>() {
            Self::change_op(this, node, SimplifiedOperatorBuilder::checked_int32_mul(Self::simplified(this), mz_mode));
        }
    }

    #[inline]
    pub unsafe fn visit_speculative_small_integer_additive_op<const T: u32>(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) where
        Self: VisitUnused<T> + VisitBinop<T>,
    {
        let left_upper = Self::get_upper_bound(this, Node::input_at(node, 0));
        let right_upper = Self::get_upper_bound(this, Node::input_at(node, 1));
        if Type::is(&raw const left_upper, (*(*this).type_cache).additive_safe_integer_or_minus_zero)
            && Type::is(&raw const right_upper, (*(*this).type_cache).additive_safe_integer_or_minus_zero)
        {
            // Only eliminate the node if its typing rule can be satisfied, namely
            // that a safe integer is produced.
            if truncation.is_unused() {
                <Self as VisitUnused<T>>::visit_unused(this, node, UseInfo::none());
                return;
            }
            // If we know how to interpret the result or if the users only care
            // about the low 32-bits, we can truncate to Word32 do a wrapping
            // addition.
            if Type::is(&Self::get_upper_bound(this, node), Type::signed32())
                || Type::is(&Self::get_upper_bound(this, node), Type::unsigned32())
                || truncation.is_used_as_word32()
            {
                // => Int32Add/Sub
                Self::visit_word32_truncating_binop::<T>(this, node);
                if Self::lower::<T>() {
                    Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                }
                return;
            }
        }
        // Try to use type feedback.
        let hint = NumberOperationHint::SignedSmall;
        // DCHECK_EQ(hint, number_operation_hint_of(node->op()));
        let left_feedback_type = Self::type_of(this, Node::input_at(node, 0));
        let right_feedback_type = Self::type_of(this, Node::input_at(node, 1));
        // Using Signed32 as restriction type amounts to promising there won't be
        // signed overflow. This is incompatible with relying on a Word32 truncation
        // in order to skip the overflow check.  Similarly, we must not drop -0 from
        // the result type unless we deopt for -0 inputs.
        let restriction: Type = if truncation.is_used_as_word32() {
            Type::any()
        } else if matches!(truncation.identify_zeros(), IdentifyZeros::IdentifyZeros) {
            Type::signed32_or_minus_zero()
        } else {
            Type::signed32()
        };
        // Handle the case when no int32 checks on inputs are necessary (but
        // an overflow check is needed on the output). Note that we do not
        // have to do any check if at most one side can be minus zero. For
        // subtraction we need to handle the case of -0 - 0 properly, since
        // that can produce -0.
        let left_constraint_type: Type = if matches!(Node::opcode(node), IrOpcodeValue::SpeculativeSmallIntegerAdd) {
            Type::signed32_or_minus_zero()
        } else {
            Type::signed32()
        };
        if Type::is(&raw const left_upper, left_constraint_type)
            && Type::is(&raw const right_upper, Type::signed32_or_minus_zero())
            && (Type::is(&raw const left_upper, Type::signed32()) || Type::is(&raw const right_upper, Type::signed32()))
        {
            Self::visit_binop::<T>(
                this,
                node,
                UseInfo::truncating_word32(),
                MachineRepresentation::Word32,
                restriction,
            );
        } else {
            // If the output's truncation is identify-zeros, we can pass it
            // along. Moreover, if the operation is addition and we know the
            // right-hand side is not minus zero, we do not have to distinguish
            // between 0 and -0.
            let mut left_identify_zeros = truncation.identify_zeros();
            if matches!(Node::opcode(node), IrOpcodeValue::SpeculativeSmallIntegerAdd)
                && !Type::maybe(&raw const right_feedback_type, Type::minus_zero())
            {
                left_identify_zeros = IdentifyZeros::IdentifyZeros;
            }
            let left_use = checked_use_info_as_word32_from_hint(hint, left_identify_zeros, &FeedbackSource::new());
            // For checked_int32_add and checked_int32_sub, we don't need to do
            // a minus zero check for the right hand side, since we already
            // know that the left hand side is a proper Signed32 value,
            // potentially guarded by a check.
            let right_use =
                checked_use_info_as_word32_from_hint(hint, IdentifyZeros::IdentifyZeros, &FeedbackSource::new());
            <Self as VisitBinop<T>>::visit_binop(
                this,
                node,
                left_use,
                right_use,
                MachineRepresentation::Word32,
                restriction,
            );
        }
        if Self::lower::<T>() {
            if truncation.is_used_as_word32()
                || !can_overflow_signed32(
                    Node::op(node),
                    left_feedback_type,
                    right_feedback_type,
                    (*this).type_cache,
                    Self::graph_zone(this),
                )
            {
                Self::change_to_pure_op(this, node, Self::int32_op(this, node));
            } else {
                Self::change_to_int32_overflow_op(this, node);
            }
        }
    }

    #[inline]
    pub unsafe fn visit_speculative_additive_op<const T: u32>(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) where
        Self: VisitBinop<T> + VisitUnused<T>,
    {
        if Self::both_inputs_are(this, node, Type::integral32())
            || (Self::both_inputs_are(this, node, Type::integral32_or_minus_zero())
                && truncation.identifies_zero_and_minus_zero())
        {
            if Type::is(&Self::get_upper_bound(this, node), Type::signed32())
                || Type::is(&Self::get_upper_bound(this, node), Type::unsigned32())
                || truncation.is_used_as_word32()
            {
                // => Int32Add/Sub
                Self::visit_binop::<T>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<T>() {
                    Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                }
                return;
            }
        }
        if Self::can_speculate_additive_safe_integer(this, node) {
            if truncation.is_unused() {
                if Self::lower::<T>() && Self::type_of(this, node).is_none() {
                    Self::defer_replacement(
                        this,
                        node,
                        Self::insert_unconditional_deopt(
                            this,
                            node,
                            DeoptimizeReason::NotAdditiveSafeInteger,
                            &FeedbackSource::new(),
                        ),
                    );
                    <Self as VisitUnused<T>>::visit_unused(this, node, UseInfo::none());
                    return;
                }
                <Self as VisitUnused<T>>::visit_unused(
                    this,
                    node,
                    UseInfo::checked_safe_int_truncating_word32(FeedbackSource::new()),
                );
                return;
            }
            if truncation.is_used_as_word32() && !Self::type_of(this, node).is_none() {
                // This case handles addition where the result might be truncated to
                // word32. Even if the inputs might be larger than 2^32, we can safely
                // perform 32-bit addition *here* if the inputs are in the additive
                // safe range. We *must* propagate the checked_safe_int_truncating_word32
                // information. This is because we need to ensure that we deoptimize
                // if either input is not an integer, or not in the range.
                // => Int32Add/Sub
                Self::visit_binop::<T>(
                    this,
                    node,
                    UseInfo::checked_safe_int_truncating_word32(FeedbackSource::new()),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<T>() {
                    Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                }
                return;
            }
            // The Word64 path is only profitable when at least one operand is
            // statically in the AdditiveSafeInteger range; otherwise the
            // checked_safe_int_as_word64 input conversion (range check + deopt) is
            // more expensive than a Float64 add. Use the static (pre-RETYPE)
            // type so the decision is consistent across PROPAGATE/RETYPE/LOWER.
            let lhs_type = NodeProperties::get_type(Node::input_at(node, 0));
            let rhs_type = NodeProperties::get_type(Node::input_at(node, 1));
            if Type::is(&raw const lhs_type, (*(*this).type_cache).additive_safe_integer)
                || Type::is(&raw const rhs_type, (*(*this).type_cache).additive_safe_integer)
            {
                // => AdditiveSafeIntegerAdd/Sub
                Self::visit_binop::<T>(
                    this,
                    node,
                    UseInfo::checked_safe_int_as_word64(FeedbackSource::new()),
                    MachineRepresentation::Word64,
                    (*(*this).type_cache).additive_safe_integer_feedback,
                );
                if Self::lower::<T>() {
                    Self::change_op(this, node, Self::additive_safe_integer_overflow_op(this, node));
                }
                return;
            }
            // Inputs aren't statically in the safe-int range, so a Word64 lowering
            // would be dominated by checked_safe_int_as_word64's range check. Lower to
            // Float64Add instead — but the input UseInfo must keep
            // check_safe_integer=true to stay compatible with the Word32-checked
            // and Word64-checked sub-paths above (PROPAGATE may revisit this node
            // as the truncation generalizes, and the per-input truncation lattice
            // requires check_safe_integer to monotonically rise). Representation
            // change only consults TypeCheckKind, so emitting the standard
            // checked_number_or_oddball_as_float64 conversion plus a ck=true marker
            // does not change codegen.
            Self::visit_binop::<T>(
                this,
                node,
                UseInfo::new(
                    MachineRepresentation::Float64,
                    Truncation::any(IdentifyZeros::DistinguishZeros, /* check_safe_integer= */ true),
                    TypeCheckKind::NumberOrOddball,
                    FeedbackSource::new(),
                ),
                MachineRepresentation::Float64,
                Type::number(),
            );
            if Self::lower::<T>() {
                Self::change_to_pure_op(this, node, Self::float64_op(this, node));
            }
            return;
        }
        // Default case => Float64Add/Sub
        Self::visit_binop::<T>(
            this,
            node,
            UseInfo::checked_number_or_oddball_as_float64(IdentifyZeros::DistinguishZeros, FeedbackSource::new()),
            MachineRepresentation::Float64,
            Type::number(),
        );
        if Self::lower::<T>() {
            Self::change_to_pure_op(this, node, Self::float64_op(this, node));
        }
    }

    #[inline]
    pub unsafe fn visit_speculative_number_modulus<const T: u32>(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) where
        Self: VisitBinop<T>,
    {
        // Int32Mod/Uint32Mod silently return 0 for mod-by-zero. That is fine for
        // a plain word32 truncation (NaN | 0 == 0), but NOT when the caller
        // requested a safe-integer check: such a caller expects to see NaN so it
        // can deopt. Gate the integer shortcut on !check_safe_integer() when the
        // trigger is the truncation alone.
        if Self::both_inputs_are(this, node, Type::unsigned32_or_minus_zero_or_nan())
            && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                || Type::is(&NodeProperties::get_type(node), Type::unsigned32()))
        {
            // => unsigned Uint32Mod
            Self::visit_word32_truncating_binop::<T>(this, node);
            if Self::lower::<T>() {
                Self::defer_replacement(this, node, SimplifiedLowering::uint32_mod(lowering, node));
            }
            return;
        }
        if Self::both_inputs_are(this, node, Type::signed32_or_minus_zero_or_nan())
            && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                || Type::is(&NodeProperties::get_type(node), Type::signed32()))
        {
            // => signed Int32Mod
            Self::visit_word32_truncating_binop::<T>(this, node);
            if Self::lower::<T>() {
                Self::defer_replacement(this, node, SimplifiedLowering::int32_mod(lowering, node));
            }
            return;
        }
        // Try to use type feedback.
        let hint = number_operation_hint_of(Node::op(node));
        // Handle the case when no uint32 checks on inputs are necessary
        // (but an overflow check is needed on the output).
        if Self::both_inputs_are_unsigned32(this, node) {
            if matches!(hint, NumberOperationHint::SignedSmall) {
                Self::visit_binop::<T>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::unsigned32(),
                );
                if Self::lower::<T>() {
                    Self::change_to_uint32_overflow_op(this, node);
                }
                return;
            }
        }
        // Handle the case when no int32 checks on inputs are necessary
        // (but an overflow check is needed on the output).
        if Self::both_inputs_are(this, node, Type::signed32()) {
            // If both the inputs the feedback are int32, use the overflow op.
            if matches!(hint, NumberOperationHint::SignedSmall) {
                Self::visit_binop::<T>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::signed32(),
                );
                if Self::lower::<T>() {
                    Self::change_to_int32_overflow_op(this, node);
                }
                return;
            }
        }
        if matches!(hint, NumberOperationHint::SignedSmall) {
            // If the result is truncated, we only need to check the inputs.
            // For the left hand side we just propagate the identify zeros
            // mode of the {truncation}; and for modulus the sign of the
            // right hand side doesn't matter anyways, so in particular there's
            // no observable difference between a 0 and a -0 then.
            let lhs_use =
                checked_use_info_as_word32_from_hint(hint, truncation.identify_zeros(), &FeedbackSource::new());
            let rhs_use =
                checked_use_info_as_word32_from_hint(hint, IdentifyZeros::IdentifyZeros, &FeedbackSource::new());
            if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                <Self as VisitBinop<T>>::visit_binop(
                    this,
                    node,
                    lhs_use,
                    rhs_use,
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<T>() {
                    Self::replace_with_value_node(this, node, SimplifiedLowering::int32_mod(lowering, node));
                }
            } else if Self::both_inputs_are(this, node, Type::unsigned32_or_minus_zero_or_nan()) {
                let restriction: Type = if truncation.identifies_zero_and_minus_zero()
                    && Type::maybe(&Self::type_of(this, Node::input_at(node, 0)), Type::minus_zero())
                {
                    Type::unsigned32_or_minus_zero()
                } else {
                    Type::unsigned32()
                };
                <Self as VisitBinop<T>>::visit_binop(
                    this,
                    node,
                    lhs_use,
                    rhs_use,
                    MachineRepresentation::Word32,
                    restriction,
                );
                if Self::lower::<T>() {
                    Self::change_to_uint32_overflow_op(this, node);
                }
            } else {
                let restriction: Type = if truncation.identifies_zero_and_minus_zero()
                    && Type::maybe(&Self::type_of(this, Node::input_at(node, 0)), Type::minus_zero())
                {
                    Type::signed32_or_minus_zero()
                } else {
                    Type::signed32()
                };
                <Self as VisitBinop<T>>::visit_binop(
                    this,
                    node,
                    lhs_use,
                    rhs_use,
                    MachineRepresentation::Word32,
                    restriction,
                );
                if Self::lower::<T>() {
                    Self::change_to_int32_overflow_op(this, node);
                }
            }
            return;
        }
        if Type::is(&Self::type_of(this, Node::input_at(node, 0)), Type::unsigned32())
            && Type::is(&Self::type_of(this, Node::input_at(node, 1)), Type::unsigned32())
            && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                || Type::is(&NodeProperties::get_type(node), Type::unsigned32()))
        {
            Self::visit_binop::<T>(
                this,
                node,
                UseInfo::truncating_word32(),
                MachineRepresentation::Word32,
                Type::number(),
            );
            if Self::lower::<T>() {
                Self::defer_replacement(this, node, SimplifiedLowering::uint32_mod(lowering, node));
            }
            return;
        }
        if Type::is(&Self::type_of(this, Node::input_at(node, 0)), Type::signed32())
            && Type::is(&Self::type_of(this, Node::input_at(node, 1)), Type::signed32())
            && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                || Type::is(&NodeProperties::get_type(node), Type::signed32()))
        {
            Self::visit_binop::<T>(
                this,
                node,
                UseInfo::truncating_word32(),
                MachineRepresentation::Word32,
                Type::number(),
            );
            if Self::lower::<T>() {
                Self::defer_replacement(this, node, SimplifiedLowering::int32_mod(lowering, node));
            }
            return;
        }
        // default case => Float64Mod
        // For the left hand side we just propagate the identify zeros
        // mode of the {truncation}; and for modulus the sign of the
        // right hand side doesn't matter anyways, so in particular there's
        // no observable difference between a 0 and a -0 then.
        let lhs_use = UseInfo::checked_number_or_oddball_as_float64(truncation.identify_zeros(), FeedbackSource::new());
        let rhs_use =
            UseInfo::checked_number_or_oddball_as_float64(IdentifyZeros::IdentifyZeros, FeedbackSource::new());
        <Self as VisitBinop<T>>::visit_binop(
            this,
            node,
            lhs_use,
            rhs_use,
            MachineRepresentation::Float64,
            Type::number(),
        );
        if Self::lower::<T>() {
            Self::change_to_pure_op(this, node, Self::float64_op(this, node));
        }
    }

    #[inline]
    pub unsafe fn visit_check_bounds<const T: u32>(this: *mut Self, node: *mut Node, lowering: *mut SimplifiedLowering)
    where
        Self: VisitBinop<T>,
    {
        let p = check_bounds_parameters_of(Node::op(node));
        let feedback = CheckParameters::feedback(CheckBoundsParameters::check_parameters(p));
        let index_type = Self::type_of(this, Node::input_at(node, 0));
        let length_type = Self::type_of(this, Node::input_at(node, 1));
        let allow_64_bit =
            bitand_4(CheckBoundsParameters::flags(p), check_bounds_flag::ALLOW64_BIT_BOUNDS).to_mask_type() != 0;
        // Conversions, if requested and needed, will be handled by the
        // representation changer, not by the lower-level Checked*Bounds operators.
        let mut new_flags = BytecodeGraphBuilderFlags::without(
            &CheckBoundsParameters::flags(p),
            BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO),
        );
        if Type::is(&raw const length_type, Type::unsigned31()) {
            if Type::is(&raw const index_type, Type::integral32())
                || (Type::is(&raw const index_type, Type::integral32_or_minus_zero())
                    && bitand_4(CheckBoundsParameters::flags(p), check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO)
                        .to_mask_type()
                        != 0)
            {
                // Map the values in the [-2^31,-1] range to the [2^31,2^32-1] range,
                // which will be considered out-of-bounds because the {length_type} is
                // limited to Unsigned31. This also converts -0 to 0.
                Self::visit_binop::<T>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<T>() {
                    if index_type.is_none()
                        || length_type.is_none()
                        || (Type::min(&raw const index_type) >= 0.0
                            && Type::max(&raw const index_type) < Type::min(&raw const length_type))
                    {
                        // The bounds check is redundant if we already know that
                        // the index is within the bounds of [0.0, length[.
                        // TODO(neis): Move this into TypedOptimization?
                        if FlagValues::TURBO_TYPER_HARDENING.to_value() {
                            BytecodeGraphBuilderFlags::bitor_assign(
                                &raw mut new_flags,
                                check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS,
                            );
                        } else {
                            Self::defer_replacement(this, node, NodeProperties::get_value_input(node, 0));
                            return;
                        }
                    }
                    Self::change_op(
                        this,
                        node,
                        SimplifiedOperatorBuilder::checked_uint32_bounds(Self::simplified(this), feedback, new_flags),
                    );
                }
            } else if bitand_4(CheckBoundsParameters::flags(p), check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO)
                .to_mask_type()
                != 0
            {
                if MachineOperatorBuilder::is64(MachineGraph::machine((*this).jsgraph as *const MachineGraph)) {
                    let index_use = UseInfo::checked_tagged_as_array_index(*feedback);
                    let bound_use: UseInfo = if allow_64_bit {
                        UseInfo::word64(IdentifyZeros::DistinguishZeros)
                    } else {
                        UseInfo::truncating_word32()
                    };
                    <Self as VisitBinop<T>>::visit_binop(
                        this,
                        node,
                        index_use,
                        bound_use,
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<T>() {
                        if allow_64_bit {
                            Self::change_op(
                                this,
                                node,
                                SimplifiedOperatorBuilder::checked_uint64_bounds(
                                    Self::simplified(this),
                                    feedback,
                                    new_flags,
                                ),
                            );
                        } else {
                            let bound = Node::input_at(node, 1);
                            let zero_extended = TFGraph::new_node_with_node(
                                Self::graph(this),
                                MachineOperatorBuilder::change_uint32_to_uint64(SimplifiedLowering::machine(lowering)),
                                bound,
                            );
                            Node::replace_input(node, 1, zero_extended);
                            Self::change_op(
                                this,
                                node,
                                SimplifiedOperatorBuilder::checked_uint64_bounds(
                                    Self::simplified(this),
                                    feedback,
                                    new_flags,
                                ),
                            );
                        }
                    }
                } else {
                    <Self as VisitBinop<T>>::visit_binop(
                        this,
                        node,
                        UseInfo::checked_tagged_as_array_index(*feedback),
                        UseInfo::word(),
                        MachineType::PointerRepresentation(),
                        Type::any(),
                    );
                    if Self::lower::<T>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::checked_uint32_bounds(
                                Self::simplified(this),
                                feedback,
                                new_flags,
                            ),
                        );
                    }
                }
            } else {
                <Self as VisitBinop<T>>::visit_binop(
                    this,
                    node,
                    UseInfo::checked_signed32_as_word32(IdentifyZeros::DistinguishZeros, *feedback),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<T>() {
                    Self::change_op(
                        this,
                        node,
                        SimplifiedOperatorBuilder::checked_uint32_bounds(Self::simplified(this), feedback, new_flags),
                    );
                }
            }
        } else {
            check!(
                Type::is(&raw const length_type, (*(*this).type_cache).positive_safe_integer),
                c"length_type.Is(type_cache_->kPositiveSafeInteger)"
            );
            check!(allow_64_bit, c"allow_64_bit");
            let zero_handling: IdentifyZeros =
                if bitand_4(CheckBoundsParameters::flags(p), check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO)
                    .to_mask_type()
                    != 0
                {
                    IdentifyZeros::IdentifyZeros
                } else {
                    IdentifyZeros::DistinguishZeros
                };
            <Self as VisitBinop<T>>::visit_binop(
                this,
                node,
                UseInfo::checked_signed64_as_word64(zero_handling, *feedback),
                UseInfo::word64(IdentifyZeros::DistinguishZeros),
                MachineRepresentation::Word64,
                Type::any(),
            );
            if Self::lower::<T>() {
                Self::change_op(
                    this,
                    node,
                    SimplifiedOperatorBuilder::checked_uint64_bounds(Self::simplified(this), feedback, new_flags),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn visit_fast_api_call<const T: u32>(this: *mut Self, node: *mut Node, lowering: *mut SimplifiedLowering)
    where
        Self: ProcessInput<T> + SetOutput<T>,
    {
        let op_params = fast_api_call_parameters_of(Node::op(node));
        // We only consider the first function signature here. In case of function
        // overloads, we only support the case of two functions that differ for one
        // argument, which must be a JSArray in one function and a TypedArray in the
        // other function, and both JSArrays and TypedArrays have the same UseInfo
        // UseInfo::any_tagged(). All the other argument types must match.
        let c_signature = FastApiCallParameters::c_function(op_params).signature;
        let c_arg_count = (*c_signature).argument_count() as i32;
        let call_descriptor = FastApiCallParameters::descriptor(op_params);
        // Arguments for CallApiCallbackOptimizedXXX builtin (including context)
        // plus JS arguments (including receiver).
        let slow_arg_count = CallDescriptor::parameter_count(call_descriptor) as i32;
        let value_input_count = Operator::value_input_count(Node::op(node));
        check_eq!(
            FastApiCallNode::arity_for_argc(c_arg_count, slow_arg_count),
            value_input_count,
            c"FastApiCallNode::ArityForArgc(c_arg_count, slow_arg_count) == value_input_count"
        );
        FastApiCallNode::new(node);
        // Propagate representation information from TypeInfo.
        let mut cursor: i32 = 0;
        for i in 0..c_arg_count {
            let use_info = Self::use_info_for_fast_api_call_argument(
                this,
                *CFunctionInfo::argument_info(c_signature, i as u32),
                (*c_signature).get_int64_representation(),
                FastApiCallParameters::feedback(op_params),
            );
            <Self as ProcessInput<T>>::process_input(this, node, cursor, use_info);
            cursor = cursor.wrapping_add(1);
        }
        // Callback data for fast call.
        // DCHECK_EQ(n.callback_data_index(), cursor);
        <Self as ProcessInput<T>>::process_input(this, node, cursor, UseInfo::any_tagged());
        cursor = cursor.wrapping_add(1);
        // The call code for the slow call.
        <Self as ProcessInput<T>>::process_input(this, node, cursor, UseInfo::any_tagged());
        cursor = cursor.wrapping_add(1);
        // For the slow builtin parameters (indexes [1, ..., params]), propagate
        // representation information from call descriptor.
        let mut i: i32 = 1;
        while i <= slow_arg_count {
            <Self as ProcessInput<T>>::process_input(
                this,
                node,
                cursor,
                truncating_use_info_from_representation(
                    CallDescriptor::get_input_type(call_descriptor, i as usize).representation(),
                    &Type::any(),
                ),
            );
            cursor = cursor.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        // Visit frame state input as tagged.
        // DCHECK_EQ(n.FrameStateIndex(), cursor);
        <Self as ProcessInput<T>>::process_input(this, node, cursor, UseInfo::any_tagged());
        cursor = cursor.wrapping_add(1);
        // DCHECK_EQ(cursor, value_input_count);
        // Effect and Control.
        let return_type = *CFunctionInfo::return_info(FastApiCallParameters::c_function(op_params).signature);
        match return_type.get_type() {
            c_type_info_type::BOOL => {
                <Self as SetOutput<T>>::set_output(this, node, MachineRepresentation::Bit, Type::any());
            }
            c_type_info_type::FLOAT32 => {
                <Self as SetOutput<T>>::set_output(this, node, MachineRepresentation::Float32, Type::any());
            }
            c_type_info_type::FLOAT64 => {
                <Self as SetOutput<T>>::set_output(this, node, MachineRepresentation::Float64, Type::any());
            }
            c_type_info_type::INT32 => {
                <Self as SetOutput<T>>::set_output(this, node, MachineRepresentation::Word32, Type::any());
            }
            c_type_info_type::INT64 | c_type_info_type::UINT64 => {
                if matches!((*c_signature).get_int64_representation(), Int64Representation::BigInt) {
                    <Self as SetOutput<T>>::set_output(this, node, MachineRepresentation::Word64, Type::any());
                    return;
                }
                // DCHECK_EQ(c_signature->get_int64_representation(), CFunctionInfo::Int64Representation::kNumber);
                <Self as SetOutput<T>>::set_output(this, node, MachineRepresentation::Float64, Type::any());
            }
            c_type_info_type::SEQ_ONE_BYTE_STRING => {
                <Self as SetOutput<T>>::set_output(this, node, MachineRepresentation::Tagged, Type::any());
            }
            c_type_info_type::UINT32 => {
                <Self as SetOutput<T>>::set_output(this, node, MachineRepresentation::Word32, Type::any());
            }
            c_type_info_type::UINT8 => {
                <Self as SetOutput<T>>::set_output(this, node, MachineRepresentation::Word8, Type::any());
            }
            c_type_info_type::ANY => {
                // This type is only supposed to be used for parameters, not returns.
                unreachable!();
            }
            c_type_info_type::POINTER
            | c_type_info_type::API_OBJECT
            | c_type_info_type::V8_VALUE
            | c_type_info_type::VOID => {
                <Self as SetOutput<T>>::set_output(this, node, MachineRepresentation::Tagged, Type::any());
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn try_optimize_bigint64_shift<const T: u32>(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) -> bool
    where
        Self: VisitBinop<T>,
    {
        // DCHECK(Is64());
        if !truncation.is_used_as_word64() {
            return false;
        }
        let input_type = Self::get_upper_bound(this, Node::input_at(node, 0));
        let shift_amount_type = Self::get_upper_bound(this, Node::input_at(node, 1));
        if !shift_amount_type.is_heap_constant() {
            return false;
        }
        let ref_ = HeapConstantType::ref_(Type::as_heap_constant(&raw const shift_amount_type));
        if !ObjectRef::is_bigint(&raw const ref_.base) {
            return false;
        }
        let bigint = ObjectRef::as_bigint(&raw const ref_.base);
        let mut lossless = false;
        let mut shift_amount = BigIntRef::as_int64(&raw const bigint, &raw mut lossless);
        // We bail out if we cannot represent the shift amount correctly.
        if !lossless {
            return false;
        }
        // Canonicalize {shift_amount}.
        let mut is_shift_left = matches!(Node::opcode(node), IrOpcodeValue::SpeculativeBigIntShiftLeft);
        if shift_amount < 0 {
            // A shift amount of abs(std::numeric_limits<int64_t>::min()) is not
            // representable.
            if shift_amount == isize::MIN {
                return false;
            }
            is_shift_left = !is_shift_left;
            shift_amount = shift_amount.wrapping_neg();
            // DCHECK_GT(shift_amount, 0);
        }
        // DCHECK_GE(shift_amount, 0);
        // If the operation is a *real* left shift, propagate truncation.
        // If it is a *real* right shift, the output representation is
        // word64 only if we know the input type is BigInt64.
        // Otherwise, fall through to using BigIntOperationHint.
        if is_shift_left {
            <Self as VisitBinop<T>>::visit_binop(
                this,
                node,
                UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                UseInfo::any(),
                MachineRepresentation::Word64,
                Type::any(),
            );
            if Self::lower::<T>() {
                if shift_amount > 63 {
                    Self::defer_replacement(
                        this,
                        node,
                        MachineGraph::int64_constant((*this).jsgraph as *mut MachineGraph, 0),
                    );
                } else if shift_amount == 0 {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                } else {
                    // DCHECK_GE(shift_amount, 1);
                    // DCHECK_LE(shift_amount, 63);
                    Self::replace_with_pure_node(
                        this,
                        node,
                        TFGraph::new_node_with_2_nodes(
                            Self::graph(this),
                            MachineOperatorBuilder::word64_shl(SimplifiedLowering::machine(lowering)),
                            Node::input_at(node, 0),
                            MachineGraph::int64_constant((*this).jsgraph as *mut MachineGraph, shift_amount),
                        ),
                    );
                }
            }
            return true;
        } else if Type::is(&raw const input_type, Type::signed_bigint64()) {
            <Self as VisitBinop<T>>::visit_binop(
                this,
                node,
                UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                UseInfo::any(),
                MachineRepresentation::Word64,
                Type::any(),
            );
            if Self::lower::<T>() {
                if shift_amount > 63 {
                    Self::replace_with_pure_node(
                        this,
                        node,
                        TFGraph::new_node_with_2_nodes(
                            Self::graph(this),
                            MachineOperatorBuilder::word64_sar(SimplifiedLowering::machine(lowering)),
                            Node::input_at(node, 0),
                            MachineGraph::int64_constant((*this).jsgraph as *mut MachineGraph, 63),
                        ),
                    );
                } else if shift_amount == 0 {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                } else {
                    // DCHECK_GE(shift_amount, 1);
                    // DCHECK_LE(shift_amount, 63);
                    Self::replace_with_pure_node(
                        this,
                        node,
                        TFGraph::new_node_with_2_nodes(
                            Self::graph(this),
                            MachineOperatorBuilder::word64_sar(SimplifiedLowering::machine(lowering)),
                            Node::input_at(node, 0),
                            MachineGraph::int64_constant((*this).jsgraph as *mut MachineGraph, shift_amount),
                        ),
                    );
                }
            }
            return true;
        } else if Type::is(&raw const input_type, Type::unsigned_bigint64()) {
            <Self as VisitBinop<T>>::visit_binop(
                this,
                node,
                UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                UseInfo::any(),
                MachineRepresentation::Word64,
                Type::any(),
            );
            if Self::lower::<T>() {
                if shift_amount > 63 {
                    Self::defer_replacement(
                        this,
                        node,
                        MachineGraph::int64_constant((*this).jsgraph as *mut MachineGraph, 0),
                    );
                } else if shift_amount == 0 {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                } else {
                    // DCHECK_GE(shift_amount, 1);
                    // DCHECK_LE(shift_amount, 63);
                    Self::replace_with_pure_node(
                        this,
                        node,
                        TFGraph::new_node_with_2_nodes(
                            Self::graph(this),
                            MachineOperatorBuilder::word64_shr(SimplifiedLowering::machine(lowering)),
                            Node::input_at(node, 0),
                            MachineGraph::int64_constant((*this).jsgraph as *mut MachineGraph, shift_amount),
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
    pub unsafe fn visit_js_wasm_call<const T: u32>(this: *mut Self, node: *mut Node, lowering: *mut SimplifiedLowering)
    where
        Self: ProcessInput<T> + ProcessRemainingInputs<T> + SetOutput<T>,
    {
        // DCHECK_EQ(JSWasmCallNode::target_index(), 0);
        // DCHECK_EQ(JSWasmCallNode::receiver_index(), 1);
        // DCHECK_EQ(JSWasmCallNode::first_argument_index(), 2);
        let n = JSWasmCallNode::new(node);
        let params = JSWasmCallNode::parameters(&raw const n);
        let wasm_module = NativeModule::module(JSWasmCallParameters::native_module(params));
        let wasm_signature = TypeCanonicalizer::lookup_function_signature(
            get_type_canonicalizer(),
            WasmModule::canonical_sig_id(
                wasm_module,
                (*vector::index(
                    &raw const (*wasm_module).functions,
                    JSWasmCallParameters::function_index(params) as usize,
                ))
                .sig_index,
            ),
        );
        let wasm_arg_count = Signature::parameter_count(wasm_signature as *const Signature<CanonicalValueType>) as i32;
        // DCHECK_EQ(wasm_arg_count, params.arity_without_implicit_args());
        // DCHECK_EQ(wasm_arg_count, n.argument_count());
        // Visit JSFunction and Receiver nodes.
        <Self as ProcessInput<T>>::process_input(this, node, JSWasmCallNode::target_index(), UseInfo::any());
        <Self as ProcessInput<T>>::process_input(this, node, JSWasmCallNode::receiver_index(), UseInfo::any());
        // Propagate representation information from TypeInfo.
        for i in 0..wasm_arg_count {
            let input = JSCallOrConstructNode::argument(&raw const n.base, i);
            // DCHECK_NOT_NULL(input);
            let use_info = Self::use_info_for_js_wasm_call_argument(
                this,
                input.to_node_ptr(),
                Signature::get_param(wasm_signature as *const Signature<CanonicalValueType>, i as usize),
                JSWasmCallParameters::feedback(params),
            );
            <Self as ProcessInput<T>>::process_input(this, node, JSCallOrConstructNode::argument_index(i), use_info);
        }
        // Visit value, context and frame state inputs as tagged.
        let first_effect_index = NodeProperties::first_effect_index(node);
        // DCHECK(first_effect_index > JSWasmCallNode::first_argument_index() + wasm_arg_count);
        let mut i = JSCallOrConstructNode::first_argument_index().wrapping_add(wasm_arg_count);
        while i < first_effect_index {
            <Self as ProcessInput<T>>::process_input(this, node, i, UseInfo::any_tagged());
            i += 1;
        }
        // Effect and Control.
        <Self as ProcessRemainingInputs<T>>::process_remaining_inputs(
            this,
            node,
            NodeProperties::first_effect_index(node),
        );
        if Signature::return_count(wasm_signature as *const Signature<CanonicalValueType>) == 1 {
            let return_type = Signature::get_return(wasm_signature as *const Signature<CanonicalValueType>, 0);
            // DCHECK_IMPLIES(return_type.is_ref(), return_type.is_reference_to(wasm::GenericKind::EXTERN));
            let machine_type = Self::machine_type_for_wasm_return_type(return_type);
            <Self as SetOutput<T>>::set_output(
                this,
                node,
                machine_type.representation(),
                JSWasmCallNode::type_for_wasm_return_kind(return_type.base.kind()),
            );
        } else {
            // DCHECK_EQ(wasm_signature->return_count(), 0);
            <Self as SetOutput<T>>::set_output(this, node, MachineRepresentation::Tagged, Type::any());
        }
        // The actual lowering of JSWasmCall nodes happens later, in the subsequent
        // "wasm-inlining" phase.
    }

    #[inline]
    pub unsafe fn get_upper_bound(this: *mut Self, node: *mut Node) -> Type { NodeProperties::get_type(node) }

    #[inline]
    // DCHECK_EQ(1, node->op()->value_input_count());
    pub unsafe fn input_cannot_be(this: *mut Self, node: *mut Node, type_: Type) -> bool {
        !Type::maybe(&Self::get_upper_bound(this, Node::input_at(node, 0)), type_)
    }

    #[inline]
    // DCHECK_EQ(1, node->op()->value_input_count());
    pub unsafe fn input_is(this: *mut Self, node: *mut Node, type_: Type) -> bool {
        Type::is(&Self::get_upper_bound(this, Node::input_at(node, 0)), type_)
    }

    #[inline]
    pub unsafe fn both_inputs_are_signed32(this: *mut Self, node: *mut Node) -> bool {
        Self::both_inputs_are(this, node, Type::signed32())
    }

    #[inline]
    pub unsafe fn both_inputs_are_unsigned32(this: *mut Self, node: *mut Node) -> bool {
        Self::both_inputs_are(this, node, Type::unsigned32())
    }

    #[inline]
    // DCHECK_EQ(2, node->op()->value_input_count());
    pub unsafe fn both_inputs_are(this: *mut Self, node: *mut Node, type_: Type) -> bool {
        Type::is(&Self::get_upper_bound(this, Node::input_at(node, 0)), type_)
            && Type::is(&Self::get_upper_bound(this, Node::input_at(node, 1)), type_)
    }

    #[inline]
    pub unsafe fn is_node_representation_tagged(this: *mut Self, node: *mut Node) -> bool {
        let representation = RepresentationSelectorNodeInfo::representation(Self::get_info(this, node));
        is_any_tagged(representation)
    }

    #[inline]
    // DCHECK_EQ(2, node->op()->value_input_count());
    pub unsafe fn one_input_cannot_be(this: *mut Self, node: *mut Node, type_: Type) -> bool {
        !Type::maybe(&Self::get_upper_bound(this, Node::input_at(node, 0)), type_)
            || !Type::maybe(&Self::get_upper_bound(this, Node::input_at(node, 1)), type_)
    }

    #[inline]
    pub unsafe fn change_to_dead_value(this: *mut Self, node: *mut Node, mut effect: *mut Node, control: *mut Node) {
        rt::dcheck!(Self::type_of(this, node).is_none());
        // If the node is unreachable, insert an Unreachable node and mark the
        // value dead.
        // TODO(jarin,turbofan) Find a way to unify/merge this insertion with
        // insert_unreachable_if_necessary.
        effect = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::unreachable(Self::common(this)),
            effect,
            control,
        );
        let unreachable = effect;
        let dead_value = CommonOperatorBuilder::dead_value(
            Self::common(this),
            RepresentationSelectorNodeInfo::representation(Self::get_info(this, node)),
            1,
        );
        Node::replace_input(node, 0, unreachable);
        Node::trim_input_count(node, Operator::value_input_count(dead_value));
        replace_effect_control_uses(node, effect, control);
        Self::change_op(this, node, dead_value);
    }

    /// This function is a generalization of change_to_pure_op. It can be used to
    /// replace a node that is part of the effect and control chain by a value-only
    /// node (one without effect or control outputs).
    #[inline]
    pub unsafe fn replace_with_value_node(this: *mut Self, node: *mut Node, replacement: *mut Node) {
        rt::dcheck!(0 == Operator::effect_output_count(Node::op(replacement)));
        rt::dcheck!(0 == Operator::control_output_count(Node::op(replacement)));
        if Operator::effect_input_count(Node::op(node)) > 0 {
            rt::dcheck!(0 < Operator::control_input_count(Node::op(node)));
            if Self::type_of(this, node).is_none() {
                Self::change_to_dead_value(
                    this,
                    node,
                    NodeProperties::get_effect_input(node, 0),
                    NodeProperties::get_control_input(node, 0),
                );
                return;
            }
            // DCHECK_EQ(0, node->op()->control_input_count());
        }
        Self::defer_replacement(this, node, replacement);
    }

    #[inline]
    pub unsafe fn replace_with_pure_node(this: *mut Self, node: *mut Node, pure_node: *mut Node) {
        rt::dcheck!(Operator::has_property(Node::op(pure_node), OperatorProperty::Pure));
        Self::replace_with_value_node(this, node, pure_node);
    }

    #[inline]
    pub unsafe fn change_to_pure_op(this: *mut Self, node: *mut Node, new_op: *const Operator) {
        rt::dcheck!(Operator::has_property(new_op, OperatorProperty::Pure));
        rt::dcheck!(Operator::value_input_count(new_op) == Operator::value_input_count(Node::op(node)));
        if Operator::effect_input_count(Node::op(node)) > 0 {
            rt::dcheck!(0 < Operator::control_input_count(Node::op(node)));
            let control = NodeProperties::get_control_input(node, 0);
            let effect = NodeProperties::get_effect_input(node, 0);
            if Self::type_of(this, node).is_none() {
                Self::change_to_dead_value(this, node, effect, control);
                return;
            }
            // Rewire the effect and control chains.
            Node::trim_input_count(node, Operator::value_input_count(new_op));
            replace_effect_control_uses(node, effect, control);
            // DCHECK_EQ(0, node->op()->control_input_count());
        }
        Self::change_op(this, node, new_op);
    }

    #[inline]
    pub unsafe fn change_unary_to_pure_binary_op(
        this: *mut Self,
        node: *mut Node,
        new_op: *const Operator,
        new_input_index: i32,
        new_input: *mut Node,
    ) {
        rt::dcheck!(Operator::has_property(new_op, OperatorProperty::Pure));
        rt::dcheck!(Operator::value_input_count(new_op) == 2);
        rt::dcheck!(Operator::value_input_count(Node::op(node)) == 1);
        rt::dcheck!(0 <= new_input_index);
        rt::dcheck!(new_input_index <= 1);
        if Operator::effect_input_count(Node::op(node)) > 0 {
            rt::dcheck!(0 < Operator::control_input_count(Node::op(node)));
            let control = NodeProperties::get_control_input(node, 0);
            let effect = NodeProperties::get_effect_input(node, 0);
            if Self::type_of(this, node).is_none() {
                Self::change_to_dead_value(this, node, effect, control);
                return;
            }
            Node::trim_input_count(node, Operator::value_input_count(Node::op(node)));
            replace_effect_control_uses(node, effect, control);
            // DCHECK_EQ(0, node->op()->control_input_count());
        }
        if new_input_index == 0 {
            Node::insert_input(node, MachineGraph::zone((*this).jsgraph as *const MachineGraph), 0, new_input);
        } else {
            rt::dcheck!(new_input_index == 1);
            rt::dcheck!(Node::input_count(node) == 1);
            Node::append_input(node, MachineGraph::zone((*this).jsgraph as *const MachineGraph), new_input);
        }
        Self::change_op(this, node, new_op);
    }

    /// Converts input {index} of {node} according to given UseInfo {use},
    /// assuming the type of the input is {input_type}. If {input_type} is null,
    /// it takes the input from the input node {type_of(node->input_at(index))}.
    #[inline]
    pub unsafe fn convert_input(this: *mut Self, node: *mut Node, index: i32, use_: UseInfo, mut input_type: Type) {
        // In the change phase, insert a change before the use if necessary.
        if matches!(UseInfo::representation(&raw const use_), MachineRepresentation::None) {
            // No input requirement on the use.
            return;
        }
        let mut input = Node::input_at(node, index);
        rt::dcheck!(!input.is_null());
        let input_info = Self::get_info(this, input);
        let input_rep = RepresentationSelectorNodeInfo::representation(input_info);
        if input_rep != UseInfo::representation(&raw const use_)
            || !matches!(UseInfo::type_check(&raw const use_), TypeCheckKind::None)
        {
            // Output representation doesn't match usage.
            if FlagValues::TRACE_REPRESENTATION.to_value() {
                printf(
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
            if FlagValues::TRACE_REPRESENTATION.to_value() {
                printf(
                    c"from %s to %s:%s\n".as_ptr(),
                    rt::va!(
                        machine_repr_to_string(RepresentationSelectorNodeInfo::representation(input_info)),
                        machine_repr_to_string(UseInfo::representation(&raw const use_)),
                        Truncation::description(&UseInfo::truncation(&raw const use_))
                    ),
                );
            }
            if input_type.is_invalid() {
                input_type = Self::type_of(this, input);
            } else {
                // This case is reached when convert_input is called for type_guard nodes
                // which explicitly set the {input_type} for their input. In order to
                // correctly verify the resulting graph, we have to preserve this
                // forced type for the verifier.
                rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::TypeGuard));
                input = Self::insert_type_override_for_verifier(this, &raw const input_type, input);
            }
            let n = RepresentationChanger::get_representation_for(
                (*this).changer,
                input,
                input_rep,
                input_type,
                node,
                use_,
            );
            Node::replace_input(node, index, n);
        }
    }

    /// Marks node as a possible revisit since it is a use of input that will be
    /// visited before input is visited.
    #[inline]
    pub unsafe fn mark_as_possible_revisit(this: *mut Self, node: *mut Node, input: *mut Node) {
        let mut it = MapNodeVector_2::find_mut_ptr(&raw mut (*this).might_need_revisit.base, &raw const input);
        if eq(it, MapNodeVector_2::end_mut(&raw mut (*this).might_need_revisit.base)) {
            {
                rt::local!(t, pair<*mut Node, NodeVector>);
                let mut t_2 = NodeVector::new(Self::zone(this));
                pair::construct_with_u1::<_, 0>(t, input, &raw mut t_2);
                it = MapNodeVector_2::insert_pair_2::<
                    MapValueCompareNodeVectorVoid,
                    LazySynthThreeWayComparatorNodeVector_2,
                >(&raw mut (*this).might_need_revisit.base, t)
                .first;
            }
        }
        NodeVector::push_back_copy(&raw mut (*MapIteratorNodeVector_2::arrow(&raw const it)).second, &raw const node);
        if FlagValues::TRACE_REPRESENTATION.to_value() {
            printf(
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
    pub unsafe fn visit_return_propagate(this: *mut Self, node: *mut Node) {
        let first_effect_index = NodeProperties::first_effect_index(node);
        // Visit integer slot count to pop
        Self::process_input(this, node, 0, UseInfo::truncating_word32());
        // Visit value, context and frame state inputs as tagged.
        for i in 1..first_effect_index {
            Self::process_input(this, node, i, UseInfo::any_tagged());
        }
        // Only enqueue other inputs (effects, control).
        let mut i = first_effect_index;
        while i < Node::input_count(node) {
            Self::enqueue_input_with_use_info(this, node, i, UseInfo::none());
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn visit_unused_propagate(this: *mut Self, node: *mut Node, use_: UseInfo) {
        let first_effect_index = NodeProperties::first_effect_index(node);
        for i in 0..first_effect_index {
            Self::process_input(this, node, i, use_);
        }
        Self::process_remaining_inputs_propagate(this, node, first_effect_index);
        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
            trace!(c"disconnecting unused #%d:%s\n".as_ptr(), Node::id(node), Operator::mnemonic(Node::op(node)));
            Self::disconnect_from_effect_and_control(this, node);
            Node::null_all_inputs(node); // Node is now dead.
            Self::defer_replacement(
                this,
                node,
                TFGraph::new_node_2(Self::graph(this), CommonOperatorBuilder::plug(Self::common(this))),
            );
        }
    }

    #[inline]
    pub unsafe fn visit_binop_use_info_propagate(
        this: *mut Self,
        node: *mut Node,
        left_use: UseInfo,
        right_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    ) {
        // DCHECK_EQ(2, node->op()->value_input_count());
        Self::process_input(this, node, 0, left_use);
        Self::process_input(this, node, 1, right_use);
        let mut i: i32 = 2;
        while i < Node::input_count(node) {
            Self::enqueue_input_with_use_info(this, node, i, UseInfo::none());
            i += 1;
        }
        Self::set_output(this, node, output, restriction_type);
    }

    #[inline]
    pub unsafe fn visit_unop_propagate(
        this: *mut Self,
        node: *mut Node,
        input_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    ) {
        // DCHECK_EQ(1, node->op()->value_input_count());
        Self::process_input(this, node, 0, input_use);
        Self::process_remaining_inputs_propagate(this, node, 1);
        Self::set_output(this, node, output, restriction_type);
    }

    /// Infer representation for phi-like nodes.
    #[inline]
    pub unsafe fn get_output_info_for_phi(this: *mut Self, type_: Type, use_: Truncation) -> MachineRepresentation {
        // Compute the representation.
        if Type::is(&raw const type_, Type::none()) {
            return MachineRepresentation::None;
        } else if Type::is(&raw const type_, Type::signed32()) || Type::is(&raw const type_, Type::unsigned32()) {
            return MachineRepresentation::Word32;
        } else if Type::is(&raw const type_, Type::number_or_oddball())
            && use_.is_used_as_word32()
            && !use_.check_safe_integer()
        {
            return MachineRepresentation::Word32;
        } else if Type::is(&raw const type_, Type::boolean()) {
            return MachineRepresentation::Bit;
        } else if Type::is(&raw const type_, Type::number_or_oddball()) && use_.truncates_oddball_and_bigint_to_number()
        {
            return MachineRepresentation::Float64;
        } else if Type::is(&raw const type_, Type::union_(Type::signed_small(), Type::nan(), Self::zone(this))) {
            // TODO(turbofan): For Phis that return either NaN or some Smi, it's
            // beneficial to not go all the way to double, unless the uses are
            // double uses. For tagging that just means some potentially expensive
            // allocation code; we might want to do the same for -0 as well?
            return MachineRepresentation::Tagged;
        } else if Type::is(&raw const type_, (*TypeCache::get()).additive_safe_integer_feedback)
            && is64()
            && use_.check_safe_integer()
        {
            return MachineRepresentation::Word64;
        } else if Type::is(&raw const type_, Type::number()) {
            return MachineRepresentation::Float64;
        } else if Type::is(&raw const type_, Type::bigint()) && is64() && use_.is_used_as_word64() {
            return MachineRepresentation::Word64;
        } else if Type::is(&raw const type_, Type::external_pointer())
            || Type::is(&raw const type_, Type::sandboxed_pointer())
        {
            return MachineType::PointerRepresentation();
        }
        MachineRepresentation::Tagged
    }

    #[inline]
    pub unsafe fn visit_call_propagate(this: *mut Self, node: *mut Node, lowering: *mut SimplifiedLowering) {
        let call_descriptor = call_descriptor_of(Node::op(node));
        let params = CallDescriptor::parameter_count(call_descriptor) as i32;
        let value_input_count = Operator::value_input_count(Node::op(node));
        // DCHECK_GT(value_input_count, 0);
        // DCHECK_GE(value_input_count, params);
        // The target of the call.
        Self::process_input(this, node, 0, UseInfo::any());
        // For the parameters (indexes [1, ..., params]), propagate representation
        // information from call descriptor.
        let mut i: i32 = 1;
        while i <= params {
            Self::process_input(
                this,
                node,
                i,
                truncating_use_info_from_representation(
                    CallDescriptor::get_input_type(call_descriptor, i as usize).representation(),
                    &Type::any(),
                ),
            );
            i = i.wrapping_add(1);
        }
        // Rest of the value inputs.
        for i in params.wrapping_add(1)..value_input_count {
            Self::process_input(this, node, i, UseInfo::any_tagged());
        }
        // Effect and Control.
        Self::process_remaining_inputs_propagate(this, node, value_input_count);
        if CallDescriptor::return_count(call_descriptor) > 0 {
            Self::set_output(
                this,
                node,
                CallDescriptor::get_return_type(call_descriptor, 0).representation(),
                Type::any(),
            );
        } else {
            Self::set_output(this, node, MachineRepresentation::Tagged, Type::any());
        }
    }

    #[inline]
    pub unsafe fn mask_shift_operand(this: *mut Self, node: *mut Node, rhs_type: Type) {
        if !Type::is(&raw const rhs_type, (*(*this).type_cache).zero_to_thirty_one) {
            let rhs = NodeProperties::get_value_input(node, 1);
            Node::replace_input(
                node,
                1,
                TFGraph::new_node_with_2_nodes(
                    Self::graph(this),
                    MachineOperatorBuilder::word32_and(MachineGraph::machine((*this).jsgraph as *const MachineGraph)),
                    rhs,
                    MachineGraph::int32_constant((*this).jsgraph as *mut MachineGraph, 0x1F),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn deopt_value_semantic_of(type_: Type) -> MachineSemantic {
        // We only need signedness to do deopt correctly.
        if Type::is(&raw const type_, Type::signed32()) {
            MachineSemantic::Int32
        } else if Type::is(&raw const type_, Type::unsigned32()) {
            MachineSemantic::Uint32
        } else {
            MachineSemantic::Any
        }
    }

    #[inline]
    pub unsafe fn deopt_machine_type_of(rep: MachineRepresentation, type_: Type) -> MachineType {
        if type_.is_none() {
            return MachineType::None_();
        }
        // Do not distinguish between various Tagged variations.
        if is_any_tagged(rep) {
            return MachineType::AnyTagged();
        }
        if matches!(rep, MachineRepresentation::Word64) {
            if Type::is(&raw const type_, Type::signed_bigint64()) {
                return MachineType::SignedBigInt64();
            }
            if Type::is(&raw const type_, Type::unsigned_bigint64()) {
                return MachineType::UnsignedBigInt64();
            }
            if Type::is(&raw const type_, Type::bigint()) {
                return MachineType::AnyTagged();
            }
            rt::dcheck!(Type::is(&raw const type_, (*TypeCache::get()).safe_integer));
            return MachineType::with_representation(rep, MachineSemantic::Int64);
        }
        let machine_type = MachineType::with_representation(rep, Self::deopt_value_semantic_of(type_));
        rt::dcheck!(
            !matches!(machine_type.representation(), MachineRepresentation::Word32)
                || (matches!(machine_type.semantic(), MachineSemantic::Int32)
                    || matches!(machine_type.semantic(), MachineSemantic::Uint32))
        );
        rt::dcheck!(
            !matches!(machine_type.representation(), MachineRepresentation::Bit)
                || Type::is(&raw const type_, Type::boolean())
        );
        machine_type
    }

    #[inline]
    pub unsafe fn visit_state_values_propagate(this: *mut Self, node: *mut Node) {
        // If the state_values' first input is the receiver, it needs to be converted
        // to tagged, such that we don't need to allocate when computing stack
        // traces.
        // TODO(nicohartmann): This is only relevant for lazy frames, but there is
        // currently no easy way to tell if a frame is eager or lazy; fix.
        let mut first_input_is_receiver = false;
        let range = Node::uses(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            if matches!(Node::opcode(use_), IrOpcodeValue::FrameState) {
                let frame_state = FrameState::new(use_);
                match FrameStateInfo::type_(frame_state.frame_state_info()) {
                    FrameStateType::UnoptimizedFunction
                    | FrameStateType::JavaScriptBuiltinContinuation
                    | FrameStateType::JavaScriptBuiltinContinuationWithCatch => {
                        if Node::input_count(use_) > FrameState::FRAME_STATE_PARAMETERS_INPUT
                            && Node::input_at(use_, FrameState::FRAME_STATE_PARAMETERS_INPUT) == node
                        {
                            first_input_is_receiver = true;
                        }
                    }
                    _ => {}
                }
            }
            UsesConstIterator::inc(&raw mut begin);
        }
        if Self::propagate::<{ Phase::PROPAGATE as u32 }>() {
            let mut i: i32 = 0;
            if first_input_is_receiver {
                Self::enqueue_input_with_use_info(this, node, i, UseInfo::any_tagged());
                i = i.wrapping_add(1);
            }
            while i < Node::input_count(node) {
                if is_large_bigint(Self::type_of(this, Node::input_at(node, i))) {
                    // BigInt64s are rematerialized in deoptimization. The other BigInts
                    // must be rematerialized before deoptimization. By propagating an
                    // any_tagged use, the RepresentationChanger is going to insert the
                    // necessary conversions.
                    Self::enqueue_input_with_use_info(this, node, i, UseInfo::any_tagged());
                } else if is_load_float16_array_element(Node::input_at(node, i)) {
                    // Loads from Float16Arrays are raw bits as word16s but have the
                    // Number type, since not all archs have native float16
                    // representation. Rematerialize them as float64s in deoptimization.
                    Self::enqueue_input_with_use_info(this, node, i, UseInfo::float64());
                } else {
                    Self::enqueue_input_with_use_info(this, node, i, UseInfo::any());
                }
                i += 1;
            }
        } else if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
            let zone = MachineGraph::zone((*this).jsgraph as *const MachineGraph);
            let types = Zone::make(zone, ZoneVector::<MachineType>::with_size(Node::input_count(node) as usize, zone));
            let mut i: i32 = 0;
            if first_input_is_receiver {
                let receiver = Node::input_at(node, 0);
                Self::convert_input(this, node, 0, UseInfo::any_tagged(), Type::invalid());
                *ZoneVector::index_mut(types, i as usize) =
                    Self::deopt_machine_type_of(MachineRepresentation::Tagged, Self::type_of(this, receiver));
                i = i.wrapping_add(1);
            }
            while i < Node::input_count(node) {
                let input = Node::input_at(node, i);
                let mut input_rep = RepresentationSelectorNodeInfo::representation(Self::get_info(this, input));
                if is_large_bigint(Self::type_of(this, input)) {
                    Self::convert_input(this, node, i, UseInfo::any_tagged(), Type::invalid());
                } else if is_load_float16_array_element(input) {
                    Self::convert_input(this, node, i, UseInfo::float64(), Type::invalid());
                    input_rep = MachineRepresentation::Float64;
                }
                *ZoneVector::index_mut(types, i as usize) =
                    Self::deopt_machine_type_of(input_rep, Self::type_of(this, input));
                i += 1;
            }
            let mask = sparse_input_mask_of(Node::op(node));
            Self::change_op(this, node, CommonOperatorBuilder::typed_state_values(Self::common(this), types, mask));
        }
        Self::set_output(this, node, MachineRepresentation::Tagged, Type::any());
    }

    #[inline]
    pub unsafe fn visit_frame_state_propagate(this: *mut Self, node: FrameState) {
        // DCHECK_EQ(5, node->op()->value_input_count());
        // DCHECK_EQ(1, OperatorProperties::get_frame_state_input_count(node->op()));
        // DCHECK_EQ(FrameState::kFrameStateInputCount, node->InputCount());
        Self::process_input(
            this,
            node.base.base.to_node_ptr(),
            FrameState::FRAME_STATE_PARAMETERS_INPUT,
            UseInfo::any_tagged(),
        );
        Self::process_input(
            this,
            node.base.base.to_node_ptr(),
            FrameState::FRAME_STATE_LOCALS_INPUT,
            UseInfo::any_tagged(),
        );
        // Accumulator is a special flower - we need to remember its type in
        // a singleton typed-state-values node (as if it was a singleton
        // state-values node).
        let mut accumulator = node.stack();
        if Self::propagate::<{ Phase::PROPAGATE as u32 }>() {
            if is_large_bigint(Self::type_of(this, accumulator)) {
                Self::enqueue_input_with_use_info(
                    this,
                    node.base.base.to_node_ptr(),
                    FrameState::FRAME_STATE_STACK_INPUT,
                    UseInfo::any_tagged(),
                );
            } else if is_load_float16_array_element(accumulator) {
                Self::enqueue_input_with_use_info(
                    this,
                    node.base.base.to_node_ptr(),
                    FrameState::FRAME_STATE_STACK_INPUT,
                    UseInfo::float64(),
                );
            } else {
                Self::enqueue_input_with_use_info(
                    this,
                    node.base.base.to_node_ptr(),
                    FrameState::FRAME_STATE_STACK_INPUT,
                    UseInfo::any(),
                );
            }
        } else if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
            let mut accumulator_rep = RepresentationSelectorNodeInfo::representation(Self::get_info(this, accumulator));
            let accumulator_type = Self::type_of(this, accumulator);
            if is_large_bigint(accumulator_type) {
                Self::convert_input(
                    this,
                    node.base.base.to_node_ptr(),
                    FrameState::FRAME_STATE_STACK_INPUT,
                    UseInfo::any_tagged(),
                    Type::invalid(),
                );
                accumulator = node.stack();
            } else if is_load_float16_array_element(accumulator) {
                Self::convert_input(
                    this,
                    node.base.base.to_node_ptr(),
                    FrameState::FRAME_STATE_STACK_INPUT,
                    UseInfo::float64(),
                    Type::invalid(),
                );
                accumulator = node.stack();
                accumulator_rep = MachineRepresentation::Float64;
            }
            let zone = MachineGraph::zone((*this).jsgraph as *const MachineGraph);
            if accumulator == JSGraph::optimized_out_constant((*this).jsgraph).to_node_ptr() {
                Node::replace_input(
                    node.base.base.arrow(),
                    FrameState::FRAME_STATE_STACK_INPUT,
                    JSGraph::single_dead_typed_state_values((*this).jsgraph).to_node_ptr(),
                );
            } else {
                let types = Zone::make(zone, ZoneVector::<MachineType>::with_size(1, zone));
                *ZoneVector::index_mut(types, 0) = Self::deopt_machine_type_of(accumulator_rep, accumulator_type);
                Node::replace_input(
                    node.base.base.arrow(),
                    FrameState::FRAME_STATE_STACK_INPUT,
                    TFGraph::new_node_with_node(
                        MachineGraph::graph((*this).jsgraph as *const MachineGraph),
                        CommonOperatorBuilder::typed_state_values(Self::common(this), types, SparseInputMask::dense()),
                        node.stack(),
                    ),
                );
            }
        }
        Self::process_input(
            this,
            node.base.base.to_node_ptr(),
            FrameState::FRAME_STATE_CONTEXT_INPUT,
            UseInfo::any_tagged(),
        );
        Self::process_input(
            this,
            node.base.base.to_node_ptr(),
            FrameState::FRAME_STATE_FUNCTION_INPUT,
            UseInfo::any_tagged(),
        );
        Self::process_input(
            this,
            node.base.base.to_node_ptr(),
            FrameState::FRAME_STATE_OUTER_STATE_INPUT,
            UseInfo::any_tagged(),
        );
        Self::set_output(this, node.base.base.to_node_ptr(), MachineRepresentation::Tagged, Type::any());
    }

    #[inline]
    pub unsafe fn visit_object_state_propagate(this: *mut Self, node: *mut Node) {
        if Self::propagate::<{ Phase::PROPAGATE as u32 }>() {
            let mut i: i32 = 0;
            while i < Node::input_count(node) {
                if is_large_bigint(Self::type_of(this, Node::input_at(node, i))) {
                    Self::enqueue_input_with_use_info(this, node, i, UseInfo::any_tagged());
                } else if is_load_float16_array_element(Node::input_at(node, i)) {
                    Self::enqueue_input_with_use_info(this, node, i, UseInfo::float64());
                } else {
                    Self::enqueue_input_with_use_info(this, node, i, UseInfo::any());
                }
                i += 1;
            }
        } else if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
            let zone = MachineGraph::zone((*this).jsgraph as *const MachineGraph);
            let types = Zone::make(zone, ZoneVector::<MachineType>::with_size(Node::input_count(node) as usize, zone));
            let mut i: i32 = 0;
            while i < Node::input_count(node) {
                let input = Node::input_at(node, i);
                let mut input_rep = RepresentationSelectorNodeInfo::representation(Self::get_info(this, input));
                if is_large_bigint(Self::type_of(this, input)) {
                    Self::convert_input(this, node, i, UseInfo::any_tagged(), Type::invalid());
                } else if is_load_float16_array_element(input) {
                    Self::convert_input(this, node, i, UseInfo::float64(), Type::invalid());
                    input_rep = MachineRepresentation::Float64;
                }
                *ZoneVector::index_mut(types, i as usize) =
                    Self::deopt_machine_type_of(input_rep, Self::type_of(this, input));
                i += 1;
            }
            Self::change_op(
                this,
                node,
                CommonOperatorBuilder::typed_object_state(Self::common(this), object_id_of(Node::op(node)), types),
            );
        }
        Self::set_output(this, node, MachineRepresentation::Tagged, Type::any());
    }

    #[inline]
    pub unsafe fn int32_op(this: *mut Self, node: *mut Node) -> *const Operator {
        RepresentationChanger::int32_operator_for((*this).changer, Node::opcode(node))
    }

    #[inline]
    pub unsafe fn int32_overflow_op(this: *mut Self, node: *mut Node) -> *const Operator {
        RepresentationChanger::int32_overflow_operator_for((*this).changer, Node::opcode(node))
    }

    #[inline]
    pub unsafe fn additive_safe_integer_overflow_op(this: *mut Self, node: *mut Node) -> *const Operator {
        RepresentationChanger::additive_safe_integer_overflow_operator_for((*this).changer, Node::opcode(node))
    }

    #[inline]
    pub unsafe fn int64_op(this: *mut Self, node: *mut Node) -> *const Operator {
        RepresentationChanger::int64_operator_for((*this).changer, Node::opcode(node))
    }

    #[inline]
    pub unsafe fn int64_overflow_op(this: *mut Self, node: *mut Node) -> *const Operator {
        RepresentationChanger::int64_overflow_operator_for((*this).changer, Node::opcode(node))
    }

    #[inline]
    pub unsafe fn bigint_op(this: *mut Self, node: *mut Node) -> *const Operator {
        RepresentationChanger::bigint_operator_for((*this).changer, Node::opcode(node))
    }

    #[inline]
    pub unsafe fn uint32_op(this: *mut Self, node: *mut Node) -> *const Operator {
        RepresentationChanger::uint32_operator_for((*this).changer, Node::opcode(node))
    }

    #[inline]
    pub unsafe fn uint32_overflow_op(this: *mut Self, node: *mut Node) -> *const Operator {
        RepresentationChanger::uint32_overflow_operator_for((*this).changer, Node::opcode(node))
    }

    #[inline]
    pub unsafe fn float64_op(this: *mut Self, node: *mut Node) -> *const Operator {
        RepresentationChanger::float64_operator_for((*this).changer, Node::opcode(node))
    }

    #[inline]
    pub unsafe fn write_barrier_kind_for(
        this: *mut Self,
        base_taggedness: BaseTaggedness,
        field_representation: MachineRepresentation,
        field_type: Type,
        value_representation: MachineRepresentation,
        value: *mut Node,
    ) -> WriteBarrierKind {
        if can_be_trusted_pointer(field_representation) {
            return WriteBarrierKind::TrustedPointerWriteBarrier;
        } else if matches!(base_taggedness, BaseTaggedness::TaggedBase) && can_be_tagged_pointer(field_representation) {
            let value_type = NodeProperties::get_type(value);
            if !matches!(field_representation, MachineRepresentation::TaggedPointer)
                && matches!(value_representation, MachineRepresentation::TaggedSigned)
            {
                // Write barriers are only for stores of heap objects. Stores to
                // TaggedPointer fields convert TaggedSigned inputs into HeapNumbers
                // during ProcessInput, so they still require a write barrier.
                return WriteBarrierKind::NoWriteBarrier;
            }
            if Type::is(&raw const field_type, Type::boolean_or_null_or_undefined())
                || Type::is(&raw const value_type, Type::boolean_or_null_or_undefined())
            {
                // Write barriers are not necessary when storing true, false, null or
                // undefined, because these special oddballs are always in the root set.
                return WriteBarrierKind::NoWriteBarrier;
            }
            if value_type.is_heap_constant() {
                let mut root_index = RootIndex::UndefinedValue;
                let roots_table = Isolate::roots_table(JSGraph::isolate((*this).jsgraph)) as *const RootsTable;
                if RootsTable::is_root_handle(
                    roots_table,
                    HeapConstantType::value(Type::as_heap_constant(&raw const value_type)),
                    &raw mut root_index,
                ) {
                    if RootsTable::is_immortal_immovable(root_index) {
                        // Write barriers are unnecessary for immortal immovable roots.
                        return WriteBarrierKind::NoWriteBarrier;
                    }
                }
            }
            if matches!(field_representation, MachineRepresentation::TaggedPointer)
                || matches!(value_representation, MachineRepresentation::TaggedPointer)
            {
                // Write barriers for heap objects are cheaper.
                return WriteBarrierKind::PointerWriteBarrier;
            }
            let m = NumberMatcher::new(value);
            if ValueMatcher::has_resolved_value(&raw const m.base) {
                if is_smi_double(*ValueMatcher::resolved_value(&raw const m.base)) {
                    // Storing a smi doesn't need a write barrier.
                    return WriteBarrierKind::NoWriteBarrier;
                }
                // The NumberConstant will be represented as HeapNumber.
                return WriteBarrierKind::PointerWriteBarrier;
            }
            return WriteBarrierKind::FullWriteBarrier;
        }
        WriteBarrierKind::NoWriteBarrier
    }

    #[inline]
    pub unsafe fn write_barrier_kind_for_i32(
        this: *mut Self,
        base_taggedness: BaseTaggedness,
        field_representation: MachineRepresentation,
        field_offset: i32,
        field_type: Type,
        value_representation: MachineRepresentation,
        value: *mut Node,
    ) -> WriteBarrierKind {
        let mut write_barrier_kind = Self::write_barrier_kind_for(
            this,
            base_taggedness,
            field_representation,
            field_type,
            value_representation,
            value,
        );
        if !matches!(write_barrier_kind, WriteBarrierKind::NoWriteBarrier) {
            if matches!(base_taggedness, BaseTaggedness::TaggedBase)
                && field_offset as usize == offset_of!(HeapObject, map)
            {
                write_barrier_kind = WriteBarrierKind::MapWriteBarrier;
            }
        }
        write_barrier_kind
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
    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified((*this).jsgraph)
    }

    #[inline]
    pub unsafe fn change_to_int32_overflow_op(this: *mut Self, node: *mut Node) {
        Self::change_op(this, node, Self::int32_overflow_op(this, node));
    }

    #[inline]
    pub unsafe fn change_to_uint32_overflow_op(this: *mut Self, node: *mut Node) {
        Self::change_op(this, node, Self::uint32_overflow_op(this, node));
    }

    #[inline]
    pub unsafe fn can_speculate_additive_safe_integer(this: *mut Self, node: *mut Node) -> bool {
        if !FlagValues::TURBOFAN_ADDITIVE_SAFE_INT_FEEDBACK.to_value() {
            return false;
        }
        matches!(number_operation_hint_of(Node::op(node)), NumberOperationHint::AdditiveSafeInteger)
    }

    #[inline]
    pub unsafe fn use_info_for_fast_api_call_argument(
        this: *mut Self,
        type_: CTypeInfo,
        repr: Int64Representation,
        feedback: *const FeedbackSource,
    ) -> UseInfo {
        let flags = type_.get_flags();
        if (flags & c_type_info_flags::ENFORCE_RANGE_BIT) != 0 || (flags & c_type_info_flags::CLAMP_BIT) != 0 {
            rt::dcheck!(!matches!(repr, Int64Representation::BigInt));
            // If the parameter is marked as `kEnforceRange` or `CLAMP_BIT`, then
            // special type conversion gets added explicitly to the generated
            // code. Therefore it is sufficient here to only require here that the
            // value is a Float64, even though the C++ signature actually asks for
            // an `int32_t`.
            return UseInfo::checked_number_as_float64(IdentifyZeros::IdentifyZeros, *feedback);
        }
        match type_.get_type() {
            c_type_info_type::VOID | c_type_info_type::UINT8 => {
                unreachable!();
            }
            c_type_info_type::BOOL => return UseInfo::bool(),
            c_type_info_type::INT32 | c_type_info_type::UINT32 => return UseInfo::checked_number_as_word32(*feedback),
            // TODO(mslekova): We deopt for unsafe integers, but ultimately we
            // want to make this less restrictive in order to stay on the fast
            // path.
            c_type_info_type::INT64 => {
                if matches!(repr, Int64Representation::BigInt) {
                    return UseInfo::checked_bigint_truncating_word64(*feedback);
                } else if matches!(repr, Int64Representation::Number) {
                    return UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, *feedback);
                } else {
                    unreachable!();
                }
            }
            c_type_info_type::UINT64 => {
                if matches!(repr, Int64Representation::BigInt) {
                    return UseInfo::checked_bigint_truncating_word64(*feedback);
                } else if matches!(repr, Int64Representation::Number) {
                    return UseInfo::checked_unsigned64_as_word64(IdentifyZeros::IdentifyZeros, *feedback);
                } else {
                    unreachable!();
                }
            }
            c_type_info_type::ANY => {
                return UseInfo::checked_signed64_as_word64(IdentifyZeros::IdentifyZeros, *feedback);
            }
            c_type_info_type::FLOAT32 | c_type_info_type::FLOAT64 => {
                return UseInfo::checked_number_as_float64(IdentifyZeros::DistinguishZeros, *feedback);
            }
            c_type_info_type::POINTER
            | c_type_info_type::V8_VALUE
            | c_type_info_type::SEQ_ONE_BYTE_STRING
            | c_type_info_type::API_OBJECT => return UseInfo::any_tagged(),
            _ => {}
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn visit_fast_api_call_propagate(this: *mut Self, node: *mut Node, lowering: *mut SimplifiedLowering) {
        let op_params = fast_api_call_parameters_of(Node::op(node));
        // We only consider the first function signature here. In case of function
        // overloads, we only support the case of two functions that differ for one
        // argument, which must be a JSArray in one function and a TypedArray in the
        // other function, and both JSArrays and TypedArrays have the same UseInfo
        // UseInfo::any_tagged(). All the other argument types must match.
        let c_signature = FastApiCallParameters::c_function(op_params).signature;
        let c_arg_count = (*c_signature).argument_count() as i32;
        let call_descriptor = FastApiCallParameters::descriptor(op_params);
        // Arguments for CallApiCallbackOptimizedXXX builtin (including context)
        // plus JS arguments (including receiver).
        let slow_arg_count = CallDescriptor::parameter_count(call_descriptor) as i32;
        let value_input_count = Operator::value_input_count(Node::op(node));
        check_eq!(
            FastApiCallNode::arity_for_argc(c_arg_count, slow_arg_count),
            value_input_count,
            c"FastApiCallNode::ArityForArgc(c_arg_count, slow_arg_count) == value_input_count"
        );
        FastApiCallNode::new(node);
        // Propagate representation information from TypeInfo.
        let mut cursor: i32 = 0;
        for i in 0..c_arg_count {
            let use_info = Self::use_info_for_fast_api_call_argument(
                this,
                *CFunctionInfo::argument_info(c_signature, i as u32),
                (*c_signature).get_int64_representation(),
                FastApiCallParameters::feedback(op_params),
            );
            Self::process_input(this, node, cursor, use_info);
            cursor = cursor.wrapping_add(1);
        }
        // Callback data for fast call.
        // DCHECK_EQ(n.callback_data_index(), cursor);
        Self::process_input(this, node, cursor, UseInfo::any_tagged());
        cursor = cursor.wrapping_add(1);
        // The call code for the slow call.
        Self::process_input(this, node, cursor, UseInfo::any_tagged());
        cursor = cursor.wrapping_add(1);
        // For the slow builtin parameters (indexes [1, ..., params]), propagate
        // representation information from call descriptor.
        let mut i: i32 = 1;
        while i <= slow_arg_count {
            Self::process_input(
                this,
                node,
                cursor,
                truncating_use_info_from_representation(
                    CallDescriptor::get_input_type(call_descriptor, i as usize).representation(),
                    &Type::any(),
                ),
            );
            cursor = cursor.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        // Visit frame state input as tagged.
        // DCHECK_EQ(n.FrameStateIndex(), cursor);
        Self::process_input(this, node, cursor, UseInfo::any_tagged());
        cursor = cursor.wrapping_add(1);
        // DCHECK_EQ(cursor, value_input_count);
        // Effect and Control.
        Self::process_remaining_inputs_propagate(this, node, value_input_count);
        let return_type = *CFunctionInfo::return_info(FastApiCallParameters::c_function(op_params).signature);
        match return_type.get_type() {
            c_type_info_type::BOOL => {
                Self::set_output(this, node, MachineRepresentation::Bit, Type::any());
            }
            c_type_info_type::FLOAT32 => {
                Self::set_output(this, node, MachineRepresentation::Float32, Type::any());
            }
            c_type_info_type::FLOAT64 => {
                Self::set_output(this, node, MachineRepresentation::Float64, Type::any());
            }
            c_type_info_type::INT32 => {
                Self::set_output(this, node, MachineRepresentation::Word32, Type::any());
            }
            c_type_info_type::INT64 | c_type_info_type::UINT64 => {
                if matches!((*c_signature).get_int64_representation(), Int64Representation::BigInt) {
                    Self::set_output(this, node, MachineRepresentation::Word64, Type::any());
                    return;
                }
                // DCHECK_EQ(c_signature->get_int64_representation(), CFunctionInfo::Int64Representation::kNumber);
                Self::set_output(this, node, MachineRepresentation::Float64, Type::any());
            }
            c_type_info_type::SEQ_ONE_BYTE_STRING => {
                Self::set_output(this, node, MachineRepresentation::Tagged, Type::any());
            }
            c_type_info_type::UINT32 => {
                Self::set_output(this, node, MachineRepresentation::Word32, Type::any());
            }
            c_type_info_type::UINT8 => {
                Self::set_output(this, node, MachineRepresentation::Word8, Type::any());
            }
            c_type_info_type::ANY => {
                // This type is only supposed to be used for parameters, not returns.
                unreachable!();
            }
            c_type_info_type::POINTER
            | c_type_info_type::API_OBJECT
            | c_type_info_type::V8_VALUE
            | c_type_info_type::VOID => {
                Self::set_output(this, node, MachineRepresentation::Tagged, Type::any());
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn machine_type_for_wasm_return_type(type_: CanonicalValueType) -> MachineType {
        match type_.base.kind() {
            ValueKind::I32 => MachineType::Int32(),
            ValueKind::I64 => MachineType::Int64(),
            ValueKind::F32 => MachineType::Float32(),
            ValueKind::F64 => MachineType::Float64(),
            ValueKind::Ref | ValueKind::RefNull => MachineType::AnyTagged(),
            _ => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn use_info_for_js_wasm_call_argument(
        this: *mut Self,
        input: *mut Node,
        type_: CanonicalValueType,
        feedback: *const FeedbackSource,
    ) -> UseInfo {
        // If the input type is a Number or Oddball, we can directly convert the
        // input into the Wasm native type of the argument. If not, we return
        // UseInfo::any_tagged to signal that WasmWrapperGraphBuilder will need to
        // add Nodes to perform the conversion (in WasmWrapperGraphBuilder::from_js).
        match type_.base.kind() {
            ValueKind::I32 => UseInfo::checked_number_or_oddball_as_word32(*feedback),
            ValueKind::I64 => UseInfo::checked_bigint_truncating_word64(*feedback),
            ValueKind::F32 | ValueKind::F64 => {
                // For Float32, TruncateFloat64ToFloat32 will be inserted later in
                // WasmWrapperGraphBuilder::build_js_to_wasm_wrapper.
                UseInfo::checked_number_or_oddball_as_float64(IdentifyZeros::DistinguishZeros, *feedback)
            }
            ValueKind::Ref | ValueKind::RefNull => UseInfo::any_tagged(),
            _ => unreachable!(),
        }
    }

    /// Dispatching routine for visiting the node {node} with the usage {use}.
    /// Depending on the operator, propagate new usage info to the inputs.
    #[inline]
    pub unsafe fn visit_node_lower(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        TickCounter::tick_and_maybe_enter_safepoint((*this).tick_counter);
        if Self::lower::<{ Phase::LOWER as u32 }>() {
            // Kill non-effectful operations that have a None-type input and are thus
            // dead code. Otherwise we might end up lowering the operation in a way,
            // e.g. by replacing it with a constant, that cuts the dependency on a
            // deopting operation (the producer of the None type), possibly resulting
            // in a nonsense schedule.
            if Operator::effect_output_count(Node::op(node)) == 0
                && Operator::control_output_count(Node::op(node)) == 0
                && !matches!(Node::opcode(node), IrOpcodeValue::DeadValue)
                && !matches!(Node::opcode(node), IrOpcodeValue::StateValues)
                && !matches!(Node::opcode(node), IrOpcodeValue::FrameState)
                && !matches!(Node::opcode(node), IrOpcodeValue::Phi)
            {
                rt::object!(
                    SmallVector<*mut Node, 2>,
                    dead_inputs = <SmallVector<*mut Node, 2>>::construct::<{ INLINE_SIZE_2 }>()
                );
                let mut i: i32 = 0;
                while i < Operator::value_input_count(Node::op(node)) {
                    let input = Node::input_at(node, i);
                    if Self::type_of(this, input).is_none() {
                        SmallVector::push_back(dead_inputs, input);
                    }
                    i += 1;
                }
                if SmallVector::size(dead_inputs) > 0 {
                    let input_count = SmallVector::size(dead_inputs) as i32;
                    for i in 0..input_count {
                        Node::replace_input(node, i, *SmallVector::index_mut(dead_inputs, i as usize));
                    }
                    Node::trim_input_count(node, input_count);
                    Self::change_op(
                        this,
                        node,
                        CommonOperatorBuilder::dead_value(
                            Self::common(this),
                            RepresentationSelectorNodeInfo::representation(Self::get_info(this, node)),
                            input_count,
                        ),
                    );
                    RepresentationSelectorNodeInfo::set_feedback_type(Self::get_info(this, node), Type::none());
                    return;
                }
            } else {
                // If any of the node's inputs is Type::None(), we turn it into an
                // Unreachable, but keep all value inputs.
                rt::object!(
                    SmallVector<*mut Node, 2>,
                    dead_inputs = <SmallVector<*mut Node, 2>>::construct::<{ INLINE_SIZE_2 }>()
                );
                if Operator::value_output_count(Node::op(node)) > 0
                    && Operator::control_output_count(Node::op(node)) == 0
                    && !matches!(Node::opcode(node), IrOpcodeValue::Phi)
                    && !matches!(Node::opcode(node), IrOpcodeValue::DeadValue)
                    && !matches!(Node::opcode(node), IrOpcodeValue::StateValues)
                    && !matches!(Node::opcode(node), IrOpcodeValue::FrameState)
                {
                    let mut i: i32 = 0;
                    while i < Operator::value_input_count(Node::op(node)) {
                        let input = Node::input_at(node, i);
                        if Self::type_of(this, input).is_none() {
                            SmallVector::push_back(dead_inputs, input);
                        }
                        i += 1;
                    }
                    let dead_input_count = SmallVector::size(dead_inputs) as i32;
                    if dead_input_count > 0 {
                        // This node is already unreachable, so handle it depending on
                        // control edge.
                        if Operator::control_input_count(Node::op(node)) > 0 {
                            let effect_input = NodeProperties::get_effect_input(node, 0);
                            let control_input = NodeProperties::get_control_input(node, 0);
                            let unreachable = TFGraph::new_node_with_2_nodes(
                                Self::graph(this),
                                CommonOperatorBuilder::unreachable(Self::common(this)),
                                effect_input,
                                control_input,
                            );
                            replace_effect_control_uses(node, unreachable, control_input);
                            // Now turn this node into a DeadValue.
                            for i in 0..dead_input_count {
                                Node::replace_input(node, i, *SmallVector::index_mut(dead_inputs, i as usize));
                            }
                            Node::trim_input_count(node, dead_input_count);
                            Self::change_op(
                                this,
                                node,
                                CommonOperatorBuilder::dead_value(
                                    Self::common(this),
                                    RepresentationSelectorNodeInfo::representation(Self::get_info(this, node)),
                                    dead_input_count,
                                ),
                            );
                            return;
                        }
                    }
                }
                Self::insert_unreachable_if_necessary(this, node);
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
        if Operator::value_input_count(Node::op(node)) > 0
            && Operator::has_property(Node::op(node), OperatorProperty::Pure)
            && truncation.is_unused()
        {
            Self::visit_unused::<{ Phase::LOWER as u32 }>(this, node, UseInfo::none());
            return;
        }
        match Node::opcode(node) {
            // ------------------------------------------------------------------
            // Common operators.
            // ------------------------------------------------------------------
            IrOpcodeValue::Start => {
                // We use Start as a terminator for the frame state chain, so even
                // tho Start doesn't really produce a value, we have to say Tagged
                // here, otherwise the input conversion will fail.
                Self::visit_leaf::<{ Phase::LOWER as u32 }>(this, node, MachineRepresentation::Tagged);
            }
            IrOpcodeValue::Parameter => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::none(),
                    Linkage::get_parameter_type(Self::linkage(this), parameter_index_of(Node::op(node)))
                        .representation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::Int32Constant => {
                // DCHECK_EQ(0, node->InputCount());
                Self::set_output_lower(this, node, MachineRepresentation::Word32, Type::any());
                // DCHECK(NodeProperties::GetType(node).Is(Type::machine()));
                if Self::verification_enabled(this) {
                    // During lowering, SimplifiedLowering generates Int32Constants which
                    // need to be treated differently by the verifier than the
                    // Int32Constants introduced explicitly in machine graphs. To be able
                    // to distinguish them, we record those that are being visited here
                    // because they were generated before SimplifiedLowering.
                    if Self::propagate::<{ Phase::LOWER as u32 }>() {
                        SimplifiedLoweringVerifier::record_machine_uses_of_constant(
                            (*this).verifier,
                            node,
                            Node::uses(node),
                        );
                    }
                }
            }
            IrOpcodeValue::Int64Constant => {
                Self::visit_leaf::<{ Phase::LOWER as u32 }>(this, node, MachineRepresentation::Word64);
            }
            IrOpcodeValue::ExternalConstant => {
                Self::visit_leaf::<{ Phase::LOWER as u32 }>(this, node, MachineType::PointerRepresentation());
            }
            IrOpcodeValue::NumberConstant => {
                let value = *op_parameter::<f64, OpEqualToF64, OpHashF64>(Node::op(node));
                let mut value_as_int: i32 = 0;
                if double_to_smi_integer(value, &raw mut value_as_int) {
                    Self::visit_leaf::<{ Phase::LOWER as u32 }>(this, node, MachineRepresentation::TaggedSigned);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        let smi = bit_cast::<isize, _>(&Smi::from_int(value_as_int));
                        let constant = Self::insert_type_override_for_verifier(
                            this,
                            &NodeProperties::get_type(node),
                            MachineGraph::int_ptr_constant(
                                SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                smi,
                            ),
                        );
                        Self::defer_replacement(this, node, constant);
                    }
                    return;
                }
                Self::visit_leaf::<{ Phase::LOWER as u32 }>(this, node, MachineRepresentation::Tagged);
            }
            IrOpcodeValue::HeapConstant => {
                Self::visit_leaf::<{ Phase::LOWER as u32 }>(this, node, MachineRepresentation::TaggedPointer);
            }
            IrOpcodeValue::TrustedHeapConstant => {
                Self::visit_leaf::<{ Phase::LOWER as u32 }>(this, node, MachineRepresentation::TaggedPointer);
            }
            IrOpcodeValue::PointerConstant => {
                Self::visit_leaf::<{ Phase::LOWER as u32 }>(this, node, MachineType::PointerRepresentation());
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    let value = *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(Node::op(node));
                    Self::defer_replacement(
                        this,
                        node,
                        MachineGraph::int_ptr_constant(
                            SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                            value,
                        ),
                    );
                }
            }
            IrOpcodeValue::Branch => {
                let p = branch_parameters_of(Node::op(node));
                if matches!((*p).semantics(), BranchSemantics::Machine) {
                    // If this is a machine branch, the condition is a machine operator,
                    // so we enter machine branch here.
                    Self::process_input_lower(this, node, 0, UseInfo::any());
                } else {
                    // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
                    Self::process_input_lower(this, node, 0, UseInfo::bool());
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            CommonOperatorBuilder::branch(Self::common(this), (*p).hint(), BranchSemantics::Machine),
                        );
                    }
                }
                Self::enqueue_input(this, node, NodeProperties::first_control_index(node));
            }
            IrOpcodeValue::Switch => {
                Self::process_input_lower(this, node, 0, UseInfo::truncating_word32());
                Self::enqueue_input(this, node, NodeProperties::first_control_index(node));
            }
            IrOpcodeValue::Select => {
                let p = select_parameters_of(Node::op(node));
                if matches!((*p).semantics(), BranchSemantics::Machine) {
                    // If this is a machine select, all inputs are machine operators.
                    Self::process_input_lower(this, node, 0, UseInfo::any());
                    Self::process_input_lower(this, node, 1, UseInfo::any());
                    Self::process_input_lower(this, node, 2, UseInfo::any());
                    Self::set_output_lower(this, node, (*p).representation(), Type::any());
                } else {
                    Self::visit_select::<{ Phase::LOWER as u32 }>(this, node, truncation, lowering);
                }
            }
            IrOpcodeValue::Phi => {
                Self::visit_phi::<{ Phase::LOWER as u32 }>(this, node, truncation, lowering);
            }
            IrOpcodeValue::Call => {
                Self::visit_call::<{ Phase::LOWER as u32 }>(this, node, lowering);
            }
            IrOpcodeValue::Assert => {
                let p = assert_parameters_of(Node::op(node));
                if matches!(AssertParameters::semantics(p), BranchSemantics::Machine) {
                    // If this is a machine condition already, we don't need to do
                    // anything.
                    Self::process_input_lower(this, node, 0, UseInfo::any());
                } else {
                    // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
                    Self::process_input_lower(this, node, 0, UseInfo::bool());
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            CommonOperatorBuilder::assert(
                                Self::common(this),
                                BranchSemantics::Machine,
                                AssertParameters::condition_string(p),
                                AssertParameters::file(p),
                                AssertParameters::line(p),
                            ),
                        );
                    }
                }
                Self::enqueue_input(this, node, NodeProperties::first_control_index(node));
            }
            // ------------------------------------------------------------------
            // JavaScript operators.
            // ------------------------------------------------------------------
            IrOpcodeValue::JSToNumber | IrOpcodeValue::JSToNumberConvertBigInt | IrOpcodeValue::JSToNumeric => {
                // DCHECK(NodeProperties::GetType(node).Is(Type::Union(Type::BigInt(), Type::number_or_oddball(),
                //     graph()->zone())));
                Self::visit_inputs_lower(this, node);
                // TODO(bmeurer): Optimize somewhat based on input type?
                if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                    Self::set_output_lower(this, node, MachineRepresentation::Word32, Type::any());
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        SimplifiedLowering::do_js_to_number_or_numeric_truncates_to_word32(lowering, node, this);
                    }
                } else if truncation.truncates_oddball_and_bigint_to_number() {
                    Self::set_output_lower(this, node, MachineRepresentation::Float64, Type::any());
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        SimplifiedLowering::do_js_to_number_or_numeric_truncates_to_float64(lowering, node, this);
                    }
                } else {
                    Self::set_output_lower(this, node, MachineRepresentation::Tagged, Type::any());
                }
            }
            IrOpcodeValue::JSToBigInt | IrOpcodeValue::JSToBigIntConvertNumber => {
                Self::visit_inputs_lower(this, node);
                Self::set_output_lower(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            // ------------------------------------------------------------------
            // Simplified operators.
            // ------------------------------------------------------------------
            IrOpcodeValue::ToBoolean => {
                if truncation.is_used_as_bool() {
                    Self::process_input_lower(this, node, 0, UseInfo::bool());
                    Self::set_output_lower(this, node, MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    Self::visit_inputs_lower(this, node);
                    Self::set_output_lower(this, node, MachineRepresentation::TaggedPointer, Type::any());
                }
            }
            IrOpcodeValue::BooleanNot => {
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    let input_info = Self::get_info(this, Node::input_at(node, 0));
                    if matches!(RepresentationSelectorNodeInfo::representation(input_info), MachineRepresentation::Bit)
                    {
                        // boolean_not(x: kRepBit) => Word32Equal(x, #0)
                        Node::append_input(
                            node,
                            MachineGraph::zone((*this).jsgraph as *const MachineGraph),
                            MachineGraph::int32_constant((*this).jsgraph as *mut MachineGraph, 0),
                        );
                        Self::change_op(
                            this,
                            node,
                            MachineOperatorBuilder::word32_equal(SimplifiedLowering::machine(lowering)),
                        );
                    } else if can_be_tagged_pointer(RepresentationSelectorNodeInfo::representation(input_info)) {
                        // boolean_not(x: kRepTagged) => TaggedEqual(x, #false)
                        Node::append_input(
                            node,
                            MachineGraph::zone((*this).jsgraph as *const MachineGraph),
                            JSGraph::false_constant((*this).jsgraph).to_node_ptr(),
                        );
                        Self::change_op(
                            this,
                            node,
                            MachineOperatorBuilder::tagged_equal(SimplifiedLowering::machine(lowering)),
                        );
                    } else {
                        // DCHECK(type_of(node->input_at(0)).is_none());
                        Self::defer_replacement(
                            this,
                            node,
                            MachineGraph::int32_constant(SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph, 0),
                        );
                    }
                } else {
                    // No input representation requirement; adapt during lowering.
                    Self::process_input_lower(this, node, 0, UseInfo::any_truncating_to_bool());
                    Self::set_output_lower(this, node, MachineRepresentation::Bit, Type::any());
                }
            }
            IrOpcodeValue::NumberEqual => {
                let lhs_type = Self::type_of(this, Node::input_at(node, 0));
                let rhs_type = Self::type_of(this, Node::input_at(node, 1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass IdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                // For equality we also handle the case that one side is non-zero, in
                // which case we allow to truncate NaN to 0 on the other side.
                if (Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero())
                    && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero()))
                    || (Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero_or_nan())
                        && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero_or_nan())
                        && Self::one_input_cannot_be(this, node, (*(*this).type_cache).zeroish))
                {
                    // => unsigned Int32Cmp
                    Self::visit_binop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_op(this, node, Self::uint32_op(this, node));
                    }
                    return;
                }
                if (Type::is(&raw const lhs_type, Type::signed32_or_minus_zero())
                    && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero()))
                    || (Type::is(&raw const lhs_type, Type::signed32_or_minus_zero_or_nan())
                        && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero_or_nan())
                        && Self::one_input_cannot_be(this, node, (*(*this).type_cache).zeroish))
                {
                    // => signed Int32Cmp
                    Self::visit_binop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_op(this, node, Self::int32_op(this, node));
                    }
                    return;
                }
                if Type::is(&raw const lhs_type, Type::boolean()) && Type::is(&raw const rhs_type, Type::boolean()) {
                    Self::visit_binop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::bool(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            MachineOperatorBuilder::word32_equal(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                // => Float64Cmp
                Self::visit_binop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::change_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberLessThan | IrOpcodeValue::NumberLessThanOrEqual => {
                let lhs_type = Self::type_of(this, Node::input_at(node, 0));
                let rhs_type = Self::type_of(this, Node::input_at(node, 1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass IdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                if Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero())
                    && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero())
                {
                    // => unsigned Int32Cmp
                    Self::visit_binop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_op(this, node, Self::uint32_op(this, node));
                    }
                } else if Type::is(&raw const lhs_type, Type::signed32_or_minus_zero())
                    && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero())
                {
                    // => signed Int32Cmp
                    Self::visit_binop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_op(this, node, Self::int32_op(this, node));
                    }
                } else {
                    // => Float64Cmp
                    Self::visit_binop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_op(this, node, Self::float64_op(this, node));
                    }
                }
            }
            IrOpcodeValue::SpeculativeSmallIntegerAdd | IrOpcodeValue::SpeculativeSmallIntegerSubtract => {
                Self::visit_speculative_small_integer_additive_op::<{ Phase::LOWER as u32 }>(
                    this, node, truncation, lowering,
                );
            }
            IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract
            | IrOpcodeValue::SpeculativeNumberAdd
            | IrOpcodeValue::SpeculativeNumberSubtract => {
                Self::visit_speculative_additive_op::<{ Phase::LOWER as u32 }>(this, node, truncation, lowering);
            }
            IrOpcodeValue::SpeculativeNumberLessThan
            | IrOpcodeValue::SpeculativeNumberLessThanOrEqual
            | IrOpcodeValue::SpeculativeNumberEqual => {
                let lhs_type = Self::type_of(this, Node::input_at(node, 0));
                let rhs_type = Self::type_of(this, Node::input_at(node, 1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass IdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                if Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero())
                    && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero())
                {
                    // => unsigned Int32Cmp
                    Self::visit_binop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::uint32_op(this, node));
                    }
                    return;
                } else if Type::is(&raw const lhs_type, Type::signed32_or_minus_zero())
                    && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero())
                {
                    // => signed Int32Cmp
                    Self::visit_binop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                    }
                    return;
                } else if Type::is(&raw const lhs_type, Type::boolean())
                    && Type::is(&raw const rhs_type, Type::boolean())
                {
                    Self::visit_binop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::bool(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                    }
                    return;
                }
                // Try to use type feedback.
                let hint = number_operation_hint_of(Node::op(node));
                match hint {
                    NumberOperationHint::SignedSmall => {
                        if Self::propagate::<{ Phase::LOWER as u32 }>() {
                            Self::visit_binop::<{ Phase::LOWER as u32 }>(
                                this,
                                node,
                                checked_use_info_as_word32_from_hint(
                                    hint,
                                    IdentifyZeros::IdentifyZeros,
                                    &FeedbackSource::new(),
                                ),
                                MachineRepresentation::Bit,
                                Type::any(),
                            );
                        } else if Self::retype::<{ Phase::LOWER as u32 }>() {
                            Self::set_output_lower(this, node, MachineRepresentation::Bit, Type::any());
                        } else {
                            // DCHECK(lower<T>());
                            let lhs = Node::input_at(node, 0);
                            let rhs = Node::input_at(node, 1);
                            if Self::is_node_representation_tagged(this, lhs)
                                && Self::is_node_representation_tagged(this, rhs)
                            {
                                Self::visit_binop::<{ Phase::LOWER as u32 }>(
                                    this,
                                    node,
                                    UseInfo::checked_signed_small_as_tagged_signed(
                                        FeedbackSource::new(),
                                        IdentifyZeros::IdentifyZeros,
                                    ),
                                    MachineRepresentation::Bit,
                                    Type::any(),
                                );
                                Self::change_to_pure_op(
                                    this,
                                    node,
                                    RepresentationChanger::tagged_signed_operator_for(
                                        (*this).changer,
                                        Node::opcode(node),
                                    ),
                                );
                            } else {
                                Self::visit_binop::<{ Phase::LOWER as u32 }>(
                                    this,
                                    node,
                                    checked_use_info_as_word32_from_hint(
                                        hint,
                                        IdentifyZeros::IdentifyZeros,
                                        &FeedbackSource::new(),
                                    ),
                                    MachineRepresentation::Bit,
                                    Type::any(),
                                );
                                Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                            }
                        }
                    }
                    NumberOperationHint::SignedSmallInputs | NumberOperationHint::AdditiveSafeInteger => {
                        // This doesn't make sense for compare operations.
                        unreachable!();
                    }
                    NumberOperationHint::NumberOrOddball
                    | NumberOperationHint::NumberOrBoolean
                    | NumberOperationHint::Number => {
                        if hint == NumberOperationHint::NumberOrOddball {
                            // Abstract and strict equality don't perform ToNumber conversions
                            // on Oddballs, so make sure we don't accidentially sneak in a
                            // hint with Oddball feedback here.
                            // DCHECK_NE(IrOpcode::SpeculativeNumberEqual, node->opcode());
                        }
                        Self::visit_binop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            checked_use_info_as_float64_from_hint(
                                hint,
                                &FeedbackSource::new(),
                                IdentifyZeros::IdentifyZeros,
                            ),
                            MachineRepresentation::Bit,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::NumberAdd | IrOpcodeValue::NumberSubtract => {
                if Type::is(
                    &Self::type_of(this, Node::input_at(node, 0)),
                    (*(*this).type_cache).additive_safe_integer_or_minus_zero,
                ) && Type::is(
                    &Self::type_of(this, Node::input_at(node, 1)),
                    (*(*this).type_cache).additive_safe_integer_or_minus_zero,
                ) && (Type::is(&Self::type_of(this, node), Type::signed32())
                    || Type::is(&Self::type_of(this, node), Type::unsigned32())
                    || truncation.is_used_as_word32())
                {
                    // => Int32Add/Sub
                    Self::visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(this, node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                    }
                } else if MachineOperatorBuilder::is64(MachineGraph::machine((*this).jsgraph as *const MachineGraph))
                    && Self::both_inputs_are(this, node, (*(*this).type_cache).safe_integer)
                    && Type::is(&Self::get_upper_bound(this, node), (*(*this).type_cache).safe_integer)
                {
                    // => Int64Add/Sub
                    Self::visit_int64_binop::<{ Phase::LOWER as u32 }>(this, node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int64_op(this, node));
                    }
                } else {
                    // => Float64Add/Sub
                    Self::visit_float64_binop::<{ Phase::LOWER as u32 }>(this, node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                    }
                }
            }
            IrOpcodeValue::SpeculativeNumberMultiply => {
                if Self::both_inputs_are(this, node, Type::integral32())
                    && (Type::is(&NodeProperties::get_type(node), Type::signed32())
                        || Type::is(&NodeProperties::get_type(node), Type::unsigned32())
                        || (truncation.is_used_as_word32()
                            && Type::is(
                                &NodeProperties::get_type(node),
                                (*(*this).type_cache).safe_integer_or_minus_zero,
                            )))
                {
                    // Multiply reduces to Int32Mul if the inputs are integers, and
                    // (a) the output is either known to be Signed32, or
                    // (b) the output is known to be Unsigned32, or
                    // (c) the uses are truncating and the result is in the safe
                    //     integer range.
                    Self::visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(this, node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                    }
                    return;
                }
                // Try to use type feedback.
                let hint = number_operation_hint_of(Node::op(node));
                let input0_type = Self::type_of(this, Node::input_at(node, 0));
                let input1_type = Self::type_of(this, Node::input_at(node, 1));
                // Handle the case when no int32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if Self::both_inputs_are(this, node, Type::signed32()) {
                    // If both inputs and feedback are int32, use the overflow op.
                    if matches!(hint, NumberOperationHint::SignedSmall) {
                        Self::visit_for_checked_int32_mul::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            truncation,
                            input0_type,
                            input1_type,
                            UseInfo::truncating_word32(),
                        );
                        return;
                    }
                }
                if matches!(hint, NumberOperationHint::SignedSmall) {
                    Self::visit_for_checked_int32_mul::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        truncation,
                        input0_type,
                        input1_type,
                        checked_use_info_as_word32_from_hint(
                            hint,
                            IdentifyZeros::DistinguishZeros,
                            &FeedbackSource::new(),
                        ),
                    );
                    return;
                }
                // Checked float64 x float64 => float64
                Self::visit_binop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::checked_number_or_oddball_as_float64(
                        IdentifyZeros::DistinguishZeros,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberMultiply => {
                if Type::is(&Self::type_of(this, Node::input_at(node, 0)), Type::integral32())
                    && Type::is(&Self::type_of(this, Node::input_at(node, 1)), Type::integral32())
                    && (Type::is(&Self::type_of(this, node), Type::signed32())
                        || Type::is(&Self::type_of(this, node), Type::unsigned32())
                        || (truncation.is_used_as_word32()
                            && Type::is(&Self::type_of(this, node), (*(*this).type_cache).safe_integer_or_minus_zero)))
                {
                    // Multiply reduces to Int32Mul if the inputs are integers, and
                    // (a) the output is either known to be Signed32, or
                    // (b) the output is known to be Unsigned32, or
                    // (c) the uses are truncating and the result is in the safe
                    //     integer range.
                    Self::visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(this, node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                    }
                    return;
                }
                // Number x Number => Float64Mul
                Self::visit_float64_binop::<{ Phase::LOWER as u32 }>(this, node);
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::SpeculativeNumberDivide => {
                // Int32Div/Uint32Div silently return 0 for div-by-zero (instead of
                // producing ±Infinity/NaN). That is fine for a plain word32
                // truncation, but NOT when the caller requested a safe-integer
                // check: such a caller expects to see the non-integer result so it
                // can deopt. Gate the integer shortcut on !check_safe_integer() when
                // the trigger is the truncation alone.
                if Self::both_inputs_are_unsigned32(this, node)
                    && truncation.is_used_as_word32()
                    && !truncation.check_safe_integer()
                {
                    // => unsigned Uint32Div
                    Self::visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(this, node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::uint32_div(lowering, node));
                    }
                    return;
                }
                if Self::both_inputs_are_signed32(this, node) {
                    if Type::is(&NodeProperties::get_type(node), Type::signed32()) {
                        // => signed Int32Div
                        Self::visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(this, node);
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::defer_replacement(this, node, SimplifiedLowering::int32_div(lowering, node));
                        }
                        return;
                    }
                    if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                        // => signed Int32Div
                        Self::visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(this, node);
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::defer_replacement(this, node, SimplifiedLowering::int32_div(lowering, node));
                        }
                        return;
                    }
                }
                // Try to use type feedback.
                let hint = number_operation_hint_of(Node::op(node));
                // Handle the case when no uint32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if Self::both_inputs_are_unsigned32(this, node) {
                    if matches!(hint, NumberOperationHint::SignedSmall) {
                        Self::visit_binop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            UseInfo::truncating_word32(),
                            MachineRepresentation::Word32,
                            Type::unsigned32(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::change_to_uint32_overflow_op(this, node);
                        }
                        return;
                    }
                }
                // Handle the case when no int32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if Self::both_inputs_are_signed32(this, node) {
                    // If both the inputs the feedback are int32, use the overflow op.
                    if matches!(hint, NumberOperationHint::SignedSmall) {
                        Self::visit_binop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            UseInfo::truncating_word32(),
                            MachineRepresentation::Word32,
                            Type::signed32(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::change_to_int32_overflow_op(this, node);
                        }
                        return;
                    }
                }
                if matches!(hint, NumberOperationHint::SignedSmall | NumberOperationHint::SignedSmallInputs) {
                    // If the result is truncated, we only need to check the inputs.
                    if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                        Self::visit_binop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            checked_use_info_as_word32_from_hint(
                                hint,
                                IdentifyZeros::DistinguishZeros,
                                &FeedbackSource::new(),
                            ),
                            MachineRepresentation::Word32,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::replace_with_value_node(this, node, SimplifiedLowering::int32_div(lowering, node));
                        }
                        return;
                    } else if !matches!(hint, NumberOperationHint::SignedSmallInputs) {
                        Self::visit_binop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            checked_use_info_as_word32_from_hint(
                                hint,
                                IdentifyZeros::DistinguishZeros,
                                &FeedbackSource::new(),
                            ),
                            MachineRepresentation::Word32,
                            Type::signed32(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::change_to_int32_overflow_op(this, node);
                        }
                        return;
                    }
                }
                // default case => Float64Div
                Self::visit_binop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::checked_number_or_oddball_as_float64(
                        IdentifyZeros::DistinguishZeros,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberDivide => {
                // See speculative_number_divide: Int32Div/Uint32Div map div-by-zero to
                // 0, losing ±Infinity/NaN, which is only acceptable for a plain
                // word32 truncation — not when a safe-integer check is required.
                if Type::is(&Self::type_of(this, Node::input_at(node, 0)), Type::unsigned32())
                    && Type::is(&Self::type_of(this, Node::input_at(node, 1)), Type::unsigned32())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || Type::is(&Self::type_of(this, node), Type::unsigned32()))
                {
                    // => unsigned Uint32Div
                    Self::visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(this, node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::uint32_div(lowering, node));
                    }
                    return;
                }
                if Type::is(&Self::type_of(this, Node::input_at(node, 0)), Type::signed32())
                    && Type::is(&Self::type_of(this, Node::input_at(node, 1)), Type::signed32())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || Type::is(&Self::type_of(this, node), Type::signed32()))
                {
                    // => signed Int32Div
                    Self::visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(this, node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::int32_div(lowering, node));
                    }
                    return;
                }
                // Number x Number => Float64Div
                Self::visit_float64_binop::<{ Phase::LOWER as u32 }>(this, node);
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::Unsigned32Divide => {
                check!(
                    Type::is(&Self::type_of(this, Node::input_at(node, 0)), Type::unsigned32()),
                    c"TypeOf(node->InputAt(0)).Is(Type::Unsigned32())"
                );
                check!(
                    Type::is(&Self::type_of(this, Node::input_at(node, 1)), Type::unsigned32()),
                    c"TypeOf(node->InputAt(1)).Is(Type::Unsigned32())"
                );
                // => unsigned Uint32Div
                Self::visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(this, node);
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::defer_replacement(this, node, SimplifiedLowering::uint32_div(lowering, node));
                }
            }
            IrOpcodeValue::SpeculativeNumberModulus => {
                Self::visit_speculative_number_modulus::<{ Phase::LOWER as u32 }>(this, node, truncation, lowering);
            }
            IrOpcodeValue::NumberModulus => {
                let lhs_type = Self::type_of(this, Node::input_at(node, 0));
                let rhs_type = Self::type_of(this, Node::input_at(node, 1));
                // Int32Mod/Uint32Mod silently return 0 for mod-by-zero. That is fine
                // for a plain word32 truncation (NaN | 0 == 0), but NOT when the
                // caller requested a safe-integer check: such a caller expects to see
                // NaN so it can deopt. Gate the integer shortcut on
                // !check_safe_integer() when the trigger is the truncation alone.
                if Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero_or_nan())
                    && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero_or_nan())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || Type::is(&Self::type_of(this, node), Type::unsigned32()))
                {
                    // => unsigned Uint32Mod
                    Self::visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(this, node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::uint32_mod(lowering, node));
                    }
                    return;
                }
                if Type::is(&raw const lhs_type, Type::signed32_or_minus_zero_or_nan())
                    && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero_or_nan())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || Type::is(&Self::type_of(this, node), Type::signed32())
                        || (truncation.identifies_zero_and_minus_zero()
                            && Type::is(&Self::type_of(this, node), Type::signed32_or_minus_zero())))
                {
                    // => signed Int32Mod
                    Self::visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(this, node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::int32_mod(lowering, node));
                    }
                    return;
                }
                // => Float64Mod
                // For the left hand side we just propagate the identify zeros
                // mode of the {truncation}; and for modulus the sign of the
                // right hand side doesn't matter anyways, so in particular there's
                // no observable difference between a 0 and a -0 then.
                let lhs_use = UseInfo::truncating_float64(truncation.identify_zeros());
                let rhs_use = UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros);
                Self::visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    lhs_use,
                    rhs_use,
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberBitwiseOr | IrOpcodeValue::NumberBitwiseXor | IrOpcodeValue::NumberBitwiseAnd => {
                Self::visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(this, node);
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::change_op(this, node, Self::int32_op(this, node));
                }
            }
            IrOpcodeValue::SpeculativeNumberBitwiseOr
            | IrOpcodeValue::SpeculativeNumberBitwiseXor
            | IrOpcodeValue::SpeculativeNumberBitwiseAnd => {
                Self::visit_speculative_int32_binop::<{ Phase::LOWER as u32 }>(this, node);
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                }
            }
            IrOpcodeValue::NumberShiftLeft => {
                let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                Self::visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::mask_shift_operand(this, node, rhs_type);
                    Self::change_to_pure_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_shl(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::SpeculativeNumberShiftLeft => {
                if Self::both_inputs_are(this, node, Type::number_or_oddball()) {
                    let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                    Self::visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::mask_shift_operand(this, node, rhs_type);
                        Self::change_to_pure_op(
                            this,
                            node,
                            MachineOperatorBuilder::word32_shl(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                let hint = number_operation_hint_of(Node::op(node));
                let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                Self::visit_binop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    checked_use_info_as_word32_from_hint(hint, IdentifyZeros::IdentifyZeros, &FeedbackSource::new()),
                    MachineRepresentation::Word32,
                    Type::signed32(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::mask_shift_operand(this, node, rhs_type);
                    Self::change_to_pure_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_shl(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::NumberShiftRight => {
                let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                Self::visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::mask_shift_operand(this, node, rhs_type);
                    Self::change_to_pure_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_sar(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::SpeculativeNumberShiftRight => {
                if Self::both_inputs_are(this, node, Type::number_or_oddball()) {
                    let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                    Self::visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::mask_shift_operand(this, node, rhs_type);
                        Self::change_to_pure_op(
                            this,
                            node,
                            MachineOperatorBuilder::word32_sar(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                let hint = number_operation_hint_of(Node::op(node));
                let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                Self::visit_binop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    checked_use_info_as_word32_from_hint(hint, IdentifyZeros::IdentifyZeros, &FeedbackSource::new()),
                    MachineRepresentation::Word32,
                    Type::signed32(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::mask_shift_operand(this, node, rhs_type);
                    Self::change_to_pure_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_sar(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::NumberShiftRightLogical => {
                let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                Self::visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::mask_shift_operand(this, node, rhs_type);
                    Self::change_to_pure_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_shr(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::SpeculativeNumberShiftRightLogical => {
                let hint = number_operation_hint_of(Node::op(node));
                let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                if Type::is(&raw const rhs_type, (*(*this).type_cache).zeroish)
                    && matches!(hint, NumberOperationHint::SignedSmall)
                    && !truncation.is_used_as_word32()
                {
                    // The signed_small or Signed32 feedback means that the results that we
                    // have seen so far were of type Unsigned31.  We speculate that this
                    // will continue to hold.  Moreover, since the RHS is 0, the result
                    // will just be the (converted) LHS.
                    Self::visit_binop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        checked_use_info_as_word32_from_hint(
                            hint,
                            IdentifyZeros::IdentifyZeros,
                            &FeedbackSource::new(),
                        ),
                        MachineRepresentation::Word32,
                        Type::unsigned31(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Node::remove_input(node, 1);
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::checked_uint32_to_int32(
                                Self::simplified(this),
                                &FeedbackSource::new(),
                            ),
                        );
                    }
                    return;
                }
                if Self::both_inputs_are(this, node, Type::number_or_oddball()) {
                    Self::visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::mask_shift_operand(this, node, rhs_type);
                        Self::change_to_pure_op(
                            this,
                            node,
                            MachineOperatorBuilder::word32_shr(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                Self::visit_binop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    checked_use_info_as_word32_from_hint(hint, IdentifyZeros::IdentifyZeros, &FeedbackSource::new()),
                    MachineRepresentation::Word32,
                    Type::unsigned32(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::mask_shift_operand(this, node, rhs_type);
                    Self::change_to_pure_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_shr(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::NumberAbs => {
                // number_abs maps both 0 and -0 to 0, so we can generally
                // pass the IdentifyZeros truncation to its input, and
                // choose to ignore minus zero in all cases.
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::unsigned32_or_minus_zero()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Type::intersect(input_type, Type::unsigned32(), Self::zone(this)),
                                Node::input_at(node, 0),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, Type::signed32_or_minus_zero()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Type::intersect(input_type, Type::unsigned32(), Self::zone(this)),
                                SimplifiedLowering::int32_abs(lowering, node),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, (*(*this).type_cache).positive_integer_or_nan) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_op(this, node, Self::float64_op(this, node));
                    }
                }
            }
            IrOpcodeValue::NumberClz32 => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::change_op(this, node, Self::uint32_op(this, node));
                }
            }
            IrOpcodeValue::NumberImul => {
                Self::visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::change_op(this, node, Self::uint32_op(this, node));
                }
            }
            IrOpcodeValue::NumberFround => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::change_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberMax => {
                // It is safe to use the feedback types for left and right hand side
                // here, since we can only narrow those types and thus we can only
                // promise a more specific truncation.
                // For NumberMax we generally propagate whether the truncation
                // identifies zeros to the inputs, and we choose to ignore minus
                // zero in those cases.
                let lhs_type = Self::type_of(this, Node::input_at(node, 0));
                let rhs_type = Self::type_of(this, Node::input_at(node, 1));
                if (Type::is(&raw const lhs_type, Type::unsigned32())
                    && Type::is(&raw const rhs_type, Type::unsigned32()))
                    || (Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero())
                        && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    Self::visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(this, node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        SimplifiedLowering::do_max(
                            lowering,
                            node,
                            MachineOperatorBuilder::uint32_less_than(SimplifiedLowering::machine(lowering)),
                            MachineRepresentation::Word32,
                        );
                    }
                } else if (Type::is(&raw const lhs_type, Type::signed32())
                    && Type::is(&raw const rhs_type, Type::signed32()))
                    || (Type::is(&raw const lhs_type, Type::signed32_or_minus_zero())
                        && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    Self::visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(this, node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        SimplifiedLowering::do_max(
                            lowering,
                            node,
                            MachineOperatorBuilder::int32_less_than(SimplifiedLowering::machine(lowering)),
                            MachineRepresentation::Word32,
                        );
                    }
                } else if MachineOperatorBuilder::is64(MachineGraph::machine((*this).jsgraph as *const MachineGraph))
                    && Type::is(&raw const lhs_type, (*(*this).type_cache).safe_integer)
                    && Type::is(&raw const rhs_type, (*(*this).type_cache).safe_integer)
                {
                    Self::visit_int64_binop::<{ Phase::LOWER as u32 }>(this, node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        SimplifiedLowering::do_max(
                            lowering,
                            node,
                            MachineOperatorBuilder::int64_less_than(SimplifiedLowering::machine(lowering)),
                            MachineRepresentation::Word64,
                        );
                    }
                } else {
                    Self::visit_binop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(truncation.identify_zeros()),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        // If the right hand side is not NaN, and the left hand side
                        // is not NaN (or -0 if the difference between the zeros is
                        // observed), we can do a simple floating point comparison here.
                        if Type::is(
                            &raw const lhs_type,
                            if truncation.identifies_zero_and_minus_zero() {
                                Type::ordered_number()
                            } else {
                                Type::plain_number()
                            },
                        ) && Type::is(&raw const rhs_type, Type::ordered_number())
                        {
                            SimplifiedLowering::do_max(
                                lowering,
                                node,
                                MachineOperatorBuilder::float64_less_than(SimplifiedLowering::machine(lowering)),
                                MachineRepresentation::Float64,
                            );
                        } else {
                            Self::change_op(this, node, Self::float64_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::NumberMin => {
                // It is safe to use the feedback types for left and right hand side
                // here, since we can only narrow those types and thus we can only
                // promise a more specific truncation.
                // For NumberMin we generally propagate whether the truncation
                // identifies zeros to the inputs, and we choose to ignore minus
                // zero in those cases.
                let lhs_type = Self::type_of(this, Node::input_at(node, 0));
                let rhs_type = Self::type_of(this, Node::input_at(node, 1));
                if (Type::is(&raw const lhs_type, Type::unsigned32())
                    && Type::is(&raw const rhs_type, Type::unsigned32()))
                    || (Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero())
                        && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    Self::visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(this, node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        SimplifiedLowering::do_min(
                            lowering,
                            node,
                            MachineOperatorBuilder::uint32_less_than(SimplifiedLowering::machine(lowering)),
                            MachineRepresentation::Word32,
                        );
                    }
                } else if (Type::is(&raw const lhs_type, Type::signed32())
                    && Type::is(&raw const rhs_type, Type::signed32()))
                    || (Type::is(&raw const lhs_type, Type::signed32_or_minus_zero())
                        && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    Self::visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(this, node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        SimplifiedLowering::do_min(
                            lowering,
                            node,
                            MachineOperatorBuilder::int32_less_than(SimplifiedLowering::machine(lowering)),
                            MachineRepresentation::Word32,
                        );
                    }
                } else if MachineOperatorBuilder::is64(MachineGraph::machine((*this).jsgraph as *const MachineGraph))
                    && Type::is(&raw const lhs_type, (*(*this).type_cache).safe_integer)
                    && Type::is(&raw const rhs_type, (*(*this).type_cache).safe_integer)
                {
                    Self::visit_int64_binop::<{ Phase::LOWER as u32 }>(this, node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        SimplifiedLowering::do_min(
                            lowering,
                            node,
                            MachineOperatorBuilder::int64_less_than(SimplifiedLowering::machine(lowering)),
                            MachineRepresentation::Word64,
                        );
                    }
                } else {
                    Self::visit_binop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(truncation.identify_zeros()),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        // If the left hand side is not NaN, and the right hand side
                        // is not NaN (or -0 if the difference between the zeros is
                        // observed), we can do a simple floating point comparison here.
                        if Type::is(&raw const lhs_type, Type::ordered_number())
                            && Type::is(
                                &raw const rhs_type,
                                if truncation.identifies_zero_and_minus_zero() {
                                    Type::ordered_number()
                                } else {
                                    Type::plain_number()
                                },
                            )
                        {
                            SimplifiedLowering::do_min(
                                lowering,
                                node,
                                MachineOperatorBuilder::float64_less_than_or_equal(SimplifiedLowering::machine(
                                    lowering,
                                )),
                                MachineRepresentation::Float64,
                            );
                        } else {
                            Self::change_op(this, node, Self::float64_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeNumberPow => {
                // Checked float64 ** float64 => float64
                Self::visit_binop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::checked_number_or_oddball_as_float64(
                        IdentifyZeros::DistinguishZeros,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberAtan2 | IrOpcodeValue::NumberPow => {
                Self::visit_binop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::change_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberCeil
            | IrOpcodeValue::NumberFloor
            | IrOpcodeValue::NumberRound
            | IrOpcodeValue::NumberTrunc => {
                // For number_ceil, number_floor, number_round and number_trunc we propagate
                // the zero identification part of the truncation, and we turn them into
                // no-ops if we figure out (late) that their input is already an
                // integer, NaN or -0.
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(truncation.identify_zeros()),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    if Type::is(&raw const input_type, (*(*this).type_cache).integer_or_minus_zero_or_nan) {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    } else if matches!(Node::opcode(node), IrOpcodeValue::NumberRound) {
                        Self::defer_replacement(this, node, SimplifiedLowering::float64_round(lowering, node));
                    } else {
                        Self::change_op(this, node, Self::float64_op(this, node));
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntAsIntN | IrOpcodeValue::SpeculativeBigIntAsUintN => {
                let is_asuintn = matches!(Node::opcode(node), IrOpcodeValue::SpeculativeBigIntAsUintN);
                let p = *speculative_bigint_as_n_parameters_of(Node::op(node));
                // DCHECK_LE(0, p.bits());
                // DCHECK_LE(p.bits(), 64);
                Self::process_input_lower(
                    this,
                    node,
                    0,
                    UseInfo::checked_bigint_truncating_word64(*SpeculativeBigIntAsNParameters::feedback(&raw const p)),
                );
                Self::set_output_lower(
                    this,
                    node,
                    MachineRepresentation::Word64,
                    if is_asuintn { Type::unsigned_bigint64() } else { Type::signed_bigint64() },
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    if SpeculativeBigIntAsNParameters::bits(&raw const p) == 0 {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Type::unsigned_bigint63(),
                                MachineGraph::int64_constant((*this).jsgraph as *mut MachineGraph, 0),
                            ),
                        );
                    } else if SpeculativeBigIntAsNParameters::bits(&raw const p) == 64 {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &if is_asuintn { Type::unsigned_bigint64() } else { Type::signed_bigint64() },
                                Node::input_at(node, 0),
                            ),
                        );
                    } else if is_asuintn {
                        let mask = 1u64
                            .wrapping_shl(SpeculativeBigIntAsNParameters::bits(&raw const p) as u32)
                            .wrapping_sub(1) as usize;
                        Self::change_unary_to_pure_binary_op(
                            this,
                            node,
                            MachineOperatorBuilder::word64_and(SimplifiedLowering::machine(lowering)),
                            1,
                            MachineGraph::int64_constant((*this).jsgraph as *mut MachineGraph, mask as isize),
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
                        let value = Node::input_at(node, 0);
                        let shifted = TFGraph::new_node_with_2_nodes(
                            Self::graph(this),
                            MachineOperatorBuilder::word64_shl(SimplifiedLowering::machine(lowering)),
                            value,
                            MachineGraph::uint64_constant((*this).jsgraph as *mut MachineGraph, shift),
                        );
                        let unshifted = TFGraph::new_node_with_2_nodes(
                            Self::graph(this),
                            MachineOperatorBuilder::word64_sar(SimplifiedLowering::machine(lowering)),
                            shifted,
                            MachineGraph::uint64_constant((*this).jsgraph as *mut MachineGraph, shift),
                        );
                        Self::replace_with_pure_node(this, node, unshifted);
                    }
                }
            }
            IrOpcodeValue::NumberAcos
            | IrOpcodeValue::NumberAcosh
            | IrOpcodeValue::NumberAsin
            | IrOpcodeValue::NumberAsinh
            | IrOpcodeValue::NumberAtan
            | IrOpcodeValue::NumberAtanh
            | IrOpcodeValue::NumberCos
            | IrOpcodeValue::NumberCosh
            | IrOpcodeValue::NumberExp
            | IrOpcodeValue::NumberExpm1
            | IrOpcodeValue::NumberLog
            | IrOpcodeValue::NumberLog1p
            | IrOpcodeValue::NumberLog2
            | IrOpcodeValue::NumberLog10
            | IrOpcodeValue::NumberCbrt
            | IrOpcodeValue::NumberSin
            | IrOpcodeValue::NumberSinh
            | IrOpcodeValue::NumberTan
            | IrOpcodeValue::NumberTanh => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::change_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberSign => {
                if Self::input_is(this, node, Type::signed32()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::int32_sign(lowering, node));
                    }
                } else {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::float64_sign(lowering, node));
                    }
                }
            }
            IrOpcodeValue::NumberSilenceNaN => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::ordered_number()) {
                    // No need to silence anything if the input cannot be NaN.
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    let mode = silence_nan_mode_of(Node::op(node));
                    if matches!(mode, SilenceNanMode::PreserveUndefined)
                        && Type::maybe(&raw const input_type, Type::undefined())
                    {
                        Self::visit_unop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            UseInfo::truncating_float64_or_undefined(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        // We preserve number_silence_nan here and lower in graph builder.
                    } else {
                        Self::visit_unop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::change_op(this, node, Self::float64_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::NumberSqrt => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::change_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberToBoolean => {
                // For number_to_boolean we don't care whether the input is 0 or
                // -0, since both of them are mapped to false anyways, so we
                // can generally pass IdentifyZeros truncation.
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::integral32_or_minus_zero_or_nan()) {
                    // 0, -0 and NaN all map to false, so we can safely truncate
                    // all of them to zero here.
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        SimplifiedLowering::do_integral32_to_bit(lowering, node);
                    }
                } else if Type::is(&raw const input_type, Type::ordered_number()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        SimplifiedLowering::do_ordered_number_to_bit(lowering, node);
                    }
                } else {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        SimplifiedLowering::do_number_to_bit(lowering, node);
                    }
                }
            }
            IrOpcodeValue::NumberToInt32 => {
                // Just change representation if necessary.
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::NumberToString => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::NumberToUint32 => {
                // Just change representation if necessary.
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::NumberToUint8Clamped => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, (*(*this).type_cache).uint8_or_minus_zero_or_nan) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else if Type::is(&raw const input_type, Type::unsigned32_or_minus_zero_or_nan()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        SimplifiedLowering::do_unsigned32_to_uint8_clamped(lowering, node);
                    }
                } else if Type::is(&raw const input_type, Type::signed32_or_minus_zero_or_nan()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        SimplifiedLowering::do_signed32_to_uint8_clamped(lowering, node);
                    }
                } else if Type::is(&raw const input_type, (*(*this).type_cache).integer_or_minus_zero_or_nan) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        SimplifiedLowering::do_integer_to_uint8_clamped(lowering, node);
                    }
                } else {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        SimplifiedLowering::do_number_to_uint8_clamped(lowering, node);
                    }
                }
            }
            IrOpcodeValue::Integral32OrMinusZeroToBigInt => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::word64(IdentifyZeros::IdentifyZeros),
                    MachineRepresentation::Word64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::defer_replacement(
                        this,
                        node,
                        Self::insert_type_override_for_verifier(
                            this,
                            &NodeProperties::get_type(node),
                            Node::input_at(node, 0),
                        ),
                    );
                }
            }
            IrOpcodeValue::ReferenceEqual => {
                Self::visit_binop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::change_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_equal(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::SameValueNumbersOnly => {
                Self::visit_binop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::SameValue => {
                if truncation.is_unused() {
                    Self::visit_unused::<{ Phase::LOWER as u32 }>(this, node, UseInfo::none());
                    return;
                }
                if Self::both_inputs_are(this, node, Type::number()) {
                    Self::visit_binop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::number_same_value(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::visit_binop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::TypeOf => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::NewConsString => {
                Self::process_input_lower(this, node, 0, UseInfo::truncating_word32()); // length
                Self::process_input_lower(this, node, 1, UseInfo::any_tagged()); // first
                Self::process_input_lower(this, node, 2, UseInfo::any_tagged()); // second
                Self::set_output_lower(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::SpeculativeBigIntAdd
            | IrOpcodeValue::SpeculativeBigIntSubtract
            | IrOpcodeValue::SpeculativeBigIntMultiply => {
                if truncation.is_unused() && Self::both_inputs_are(this, node, Type::bigint()) {
                    Self::visit_unused::<{ Phase::LOWER as u32 }>(this, node, UseInfo::none());
                    return;
                }
                if is64() && truncation.is_used_as_word64() {
                    Self::visit_binop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int64_op(this, node));
                    }
                    return;
                }
                let hint = bigint_operation_hint_of(Node::op(node));
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        Self::visit_binop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Word64,
                            Type::signed_bigint64(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::change_op(this, node, Self::int64_overflow_op(this, node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        Self::visit_binop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::change_op(this, node, Self::bigint_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntDivide | IrOpcodeValue::SpeculativeBigIntModulus => {
                if truncation.is_unused() && Self::both_inputs_are(this, node, Type::bigint()) {
                    Self::visit_unused::<{ Phase::LOWER as u32 }>(this, node, UseInfo::none());
                    return;
                }
                let hint = bigint_operation_hint_of(Node::op(node));
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        Self::visit_binop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Word64,
                            Type::signed_bigint64(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::change_op(this, node, Self::int64_overflow_op(this, node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        Self::visit_binop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::change_op(this, node, Self::bigint_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntBitwiseAnd
            | IrOpcodeValue::SpeculativeBigIntBitwiseOr
            | IrOpcodeValue::SpeculativeBigIntBitwiseXor => {
                if truncation.is_unused() && Self::both_inputs_are(this, node, Type::bigint()) {
                    Self::visit_unused::<{ Phase::LOWER as u32 }>(this, node, UseInfo::none());
                    return;
                }
                if is64() && truncation.is_used_as_word64() {
                    Self::visit_binop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int64_op(this, node));
                    }
                    return;
                }
                let hint = bigint_operation_hint_of(Node::op(node));
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        Self::visit_binop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Word64,
                            Type::signed_bigint64(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::change_to_pure_op(this, node, Self::int64_op(this, node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        Self::visit_binop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::change_op(this, node, Self::bigint_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntShiftLeft | IrOpcodeValue::SpeculativeBigIntShiftRight => {
                if truncation.is_unused() && Self::both_inputs_are(this, node, Type::bigint()) {
                    Self::visit_unused::<{ Phase::LOWER as u32 }>(this, node, UseInfo::none());
                    return;
                }
                if is64()
                    && Self::try_optimize_bigint64_shift::<{ Phase::LOWER as u32 }>(this, node, truncation, lowering)
                {
                    return;
                }
                // DCHECK_EQ(bigint_operation_hint_of(node->op()), BigIntOperationHint::kBigInt);
                Self::visit_binop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::change_op(this, node, Self::bigint_op(this, node));
                }
            }
            IrOpcodeValue::SpeculativeBigIntEqual
            | IrOpcodeValue::SpeculativeBigIntLessThan
            | IrOpcodeValue::SpeculativeBigIntLessThanOrEqual => {
                // Loose equality can throw a type_error when failing to cast an object
                // operand to primitive.
                if truncation.is_unused() && Self::both_inputs_are(this, node, Type::bigint()) {
                    Self::visit_unused::<{ Phase::LOWER as u32 }>(this, node, UseInfo::none());
                    return;
                }
                let hint = bigint_operation_hint_of(Node::op(node));
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        Self::visit_binop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Bit,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::change_to_pure_op(this, node, Self::int64_op(this, node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        Self::visit_binop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::change_to_pure_op(this, node, Self::bigint_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntNegate => {
                // NOTE: If truncation is Unused, we still need to preserve at least the
                // BigInt type check (see http://crbug.com/1431713 for some details).
                // We can use the standard lowering to word64 operations and have
                // following phases remove the unused truncation and subtraction
                // operations.
                if is64() && truncation.is_used_as_word64() {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_unary_to_pure_binary_op(
                            this,
                            node,
                            MachineOperatorBuilder::int64_sub(SimplifiedLowering::machine(lowering)),
                            0,
                            MachineGraph::int64_constant((*this).jsgraph as *mut MachineGraph, 0),
                        );
                    }
                } else {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_to_pure_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::bigint_negate(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                }
            }
            IrOpcodeValue::StringConcat => {
                // TODO(turbofan): We currently depend on having this first length input
                // to make sure that the overflow check is properly scheduled before the
                // actual string concatenation. We should also use the length to pass it
                // to the builtin or decide in optimized code how to construct the
                // resulting string (i.e. cons string or sequential string).
                Self::process_input_lower(this, node, 0, UseInfo::tagged_signed()); // length
                Self::process_input_lower(this, node, 1, UseInfo::any_tagged()); // first
                Self::process_input_lower(this, node, 2, UseInfo::any_tagged()); // second
                Self::set_output_lower(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::StringEqual
            | IrOpcodeValue::StringLessThan
            | IrOpcodeValue::StringLessThanOrEqual
            | IrOpcodeValue::StringOrOddballStrictEqual => {
                Self::visit_binop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringCharCodeAt => {
                Self::visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::word(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringCodePointAt => {
                Self::visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::word(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringFromSingleCharCode => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringFromSingleCodePoint => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringFromCodePointAt => {
                Self::visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::word(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringIndexOf => {
                Self::process_input_lower(this, node, 0, UseInfo::any_tagged());
                Self::process_input_lower(this, node, 1, UseInfo::any_tagged());
                Self::process_input_lower(this, node, 2, UseInfo::tagged_signed());
                Self::set_output_lower(this, node, MachineRepresentation::TaggedSigned, Type::any());
            }
            IrOpcodeValue::StringLength | IrOpcodeValue::StringWrapperLength => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::tagged_pointer(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
            }
            IrOpcodeValue::TypedArrayLength => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineType::PointerRepresentation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::StringSubstring => {
                Self::process_input_lower(this, node, 0, UseInfo::any_tagged());
                Self::process_input_lower(this, node, 1, UseInfo::truncating_word32());
                Self::process_input_lower(this, node, 2, UseInfo::truncating_word32());
                Self::set_output_lower(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::StringToLowerCaseIntl | IrOpcodeValue::StringToUpperCaseIntl => {
                Self::process_input_lower(this, node, 0, UseInfo::any_tagged());
                Self::process_input_lower(this, node, 1, UseInfo::tagged_pointer());
                Self::process_input_lower(this, node, 2, UseInfo::tagged_pointer());
                Self::set_output_lower(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::StringLocaleCompareIntl => {
                Self::process_input_lower(this, node, 0, UseInfo::any_tagged()); // localeCompareFn
                Self::process_input_lower(this, node, 1, UseInfo::any_tagged()); // left
                Self::process_input_lower(this, node, 2, UseInfo::any_tagged()); // right
                Self::process_input_lower(this, node, 3, UseInfo::any_tagged()); // locales
                Self::process_input_lower(this, node, 4, UseInfo::tagged_pointer()); // context
                Self::process_input_lower(this, node, 5, UseInfo::tagged_pointer()); // frame_state
                Self::set_output_lower(this, node, MachineRepresentation::TaggedSigned, Type::any());
            }
            IrOpcodeValue::CheckBounds => {
                Self::visit_check_bounds::<{ Phase::LOWER as u32 }>(this, node, lowering);
            }
            IrOpcodeValue::CheckHeapObject => {
                if Self::input_cannot_be(this, node, Type::signed_small()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                } else {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::CheckIf => {
                Self::process_input_lower(this, node, 0, UseInfo::bool());
                Self::set_output_lower(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::CheckInternalizedString => {
                Self::visit_check::<{ Phase::LOWER as u32 }>(this, node, Type::internalized_string(), lowering);
            }
            IrOpcodeValue::CheckNumber => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::number()) {
                    Self::visit_noop::<{ Phase::LOWER as u32 }>(this, node, truncation, Type::any());
                } else {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckNumberOrUndefined => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                let output_type = Type::intersect(input_type, Type::number_or_undefined(), Self::zone(this));
                if Type::is(&raw const input_type, Type::number_or_undefined()) {
                    if truncation.is_unused() {
                        Self::visit_unused::<{ Phase::LOWER as u32 }>(this, node, UseInfo::none());
                    } else if truncation.truncates_boolean_and_null_and_bigint_to_number() {
                        Self::visit_unop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            UseInfo::truncating_float64_or_undefined(truncation.identify_zeros()),
                            MachineRepresentation::Float64,
                            output_type,
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::defer_replacement(this, node, Node::input_at(node, 0));
                        }
                    } else {
                        Self::visit_noop::<{ Phase::LOWER as u32 }>(this, node, truncation, output_type);
                    }
                } else {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        output_type,
                    );
                }
            }
            IrOpcodeValue::CheckNumberFitsInt32 => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::signed32()) {
                    Self::visit_noop::<{ Phase::LOWER as u32 }>(this, node, truncation, Type::any());
                } else {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckReceiver => {
                Self::visit_check::<{ Phase::LOWER as u32 }>(this, node, Type::receiver(), lowering);
            }
            IrOpcodeValue::CheckReceiverOrNullOrUndefined => {
                Self::visit_check::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    Type::receiver_or_null_or_undefined(),
                    lowering,
                );
            }
            IrOpcodeValue::CheckSmi => {
                let params = check_parameters_of(Node::op(node));
                if smi_values_are32_bits() && truncation.is_used_as_word32() {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::checked_signed_small_as_word32(
                            IdentifyZeros::DistinguishZeros,
                            *CheckParameters::feedback(params),
                        ),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                } else {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::checked_signed_small_as_tagged_signed(
                            *CheckParameters::feedback(params),
                            IdentifyZeros::DistinguishZeros,
                        ),
                        MachineRepresentation::TaggedSigned,
                        Type::any(),
                    );
                }
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::CheckString => {
                let params = check_parameters_of(Node::op(node));
                if Self::input_is(this, node, Type::string()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(*CheckParameters::feedback(params)),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckStringOrStringWrapper => {
                let params = check_parameters_of(Node::op(node));
                if Self::input_is(this, node, Type::string_or_string_wrapper()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(*CheckParameters::feedback(params)),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckStringOrOddball => {
                let params = check_parameters_of(Node::op(node));
                if Self::input_is(this, node, Type::string_or_oddball()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(*CheckParameters::feedback(params)),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckSymbol => {
                Self::visit_check::<{ Phase::LOWER as u32 }>(this, node, Type::symbol(), lowering);
            }
            IrOpcodeValue::Allocate => {
                Self::process_input_lower(this, node, 0, UseInfo::word());
                Self::set_output_lower(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::LoadFramePointer => {
                Self::set_output_lower(this, node, MachineType::PointerRepresentation(), Type::any());
            }
            IrOpcodeValue::LoadStackPointer => {
                Self::set_output_lower(this, node, MachineType::PointerRepresentation(), Type::any());
            }
            IrOpcodeValue::SetStackPointer => {
                Self::set_output_lower(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::LoadMessage => {
                if truncation.is_unused() {
                    Self::visit_unused::<{ Phase::LOWER as u32 }>(this, node, UseInfo::none());
                    return;
                }
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::word(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::StoreMessage => {
                Self::process_input_lower(this, node, 0, UseInfo::word());
                Self::process_input_lower(this, node, 1, UseInfo::any_tagged());
                Self::set_output_lower(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::LoadFieldByIndex => {
                if truncation.is_unused() {
                    Self::visit_unused::<{ Phase::LOWER as u32 }>(this, node, UseInfo::none());
                    return;
                }
                Self::visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::LoadDictionaryField => {
                Self::process_input_lower(this, node, 0, UseInfo::any_tagged()); // lookup start object
                Self::process_input_lower(this, node, 1, UseInfo::any_tagged()); // receiver
                Self::process_input_lower(this, node, 2, UseInfo::any_tagged()); // context
                Self::process_input_lower(this, node, 3, UseInfo::any_tagged()); // frame state
                Self::set_output_lower(this, node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::LoadField => {
                if truncation.is_unused() {
                    Self::visit_unused::<{ Phase::LOWER as u32 }>(this, node, UseInfo::none());
                    return;
                }
                let mut access = *field_access_of(Node::op(node));
                let representation = access.machine_type.representation();
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    use_info_for_base_pointer(&raw const access),
                    representation,
                    Type::any(),
                );
            }
            IrOpcodeValue::StoreField => {
                let mut access = *field_access_of(Node::op(node));
                let value_node = Node::input_at(node, 1);
                let input_info = Self::get_info(this, value_node);
                let mut field_representation = access.machine_type.representation();
                // Convert to Smi if possible, such that we can avoid a write barrier.
                if matches!(field_representation, MachineRepresentation::Tagged)
                    && Type::is(&Self::type_of(this, value_node), Type::signed_small())
                {
                    field_representation = MachineRepresentation::TaggedSigned;
                }
                let write_barrier_kind = Self::write_barrier_kind_for_i32(
                    this,
                    access.base_is_tagged,
                    field_representation,
                    access.offset,
                    access.type_,
                    RepresentationSelectorNodeInfo::representation(input_info),
                    value_node,
                );
                Self::process_input_lower(this, node, 0, use_info_for_base_pointer(&raw const access));
                Self::process_input_lower(
                    this,
                    node,
                    1,
                    truncating_use_info_from_representation(field_representation, &Type::any()),
                );
                Self::set_output_lower(this, node, MachineRepresentation::None, Type::any());
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    if (write_barrier_kind as i32) < access.write_barrier_kind as i32 {
                        access.write_barrier_kind = write_barrier_kind;
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::store_field(
                                JSGraph::simplified((*this).jsgraph),
                                &raw const access,
                                true,
                            ),
                        );
                    }
                }
            }
            IrOpcodeValue::LoadElement => {
                if truncation.is_unused() {
                    Self::visit_unused::<{ Phase::LOWER as u32 }>(this, node, UseInfo::none());
                    return;
                }
                let mut access = *element_access_of(Node::op(node));
                Self::visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    use_info_for_base_pointer_element_access(&raw const access),
                    UseInfo::word(),
                    access.machine_type.representation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::LoadStackArgument => {
                if truncation.is_unused() {
                    Self::visit_unused::<{ Phase::LOWER as u32 }>(this, node, UseInfo::none());
                    return;
                }
                Self::visit_binop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::word(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::StoreElement => {
                let mut access = *element_access_of(Node::op(node));
                let value_node = Node::input_at(node, 2);
                let input_info = Self::get_info(this, value_node);
                let mut element_representation = access.machine_type.representation();
                // Convert to Smi if possible, such that we can avoid a write barrier.
                if matches!(element_representation, MachineRepresentation::Tagged)
                    && Type::is(&Self::type_of(this, value_node), Type::signed_small())
                {
                    element_representation = MachineRepresentation::TaggedSigned;
                }
                let write_barrier_kind = Self::write_barrier_kind_for(
                    this,
                    access.base_is_tagged,
                    element_representation,
                    access.type_,
                    RepresentationSelectorNodeInfo::representation(input_info),
                    value_node,
                );
                Self::process_input_lower(this, node, 0, use_info_for_base_pointer_element_access(&raw const access)); // base
                Self::process_input_lower(this, node, 1, UseInfo::word()); // index
                Self::process_input_lower(
                    this,
                    node,
                    2,
                    truncating_use_info_from_representation(element_representation, &raw const access.type_),
                ); // value
                Self::set_output_lower(this, node, MachineRepresentation::None, Type::any());
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    if (write_barrier_kind as i32) < access.write_barrier_kind as i32 {
                        access.write_barrier_kind = write_barrier_kind;
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::store_element(
                                JSGraph::simplified((*this).jsgraph),
                                &raw const access,
                            ),
                        );
                    }
                }
            }
            IrOpcodeValue::NumberIsFloat64Hole => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::TransitionAndStoreElement => {
                let value_type = Self::type_of(this, Node::input_at(node, 2));
                Self::process_input_lower(this, node, 0, UseInfo::any_tagged()); // array
                Self::process_input_lower(this, node, 1, UseInfo::word()); // index
                if Type::is(&raw const value_type, Type::signed_small()) {
                    Self::process_input_lower(this, node, 2, UseInfo::truncating_word32()); // value
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::store_signed_small_element(Self::simplified(this)),
                        );
                    }
                } else if Type::is(&raw const value_type, Type::number()) {
                    Self::process_input_lower(
                        this,
                        node,
                        2,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    ); // value
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        let double_map = double_map_parameter_of(Node::op(node));
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::transition_and_store_number_element(
                                Self::simplified(this),
                                double_map,
                            ),
                        );
                    }
                } else if Type::is(&raw const value_type, Type::non_number()) {
                    Self::process_input_lower(this, node, 2, UseInfo::any_tagged()); // value
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        let fast_map = fast_map_parameter_of(Node::op(node));
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::transition_and_store_non_number_element(
                                Self::simplified(this),
                                fast_map,
                                value_type,
                            ),
                        );
                    }
                } else {
                    Self::process_input_lower(this, node, 2, UseInfo::any_tagged()); // value
                }
                Self::set_output_lower(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::LoadTypedElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(Node::op(node)));
                Self::process_input_lower(this, node, 0, UseInfo::any_tagged()); // buffer
                Self::process_input_lower(this, node, 1, UseInfo::any_tagged()); // base pointer
                Self::process_input_lower(this, node, 2, UseInfo::word()); // external pointer
                Self::process_input_lower(this, node, 3, UseInfo::word()); // index
                Self::set_output_lower(this, node, rep, Type::any());
            }
            IrOpcodeValue::LoadDataViewElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(Node::op(node)));
                Self::process_input_lower(this, node, 0, UseInfo::any_tagged()); // object
                Self::process_input_lower(this, node, 1, UseInfo::word()); // base
                Self::process_input_lower(this, node, 2, UseInfo::word()); // index
                Self::process_input_lower(this, node, 3, UseInfo::bool()); // little-endian
                Self::set_output_lower(this, node, rep, Type::any());
            }
            IrOpcodeValue::StoreTypedElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(Node::op(node)));
                Self::process_input_lower(this, node, 0, UseInfo::any_tagged()); // buffer
                Self::process_input_lower(this, node, 1, UseInfo::any_tagged()); // base pointer
                Self::process_input_lower(this, node, 2, UseInfo::word()); // external pointer
                Self::process_input_lower(this, node, 3, UseInfo::word()); // index
                Self::process_input_lower(this, node, 4, truncating_use_info_from_representation(rep, &Type::any())); // value
                Self::set_output_lower(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::StoreDataViewElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(Node::op(node)));
                Self::process_input_lower(this, node, 0, UseInfo::any_tagged()); // object
                Self::process_input_lower(this, node, 1, UseInfo::word()); // base
                Self::process_input_lower(this, node, 2, UseInfo::word()); // index
                Self::process_input_lower(this, node, 3, truncating_use_info_from_representation(rep, &Type::any())); // value
                Self::process_input_lower(this, node, 4, UseInfo::bool()); // little-endian
                Self::set_output_lower(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::ConvertReceiver => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                Self::process_input_lower(this, node, 0, UseInfo::any_tagged()); // object
                Self::process_input_lower(this, node, 1, UseInfo::any_tagged()); // native_context
                Self::process_input_lower(this, node, 2, UseInfo::any_tagged()); // global_proxy
                Self::set_output_lower(this, node, MachineRepresentation::TaggedPointer, Type::any());
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    // Try to optimize the {node} based on the input type.
                    if Type::is(&raw const input_type, Type::receiver()) {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    } else if Type::is(&raw const input_type, Type::null_or_undefined()) {
                        Self::defer_replacement(this, node, Node::input_at(node, 2));
                    } else if !Type::maybe(&raw const input_type, Type::null_or_undefined()) {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::convert_receiver(
                                SimplifiedLowering::simplified(lowering),
                                ConvertReceiverMode::NotNullOrUndefined,
                            ),
                        );
                    }
                }
            }
            IrOpcodeValue::PlainPrimitiveToNumber => {
                if Self::input_is(this, node, Type::boolean()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::bool(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_semantics_hint_for_verifier(this, Node::op(node), Node::input_at(node, 0)),
                        );
                    }
                } else if Self::input_is(this, node, Type::string()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::string_to_number(Self::simplified(this)),
                        );
                    }
                } else if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                    if Self::input_is(this, node, Type::number_or_oddball()) {
                        Self::visit_unop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            UseInfo::truncating_word32(),
                            MachineRepresentation::Word32,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::defer_replacement(
                                this,
                                node,
                                Self::insert_semantics_hint_for_verifier(this, Node::op(node), Node::input_at(node, 0)),
                            );
                        }
                    } else {
                        Self::visit_unop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            UseInfo::any_tagged(),
                            MachineRepresentation::Word32,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::change_op(
                                this,
                                node,
                                SimplifiedOperatorBuilder::plain_primitive_to_word32(Self::simplified(this)),
                            );
                        }
                    }
                } else if truncation.truncates_oddball_and_bigint_to_number() {
                    if Self::input_is(this, node, Type::number_or_oddball()) {
                        Self::visit_unop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::defer_replacement(
                                this,
                                node,
                                Self::insert_semantics_hint_for_verifier(this, Node::op(node), Node::input_at(node, 0)),
                            );
                        }
                    } else {
                        Self::visit_unop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            UseInfo::any_tagged(),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::change_op(
                                this,
                                node,
                                SimplifiedOperatorBuilder::plain_primitive_to_float64(Self::simplified(this)),
                            );
                        }
                    }
                } else {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::SpeculativeToNumber => {
                let p = number_operation_parameters_of(Node::op(node));
                match NumberOperationParameters::hint(p) {
                    NumberOperationHint::SignedSmall | NumberOperationHint::SignedSmallInputs => {
                        Self::visit_unop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            checked_use_info_as_word32_from_hint(
                                NumberOperationParameters::hint(p),
                                IdentifyZeros::DistinguishZeros,
                                NumberOperationParameters::feedback(p),
                            ),
                            MachineRepresentation::Word32,
                            Type::signed32(),
                        );
                    }
                    NumberOperationHint::AdditiveSafeInteger
                    | NumberOperationHint::Number
                    | NumberOperationHint::NumberOrBoolean
                    | NumberOperationHint::NumberOrOddball => {
                        Self::visit_unop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            checked_use_info_as_float64_from_hint(
                                NumberOperationParameters::hint(p),
                                NumberOperationParameters::feedback(p),
                                IdentifyZeros::DistinguishZeros,
                            ),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                    }
                }
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::SpeculativeToBigInt => {
                if truncation.is_unused() && Self::input_is(this, node, Type::bigint()) {
                    Self::visit_unused::<{ Phase::LOWER as u32 }>(this, node, UseInfo::none());
                    return;
                }
                if is64() && truncation.is_used_as_word64() {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                } else {
                    let p = bigint_operation_parameters_of(Node::op(node));
                    match BigIntOperationParameters::hint(p) {
                        BigIntOperationHint::BigInt64 => {
                            Self::visit_unop::<{ Phase::LOWER as u32 }>(
                                this,
                                node,
                                UseInfo::checked_bigint64_as_word64(*BigIntOperationParameters::feedback(p)),
                                MachineRepresentation::Word64,
                                Type::any(),
                            );
                        }
                        BigIntOperationHint::BigInt => {
                            Self::visit_unop::<{ Phase::LOWER as u32 }>(
                                this,
                                node,
                                UseInfo::checked_bigint_as_tagged_pointer(*BigIntOperationParameters::feedback(p)),
                                MachineRepresentation::TaggedPointer,
                                Type::any(),
                            );
                        }
                    }
                }
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::ObjectIsArrayBufferView => {
                // TODO(turbofan): Introduce a Type::ArrayBufferView?
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsBigInt => {
                Self::visit_object_is::<{ Phase::LOWER as u32 }>(this, node, Type::bigint(), lowering);
            }
            IrOpcodeValue::ObjectIsCallable => {
                Self::visit_object_is::<{ Phase::LOWER as u32 }>(this, node, Type::callable(), lowering);
            }
            IrOpcodeValue::ObjectIsConstructor => {
                // TODO(turbofan): Introduce a Type::Constructor?
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsDetectableCallable => {
                Self::visit_object_is::<{ Phase::LOWER as u32 }>(this, node, Type::detectable_callable(), lowering);
            }
            IrOpcodeValue::ObjectIsFiniteNumber => {
                let input_type = Self::get_upper_bound(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, (*(*this).type_cache).safe_integer) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::maybe(&raw const input_type, Type::number()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, Type::number()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::number_is_finite(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::NumberIsFinite => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsSafeInteger => {
                let input_type = Self::get_upper_bound(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, (*(*this).type_cache).safe_integer) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::maybe(&raw const input_type, Type::number()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, Type::number()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::number_is_safe_integer(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::NumberIsSafeInteger => {
                unreachable!();
            }
            IrOpcodeValue::ObjectIsInteger => {
                let input_type = Self::get_upper_bound(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, (*(*this).type_cache).safe_integer) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::maybe(&raw const input_type, Type::number()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, Type::number()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::number_is_integer(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::NumberIsInteger => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsMinusZero => {
                let input_type = Self::get_upper_bound(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::minus_zero()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::maybe(&raw const input_type, Type::minus_zero()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, Type::number()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::number_is_minus_zero(Self::simplified(this)),
                        );
                    }
                } else {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::ObjectIsNaN => {
                let input_type = Self::get_upper_bound(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::nan()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::maybe(&raw const input_type, Type::nan()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, Type::number()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_op(this, node, SimplifiedOperatorBuilder::number_is_nan(Self::simplified(this)));
                    }
                } else {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::NumberIsNaN => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsNonCallable => {
                Self::visit_object_is::<{ Phase::LOWER as u32 }>(this, node, Type::non_callable(), lowering);
            }
            IrOpcodeValue::ObjectIsNumber => {
                Self::visit_object_is::<{ Phase::LOWER as u32 }>(this, node, Type::number(), lowering);
            }
            IrOpcodeValue::ObjectIsReceiver => {
                Self::visit_object_is::<{ Phase::LOWER as u32 }>(this, node, Type::receiver(), lowering);
            }
            IrOpcodeValue::ObjectIsSmi => {
                // TODO(turbofan): Optimize based on input representation.
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsString => {
                Self::visit_object_is::<{ Phase::LOWER as u32 }>(this, node, Type::string(), lowering);
            }
            IrOpcodeValue::ObjectIsSymbol => {
                Self::visit_object_is::<{ Phase::LOWER as u32 }>(this, node, Type::symbol(), lowering);
            }
            IrOpcodeValue::ObjectIsUndetectable => {
                Self::visit_object_is::<{ Phase::LOWER as u32 }>(this, node, Type::undetectable(), lowering);
            }
            IrOpcodeValue::ArgumentsLength | IrOpcodeValue::RestLength => {
                Self::set_output_lower(this, node, MachineRepresentation::TaggedSigned, Type::any());
            }
            IrOpcodeValue::NewDoubleElements | IrOpcodeValue::NewSmiOrObjectElements => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::word(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::NewArgumentsElements => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::tagged_signed(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckFloat64Hole => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                let mode = CheckFloat64HoleParameters::mode(check_float64_hole_parameters_of(Node::op(node)));
                if matches!(mode, CheckFloat64HoleMode::AllowReturnHole) {
                    // If {mode} is allow-return-hole _and_ the {truncation}
                    // identifies NaN and undefined, we can just pass along
                    // the {truncation} and completely wipe the {node}.
                    if truncation.is_unused() {
                        Self::visit_unused::<{ Phase::LOWER as u32 }>(this, node, UseInfo::none());
                        return;
                    }
                    if truncation.truncates_oddball_and_bigint_to_number() {
                        Self::visit_unop::<{ Phase::LOWER as u32 }>(
                            this,
                            node,
                            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            Self::defer_replacement(this, node, Node::input_at(node, 0));
                        }
                        return;
                    }
                }
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::new(
                        MachineRepresentation::Float64,
                        Truncation::any(IdentifyZeros::DistinguishZeros, false),
                        TypeCheckKind::None,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() && Type::is(&raw const input_type, Type::number()) {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::ChangeFloat64HoleToTagged => {
                // If the {truncation} identifies NaN and undefined, we can just pass
                // along the {truncation} and completely wipe the {node}.
                if truncation.is_unused() {
                    Self::visit_unused::<{ Phase::LOWER as u32 }>(this, node, UseInfo::none());
                    return;
                }
                if truncation.truncates_oddball_and_bigint_to_number() {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                    return;
                }
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::new(
                        MachineRepresentation::Float64,
                        Truncation::any(IdentifyZeros::DistinguishZeros, false),
                        TypeCheckKind::None,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::ChangeFloat64OrUndefinedOrHoleToTagged => {
                // TODO(nicohartmann): Consider using truncation.
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::new(
                        MachineRepresentation::Float64,
                        Truncation::boolean_and_null_and_bigint_to_number(IdentifyZeros::DistinguishZeros),
                        TypeCheckKind::None,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckNotTaggedHole => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckClosure => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::ConvertTaggedHoleToUndefined => {
                if Self::input_is(this, node, Type::number_or_hole())
                    && truncation.is_used_as_word32()
                    && !truncation.check_safe_integer()
                {
                    // Propagate the Word32 truncation.
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else if Self::input_is(this, node, Type::number_or_hole())
                    && truncation.truncates_oddball_and_bigint_to_number()
                {
                    // Propagate the Float64 truncation.
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else if Self::input_is(this, node, Type::number_or_undefined_or_hole())
                    && truncation.truncates_boolean_and_null_and_bigint_to_number()
                {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                } else if Self::input_is(this, node, Type::non_internal()) {
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    // TODO(turbofan): Add a (Tagged) truncation that identifies hole
                    // and undefined, i.e. for a[i] === obj cases.
                    Self::visit_unop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckEqualsSymbol | IrOpcodeValue::CheckEqualsInternalizedString => {
                Self::visit_binop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::MapGuard => {
                // Eliminate map_guard nodes here.
                Self::visit_unused::<{ Phase::LOWER as u32 }>(this, node, UseInfo::none());
            }
            IrOpcodeValue::CheckMaps => {
                let p = check_maps_parameters_of(Node::op(node));
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(*CheckMapsParameters::feedback(p)),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckHomomorphic => {
                let p = check_homomorphic_parameters_of(Node::op(node));
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(*CheckHomomorphicParameters::feedback(p)),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::TransitionElementsKind => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::TransitionElementsKindOrCheckMap => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::CompareMaps => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::EnsureWritableFastElements => {
                Self::visit_binop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::MaybeGrowFastElements => {
                Self::process_input_lower(this, node, 0, UseInfo::any_tagged()); // object
                Self::process_input_lower(this, node, 1, UseInfo::any_tagged()); // elements
                Self::process_input_lower(this, node, 2, UseInfo::truncating_word32()); // index
                Self::process_input_lower(this, node, 3, UseInfo::truncating_word32()); // length
                Self::set_output_lower(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::DateNow => {
                Self::visit_inputs_lower(this, node);
                Self::set_output_lower(this, node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::DoubleArrayMax => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::DoubleArrayMin => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::FrameState => {
                Self::visit_frame_state::<{ Phase::LOWER as u32 }>(this, FrameState::new(node));
            }
            IrOpcodeValue::StateValues => {
                Self::visit_state_values::<{ Phase::LOWER as u32 }>(this, node);
            }
            IrOpcodeValue::ObjectState => {
                Self::visit_object_state::<{ Phase::LOWER as u32 }>(this, node);
            }
            IrOpcodeValue::ObjectId => {
                Self::set_output_lower(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::TypeGuard => {
                if truncation.is_unused() {
                    Self::visit_unused::<{ Phase::LOWER as u32 }>(this, node, UseInfo::none());
                    return;
                }
                // We just get rid of the sigma here, choosing the best representation
                // for the sigma's type.
                let type_ = Self::type_of(this, node);
                let representation = Self::get_output_info_for_phi(this, type_, truncation);
                // Here we pretend that the input has the sigma's type for the
                // conversion.
                let use_ = UseInfo::new(representation, truncation, TypeCheckKind::None, FeedbackSource::new());
                if !Self::propagate::<{ Phase::LOWER as u32 }>() {
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::convert_input(this, node, 0, use_, type_);
                    }
                }
                Self::set_output_lower(this, node, representation, Type::any());
            }
            IrOpcodeValue::FinishRegion => {
                Self::visit_inputs_lower(this, node);
                // Assume the output is tagged pointer.
                Self::set_output_lower(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::Return => {
                Self::visit_return::<{ Phase::LOWER as u32 }>(this, node);
                // Assume the output is tagged.
                Self::set_output_lower(this, node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::FindOrderedHashMapEntry => {
                let key_type = Self::type_of(this, Node::input_at(node, 1));
                if Type::is(&raw const key_type, Type::signed32_or_minus_zero()) {
                    Self::visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        UseInfo::truncating_word32(),
                        MachineType::PointerRepresentation(),
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::find_ordered_hash_map_entry_for_int32_key(
                                SimplifiedLowering::simplified(lowering),
                            ),
                        );
                    }
                } else {
                    Self::visit_binop::<{ Phase::LOWER as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedSigned,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::FindOrderedHashSetEntry => {
                Self::visit_binop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedSigned,
                    Type::any(),
                );
            }
            IrOpcodeValue::WeakCollectionGet => {
                Self::visit_binop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::FastApiCall => {
                Self::visit_fast_api_call::<{ Phase::LOWER as u32 }>(this, node, lowering);
            }
            // Operators with all inputs tagged and no or tagged output have uniform
            // handling.
            IrOpcodeValue::End
            | IrOpcodeValue::IfSuccess
            | IrOpcodeValue::IfException
            | IrOpcodeValue::IfTrue
            | IrOpcodeValue::IfFalse
            | IrOpcodeValue::IfValue
            | IrOpcodeValue::IfDefault
            | IrOpcodeValue::Deoptimize
            | IrOpcodeValue::EffectPhi
            | IrOpcodeValue::Terminate
            | IrOpcodeValue::Checkpoint
            | IrOpcodeValue::Loop
            | IrOpcodeValue::Merge
            | IrOpcodeValue::Throw
            | IrOpcodeValue::BeginRegion
            | IrOpcodeValue::Projection
            | IrOpcodeValue::OsrValue
            | IrOpcodeValue::ArgumentsElementsState
            | IrOpcodeValue::ArgumentsLengthState
            | IrOpcodeValue::Unreachable
            | IrOpcodeValue::RuntimeAbort
            | IrOpcodeValue::JSEqual
            | IrOpcodeValue::JSStrictEqual
            | IrOpcodeValue::JSLessThan
            | IrOpcodeValue::JSGreaterThan
            | IrOpcodeValue::JSLessThanOrEqual
            | IrOpcodeValue::JSGreaterThanOrEqual
            | IrOpcodeValue::JSBitwiseOr
            | IrOpcodeValue::JSBitwiseXor
            | IrOpcodeValue::JSBitwiseAnd
            | IrOpcodeValue::JSShiftLeft
            | IrOpcodeValue::JSShiftRight
            | IrOpcodeValue::JSShiftRightLogical
            | IrOpcodeValue::JSAdd
            | IrOpcodeValue::JSSubtract
            | IrOpcodeValue::JSMultiply
            | IrOpcodeValue::JSDivide
            | IrOpcodeValue::JSModulus
            | IrOpcodeValue::JSExponentiate
            | IrOpcodeValue::JSHasInPrototypeChain
            | IrOpcodeValue::JSInstanceOf
            | IrOpcodeValue::JSOrdinaryHasInstance
            | IrOpcodeValue::JSCloneObject
            | IrOpcodeValue::JSCreate
            | IrOpcodeValue::JSCreateArguments
            | IrOpcodeValue::JSCreateArray
            | IrOpcodeValue::JSCreateArrayFromIterable
            | IrOpcodeValue::JSCreateArrayIterator
            | IrOpcodeValue::JSCreateAsyncFunctionObject
            | IrOpcodeValue::JSCreateBoundFunction
            | IrOpcodeValue::JSCreateClosure
            | IrOpcodeValue::JSCreateCollectionIterator
            | IrOpcodeValue::JSCreateEmptyLiteralArray
            | IrOpcodeValue::JSCreateEmptyLiteralObject
            | IrOpcodeValue::JSCreateGeneratorObject
            | IrOpcodeValue::JSCreateIterResultObject
            | IrOpcodeValue::JSCreateKeyValueArray
            | IrOpcodeValue::JSCreateLiteralArray
            | IrOpcodeValue::JSCreateLiteralObject
            | IrOpcodeValue::JSCreateLiteralRegExp
            | IrOpcodeValue::JSCreateObject
            | IrOpcodeValue::JSCreateStringWrapper
            | IrOpcodeValue::JSCreatePromise
            | IrOpcodeValue::JSCreateStringIterator
            | IrOpcodeValue::JSCreateTypedArray
            | IrOpcodeValue::JSGetTemplateObject
            | IrOpcodeValue::JSLoadProperty
            | IrOpcodeValue::JSLoadNamed
            | IrOpcodeValue::JSLoadNamedFromSuper
            | IrOpcodeValue::JSLoadGlobal
            | IrOpcodeValue::JSSetKeyedProperty
            | IrOpcodeValue::JSDefineKeyedOwnProperty
            | IrOpcodeValue::JSSetNamedProperty
            | IrOpcodeValue::JSSetPrototypeProperties
            | IrOpcodeValue::JSDefineNamedOwnProperty
            | IrOpcodeValue::JSStoreGlobal
            | IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral
            | IrOpcodeValue::JSStoreInArrayLiteral
            | IrOpcodeValue::JSDeleteProperty
            | IrOpcodeValue::JSHasProperty
            | IrOpcodeValue::JSGetSuperConstructor
            | IrOpcodeValue::JSFindNonDefaultConstructorOrConstruct
            | IrOpcodeValue::JSHasContextExtension
            | IrOpcodeValue::JSLoadContextNoCell
            | IrOpcodeValue::JSLoadContext
            | IrOpcodeValue::JSStoreContextNoCell
            | IrOpcodeValue::JSStoreContext
            | IrOpcodeValue::JSCreateFunctionContext
            | IrOpcodeValue::JSCreateCatchContext
            | IrOpcodeValue::JSCreateWithContext
            | IrOpcodeValue::JSCreateBlockContext
            | IrOpcodeValue::JSCall
            | IrOpcodeValue::JSCallForwardVarargs
            | IrOpcodeValue::JSCallWithArrayLike
            | IrOpcodeValue::JSCallWithSpread
            | IrOpcodeValue::JSWasmCall
            | IrOpcodeValue::JSConstructForwardVarargs
            | IrOpcodeValue::JSConstructForwardAllArgs
            | IrOpcodeValue::JSConstruct
            | IrOpcodeValue::JSConstructWithArrayLike
            | IrOpcodeValue::JSConstructWithSpread
            | IrOpcodeValue::JSAsyncFunctionAwait
            | IrOpcodeValue::JSAsyncFunctionEnter
            | IrOpcodeValue::JSAsyncFunctionReject
            | IrOpcodeValue::JSAsyncFunctionResolve
            | IrOpcodeValue::JSCallRuntime
            | IrOpcodeValue::JSDetachContextCell
            | IrOpcodeValue::JSForInEnumerate
            | IrOpcodeValue::JSForInNext
            | IrOpcodeValue::JSForInPrepare
            | IrOpcodeValue::JSGetIterator
            | IrOpcodeValue::JSForOfNext
            | IrOpcodeValue::JSLoadMessage
            | IrOpcodeValue::JSStoreMessage
            | IrOpcodeValue::JSLoadModule
            | IrOpcodeValue::JSStoreModule
            | IrOpcodeValue::JSGetImportMeta
            | IrOpcodeValue::JSGeneratorStore
            | IrOpcodeValue::JSGeneratorRestoreContinuation
            | IrOpcodeValue::JSGeneratorRestoreContextNoCell
            | IrOpcodeValue::JSGeneratorRestoreRegister
            | IrOpcodeValue::JSGeneratorRestoreInputOrDebugPos
            | IrOpcodeValue::JSFulfillPromise
            | IrOpcodeValue::JSPerformPromiseThen
            | IrOpcodeValue::JSPromiseResolve
            | IrOpcodeValue::JSRejectPromise
            | IrOpcodeValue::JSResolvePromise
            | IrOpcodeValue::JSStackCheck
            | IrOpcodeValue::JSObjectIsArray
            | IrOpcodeValue::JSRegExpTest
            | IrOpcodeValue::JSDebugger
            | IrOpcodeValue::JSBitwiseNot
            | IrOpcodeValue::JSDecrement
            | IrOpcodeValue::JSIncrement
            | IrOpcodeValue::JSNegate
            | IrOpcodeValue::JSToLength
            | IrOpcodeValue::JSToName
            | IrOpcodeValue::JSToObject
            | IrOpcodeValue::JSToString
            | IrOpcodeValue::JSParseInt => {
                if matches!(Node::opcode(node), IrOpcodeValue::JSWasmCall) {
                    Self::visit_js_wasm_call::<{ Phase::LOWER as u32 }>(this, node, lowering);
                    return;
                }
                Self::visit_inputs_lower(this, node);
                // Assume the output is tagged.
                Self::set_output_lower(this, node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::DeadValue => {
                Self::process_input_lower(this, node, 0, UseInfo::any());
                Self::set_output_lower(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::MemoryBarrier => {
                Self::set_output_lower(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::MajorGCForCompilerTesting => {
                Self::set_output_lower(this, node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::StaticAssert => {
                // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::bool(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::AssertType => {
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::VerifyType => {
                let input_type_2 = Self::type_of(this, Node::input_at(node, 0));
                Self::visit_unop::<{ Phase::LOWER as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    input_type_2,
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    if Type::can_be_asserted(&raw const input_type_2) {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::assert_type(Self::simplified(this), input_type_2),
                        );
                    } else {
                        if !V8_FLAGS.fuzzing.to_value() {
                            fatal!(c"%%VerifyType: unsupported type");
                        }
                        Self::disconnect_from_effect_and_control(this, node);
                    }
                }
            }
            IrOpcodeValue::CheckTurboshaftTypeOf => {
                let info = Self::get_info(this, Node::input_at(node, 0));
                let input_rep = RepresentationSelectorNodeInfo::representation(info);
                Self::process_input_lower(
                    this,
                    node,
                    0,
                    UseInfo::new(input_rep, Truncation::none(), TypeCheckKind::None, FeedbackSource::new()),
                );
                Self::process_input_lower(this, node, 1, UseInfo::any());
                Self::set_output_lower(this, node, input_rep, Type::any());
            }
            IrOpcodeValue::DebugBreak => {}
            // Nodes from machine graphs.
            IrOpcodeValue::EnterMachineGraph => {
                // DCHECK_EQ(1, node->op()->value_input_count());
                let use_info = *op_parameter::<UseInfo, OpEqualTo<UseInfo>, OpHash<UseInfo>>(Node::op(node));
                Self::process_input_lower(this, node, 0, use_info);
                Self::set_output_lower(this, node, UseInfo::representation(&raw const use_info), Type::any());
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::defer_replacement(
                        this,
                        node,
                        Self::insert_type_override_for_verifier(this, &Type::machine(), Node::input_at(node, 0)),
                    );
                }
            }
            IrOpcodeValue::ExitMachineGraph => {
                // DCHECK_EQ(1, node->op()->value_input_count());
                Self::process_input_lower(this, node, 0, UseInfo::any());
                let p = exit_machine_graph_parameters_of(Node::op(node));
                Self::set_output_lower(
                    this,
                    node,
                    (*p).output_representation(),
                    *ExitMachineGraphParameters::output_type(p),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    Self::defer_replacement(
                        this,
                        node,
                        Self::insert_type_override_for_verifier(
                            this,
                            ExitMachineGraphParameters::output_type(p),
                            Node::input_at(node, 0),
                        ),
                    );
                }
            }
            IrOpcodeValue::Int32Add
            | IrOpcodeValue::Int32LessThanOrEqual
            | IrOpcodeValue::Int32Sub
            | IrOpcodeValue::Uint32LessThan
            | IrOpcodeValue::Uint32LessThanOrEqual
            | IrOpcodeValue::Uint64LessThan
            | IrOpcodeValue::Uint64LessThanOrEqual
            | IrOpcodeValue::Uint32Div
            | IrOpcodeValue::Word32And
            | IrOpcodeValue::Word32Equal
            | IrOpcodeValue::Word32Or
            | IrOpcodeValue::Word32Shl
            | IrOpcodeValue::Word32Shr => {
                let mut i: i32 = 0;
                while i < Node::input_count(node) {
                    Self::process_input_lower(this, node, i, UseInfo::any());
                    i += 1;
                }
                Self::set_output_lower(this, node, MachineRepresentation::Word32, Type::any());
            }
            IrOpcodeValue::Int64Add
            | IrOpcodeValue::Int64Sub
            | IrOpcodeValue::Uint64Div
            | IrOpcodeValue::Word64And
            | IrOpcodeValue::Word64Shl
            | IrOpcodeValue::Word64Shr
            | IrOpcodeValue::ChangeUint32ToUint64 => {
                let mut i: i32 = 0;
                while i < Node::input_count(node) {
                    Self::process_input_lower(this, node, i, UseInfo::any());
                    i += 1;
                }
                Self::set_output_lower(this, node, MachineRepresentation::Word64, Type::any());
            }
            IrOpcodeValue::Load => {
                let mut i: i32 = 0;
                while i < Node::input_count(node) {
                    Self::process_input_lower(this, node, i, UseInfo::any());
                    i += 1;
                }
                Self::set_output_lower(
                    this,
                    node,
                    load_representation_of(Node::op(node)).representation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::GetContinuationPreservedEmbedderData => {
                Self::set_output_lower(this, node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::SetContinuationPreservedEmbedderData => {
                Self::process_input_lower(this, node, 0, UseInfo::any_tagged());
                Self::set_output_lower(this, node, MachineRepresentation::None, Type::any());
            }
            _ => {
                v8_fatal(
                    c"Representation inference: unsupported opcode %i (%s), node #%i\n.".as_ptr(),
                    rt::va!(Node::opcode(node) as i32, Operator::mnemonic(Node::op(node)), Node::id(node)),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn visit_node_propagate(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        TickCounter::tick_and_maybe_enter_safepoint((*this).tick_counter);
        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
            // Kill non-effectful operations that have a None-type input and are thus
            // dead code. Otherwise we might end up lowering the operation in a way,
            // e.g. by replacing it with a constant, that cuts the dependency on a
            // deopting operation (the producer of the None type), possibly resulting
            // in a nonsense schedule.
            if Operator::effect_output_count(Node::op(node)) == 0
                && Operator::control_output_count(Node::op(node)) == 0
                && !matches!(Node::opcode(node), IrOpcodeValue::DeadValue)
                && !matches!(Node::opcode(node), IrOpcodeValue::StateValues)
                && !matches!(Node::opcode(node), IrOpcodeValue::FrameState)
                && !matches!(Node::opcode(node), IrOpcodeValue::Phi)
            {
                rt::object!(
                    SmallVector<*mut Node, 2>,
                    dead_inputs = <SmallVector<*mut Node, 2>>::construct::<{ INLINE_SIZE_2 }>()
                );
                let mut i: i32 = 0;
                while i < Operator::value_input_count(Node::op(node)) {
                    let input = Node::input_at(node, i);
                    if Self::type_of(this, input).is_none() {
                        SmallVector::push_back(dead_inputs, input);
                    }
                    i += 1;
                }
                if SmallVector::size(dead_inputs) > 0 {
                    let input_count = SmallVector::size(dead_inputs) as i32;
                    for i in 0..input_count {
                        Node::replace_input(node, i, *SmallVector::index_mut(dead_inputs, i as usize));
                    }
                    Node::trim_input_count(node, input_count);
                    Self::change_op(
                        this,
                        node,
                        CommonOperatorBuilder::dead_value(
                            Self::common(this),
                            RepresentationSelectorNodeInfo::representation(Self::get_info(this, node)),
                            input_count,
                        ),
                    );
                    RepresentationSelectorNodeInfo::set_feedback_type(Self::get_info(this, node), Type::none());
                    return;
                }
            } else {
                // If any of the node's inputs is Type::None(), we turn it into an
                // Unreachable, but keep all value inputs.
                rt::object!(
                    SmallVector<*mut Node, 2>,
                    dead_inputs = <SmallVector<*mut Node, 2>>::construct::<{ INLINE_SIZE_2 }>()
                );
                if Operator::value_output_count(Node::op(node)) > 0
                    && Operator::control_output_count(Node::op(node)) == 0
                    && !matches!(Node::opcode(node), IrOpcodeValue::Phi)
                    && !matches!(Node::opcode(node), IrOpcodeValue::DeadValue)
                    && !matches!(Node::opcode(node), IrOpcodeValue::StateValues)
                    && !matches!(Node::opcode(node), IrOpcodeValue::FrameState)
                {
                    let mut i: i32 = 0;
                    while i < Operator::value_input_count(Node::op(node)) {
                        let input = Node::input_at(node, i);
                        if Self::type_of(this, input).is_none() {
                            SmallVector::push_back(dead_inputs, input);
                        }
                        i += 1;
                    }
                    let dead_input_count = SmallVector::size(dead_inputs) as i32;
                    if dead_input_count > 0 {
                        // This node is already unreachable, so handle it depending on
                        // control edge.
                        if Operator::control_input_count(Node::op(node)) > 0 {
                            let effect_input = NodeProperties::get_effect_input(node, 0);
                            let control_input = NodeProperties::get_control_input(node, 0);
                            let unreachable = TFGraph::new_node_with_2_nodes(
                                Self::graph(this),
                                CommonOperatorBuilder::unreachable(Self::common(this)),
                                effect_input,
                                control_input,
                            );
                            replace_effect_control_uses(node, unreachable, control_input);
                            // Now turn this node into a DeadValue.
                            for i in 0..dead_input_count {
                                Node::replace_input(node, i, *SmallVector::index_mut(dead_inputs, i as usize));
                            }
                            Node::trim_input_count(node, dead_input_count);
                            Self::change_op(
                                this,
                                node,
                                CommonOperatorBuilder::dead_value(
                                    Self::common(this),
                                    RepresentationSelectorNodeInfo::representation(Self::get_info(this, node)),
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
        if Operator::value_input_count(Node::op(node)) > 0
            && Operator::has_property(Node::op(node), OperatorProperty::Pure)
            && truncation.is_unused()
        {
            Self::visit_unused_propagate(this, node, UseInfo::none());
            return;
        }
        match Node::opcode(node) {
            // ------------------------------------------------------------------
            // Common operators.
            // ------------------------------------------------------------------
            IrOpcodeValue::Start => {
                // We use Start as a terminator for the frame state chain, so even
                // tho Start doesn't really produce a value, we have to say Tagged
                // here, otherwise the input conversion will fail.
                Self::visit_leaf::<{ Phase::PROPAGATE as u32 }>(this, node, MachineRepresentation::Tagged);
            }
            IrOpcodeValue::Parameter => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::none(),
                    Linkage::get_parameter_type(Self::linkage(this), parameter_index_of(Node::op(node)))
                        .representation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::Int32Constant => {
                // DCHECK_EQ(0, node->InputCount());
                Self::set_output(this, node, MachineRepresentation::Word32, Type::any());
                // DCHECK(NodeProperties::GetType(node).Is(Type::machine()));
                if Self::verification_enabled(this) {
                    // During lowering, SimplifiedLowering generates Int32Constants which
                    // need to be treated differently by the verifier than the
                    // Int32Constants introduced explicitly in machine graphs. To be able
                    // to distinguish them, we record those that are being visited here
                    // because they were generated before SimplifiedLowering.
                    if Self::propagate::<{ Phase::PROPAGATE as u32 }>() {
                        SimplifiedLoweringVerifier::record_machine_uses_of_constant(
                            (*this).verifier,
                            node,
                            Node::uses(node),
                        );
                    }
                }
            }
            IrOpcodeValue::Int64Constant => {
                Self::visit_leaf::<{ Phase::PROPAGATE as u32 }>(this, node, MachineRepresentation::Word64);
            }
            IrOpcodeValue::ExternalConstant => {
                Self::visit_leaf::<{ Phase::PROPAGATE as u32 }>(this, node, MachineType::PointerRepresentation());
            }
            IrOpcodeValue::NumberConstant => {
                let value = *op_parameter::<f64, OpEqualToF64, OpHashF64>(Node::op(node));
                let mut value_as_int: i32 = 0;
                if double_to_smi_integer(value, &raw mut value_as_int) {
                    Self::visit_leaf::<{ Phase::PROPAGATE as u32 }>(this, node, MachineRepresentation::TaggedSigned);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        let smi = bit_cast::<isize, _>(&Smi::from_int(value_as_int));
                        let constant = Self::insert_type_override_for_verifier(
                            this,
                            &NodeProperties::get_type(node),
                            MachineGraph::int_ptr_constant(
                                SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                smi,
                            ),
                        );
                        Self::defer_replacement(this, node, constant);
                    }
                    return;
                }
                Self::visit_leaf::<{ Phase::PROPAGATE as u32 }>(this, node, MachineRepresentation::Tagged);
            }
            IrOpcodeValue::HeapConstant => {
                Self::visit_leaf::<{ Phase::PROPAGATE as u32 }>(this, node, MachineRepresentation::TaggedPointer);
            }
            IrOpcodeValue::TrustedHeapConstant => {
                Self::visit_leaf::<{ Phase::PROPAGATE as u32 }>(this, node, MachineRepresentation::TaggedPointer);
            }
            IrOpcodeValue::PointerConstant => {
                Self::visit_leaf::<{ Phase::PROPAGATE as u32 }>(this, node, MachineType::PointerRepresentation());
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    let value = *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(Node::op(node));
                    Self::defer_replacement(
                        this,
                        node,
                        MachineGraph::int_ptr_constant(
                            SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                            value,
                        ),
                    );
                }
            }
            IrOpcodeValue::Branch => {
                let p = branch_parameters_of(Node::op(node));
                if matches!((*p).semantics(), BranchSemantics::Machine) {
                    // If this is a machine branch, the condition is a machine operator,
                    // so we enter machine branch here.
                    Self::process_input(this, node, 0, UseInfo::any());
                } else {
                    // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
                    Self::process_input(this, node, 0, UseInfo::bool());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            CommonOperatorBuilder::branch(Self::common(this), (*p).hint(), BranchSemantics::Machine),
                        );
                    }
                }
                Self::enqueue_input_with_use_info(
                    this,
                    node,
                    NodeProperties::first_control_index(node),
                    UseInfo::none(),
                );
            }
            IrOpcodeValue::Switch => {
                Self::process_input(this, node, 0, UseInfo::truncating_word32());
                Self::enqueue_input_with_use_info(
                    this,
                    node,
                    NodeProperties::first_control_index(node),
                    UseInfo::none(),
                );
            }
            IrOpcodeValue::Select => {
                let p = select_parameters_of(Node::op(node));
                if matches!((*p).semantics(), BranchSemantics::Machine) {
                    // If this is a machine select, all inputs are machine operators.
                    Self::process_input(this, node, 0, UseInfo::any());
                    Self::process_input(this, node, 1, UseInfo::any());
                    Self::process_input(this, node, 2, UseInfo::any());
                    Self::set_output(this, node, (*p).representation(), Type::any());
                } else {
                    Self::visit_select::<{ Phase::PROPAGATE as u32 }>(this, node, truncation, lowering);
                }
            }
            IrOpcodeValue::Phi => {
                Self::visit_phi::<{ Phase::PROPAGATE as u32 }>(this, node, truncation, lowering);
            }
            IrOpcodeValue::Call => {
                Self::visit_call_propagate(this, node, lowering);
            }
            IrOpcodeValue::Assert => {
                let p = assert_parameters_of(Node::op(node));
                if matches!(AssertParameters::semantics(p), BranchSemantics::Machine) {
                    // If this is a machine condition already, we don't need to do
                    // anything.
                    Self::process_input(this, node, 0, UseInfo::any());
                } else {
                    // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
                    Self::process_input(this, node, 0, UseInfo::bool());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            CommonOperatorBuilder::assert(
                                Self::common(this),
                                BranchSemantics::Machine,
                                AssertParameters::condition_string(p),
                                AssertParameters::file(p),
                                AssertParameters::line(p),
                            ),
                        );
                    }
                }
                Self::enqueue_input_with_use_info(
                    this,
                    node,
                    NodeProperties::first_control_index(node),
                    UseInfo::none(),
                );
            }
            // ------------------------------------------------------------------
            // JavaScript operators.
            // ------------------------------------------------------------------
            IrOpcodeValue::JSToNumber | IrOpcodeValue::JSToNumberConvertBigInt | IrOpcodeValue::JSToNumeric => {
                // DCHECK(NodeProperties::GetType(node).Is(Type::Union(Type::BigInt(), Type::number_or_oddball(),
                //     graph()->zone())));
                Self::visit_inputs(this, node);
                // TODO(bmeurer): Optimize somewhat based on input type?
                if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                    Self::set_output(this, node, MachineRepresentation::Word32, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        SimplifiedLowering::do_js_to_number_or_numeric_truncates_to_word32(lowering, node, this);
                    }
                } else if truncation.truncates_oddball_and_bigint_to_number() {
                    Self::set_output(this, node, MachineRepresentation::Float64, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        SimplifiedLowering::do_js_to_number_or_numeric_truncates_to_float64(lowering, node, this);
                    }
                } else {
                    Self::set_output(this, node, MachineRepresentation::Tagged, Type::any());
                }
            }
            IrOpcodeValue::JSToBigInt | IrOpcodeValue::JSToBigIntConvertNumber => {
                Self::visit_inputs(this, node);
                Self::set_output(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            // ------------------------------------------------------------------
            // Simplified operators.
            // ------------------------------------------------------------------
            IrOpcodeValue::ToBoolean => {
                if truncation.is_used_as_bool() {
                    Self::process_input(this, node, 0, UseInfo::bool());
                    Self::set_output(this, node, MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    Self::visit_inputs(this, node);
                    Self::set_output(this, node, MachineRepresentation::TaggedPointer, Type::any());
                }
            }
            IrOpcodeValue::BooleanNot => {
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    let input_info = Self::get_info(this, Node::input_at(node, 0));
                    if matches!(RepresentationSelectorNodeInfo::representation(input_info), MachineRepresentation::Bit)
                    {
                        // boolean_not(x: kRepBit) => Word32Equal(x, #0)
                        Node::append_input(
                            node,
                            MachineGraph::zone((*this).jsgraph as *const MachineGraph),
                            MachineGraph::int32_constant((*this).jsgraph as *mut MachineGraph, 0),
                        );
                        Self::change_op(
                            this,
                            node,
                            MachineOperatorBuilder::word32_equal(SimplifiedLowering::machine(lowering)),
                        );
                    } else if can_be_tagged_pointer(RepresentationSelectorNodeInfo::representation(input_info)) {
                        // boolean_not(x: kRepTagged) => TaggedEqual(x, #false)
                        Node::append_input(
                            node,
                            MachineGraph::zone((*this).jsgraph as *const MachineGraph),
                            JSGraph::false_constant((*this).jsgraph).to_node_ptr(),
                        );
                        Self::change_op(
                            this,
                            node,
                            MachineOperatorBuilder::tagged_equal(SimplifiedLowering::machine(lowering)),
                        );
                    } else {
                        // DCHECK(type_of(node->input_at(0)).is_none());
                        Self::defer_replacement(
                            this,
                            node,
                            MachineGraph::int32_constant(SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph, 0),
                        );
                    }
                } else {
                    // No input representation requirement; adapt during lowering.
                    Self::process_input(this, node, 0, UseInfo::any_truncating_to_bool());
                    Self::set_output(this, node, MachineRepresentation::Bit, Type::any());
                }
            }
            IrOpcodeValue::NumberEqual => {
                let lhs_type = Self::type_of(this, Node::input_at(node, 0));
                let rhs_type = Self::type_of(this, Node::input_at(node, 1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass IdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                // For equality we also handle the case that one side is non-zero, in
                // which case we allow to truncate NaN to 0 on the other side.
                if (Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero())
                    && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero()))
                    || (Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero_or_nan())
                        && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero_or_nan())
                        && Self::one_input_cannot_be(this, node, (*(*this).type_cache).zeroish))
                {
                    // => unsigned Int32Cmp
                    Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_op(this, node, Self::uint32_op(this, node));
                    }
                    return;
                }
                if (Type::is(&raw const lhs_type, Type::signed32_or_minus_zero())
                    && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero()))
                    || (Type::is(&raw const lhs_type, Type::signed32_or_minus_zero_or_nan())
                        && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero_or_nan())
                        && Self::one_input_cannot_be(this, node, (*(*this).type_cache).zeroish))
                {
                    // => signed Int32Cmp
                    Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_op(this, node, Self::int32_op(this, node));
                    }
                    return;
                }
                if Type::is(&raw const lhs_type, Type::boolean()) && Type::is(&raw const rhs_type, Type::boolean()) {
                    Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        this,
                        node,
                        UseInfo::bool(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            MachineOperatorBuilder::word32_equal(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                // => Float64Cmp
                Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::change_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberLessThan | IrOpcodeValue::NumberLessThanOrEqual => {
                let lhs_type = Self::type_of(this, Node::input_at(node, 0));
                let rhs_type = Self::type_of(this, Node::input_at(node, 1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass IdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                if Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero())
                    && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero())
                {
                    // => unsigned Int32Cmp
                    Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_op(this, node, Self::uint32_op(this, node));
                    }
                } else if Type::is(&raw const lhs_type, Type::signed32_or_minus_zero())
                    && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero())
                {
                    // => signed Int32Cmp
                    Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_op(this, node, Self::int32_op(this, node));
                    }
                } else {
                    // => Float64Cmp
                    Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_op(this, node, Self::float64_op(this, node));
                    }
                }
            }
            IrOpcodeValue::SpeculativeSmallIntegerAdd | IrOpcodeValue::SpeculativeSmallIntegerSubtract => {
                Self::visit_speculative_small_integer_additive_op::<{ Phase::PROPAGATE as u32 }>(
                    this, node, truncation, lowering,
                );
            }
            IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract
            | IrOpcodeValue::SpeculativeNumberAdd
            | IrOpcodeValue::SpeculativeNumberSubtract => {
                Self::visit_speculative_additive_op::<{ Phase::PROPAGATE as u32 }>(this, node, truncation, lowering);
            }
            IrOpcodeValue::SpeculativeNumberLessThan
            | IrOpcodeValue::SpeculativeNumberLessThanOrEqual
            | IrOpcodeValue::SpeculativeNumberEqual => {
                let lhs_type = Self::type_of(this, Node::input_at(node, 0));
                let rhs_type = Self::type_of(this, Node::input_at(node, 1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass IdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                if Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero())
                    && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero())
                {
                    // => unsigned Int32Cmp
                    Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::uint32_op(this, node));
                    }
                    return;
                } else if Type::is(&raw const lhs_type, Type::signed32_or_minus_zero())
                    && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero())
                {
                    // => signed Int32Cmp
                    Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                    }
                    return;
                } else if Type::is(&raw const lhs_type, Type::boolean())
                    && Type::is(&raw const rhs_type, Type::boolean())
                {
                    Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        this,
                        node,
                        UseInfo::bool(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                    }
                    return;
                }
                // Try to use type feedback.
                let hint = number_operation_hint_of(Node::op(node));
                match hint {
                    NumberOperationHint::SignedSmall => {
                        if Self::propagate::<{ Phase::PROPAGATE as u32 }>() {
                            Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                                this,
                                node,
                                checked_use_info_as_word32_from_hint(
                                    hint,
                                    IdentifyZeros::IdentifyZeros,
                                    &FeedbackSource::new(),
                                ),
                                MachineRepresentation::Bit,
                                Type::any(),
                            );
                        } else if Self::retype::<{ Phase::PROPAGATE as u32 }>() {
                            Self::set_output(this, node, MachineRepresentation::Bit, Type::any());
                        } else {
                            // DCHECK(lower<T>());
                            let lhs = Node::input_at(node, 0);
                            let rhs = Node::input_at(node, 1);
                            if Self::is_node_representation_tagged(this, lhs)
                                && Self::is_node_representation_tagged(this, rhs)
                            {
                                Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                                    this,
                                    node,
                                    UseInfo::checked_signed_small_as_tagged_signed(
                                        FeedbackSource::new(),
                                        IdentifyZeros::IdentifyZeros,
                                    ),
                                    MachineRepresentation::Bit,
                                    Type::any(),
                                );
                                Self::change_to_pure_op(
                                    this,
                                    node,
                                    RepresentationChanger::tagged_signed_operator_for(
                                        (*this).changer,
                                        Node::opcode(node),
                                    ),
                                );
                            } else {
                                Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                                    this,
                                    node,
                                    checked_use_info_as_word32_from_hint(
                                        hint,
                                        IdentifyZeros::IdentifyZeros,
                                        &FeedbackSource::new(),
                                    ),
                                    MachineRepresentation::Bit,
                                    Type::any(),
                                );
                                Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                            }
                        }
                    }
                    NumberOperationHint::SignedSmallInputs | NumberOperationHint::AdditiveSafeInteger => {
                        // This doesn't make sense for compare operations.
                        unreachable!();
                    }
                    NumberOperationHint::NumberOrOddball
                    | NumberOperationHint::NumberOrBoolean
                    | NumberOperationHint::Number => {
                        if hint == NumberOperationHint::NumberOrOddball {
                            // Abstract and strict equality don't perform ToNumber conversions
                            // on Oddballs, so make sure we don't accidentially sneak in a
                            // hint with Oddball feedback here.
                            // DCHECK_NE(IrOpcode::SpeculativeNumberEqual, node->opcode());
                        }
                        Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            this,
                            node,
                            checked_use_info_as_float64_from_hint(
                                hint,
                                &FeedbackSource::new(),
                                IdentifyZeros::IdentifyZeros,
                            ),
                            MachineRepresentation::Bit,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::NumberAdd | IrOpcodeValue::NumberSubtract => {
                if Type::is(
                    &Self::type_of(this, Node::input_at(node, 0)),
                    (*(*this).type_cache).additive_safe_integer_or_minus_zero,
                ) && Type::is(
                    &Self::type_of(this, Node::input_at(node, 1)),
                    (*(*this).type_cache).additive_safe_integer_or_minus_zero,
                ) && (Type::is(&Self::type_of(this, node), Type::signed32())
                    || Type::is(&Self::type_of(this, node), Type::unsigned32())
                    || truncation.is_used_as_word32())
                {
                    // => Int32Add/Sub
                    Self::visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                    }
                } else if MachineOperatorBuilder::is64(MachineGraph::machine((*this).jsgraph as *const MachineGraph))
                    && Self::both_inputs_are(this, node, (*(*this).type_cache).safe_integer)
                    && Type::is(&Self::get_upper_bound(this, node), (*(*this).type_cache).safe_integer)
                {
                    // => Int64Add/Sub
                    Self::visit_int64_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int64_op(this, node));
                    }
                } else {
                    // => Float64Add/Sub
                    Self::visit_float64_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                    }
                }
            }
            IrOpcodeValue::SpeculativeNumberMultiply => {
                if Self::both_inputs_are(this, node, Type::integral32())
                    && (Type::is(&NodeProperties::get_type(node), Type::signed32())
                        || Type::is(&NodeProperties::get_type(node), Type::unsigned32())
                        || (truncation.is_used_as_word32()
                            && Type::is(
                                &NodeProperties::get_type(node),
                                (*(*this).type_cache).safe_integer_or_minus_zero,
                            )))
                {
                    // Multiply reduces to Int32Mul if the inputs are integers, and
                    // (a) the output is either known to be Signed32, or
                    // (b) the output is known to be Unsigned32, or
                    // (c) the uses are truncating and the result is in the safe
                    //     integer range.
                    Self::visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                    }
                    return;
                }
                // Try to use type feedback.
                let hint = number_operation_hint_of(Node::op(node));
                let input0_type = Self::type_of(this, Node::input_at(node, 0));
                let input1_type = Self::type_of(this, Node::input_at(node, 1));
                // Handle the case when no int32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if Self::both_inputs_are(this, node, Type::signed32()) {
                    // If both inputs and feedback are int32, use the overflow op.
                    if matches!(hint, NumberOperationHint::SignedSmall) {
                        Self::visit_for_checked_int32_mul::<{ Phase::PROPAGATE as u32 }>(
                            this,
                            node,
                            truncation,
                            input0_type,
                            input1_type,
                            UseInfo::truncating_word32(),
                        );
                        return;
                    }
                }
                if matches!(hint, NumberOperationHint::SignedSmall) {
                    Self::visit_for_checked_int32_mul::<{ Phase::PROPAGATE as u32 }>(
                        this,
                        node,
                        truncation,
                        input0_type,
                        input1_type,
                        checked_use_info_as_word32_from_hint(
                            hint,
                            IdentifyZeros::DistinguishZeros,
                            &FeedbackSource::new(),
                        ),
                    );
                    return;
                }
                // Checked float64 x float64 => float64
                Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    this,
                    node,
                    UseInfo::checked_number_or_oddball_as_float64(
                        IdentifyZeros::DistinguishZeros,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberMultiply => {
                if Type::is(&Self::type_of(this, Node::input_at(node, 0)), Type::integral32())
                    && Type::is(&Self::type_of(this, Node::input_at(node, 1)), Type::integral32())
                    && (Type::is(&Self::type_of(this, node), Type::signed32())
                        || Type::is(&Self::type_of(this, node), Type::unsigned32())
                        || (truncation.is_used_as_word32()
                            && Type::is(&Self::type_of(this, node), (*(*this).type_cache).safe_integer_or_minus_zero)))
                {
                    // Multiply reduces to Int32Mul if the inputs are integers, and
                    // (a) the output is either known to be Signed32, or
                    // (b) the output is known to be Unsigned32, or
                    // (c) the uses are truncating and the result is in the safe
                    //     integer range.
                    Self::visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                    }
                    return;
                }
                // Number x Number => Float64Mul
                Self::visit_float64_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::SpeculativeNumberDivide => {
                // Int32Div/Uint32Div silently return 0 for div-by-zero (instead of
                // producing ±Infinity/NaN). That is fine for a plain word32
                // truncation, but NOT when the caller requested a safe-integer
                // check: such a caller expects to see the non-integer result so it
                // can deopt. Gate the integer shortcut on !check_safe_integer() when
                // the trigger is the truncation alone.
                if Self::both_inputs_are_unsigned32(this, node)
                    && truncation.is_used_as_word32()
                    && !truncation.check_safe_integer()
                {
                    // => unsigned Uint32Div
                    Self::visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::uint32_div(lowering, node));
                    }
                    return;
                }
                if Self::both_inputs_are_signed32(this, node) {
                    if Type::is(&NodeProperties::get_type(node), Type::signed32()) {
                        // => signed Int32Div
                        Self::visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::defer_replacement(this, node, SimplifiedLowering::int32_div(lowering, node));
                        }
                        return;
                    }
                    if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                        // => signed Int32Div
                        Self::visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::defer_replacement(this, node, SimplifiedLowering::int32_div(lowering, node));
                        }
                        return;
                    }
                }
                // Try to use type feedback.
                let hint = number_operation_hint_of(Node::op(node));
                // Handle the case when no uint32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if Self::both_inputs_are_unsigned32(this, node) {
                    if matches!(hint, NumberOperationHint::SignedSmall) {
                        Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            this,
                            node,
                            UseInfo::truncating_word32(),
                            MachineRepresentation::Word32,
                            Type::unsigned32(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::change_to_uint32_overflow_op(this, node);
                        }
                        return;
                    }
                }
                // Handle the case when no int32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if Self::both_inputs_are_signed32(this, node) {
                    // If both the inputs the feedback are int32, use the overflow op.
                    if matches!(hint, NumberOperationHint::SignedSmall) {
                        Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            this,
                            node,
                            UseInfo::truncating_word32(),
                            MachineRepresentation::Word32,
                            Type::signed32(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::change_to_int32_overflow_op(this, node);
                        }
                        return;
                    }
                }
                if matches!(hint, NumberOperationHint::SignedSmall | NumberOperationHint::SignedSmallInputs) {
                    // If the result is truncated, we only need to check the inputs.
                    if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                        Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            this,
                            node,
                            checked_use_info_as_word32_from_hint(
                                hint,
                                IdentifyZeros::DistinguishZeros,
                                &FeedbackSource::new(),
                            ),
                            MachineRepresentation::Word32,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::replace_with_value_node(this, node, SimplifiedLowering::int32_div(lowering, node));
                        }
                        return;
                    } else if !matches!(hint, NumberOperationHint::SignedSmallInputs) {
                        Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            this,
                            node,
                            checked_use_info_as_word32_from_hint(
                                hint,
                                IdentifyZeros::DistinguishZeros,
                                &FeedbackSource::new(),
                            ),
                            MachineRepresentation::Word32,
                            Type::signed32(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::change_to_int32_overflow_op(this, node);
                        }
                        return;
                    }
                }
                // default case => Float64Div
                Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    this,
                    node,
                    UseInfo::checked_number_or_oddball_as_float64(
                        IdentifyZeros::DistinguishZeros,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberDivide => {
                // See speculative_number_divide: Int32Div/Uint32Div map div-by-zero to
                // 0, losing ±Infinity/NaN, which is only acceptable for a plain
                // word32 truncation — not when a safe-integer check is required.
                if Type::is(&Self::type_of(this, Node::input_at(node, 0)), Type::unsigned32())
                    && Type::is(&Self::type_of(this, Node::input_at(node, 1)), Type::unsigned32())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || Type::is(&Self::type_of(this, node), Type::unsigned32()))
                {
                    // => unsigned Uint32Div
                    Self::visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::uint32_div(lowering, node));
                    }
                    return;
                }
                if Type::is(&Self::type_of(this, Node::input_at(node, 0)), Type::signed32())
                    && Type::is(&Self::type_of(this, Node::input_at(node, 1)), Type::signed32())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || Type::is(&Self::type_of(this, node), Type::signed32()))
                {
                    // => signed Int32Div
                    Self::visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::int32_div(lowering, node));
                    }
                    return;
                }
                // Number x Number => Float64Div
                Self::visit_float64_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::Unsigned32Divide => {
                check!(
                    Type::is(&Self::type_of(this, Node::input_at(node, 0)), Type::unsigned32()),
                    c"TypeOf(node->InputAt(0)).Is(Type::Unsigned32())"
                );
                check!(
                    Type::is(&Self::type_of(this, Node::input_at(node, 1)), Type::unsigned32()),
                    c"TypeOf(node->InputAt(1)).Is(Type::Unsigned32())"
                );
                // => unsigned Uint32Div
                Self::visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::defer_replacement(this, node, SimplifiedLowering::uint32_div(lowering, node));
                }
            }
            IrOpcodeValue::SpeculativeNumberModulus => {
                Self::visit_speculative_number_modulus::<{ Phase::PROPAGATE as u32 }>(this, node, truncation, lowering);
            }
            IrOpcodeValue::NumberModulus => {
                let lhs_type = Self::type_of(this, Node::input_at(node, 0));
                let rhs_type = Self::type_of(this, Node::input_at(node, 1));
                // Int32Mod/Uint32Mod silently return 0 for mod-by-zero. That is fine
                // for a plain word32 truncation (NaN | 0 == 0), but NOT when the
                // caller requested a safe-integer check: such a caller expects to see
                // NaN so it can deopt. Gate the integer shortcut on
                // !check_safe_integer() when the trigger is the truncation alone.
                if Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero_or_nan())
                    && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero_or_nan())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || Type::is(&Self::type_of(this, node), Type::unsigned32()))
                {
                    // => unsigned Uint32Mod
                    Self::visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::uint32_mod(lowering, node));
                    }
                    return;
                }
                if Type::is(&raw const lhs_type, Type::signed32_or_minus_zero_or_nan())
                    && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero_or_nan())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || Type::is(&Self::type_of(this, node), Type::signed32())
                        || (truncation.identifies_zero_and_minus_zero()
                            && Type::is(&Self::type_of(this, node), Type::signed32_or_minus_zero())))
                {
                    // => signed Int32Mod
                    Self::visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::int32_mod(lowering, node));
                    }
                    return;
                }
                // => Float64Mod
                // For the left hand side we just propagate the identify zeros
                // mode of the {truncation}; and for modulus the sign of the
                // right hand side doesn't matter anyways, so in particular there's
                // no observable difference between a 0 and a -0 then.
                let lhs_use = UseInfo::truncating_float64(truncation.identify_zeros());
                let rhs_use = UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros);
                Self::visit_binop_use_info_propagate(
                    this,
                    node,
                    lhs_use,
                    rhs_use,
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberBitwiseOr | IrOpcodeValue::NumberBitwiseXor | IrOpcodeValue::NumberBitwiseAnd => {
                Self::visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::change_op(this, node, Self::int32_op(this, node));
                }
            }
            IrOpcodeValue::SpeculativeNumberBitwiseOr
            | IrOpcodeValue::SpeculativeNumberBitwiseXor
            | IrOpcodeValue::SpeculativeNumberBitwiseAnd => {
                Self::visit_speculative_int32_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                }
            }
            IrOpcodeValue::NumberShiftLeft => {
                let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                Self::visit_binop_use_info_propagate(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::mask_shift_operand(this, node, rhs_type);
                    Self::change_to_pure_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_shl(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::SpeculativeNumberShiftLeft => {
                if Self::both_inputs_are(this, node, Type::number_or_oddball()) {
                    let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                    Self::visit_binop_use_info_propagate(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::mask_shift_operand(this, node, rhs_type);
                        Self::change_to_pure_op(
                            this,
                            node,
                            MachineOperatorBuilder::word32_shl(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                let hint = number_operation_hint_of(Node::op(node));
                let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    this,
                    node,
                    checked_use_info_as_word32_from_hint(hint, IdentifyZeros::IdentifyZeros, &FeedbackSource::new()),
                    MachineRepresentation::Word32,
                    Type::signed32(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::mask_shift_operand(this, node, rhs_type);
                    Self::change_to_pure_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_shl(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::NumberShiftRight => {
                let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                Self::visit_binop_use_info_propagate(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::mask_shift_operand(this, node, rhs_type);
                    Self::change_to_pure_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_sar(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::SpeculativeNumberShiftRight => {
                if Self::both_inputs_are(this, node, Type::number_or_oddball()) {
                    let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                    Self::visit_binop_use_info_propagate(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::mask_shift_operand(this, node, rhs_type);
                        Self::change_to_pure_op(
                            this,
                            node,
                            MachineOperatorBuilder::word32_sar(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                let hint = number_operation_hint_of(Node::op(node));
                let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    this,
                    node,
                    checked_use_info_as_word32_from_hint(hint, IdentifyZeros::IdentifyZeros, &FeedbackSource::new()),
                    MachineRepresentation::Word32,
                    Type::signed32(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::mask_shift_operand(this, node, rhs_type);
                    Self::change_to_pure_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_sar(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::NumberShiftRightLogical => {
                let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                Self::visit_binop_use_info_propagate(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::mask_shift_operand(this, node, rhs_type);
                    Self::change_to_pure_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_shr(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::SpeculativeNumberShiftRightLogical => {
                let hint = number_operation_hint_of(Node::op(node));
                let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                if Type::is(&raw const rhs_type, (*(*this).type_cache).zeroish)
                    && matches!(hint, NumberOperationHint::SignedSmall)
                    && !truncation.is_used_as_word32()
                {
                    // The signed_small or Signed32 feedback means that the results that we
                    // have seen so far were of type Unsigned31.  We speculate that this
                    // will continue to hold.  Moreover, since the RHS is 0, the result
                    // will just be the (converted) LHS.
                    Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        this,
                        node,
                        checked_use_info_as_word32_from_hint(
                            hint,
                            IdentifyZeros::IdentifyZeros,
                            &FeedbackSource::new(),
                        ),
                        MachineRepresentation::Word32,
                        Type::unsigned31(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Node::remove_input(node, 1);
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::checked_uint32_to_int32(
                                Self::simplified(this),
                                &FeedbackSource::new(),
                            ),
                        );
                    }
                    return;
                }
                if Self::both_inputs_are(this, node, Type::number_or_oddball()) {
                    Self::visit_binop_use_info_propagate(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::mask_shift_operand(this, node, rhs_type);
                        Self::change_to_pure_op(
                            this,
                            node,
                            MachineOperatorBuilder::word32_shr(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    this,
                    node,
                    checked_use_info_as_word32_from_hint(hint, IdentifyZeros::IdentifyZeros, &FeedbackSource::new()),
                    MachineRepresentation::Word32,
                    Type::unsigned32(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::mask_shift_operand(this, node, rhs_type);
                    Self::change_to_pure_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_shr(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::NumberAbs => {
                // number_abs maps both 0 and -0 to 0, so we can generally
                // pass the IdentifyZeros truncation to its input, and
                // choose to ignore minus zero in all cases.
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::unsigned32_or_minus_zero()) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Type::intersect(input_type, Type::unsigned32(), Self::zone(this)),
                                Node::input_at(node, 0),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, Type::signed32_or_minus_zero()) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Type::intersect(input_type, Type::unsigned32(), Self::zone(this)),
                                SimplifiedLowering::int32_abs(lowering, node),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, (*(*this).type_cache).positive_integer_or_nan) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_op(this, node, Self::float64_op(this, node));
                    }
                }
            }
            IrOpcodeValue::NumberClz32 => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::change_op(this, node, Self::uint32_op(this, node));
                }
            }
            IrOpcodeValue::NumberImul => {
                Self::visit_binop_use_info_propagate(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::change_op(this, node, Self::uint32_op(this, node));
                }
            }
            IrOpcodeValue::NumberFround => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::change_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberMax => {
                // It is safe to use the feedback types for left and right hand side
                // here, since we can only narrow those types and thus we can only
                // promise a more specific truncation.
                // For NumberMax we generally propagate whether the truncation
                // identifies zeros to the inputs, and we choose to ignore minus
                // zero in those cases.
                let lhs_type = Self::type_of(this, Node::input_at(node, 0));
                let rhs_type = Self::type_of(this, Node::input_at(node, 1));
                if (Type::is(&raw const lhs_type, Type::unsigned32())
                    && Type::is(&raw const rhs_type, Type::unsigned32()))
                    || (Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero())
                        && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    Self::visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        SimplifiedLowering::do_max(
                            lowering,
                            node,
                            MachineOperatorBuilder::uint32_less_than(SimplifiedLowering::machine(lowering)),
                            MachineRepresentation::Word32,
                        );
                    }
                } else if (Type::is(&raw const lhs_type, Type::signed32())
                    && Type::is(&raw const rhs_type, Type::signed32()))
                    || (Type::is(&raw const lhs_type, Type::signed32_or_minus_zero())
                        && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    Self::visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        SimplifiedLowering::do_max(
                            lowering,
                            node,
                            MachineOperatorBuilder::int32_less_than(SimplifiedLowering::machine(lowering)),
                            MachineRepresentation::Word32,
                        );
                    }
                } else if MachineOperatorBuilder::is64(MachineGraph::machine((*this).jsgraph as *const MachineGraph))
                    && Type::is(&raw const lhs_type, (*(*this).type_cache).safe_integer)
                    && Type::is(&raw const rhs_type, (*(*this).type_cache).safe_integer)
                {
                    Self::visit_int64_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        SimplifiedLowering::do_max(
                            lowering,
                            node,
                            MachineOperatorBuilder::int64_less_than(SimplifiedLowering::machine(lowering)),
                            MachineRepresentation::Word64,
                        );
                    }
                } else {
                    Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(truncation.identify_zeros()),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        // If the right hand side is not NaN, and the left hand side
                        // is not NaN (or -0 if the difference between the zeros is
                        // observed), we can do a simple floating point comparison here.
                        if Type::is(
                            &raw const lhs_type,
                            if truncation.identifies_zero_and_minus_zero() {
                                Type::ordered_number()
                            } else {
                                Type::plain_number()
                            },
                        ) && Type::is(&raw const rhs_type, Type::ordered_number())
                        {
                            SimplifiedLowering::do_max(
                                lowering,
                                node,
                                MachineOperatorBuilder::float64_less_than(SimplifiedLowering::machine(lowering)),
                                MachineRepresentation::Float64,
                            );
                        } else {
                            Self::change_op(this, node, Self::float64_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::NumberMin => {
                // It is safe to use the feedback types for left and right hand side
                // here, since we can only narrow those types and thus we can only
                // promise a more specific truncation.
                // For NumberMin we generally propagate whether the truncation
                // identifies zeros to the inputs, and we choose to ignore minus
                // zero in those cases.
                let lhs_type = Self::type_of(this, Node::input_at(node, 0));
                let rhs_type = Self::type_of(this, Node::input_at(node, 1));
                if (Type::is(&raw const lhs_type, Type::unsigned32())
                    && Type::is(&raw const rhs_type, Type::unsigned32()))
                    || (Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero())
                        && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    Self::visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        SimplifiedLowering::do_min(
                            lowering,
                            node,
                            MachineOperatorBuilder::uint32_less_than(SimplifiedLowering::machine(lowering)),
                            MachineRepresentation::Word32,
                        );
                    }
                } else if (Type::is(&raw const lhs_type, Type::signed32())
                    && Type::is(&raw const rhs_type, Type::signed32()))
                    || (Type::is(&raw const lhs_type, Type::signed32_or_minus_zero())
                        && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    Self::visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        SimplifiedLowering::do_min(
                            lowering,
                            node,
                            MachineOperatorBuilder::int32_less_than(SimplifiedLowering::machine(lowering)),
                            MachineRepresentation::Word32,
                        );
                    }
                } else if MachineOperatorBuilder::is64(MachineGraph::machine((*this).jsgraph as *const MachineGraph))
                    && Type::is(&raw const lhs_type, (*(*this).type_cache).safe_integer)
                    && Type::is(&raw const rhs_type, (*(*this).type_cache).safe_integer)
                {
                    Self::visit_int64_binop::<{ Phase::PROPAGATE as u32 }>(this, node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        SimplifiedLowering::do_min(
                            lowering,
                            node,
                            MachineOperatorBuilder::int64_less_than(SimplifiedLowering::machine(lowering)),
                            MachineRepresentation::Word64,
                        );
                    }
                } else {
                    Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(truncation.identify_zeros()),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        // If the left hand side is not NaN, and the right hand side
                        // is not NaN (or -0 if the difference between the zeros is
                        // observed), we can do a simple floating point comparison here.
                        if Type::is(&raw const lhs_type, Type::ordered_number())
                            && Type::is(
                                &raw const rhs_type,
                                if truncation.identifies_zero_and_minus_zero() {
                                    Type::ordered_number()
                                } else {
                                    Type::plain_number()
                                },
                            )
                        {
                            SimplifiedLowering::do_min(
                                lowering,
                                node,
                                MachineOperatorBuilder::float64_less_than_or_equal(SimplifiedLowering::machine(
                                    lowering,
                                )),
                                MachineRepresentation::Float64,
                            );
                        } else {
                            Self::change_op(this, node, Self::float64_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeNumberPow => {
                // Checked float64 ** float64 => float64
                Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    this,
                    node,
                    UseInfo::checked_number_or_oddball_as_float64(
                        IdentifyZeros::DistinguishZeros,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberAtan2 | IrOpcodeValue::NumberPow => {
                Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::change_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberCeil
            | IrOpcodeValue::NumberFloor
            | IrOpcodeValue::NumberRound
            | IrOpcodeValue::NumberTrunc => {
                // For number_ceil, number_floor, number_round and number_trunc we propagate
                // the zero identification part of the truncation, and we turn them into
                // no-ops if we figure out (late) that their input is already an
                // integer, NaN or -0.
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::truncating_float64(truncation.identify_zeros()),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    if Type::is(&raw const input_type, (*(*this).type_cache).integer_or_minus_zero_or_nan) {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    } else if matches!(Node::opcode(node), IrOpcodeValue::NumberRound) {
                        Self::defer_replacement(this, node, SimplifiedLowering::float64_round(lowering, node));
                    } else {
                        Self::change_op(this, node, Self::float64_op(this, node));
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntAsIntN | IrOpcodeValue::SpeculativeBigIntAsUintN => {
                let is_asuintn = matches!(Node::opcode(node), IrOpcodeValue::SpeculativeBigIntAsUintN);
                let p = *speculative_bigint_as_n_parameters_of(Node::op(node));
                // DCHECK_LE(0, p.bits());
                // DCHECK_LE(p.bits(), 64);
                Self::process_input(
                    this,
                    node,
                    0,
                    UseInfo::checked_bigint_truncating_word64(*SpeculativeBigIntAsNParameters::feedback(&raw const p)),
                );
                Self::set_output(
                    this,
                    node,
                    MachineRepresentation::Word64,
                    if is_asuintn { Type::unsigned_bigint64() } else { Type::signed_bigint64() },
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    if SpeculativeBigIntAsNParameters::bits(&raw const p) == 0 {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Type::unsigned_bigint63(),
                                MachineGraph::int64_constant((*this).jsgraph as *mut MachineGraph, 0),
                            ),
                        );
                    } else if SpeculativeBigIntAsNParameters::bits(&raw const p) == 64 {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &if is_asuintn { Type::unsigned_bigint64() } else { Type::signed_bigint64() },
                                Node::input_at(node, 0),
                            ),
                        );
                    } else if is_asuintn {
                        let mask = 1u64
                            .wrapping_shl(SpeculativeBigIntAsNParameters::bits(&raw const p) as u32)
                            .wrapping_sub(1) as usize;
                        Self::change_unary_to_pure_binary_op(
                            this,
                            node,
                            MachineOperatorBuilder::word64_and(SimplifiedLowering::machine(lowering)),
                            1,
                            MachineGraph::int64_constant((*this).jsgraph as *mut MachineGraph, mask as isize),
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
                        let value = Node::input_at(node, 0);
                        let shifted = TFGraph::new_node_with_2_nodes(
                            Self::graph(this),
                            MachineOperatorBuilder::word64_shl(SimplifiedLowering::machine(lowering)),
                            value,
                            MachineGraph::uint64_constant((*this).jsgraph as *mut MachineGraph, shift),
                        );
                        let unshifted = TFGraph::new_node_with_2_nodes(
                            Self::graph(this),
                            MachineOperatorBuilder::word64_sar(SimplifiedLowering::machine(lowering)),
                            shifted,
                            MachineGraph::uint64_constant((*this).jsgraph as *mut MachineGraph, shift),
                        );
                        Self::replace_with_pure_node(this, node, unshifted);
                    }
                }
            }
            IrOpcodeValue::NumberAcos
            | IrOpcodeValue::NumberAcosh
            | IrOpcodeValue::NumberAsin
            | IrOpcodeValue::NumberAsinh
            | IrOpcodeValue::NumberAtan
            | IrOpcodeValue::NumberAtanh
            | IrOpcodeValue::NumberCos
            | IrOpcodeValue::NumberCosh
            | IrOpcodeValue::NumberExp
            | IrOpcodeValue::NumberExpm1
            | IrOpcodeValue::NumberLog
            | IrOpcodeValue::NumberLog1p
            | IrOpcodeValue::NumberLog2
            | IrOpcodeValue::NumberLog10
            | IrOpcodeValue::NumberCbrt
            | IrOpcodeValue::NumberSin
            | IrOpcodeValue::NumberSinh
            | IrOpcodeValue::NumberTan
            | IrOpcodeValue::NumberTanh => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::change_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberSign => {
                if Self::input_is(this, node, Type::signed32()) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::int32_sign(lowering, node));
                    }
                } else {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::float64_sign(lowering, node));
                    }
                }
            }
            IrOpcodeValue::NumberSilenceNaN => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::ordered_number()) {
                    // No need to silence anything if the input cannot be NaN.
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    let mode = silence_nan_mode_of(Node::op(node));
                    if matches!(mode, SilenceNanMode::PreserveUndefined)
                        && Type::maybe(&raw const input_type, Type::undefined())
                    {
                        Self::visit_unop_propagate(
                            this,
                            node,
                            UseInfo::truncating_float64_or_undefined(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        // We preserve number_silence_nan here and lower in graph builder.
                    } else {
                        Self::visit_unop_propagate(
                            this,
                            node,
                            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::change_op(this, node, Self::float64_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::NumberSqrt => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::change_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberToBoolean => {
                // For number_to_boolean we don't care whether the input is 0 or
                // -0, since both of them are mapped to false anyways, so we
                // can generally pass IdentifyZeros truncation.
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::integral32_or_minus_zero_or_nan()) {
                    // 0, -0 and NaN all map to false, so we can safely truncate
                    // all of them to zero here.
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        SimplifiedLowering::do_integral32_to_bit(lowering, node);
                    }
                } else if Type::is(&raw const input_type, Type::ordered_number()) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        SimplifiedLowering::do_ordered_number_to_bit(lowering, node);
                    }
                } else {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        SimplifiedLowering::do_number_to_bit(lowering, node);
                    }
                }
            }
            IrOpcodeValue::NumberToInt32 => {
                // Just change representation if necessary.
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::NumberToString => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::NumberToUint32 => {
                // Just change representation if necessary.
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::NumberToUint8Clamped => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, (*(*this).type_cache).uint8_or_minus_zero_or_nan) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else if Type::is(&raw const input_type, Type::unsigned32_or_minus_zero_or_nan()) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        SimplifiedLowering::do_unsigned32_to_uint8_clamped(lowering, node);
                    }
                } else if Type::is(&raw const input_type, Type::signed32_or_minus_zero_or_nan()) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        SimplifiedLowering::do_signed32_to_uint8_clamped(lowering, node);
                    }
                } else if Type::is(&raw const input_type, (*(*this).type_cache).integer_or_minus_zero_or_nan) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        SimplifiedLowering::do_integer_to_uint8_clamped(lowering, node);
                    }
                } else {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        SimplifiedLowering::do_number_to_uint8_clamped(lowering, node);
                    }
                }
            }
            IrOpcodeValue::Integral32OrMinusZeroToBigInt => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::word64(IdentifyZeros::IdentifyZeros),
                    MachineRepresentation::Word64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::defer_replacement(
                        this,
                        node,
                        Self::insert_type_override_for_verifier(
                            this,
                            &NodeProperties::get_type(node),
                            Node::input_at(node, 0),
                        ),
                    );
                }
            }
            IrOpcodeValue::ReferenceEqual => {
                Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::change_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_equal(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::SameValueNumbersOnly => {
                Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::SameValue => {
                if truncation.is_unused() {
                    Self::visit_unused_propagate(this, node, UseInfo::none());
                    return;
                }
                if Self::both_inputs_are(this, node, Type::number()) {
                    Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::number_same_value(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::TypeOf => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::NewConsString => {
                Self::process_input(this, node, 0, UseInfo::truncating_word32()); // length
                Self::process_input(this, node, 1, UseInfo::any_tagged()); // first
                Self::process_input(this, node, 2, UseInfo::any_tagged()); // second
                Self::set_output(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::SpeculativeBigIntAdd
            | IrOpcodeValue::SpeculativeBigIntSubtract
            | IrOpcodeValue::SpeculativeBigIntMultiply => {
                if truncation.is_unused() && Self::both_inputs_are(this, node, Type::bigint()) {
                    Self::visit_unused_propagate(this, node, UseInfo::none());
                    return;
                }
                if is64() && truncation.is_used_as_word64() {
                    Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        this,
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int64_op(this, node));
                    }
                    return;
                }
                let hint = bigint_operation_hint_of(Node::op(node));
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Word64,
                            Type::signed_bigint64(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::change_op(this, node, Self::int64_overflow_op(this, node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::change_op(this, node, Self::bigint_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntDivide | IrOpcodeValue::SpeculativeBigIntModulus => {
                if truncation.is_unused() && Self::both_inputs_are(this, node, Type::bigint()) {
                    Self::visit_unused_propagate(this, node, UseInfo::none());
                    return;
                }
                let hint = bigint_operation_hint_of(Node::op(node));
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Word64,
                            Type::signed_bigint64(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::change_op(this, node, Self::int64_overflow_op(this, node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::change_op(this, node, Self::bigint_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntBitwiseAnd
            | IrOpcodeValue::SpeculativeBigIntBitwiseOr
            | IrOpcodeValue::SpeculativeBigIntBitwiseXor => {
                if truncation.is_unused() && Self::both_inputs_are(this, node, Type::bigint()) {
                    Self::visit_unused_propagate(this, node, UseInfo::none());
                    return;
                }
                if is64() && truncation.is_used_as_word64() {
                    Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        this,
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int64_op(this, node));
                    }
                    return;
                }
                let hint = bigint_operation_hint_of(Node::op(node));
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Word64,
                            Type::signed_bigint64(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::change_to_pure_op(this, node, Self::int64_op(this, node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::change_op(this, node, Self::bigint_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntShiftLeft | IrOpcodeValue::SpeculativeBigIntShiftRight => {
                if truncation.is_unused() && Self::both_inputs_are(this, node, Type::bigint()) {
                    Self::visit_unused_propagate(this, node, UseInfo::none());
                    return;
                }
                if is64()
                    && Self::try_optimize_bigint64_shift::<{ Phase::PROPAGATE as u32 }>(
                        this, node, truncation, lowering,
                    )
                {
                    return;
                }
                // DCHECK_EQ(bigint_operation_hint_of(node->op()), BigIntOperationHint::kBigInt);
                Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    this,
                    node,
                    UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::change_op(this, node, Self::bigint_op(this, node));
                }
            }
            IrOpcodeValue::SpeculativeBigIntEqual
            | IrOpcodeValue::SpeculativeBigIntLessThan
            | IrOpcodeValue::SpeculativeBigIntLessThanOrEqual => {
                // Loose equality can throw a type_error when failing to cast an object
                // operand to primitive.
                if truncation.is_unused() && Self::both_inputs_are(this, node, Type::bigint()) {
                    Self::visit_unused_propagate(this, node, UseInfo::none());
                    return;
                }
                let hint = bigint_operation_hint_of(Node::op(node));
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Bit,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::change_to_pure_op(this, node, Self::int64_op(this, node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::change_to_pure_op(this, node, Self::bigint_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntNegate => {
                // NOTE: If truncation is Unused, we still need to preserve at least the
                // BigInt type check (see http://crbug.com/1431713 for some details).
                // We can use the standard lowering to word64 operations and have
                // following phases remove the unused truncation and subtraction
                // operations.
                if is64() && truncation.is_used_as_word64() {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_unary_to_pure_binary_op(
                            this,
                            node,
                            MachineOperatorBuilder::int64_sub(SimplifiedLowering::machine(lowering)),
                            0,
                            MachineGraph::int64_constant((*this).jsgraph as *mut MachineGraph, 0),
                        );
                    }
                } else {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_to_pure_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::bigint_negate(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                }
            }
            IrOpcodeValue::StringConcat => {
                // TODO(turbofan): We currently depend on having this first length input
                // to make sure that the overflow check is properly scheduled before the
                // actual string concatenation. We should also use the length to pass it
                // to the builtin or decide in optimized code how to construct the
                // resulting string (i.e. cons string or sequential string).
                Self::process_input(this, node, 0, UseInfo::tagged_signed()); // length
                Self::process_input(this, node, 1, UseInfo::any_tagged()); // first
                Self::process_input(this, node, 2, UseInfo::any_tagged()); // second
                Self::set_output(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::StringEqual
            | IrOpcodeValue::StringLessThan
            | IrOpcodeValue::StringLessThanOrEqual
            | IrOpcodeValue::StringOrOddballStrictEqual => {
                Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringCharCodeAt => {
                Self::visit_binop_use_info_propagate(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::word(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringCodePointAt => {
                Self::visit_binop_use_info_propagate(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::word(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringFromSingleCharCode => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringFromSingleCodePoint => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringFromCodePointAt => {
                Self::visit_binop_use_info_propagate(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::word(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringIndexOf => {
                Self::process_input(this, node, 0, UseInfo::any_tagged());
                Self::process_input(this, node, 1, UseInfo::any_tagged());
                Self::process_input(this, node, 2, UseInfo::tagged_signed());
                Self::set_output(this, node, MachineRepresentation::TaggedSigned, Type::any());
            }
            IrOpcodeValue::StringLength | IrOpcodeValue::StringWrapperLength => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::tagged_pointer(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
            }
            IrOpcodeValue::TypedArrayLength => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineType::PointerRepresentation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::StringSubstring => {
                Self::process_input(this, node, 0, UseInfo::any_tagged());
                Self::process_input(this, node, 1, UseInfo::truncating_word32());
                Self::process_input(this, node, 2, UseInfo::truncating_word32());
                Self::process_remaining_inputs_propagate(this, node, 3);
                Self::set_output(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::StringToLowerCaseIntl | IrOpcodeValue::StringToUpperCaseIntl => {
                Self::process_input(this, node, 0, UseInfo::any_tagged());
                Self::process_input(this, node, 1, UseInfo::tagged_pointer());
                Self::process_input(this, node, 2, UseInfo::tagged_pointer());
                Self::process_remaining_inputs_propagate(this, node, 3);
                Self::set_output(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::StringLocaleCompareIntl => {
                Self::process_input(this, node, 0, UseInfo::any_tagged()); // localeCompareFn
                Self::process_input(this, node, 1, UseInfo::any_tagged()); // left
                Self::process_input(this, node, 2, UseInfo::any_tagged()); // right
                Self::process_input(this, node, 3, UseInfo::any_tagged()); // locales
                Self::process_input(this, node, 4, UseInfo::tagged_pointer()); // context
                Self::process_input(this, node, 5, UseInfo::tagged_pointer()); // frame_state
                Self::process_remaining_inputs_propagate(this, node, 6);
                Self::set_output(this, node, MachineRepresentation::TaggedSigned, Type::any());
            }
            IrOpcodeValue::CheckBounds => {
                Self::visit_check_bounds::<{ Phase::PROPAGATE as u32 }>(this, node, lowering);
            }
            IrOpcodeValue::CheckHeapObject => {
                if Self::input_cannot_be(this, node, Type::signed_small()) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                } else {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::CheckIf => {
                Self::process_input(this, node, 0, UseInfo::bool());
                Self::process_remaining_inputs_propagate(this, node, 1);
                Self::set_output(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::CheckInternalizedString => {
                Self::visit_check::<{ Phase::PROPAGATE as u32 }>(this, node, Type::internalized_string(), lowering);
            }
            IrOpcodeValue::CheckNumber => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::number()) {
                    Self::visit_noop::<{ Phase::PROPAGATE as u32 }>(this, node, truncation, Type::any());
                } else {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckNumberOrUndefined => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                let output_type = Type::intersect(input_type, Type::number_or_undefined(), Self::zone(this));
                if Type::is(&raw const input_type, Type::number_or_undefined()) {
                    if truncation.is_unused() {
                        Self::visit_unused_propagate(this, node, UseInfo::none());
                    } else if truncation.truncates_boolean_and_null_and_bigint_to_number() {
                        Self::visit_unop_propagate(
                            this,
                            node,
                            UseInfo::truncating_float64_or_undefined(truncation.identify_zeros()),
                            MachineRepresentation::Float64,
                            output_type,
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::defer_replacement(this, node, Node::input_at(node, 0));
                        }
                    } else {
                        Self::visit_noop::<{ Phase::PROPAGATE as u32 }>(this, node, truncation, output_type);
                    }
                } else {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        output_type,
                    );
                }
            }
            IrOpcodeValue::CheckNumberFitsInt32 => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::signed32()) {
                    Self::visit_noop::<{ Phase::PROPAGATE as u32 }>(this, node, truncation, Type::any());
                } else {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckReceiver => {
                Self::visit_check::<{ Phase::PROPAGATE as u32 }>(this, node, Type::receiver(), lowering);
            }
            IrOpcodeValue::CheckReceiverOrNullOrUndefined => {
                Self::visit_check::<{ Phase::PROPAGATE as u32 }>(
                    this,
                    node,
                    Type::receiver_or_null_or_undefined(),
                    lowering,
                );
            }
            IrOpcodeValue::CheckSmi => {
                let params = check_parameters_of(Node::op(node));
                if smi_values_are32_bits() && truncation.is_used_as_word32() {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::checked_signed_small_as_word32(
                            IdentifyZeros::DistinguishZeros,
                            *CheckParameters::feedback(params),
                        ),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                } else {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::checked_signed_small_as_tagged_signed(
                            *CheckParameters::feedback(params),
                            IdentifyZeros::DistinguishZeros,
                        ),
                        MachineRepresentation::TaggedSigned,
                        Type::any(),
                    );
                }
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::CheckString => {
                let params = check_parameters_of(Node::op(node));
                if Self::input_is(this, node, Type::string()) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(*CheckParameters::feedback(params)),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckStringOrStringWrapper => {
                let params = check_parameters_of(Node::op(node));
                if Self::input_is(this, node, Type::string_or_string_wrapper()) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(*CheckParameters::feedback(params)),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckStringOrOddball => {
                let params = check_parameters_of(Node::op(node));
                if Self::input_is(this, node, Type::string_or_oddball()) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(*CheckParameters::feedback(params)),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckSymbol => {
                Self::visit_check::<{ Phase::PROPAGATE as u32 }>(this, node, Type::symbol(), lowering);
            }
            IrOpcodeValue::Allocate => {
                Self::process_input(this, node, 0, UseInfo::word());
                Self::process_remaining_inputs_propagate(this, node, 1);
                Self::set_output(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::LoadFramePointer => {
                Self::set_output(this, node, MachineType::PointerRepresentation(), Type::any());
            }
            IrOpcodeValue::LoadStackPointer => {
                Self::set_output(this, node, MachineType::PointerRepresentation(), Type::any());
            }
            IrOpcodeValue::SetStackPointer => {
                Self::set_output(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::LoadMessage => {
                if truncation.is_unused() {
                    Self::visit_unused_propagate(this, node, UseInfo::none());
                    return;
                }
                Self::visit_unop_propagate(this, node, UseInfo::word(), MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::StoreMessage => {
                Self::process_input(this, node, 0, UseInfo::word());
                Self::process_input(this, node, 1, UseInfo::any_tagged());
                Self::process_remaining_inputs_propagate(this, node, 2);
                Self::set_output(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::LoadFieldByIndex => {
                if truncation.is_unused() {
                    Self::visit_unused_propagate(this, node, UseInfo::none());
                    return;
                }
                Self::visit_binop_use_info_propagate(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::LoadDictionaryField => {
                Self::process_input(this, node, 0, UseInfo::any_tagged()); // lookup start object
                Self::process_input(this, node, 1, UseInfo::any_tagged()); // receiver
                Self::process_input(this, node, 2, UseInfo::any_tagged()); // context
                Self::process_input(this, node, 3, UseInfo::any_tagged()); // frame state
                Self::process_remaining_inputs_propagate(this, node, 4); // effect and control
                Self::set_output(this, node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::LoadField => {
                if truncation.is_unused() {
                    Self::visit_unused_propagate(this, node, UseInfo::none());
                    return;
                }
                let mut access = *field_access_of(Node::op(node));
                let representation = access.machine_type.representation();
                Self::visit_unop_propagate(
                    this,
                    node,
                    use_info_for_base_pointer(&raw const access),
                    representation,
                    Type::any(),
                );
            }
            IrOpcodeValue::StoreField => {
                let mut access = *field_access_of(Node::op(node));
                let value_node = Node::input_at(node, 1);
                let input_info = Self::get_info(this, value_node);
                let mut field_representation = access.machine_type.representation();
                // Convert to Smi if possible, such that we can avoid a write barrier.
                if matches!(field_representation, MachineRepresentation::Tagged)
                    && Type::is(&Self::type_of(this, value_node), Type::signed_small())
                {
                    field_representation = MachineRepresentation::TaggedSigned;
                }
                let write_barrier_kind = Self::write_barrier_kind_for_i32(
                    this,
                    access.base_is_tagged,
                    field_representation,
                    access.offset,
                    access.type_,
                    RepresentationSelectorNodeInfo::representation(input_info),
                    value_node,
                );
                Self::process_input(this, node, 0, use_info_for_base_pointer(&raw const access));
                Self::process_input(
                    this,
                    node,
                    1,
                    truncating_use_info_from_representation(field_representation, &Type::any()),
                );
                Self::process_remaining_inputs_propagate(this, node, 2);
                Self::set_output(this, node, MachineRepresentation::None, Type::any());
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    if (write_barrier_kind as i32) < access.write_barrier_kind as i32 {
                        access.write_barrier_kind = write_barrier_kind;
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::store_field(
                                JSGraph::simplified((*this).jsgraph),
                                &raw const access,
                                true,
                            ),
                        );
                    }
                }
            }
            IrOpcodeValue::LoadElement => {
                if truncation.is_unused() {
                    Self::visit_unused_propagate(this, node, UseInfo::none());
                    return;
                }
                let mut access = *element_access_of(Node::op(node));
                Self::visit_binop_use_info_propagate(
                    this,
                    node,
                    use_info_for_base_pointer_element_access(&raw const access),
                    UseInfo::word(),
                    access.machine_type.representation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::LoadStackArgument => {
                if truncation.is_unused() {
                    Self::visit_unused_propagate(this, node, UseInfo::none());
                    return;
                }
                Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    this,
                    node,
                    UseInfo::word(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::StoreElement => {
                let mut access = *element_access_of(Node::op(node));
                let value_node = Node::input_at(node, 2);
                let input_info = Self::get_info(this, value_node);
                let mut element_representation = access.machine_type.representation();
                // Convert to Smi if possible, such that we can avoid a write barrier.
                if matches!(element_representation, MachineRepresentation::Tagged)
                    && Type::is(&Self::type_of(this, value_node), Type::signed_small())
                {
                    element_representation = MachineRepresentation::TaggedSigned;
                }
                let write_barrier_kind = Self::write_barrier_kind_for(
                    this,
                    access.base_is_tagged,
                    element_representation,
                    access.type_,
                    RepresentationSelectorNodeInfo::representation(input_info),
                    value_node,
                );
                Self::process_input(this, node, 0, use_info_for_base_pointer_element_access(&raw const access)); // base
                Self::process_input(this, node, 1, UseInfo::word()); // index
                Self::process_input(
                    this,
                    node,
                    2,
                    truncating_use_info_from_representation(element_representation, &raw const access.type_),
                ); // value
                Self::process_remaining_inputs_propagate(this, node, 3);
                Self::set_output(this, node, MachineRepresentation::None, Type::any());
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    if (write_barrier_kind as i32) < access.write_barrier_kind as i32 {
                        access.write_barrier_kind = write_barrier_kind;
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::store_element(
                                JSGraph::simplified((*this).jsgraph),
                                &raw const access,
                            ),
                        );
                    }
                }
            }
            IrOpcodeValue::NumberIsFloat64Hole => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::TransitionAndStoreElement => {
                let value_type = Self::type_of(this, Node::input_at(node, 2));
                Self::process_input(this, node, 0, UseInfo::any_tagged()); // array
                Self::process_input(this, node, 1, UseInfo::word()); // index
                if Type::is(&raw const value_type, Type::signed_small()) {
                    Self::process_input(this, node, 2, UseInfo::truncating_word32()); // value
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::store_signed_small_element(Self::simplified(this)),
                        );
                    }
                } else if Type::is(&raw const value_type, Type::number()) {
                    Self::process_input(this, node, 2, UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros)); // value
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        let double_map = double_map_parameter_of(Node::op(node));
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::transition_and_store_number_element(
                                Self::simplified(this),
                                double_map,
                            ),
                        );
                    }
                } else if Type::is(&raw const value_type, Type::non_number()) {
                    Self::process_input(this, node, 2, UseInfo::any_tagged()); // value
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        let fast_map = fast_map_parameter_of(Node::op(node));
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::transition_and_store_non_number_element(
                                Self::simplified(this),
                                fast_map,
                                value_type,
                            ),
                        );
                    }
                } else {
                    Self::process_input(this, node, 2, UseInfo::any_tagged()); // value
                }
                Self::process_remaining_inputs_propagate(this, node, 3);
                Self::set_output(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::LoadTypedElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(Node::op(node)));
                Self::process_input(this, node, 0, UseInfo::any_tagged()); // buffer
                Self::process_input(this, node, 1, UseInfo::any_tagged()); // base pointer
                Self::process_input(this, node, 2, UseInfo::word()); // external pointer
                Self::process_input(this, node, 3, UseInfo::word()); // index
                Self::process_remaining_inputs_propagate(this, node, 4);
                Self::set_output(this, node, rep, Type::any());
            }
            IrOpcodeValue::LoadDataViewElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(Node::op(node)));
                Self::process_input(this, node, 0, UseInfo::any_tagged()); // object
                Self::process_input(this, node, 1, UseInfo::word()); // base
                Self::process_input(this, node, 2, UseInfo::word()); // index
                Self::process_input(this, node, 3, UseInfo::bool()); // little-endian
                Self::process_remaining_inputs_propagate(this, node, 4);
                Self::set_output(this, node, rep, Type::any());
            }
            IrOpcodeValue::StoreTypedElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(Node::op(node)));
                Self::process_input(this, node, 0, UseInfo::any_tagged()); // buffer
                Self::process_input(this, node, 1, UseInfo::any_tagged()); // base pointer
                Self::process_input(this, node, 2, UseInfo::word()); // external pointer
                Self::process_input(this, node, 3, UseInfo::word()); // index
                Self::process_input(this, node, 4, truncating_use_info_from_representation(rep, &Type::any())); // value
                Self::process_remaining_inputs_propagate(this, node, 5);
                Self::set_output(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::StoreDataViewElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(Node::op(node)));
                Self::process_input(this, node, 0, UseInfo::any_tagged()); // object
                Self::process_input(this, node, 1, UseInfo::word()); // base
                Self::process_input(this, node, 2, UseInfo::word()); // index
                Self::process_input(this, node, 3, truncating_use_info_from_representation(rep, &Type::any())); // value
                Self::process_input(this, node, 4, UseInfo::bool()); // little-endian
                Self::process_remaining_inputs_propagate(this, node, 5);
                Self::set_output(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::ConvertReceiver => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                Self::process_input(this, node, 0, UseInfo::any_tagged()); // object
                Self::process_input(this, node, 1, UseInfo::any_tagged()); // native_context
                Self::process_input(this, node, 2, UseInfo::any_tagged()); // global_proxy
                Self::process_remaining_inputs_propagate(this, node, 3);
                Self::set_output(this, node, MachineRepresentation::TaggedPointer, Type::any());
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    // Try to optimize the {node} based on the input type.
                    if Type::is(&raw const input_type, Type::receiver()) {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    } else if Type::is(&raw const input_type, Type::null_or_undefined()) {
                        Self::defer_replacement(this, node, Node::input_at(node, 2));
                    } else if !Type::maybe(&raw const input_type, Type::null_or_undefined()) {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::convert_receiver(
                                SimplifiedLowering::simplified(lowering),
                                ConvertReceiverMode::NotNullOrUndefined,
                            ),
                        );
                    }
                }
            }
            IrOpcodeValue::PlainPrimitiveToNumber => {
                if Self::input_is(this, node, Type::boolean()) {
                    Self::visit_unop_propagate(this, node, UseInfo::bool(), MachineRepresentation::Word32, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_semantics_hint_for_verifier(this, Node::op(node), Node::input_at(node, 0)),
                        );
                    }
                } else if Self::input_is(this, node, Type::string()) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::string_to_number(Self::simplified(this)),
                        );
                    }
                } else if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                    if Self::input_is(this, node, Type::number_or_oddball()) {
                        Self::visit_unop_propagate(
                            this,
                            node,
                            UseInfo::truncating_word32(),
                            MachineRepresentation::Word32,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::defer_replacement(
                                this,
                                node,
                                Self::insert_semantics_hint_for_verifier(this, Node::op(node), Node::input_at(node, 0)),
                            );
                        }
                    } else {
                        Self::visit_unop_propagate(
                            this,
                            node,
                            UseInfo::any_tagged(),
                            MachineRepresentation::Word32,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::change_op(
                                this,
                                node,
                                SimplifiedOperatorBuilder::plain_primitive_to_word32(Self::simplified(this)),
                            );
                        }
                    }
                } else if truncation.truncates_oddball_and_bigint_to_number() {
                    if Self::input_is(this, node, Type::number_or_oddball()) {
                        Self::visit_unop_propagate(
                            this,
                            node,
                            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::defer_replacement(
                                this,
                                node,
                                Self::insert_semantics_hint_for_verifier(this, Node::op(node), Node::input_at(node, 0)),
                            );
                        }
                    } else {
                        Self::visit_unop_propagate(
                            this,
                            node,
                            UseInfo::any_tagged(),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::change_op(
                                this,
                                node,
                                SimplifiedOperatorBuilder::plain_primitive_to_float64(Self::simplified(this)),
                            );
                        }
                    }
                } else {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::SpeculativeToNumber => {
                let p = number_operation_parameters_of(Node::op(node));
                match NumberOperationParameters::hint(p) {
                    NumberOperationHint::SignedSmall | NumberOperationHint::SignedSmallInputs => {
                        Self::visit_unop_propagate(
                            this,
                            node,
                            checked_use_info_as_word32_from_hint(
                                NumberOperationParameters::hint(p),
                                IdentifyZeros::DistinguishZeros,
                                NumberOperationParameters::feedback(p),
                            ),
                            MachineRepresentation::Word32,
                            Type::signed32(),
                        );
                    }
                    NumberOperationHint::AdditiveSafeInteger
                    | NumberOperationHint::Number
                    | NumberOperationHint::NumberOrBoolean
                    | NumberOperationHint::NumberOrOddball => {
                        Self::visit_unop_propagate(
                            this,
                            node,
                            checked_use_info_as_float64_from_hint(
                                NumberOperationParameters::hint(p),
                                NumberOperationParameters::feedback(p),
                                IdentifyZeros::DistinguishZeros,
                            ),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                    }
                }
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::SpeculativeToBigInt => {
                if truncation.is_unused() && Self::input_is(this, node, Type::bigint()) {
                    Self::visit_unused_propagate(this, node, UseInfo::none());
                    return;
                }
                if is64() && truncation.is_used_as_word64() {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                } else {
                    let p = bigint_operation_parameters_of(Node::op(node));
                    match BigIntOperationParameters::hint(p) {
                        BigIntOperationHint::BigInt64 => {
                            Self::visit_unop_propagate(
                                this,
                                node,
                                UseInfo::checked_bigint64_as_word64(*BigIntOperationParameters::feedback(p)),
                                MachineRepresentation::Word64,
                                Type::any(),
                            );
                        }
                        BigIntOperationHint::BigInt => {
                            Self::visit_unop_propagate(
                                this,
                                node,
                                UseInfo::checked_bigint_as_tagged_pointer(*BigIntOperationParameters::feedback(p)),
                                MachineRepresentation::TaggedPointer,
                                Type::any(),
                            );
                        }
                    }
                }
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::ObjectIsArrayBufferView => {
                // TODO(turbofan): Introduce a Type::ArrayBufferView?
                Self::visit_unop_propagate(this, node, UseInfo::any_tagged(), MachineRepresentation::Bit, Type::any());
            }
            IrOpcodeValue::ObjectIsBigInt => {
                Self::visit_object_is::<{ Phase::PROPAGATE as u32 }>(this, node, Type::bigint(), lowering);
            }
            IrOpcodeValue::ObjectIsCallable => {
                Self::visit_object_is::<{ Phase::PROPAGATE as u32 }>(this, node, Type::callable(), lowering);
            }
            IrOpcodeValue::ObjectIsConstructor => {
                // TODO(turbofan): Introduce a Type::Constructor?
                Self::visit_unop_propagate(this, node, UseInfo::any_tagged(), MachineRepresentation::Bit, Type::any());
            }
            IrOpcodeValue::ObjectIsDetectableCallable => {
                Self::visit_object_is::<{ Phase::PROPAGATE as u32 }>(this, node, Type::detectable_callable(), lowering);
            }
            IrOpcodeValue::ObjectIsFiniteNumber => {
                let input_type = Self::get_upper_bound(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, (*(*this).type_cache).safe_integer) {
                    Self::visit_unop_propagate(this, node, UseInfo::none(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::maybe(&raw const input_type, Type::number()) {
                    Self::visit_unop_propagate(this, node, UseInfo::any(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, Type::number()) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::number_is_finite(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::NumberIsFinite => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsSafeInteger => {
                let input_type = Self::get_upper_bound(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, (*(*this).type_cache).safe_integer) {
                    Self::visit_unop_propagate(this, node, UseInfo::none(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::maybe(&raw const input_type, Type::number()) {
                    Self::visit_unop_propagate(this, node, UseInfo::any(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, Type::number()) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::number_is_safe_integer(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::NumberIsSafeInteger => {
                unreachable!();
            }
            IrOpcodeValue::ObjectIsInteger => {
                let input_type = Self::get_upper_bound(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, (*(*this).type_cache).safe_integer) {
                    Self::visit_unop_propagate(this, node, UseInfo::none(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::maybe(&raw const input_type, Type::number()) {
                    Self::visit_unop_propagate(this, node, UseInfo::any(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, Type::number()) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::number_is_integer(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::NumberIsInteger => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsMinusZero => {
                let input_type = Self::get_upper_bound(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::minus_zero()) {
                    Self::visit_unop_propagate(this, node, UseInfo::none(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::maybe(&raw const input_type, Type::minus_zero()) {
                    Self::visit_unop_propagate(this, node, UseInfo::any(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, Type::number()) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::number_is_minus_zero(Self::simplified(this)),
                        );
                    }
                } else {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::ObjectIsNaN => {
                let input_type = Self::get_upper_bound(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::nan()) {
                    Self::visit_unop_propagate(this, node, UseInfo::none(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::maybe(&raw const input_type, Type::nan()) {
                    Self::visit_unop_propagate(this, node, UseInfo::any(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, Type::number()) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_op(this, node, SimplifiedOperatorBuilder::number_is_nan(Self::simplified(this)));
                    }
                } else {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::NumberIsNaN => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsNonCallable => {
                Self::visit_object_is::<{ Phase::PROPAGATE as u32 }>(this, node, Type::non_callable(), lowering);
            }
            IrOpcodeValue::ObjectIsNumber => {
                Self::visit_object_is::<{ Phase::PROPAGATE as u32 }>(this, node, Type::number(), lowering);
            }
            IrOpcodeValue::ObjectIsReceiver => {
                Self::visit_object_is::<{ Phase::PROPAGATE as u32 }>(this, node, Type::receiver(), lowering);
            }
            IrOpcodeValue::ObjectIsSmi => {
                // TODO(turbofan): Optimize based on input representation.
                Self::visit_unop_propagate(this, node, UseInfo::any_tagged(), MachineRepresentation::Bit, Type::any());
            }
            IrOpcodeValue::ObjectIsString => {
                Self::visit_object_is::<{ Phase::PROPAGATE as u32 }>(this, node, Type::string(), lowering);
            }
            IrOpcodeValue::ObjectIsSymbol => {
                Self::visit_object_is::<{ Phase::PROPAGATE as u32 }>(this, node, Type::symbol(), lowering);
            }
            IrOpcodeValue::ObjectIsUndetectable => {
                Self::visit_object_is::<{ Phase::PROPAGATE as u32 }>(this, node, Type::undetectable(), lowering);
            }
            IrOpcodeValue::ArgumentsLength | IrOpcodeValue::RestLength => {
                Self::set_output(this, node, MachineRepresentation::TaggedSigned, Type::any());
            }
            IrOpcodeValue::NewDoubleElements | IrOpcodeValue::NewSmiOrObjectElements => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::word(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::NewArgumentsElements => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::tagged_signed(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckFloat64Hole => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                let mode = CheckFloat64HoleParameters::mode(check_float64_hole_parameters_of(Node::op(node)));
                if matches!(mode, CheckFloat64HoleMode::AllowReturnHole) {
                    // If {mode} is allow-return-hole _and_ the {truncation}
                    // identifies NaN and undefined, we can just pass along
                    // the {truncation} and completely wipe the {node}.
                    if truncation.is_unused() {
                        Self::visit_unused_propagate(this, node, UseInfo::none());
                        return;
                    }
                    if truncation.truncates_oddball_and_bigint_to_number() {
                        Self::visit_unop_propagate(
                            this,
                            node,
                            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            Self::defer_replacement(this, node, Node::input_at(node, 0));
                        }
                        return;
                    }
                }
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::new(
                        MachineRepresentation::Float64,
                        Truncation::any(IdentifyZeros::DistinguishZeros, false),
                        TypeCheckKind::None,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() && Type::is(&raw const input_type, Type::number()) {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::ChangeFloat64HoleToTagged => {
                // If the {truncation} identifies NaN and undefined, we can just pass
                // along the {truncation} and completely wipe the {node}.
                if truncation.is_unused() {
                    Self::visit_unused_propagate(this, node, UseInfo::none());
                    return;
                }
                if truncation.truncates_oddball_and_bigint_to_number() {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                    return;
                }
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::new(
                        MachineRepresentation::Float64,
                        Truncation::any(IdentifyZeros::DistinguishZeros, false),
                        TypeCheckKind::None,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::ChangeFloat64OrUndefinedOrHoleToTagged => {
                // TODO(nicohartmann): Consider using truncation.
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::new(
                        MachineRepresentation::Float64,
                        Truncation::boolean_and_null_and_bigint_to_number(IdentifyZeros::DistinguishZeros),
                        TypeCheckKind::None,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckNotTaggedHole => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckClosure => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::ConvertTaggedHoleToUndefined => {
                if Self::input_is(this, node, Type::number_or_hole())
                    && truncation.is_used_as_word32()
                    && !truncation.check_safe_integer()
                {
                    // Propagate the Word32 truncation.
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else if Self::input_is(this, node, Type::number_or_hole())
                    && truncation.truncates_oddball_and_bigint_to_number()
                {
                    // Propagate the Float64 truncation.
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else if Self::input_is(this, node, Type::number_or_undefined_or_hole())
                    && truncation.truncates_boolean_and_null_and_bigint_to_number()
                {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                } else if Self::input_is(this, node, Type::non_internal()) {
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    // TODO(turbofan): Add a (Tagged) truncation that identifies hole
                    // and undefined, i.e. for a[i] === obj cases.
                    Self::visit_unop_propagate(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckEqualsSymbol | IrOpcodeValue::CheckEqualsInternalizedString => {
                Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::MapGuard => {
                // Eliminate map_guard nodes here.
                Self::visit_unused_propagate(this, node, UseInfo::none());
            }
            IrOpcodeValue::CheckMaps => {
                let p = check_maps_parameters_of(Node::op(node));
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(*CheckMapsParameters::feedback(p)),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckHomomorphic => {
                let p = check_homomorphic_parameters_of(Node::op(node));
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(*CheckHomomorphicParameters::feedback(p)),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::TransitionElementsKind => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::TransitionElementsKindOrCheckMap => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::CompareMaps => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::EnsureWritableFastElements => {
                Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::MaybeGrowFastElements => {
                Self::process_input(this, node, 0, UseInfo::any_tagged()); // object
                Self::process_input(this, node, 1, UseInfo::any_tagged()); // elements
                Self::process_input(this, node, 2, UseInfo::truncating_word32()); // index
                Self::process_input(this, node, 3, UseInfo::truncating_word32()); // length
                Self::process_remaining_inputs_propagate(this, node, 4);
                Self::set_output(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::DateNow => {
                Self::visit_inputs(this, node);
                Self::set_output(this, node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::DoubleArrayMax => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::DoubleArrayMin => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::FrameState => {
                Self::visit_frame_state_propagate(this, FrameState::new(node));
            }
            IrOpcodeValue::StateValues => {
                Self::visit_state_values_propagate(this, node);
            }
            IrOpcodeValue::ObjectState => {
                Self::visit_object_state_propagate(this, node);
            }
            IrOpcodeValue::ObjectId => {
                Self::set_output(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::TypeGuard => {
                if truncation.is_unused() {
                    Self::visit_unused_propagate(this, node, UseInfo::none());
                    return;
                }
                // We just get rid of the sigma here, choosing the best representation
                // for the sigma's type.
                let type_ = Self::type_of(this, node);
                let representation = Self::get_output_info_for_phi(this, type_, truncation);
                // Here we pretend that the input has the sigma's type for the
                // conversion.
                let use_ = UseInfo::new(representation, truncation, TypeCheckKind::None, FeedbackSource::new());
                if Self::propagate::<{ Phase::PROPAGATE as u32 }>() {
                    Self::enqueue_input_with_use_info(this, node, 0, use_);
                } else if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::convert_input(this, node, 0, use_, type_);
                }
                Self::process_remaining_inputs_propagate(this, node, 1);
                Self::set_output(this, node, representation, Type::any());
            }
            IrOpcodeValue::FinishRegion => {
                Self::visit_inputs(this, node);
                // Assume the output is tagged pointer.
                Self::set_output(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::Return => {
                Self::visit_return_propagate(this, node);
                // Assume the output is tagged.
                Self::set_output(this, node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::FindOrderedHashMapEntry => {
                let key_type = Self::type_of(this, Node::input_at(node, 1));
                if Type::is(&raw const key_type, Type::signed32_or_minus_zero()) {
                    Self::visit_binop_use_info_propagate(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        UseInfo::truncating_word32(),
                        MachineType::PointerRepresentation(),
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::find_ordered_hash_map_entry_for_int32_key(
                                SimplifiedLowering::simplified(lowering),
                            ),
                        );
                    }
                } else {
                    Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedSigned,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::FindOrderedHashSetEntry => {
                Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedSigned,
                    Type::any(),
                );
            }
            IrOpcodeValue::WeakCollectionGet => {
                Self::visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::FastApiCall => {
                Self::visit_fast_api_call_propagate(this, node, lowering);
            }
            // Operators with all inputs tagged and no or tagged output have uniform
            // handling.
            IrOpcodeValue::End
            | IrOpcodeValue::IfSuccess
            | IrOpcodeValue::IfException
            | IrOpcodeValue::IfTrue
            | IrOpcodeValue::IfFalse
            | IrOpcodeValue::IfValue
            | IrOpcodeValue::IfDefault
            | IrOpcodeValue::Deoptimize
            | IrOpcodeValue::EffectPhi
            | IrOpcodeValue::Terminate
            | IrOpcodeValue::Checkpoint
            | IrOpcodeValue::Loop
            | IrOpcodeValue::Merge
            | IrOpcodeValue::Throw
            | IrOpcodeValue::BeginRegion
            | IrOpcodeValue::Projection
            | IrOpcodeValue::OsrValue
            | IrOpcodeValue::ArgumentsElementsState
            | IrOpcodeValue::ArgumentsLengthState
            | IrOpcodeValue::Unreachable
            | IrOpcodeValue::RuntimeAbort
            | IrOpcodeValue::JSEqual
            | IrOpcodeValue::JSStrictEqual
            | IrOpcodeValue::JSLessThan
            | IrOpcodeValue::JSGreaterThan
            | IrOpcodeValue::JSLessThanOrEqual
            | IrOpcodeValue::JSGreaterThanOrEqual
            | IrOpcodeValue::JSBitwiseOr
            | IrOpcodeValue::JSBitwiseXor
            | IrOpcodeValue::JSBitwiseAnd
            | IrOpcodeValue::JSShiftLeft
            | IrOpcodeValue::JSShiftRight
            | IrOpcodeValue::JSShiftRightLogical
            | IrOpcodeValue::JSAdd
            | IrOpcodeValue::JSSubtract
            | IrOpcodeValue::JSMultiply
            | IrOpcodeValue::JSDivide
            | IrOpcodeValue::JSModulus
            | IrOpcodeValue::JSExponentiate
            | IrOpcodeValue::JSHasInPrototypeChain
            | IrOpcodeValue::JSInstanceOf
            | IrOpcodeValue::JSOrdinaryHasInstance
            | IrOpcodeValue::JSCloneObject
            | IrOpcodeValue::JSCreate
            | IrOpcodeValue::JSCreateArguments
            | IrOpcodeValue::JSCreateArray
            | IrOpcodeValue::JSCreateArrayFromIterable
            | IrOpcodeValue::JSCreateArrayIterator
            | IrOpcodeValue::JSCreateAsyncFunctionObject
            | IrOpcodeValue::JSCreateBoundFunction
            | IrOpcodeValue::JSCreateClosure
            | IrOpcodeValue::JSCreateCollectionIterator
            | IrOpcodeValue::JSCreateEmptyLiteralArray
            | IrOpcodeValue::JSCreateEmptyLiteralObject
            | IrOpcodeValue::JSCreateGeneratorObject
            | IrOpcodeValue::JSCreateIterResultObject
            | IrOpcodeValue::JSCreateKeyValueArray
            | IrOpcodeValue::JSCreateLiteralArray
            | IrOpcodeValue::JSCreateLiteralObject
            | IrOpcodeValue::JSCreateLiteralRegExp
            | IrOpcodeValue::JSCreateObject
            | IrOpcodeValue::JSCreateStringWrapper
            | IrOpcodeValue::JSCreatePromise
            | IrOpcodeValue::JSCreateStringIterator
            | IrOpcodeValue::JSCreateTypedArray
            | IrOpcodeValue::JSGetTemplateObject
            | IrOpcodeValue::JSLoadProperty
            | IrOpcodeValue::JSLoadNamed
            | IrOpcodeValue::JSLoadNamedFromSuper
            | IrOpcodeValue::JSLoadGlobal
            | IrOpcodeValue::JSSetKeyedProperty
            | IrOpcodeValue::JSDefineKeyedOwnProperty
            | IrOpcodeValue::JSSetNamedProperty
            | IrOpcodeValue::JSSetPrototypeProperties
            | IrOpcodeValue::JSDefineNamedOwnProperty
            | IrOpcodeValue::JSStoreGlobal
            | IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral
            | IrOpcodeValue::JSStoreInArrayLiteral
            | IrOpcodeValue::JSDeleteProperty
            | IrOpcodeValue::JSHasProperty
            | IrOpcodeValue::JSGetSuperConstructor
            | IrOpcodeValue::JSFindNonDefaultConstructorOrConstruct
            | IrOpcodeValue::JSHasContextExtension
            | IrOpcodeValue::JSLoadContextNoCell
            | IrOpcodeValue::JSLoadContext
            | IrOpcodeValue::JSStoreContextNoCell
            | IrOpcodeValue::JSStoreContext
            | IrOpcodeValue::JSCreateFunctionContext
            | IrOpcodeValue::JSCreateCatchContext
            | IrOpcodeValue::JSCreateWithContext
            | IrOpcodeValue::JSCreateBlockContext
            | IrOpcodeValue::JSCall
            | IrOpcodeValue::JSCallForwardVarargs
            | IrOpcodeValue::JSCallWithArrayLike
            | IrOpcodeValue::JSCallWithSpread
            | IrOpcodeValue::JSWasmCall
            | IrOpcodeValue::JSConstructForwardVarargs
            | IrOpcodeValue::JSConstructForwardAllArgs
            | IrOpcodeValue::JSConstruct
            | IrOpcodeValue::JSConstructWithArrayLike
            | IrOpcodeValue::JSConstructWithSpread
            | IrOpcodeValue::JSAsyncFunctionAwait
            | IrOpcodeValue::JSAsyncFunctionEnter
            | IrOpcodeValue::JSAsyncFunctionReject
            | IrOpcodeValue::JSAsyncFunctionResolve
            | IrOpcodeValue::JSCallRuntime
            | IrOpcodeValue::JSDetachContextCell
            | IrOpcodeValue::JSForInEnumerate
            | IrOpcodeValue::JSForInNext
            | IrOpcodeValue::JSForInPrepare
            | IrOpcodeValue::JSGetIterator
            | IrOpcodeValue::JSForOfNext
            | IrOpcodeValue::JSLoadMessage
            | IrOpcodeValue::JSStoreMessage
            | IrOpcodeValue::JSLoadModule
            | IrOpcodeValue::JSStoreModule
            | IrOpcodeValue::JSGetImportMeta
            | IrOpcodeValue::JSGeneratorStore
            | IrOpcodeValue::JSGeneratorRestoreContinuation
            | IrOpcodeValue::JSGeneratorRestoreContextNoCell
            | IrOpcodeValue::JSGeneratorRestoreRegister
            | IrOpcodeValue::JSGeneratorRestoreInputOrDebugPos
            | IrOpcodeValue::JSFulfillPromise
            | IrOpcodeValue::JSPerformPromiseThen
            | IrOpcodeValue::JSPromiseResolve
            | IrOpcodeValue::JSRejectPromise
            | IrOpcodeValue::JSResolvePromise
            | IrOpcodeValue::JSStackCheck
            | IrOpcodeValue::JSObjectIsArray
            | IrOpcodeValue::JSRegExpTest
            | IrOpcodeValue::JSDebugger
            | IrOpcodeValue::JSBitwiseNot
            | IrOpcodeValue::JSDecrement
            | IrOpcodeValue::JSIncrement
            | IrOpcodeValue::JSNegate
            | IrOpcodeValue::JSToLength
            | IrOpcodeValue::JSToName
            | IrOpcodeValue::JSToObject
            | IrOpcodeValue::JSToString
            | IrOpcodeValue::JSParseInt => {
                if matches!(Node::opcode(node), IrOpcodeValue::JSWasmCall) {
                    Self::visit_js_wasm_call::<{ Phase::PROPAGATE as u32 }>(this, node, lowering);
                    return;
                }
                Self::visit_inputs(this, node);
                // Assume the output is tagged.
                Self::set_output(this, node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::DeadValue => {
                Self::process_input(this, node, 0, UseInfo::any());
                Self::set_output(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::MemoryBarrier => {
                Self::set_output(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::MajorGCForCompilerTesting => {
                Self::process_remaining_inputs_propagate(this, node, 0);
                Self::set_output(this, node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::StaticAssert => {
                // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
                Self::visit_unop_propagate(this, node, UseInfo::bool(), MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::AssertType => {
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::VerifyType => {
                let input_type_2 = Self::type_of(this, Node::input_at(node, 0));
                Self::visit_unop_propagate(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    input_type_2,
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    if Type::can_be_asserted(&raw const input_type_2) {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::assert_type(Self::simplified(this), input_type_2),
                        );
                    } else {
                        if !V8_FLAGS.fuzzing.to_value() {
                            fatal!(c"%%VerifyType: unsupported type");
                        }
                        Self::disconnect_from_effect_and_control(this, node);
                    }
                }
            }
            IrOpcodeValue::CheckTurboshaftTypeOf => {
                let info = Self::get_info(this, Node::input_at(node, 0));
                let input_rep = RepresentationSelectorNodeInfo::representation(info);
                Self::process_input(
                    this,
                    node,
                    0,
                    UseInfo::new(input_rep, Truncation::none(), TypeCheckKind::None, FeedbackSource::new()),
                );
                Self::process_input(this, node, 1, UseInfo::any());
                Self::set_output(this, node, input_rep, Type::any());
            }
            IrOpcodeValue::DebugBreak => {}
            // Nodes from machine graphs.
            IrOpcodeValue::EnterMachineGraph => {
                // DCHECK_EQ(1, node->op()->value_input_count());
                let use_info = *op_parameter::<UseInfo, OpEqualTo<UseInfo>, OpHash<UseInfo>>(Node::op(node));
                Self::process_input(this, node, 0, use_info);
                Self::set_output(this, node, UseInfo::representation(&raw const use_info), Type::any());
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::defer_replacement(
                        this,
                        node,
                        Self::insert_type_override_for_verifier(this, &Type::machine(), Node::input_at(node, 0)),
                    );
                }
            }
            IrOpcodeValue::ExitMachineGraph => {
                // DCHECK_EQ(1, node->op()->value_input_count());
                Self::process_input(this, node, 0, UseInfo::any());
                let p = exit_machine_graph_parameters_of(Node::op(node));
                Self::set_output(this, node, (*p).output_representation(), *ExitMachineGraphParameters::output_type(p));
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    Self::defer_replacement(
                        this,
                        node,
                        Self::insert_type_override_for_verifier(
                            this,
                            ExitMachineGraphParameters::output_type(p),
                            Node::input_at(node, 0),
                        ),
                    );
                }
            }
            IrOpcodeValue::Int32Add
            | IrOpcodeValue::Int32LessThanOrEqual
            | IrOpcodeValue::Int32Sub
            | IrOpcodeValue::Uint32LessThan
            | IrOpcodeValue::Uint32LessThanOrEqual
            | IrOpcodeValue::Uint64LessThan
            | IrOpcodeValue::Uint64LessThanOrEqual
            | IrOpcodeValue::Uint32Div
            | IrOpcodeValue::Word32And
            | IrOpcodeValue::Word32Equal
            | IrOpcodeValue::Word32Or
            | IrOpcodeValue::Word32Shl
            | IrOpcodeValue::Word32Shr => {
                let mut i: i32 = 0;
                while i < Node::input_count(node) {
                    Self::process_input(this, node, i, UseInfo::any());
                    i += 1;
                }
                Self::set_output(this, node, MachineRepresentation::Word32, Type::any());
            }
            IrOpcodeValue::Int64Add
            | IrOpcodeValue::Int64Sub
            | IrOpcodeValue::Uint64Div
            | IrOpcodeValue::Word64And
            | IrOpcodeValue::Word64Shl
            | IrOpcodeValue::Word64Shr
            | IrOpcodeValue::ChangeUint32ToUint64 => {
                let mut i: i32 = 0;
                while i < Node::input_count(node) {
                    Self::process_input(this, node, i, UseInfo::any());
                    i += 1;
                }
                Self::set_output(this, node, MachineRepresentation::Word64, Type::any());
            }
            IrOpcodeValue::Load => {
                let mut i: i32 = 0;
                while i < Node::input_count(node) {
                    Self::process_input(this, node, i, UseInfo::any());
                    i += 1;
                }
                Self::set_output(this, node, load_representation_of(Node::op(node)).representation(), Type::any());
            }
            IrOpcodeValue::GetContinuationPreservedEmbedderData => {
                Self::set_output(this, node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::SetContinuationPreservedEmbedderData => {
                Self::process_input(this, node, 0, UseInfo::any_tagged());
                Self::set_output(this, node, MachineRepresentation::None, Type::any());
            }
            _ => {
                v8_fatal(
                    c"Representation inference: unsupported opcode %i (%s), node #%i\n.".as_ptr(),
                    rt::va!(Node::opcode(node) as i32, Operator::mnemonic(Node::op(node)), Node::id(node)),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn visit_node_retype(
        this: *mut Self,
        node: *mut Node,
        truncation: Truncation,
        lowering: *mut SimplifiedLowering,
    ) {
        TickCounter::tick_and_maybe_enter_safepoint((*this).tick_counter);
        if Self::lower::<{ Phase::RETYPE as u32 }>() {
            // Kill non-effectful operations that have a None-type input and are thus
            // dead code. Otherwise we might end up lowering the operation in a way,
            // e.g. by replacing it with a constant, that cuts the dependency on a
            // deopting operation (the producer of the None type), possibly resulting
            // in a nonsense schedule.
            if Operator::effect_output_count(Node::op(node)) == 0
                && Operator::control_output_count(Node::op(node)) == 0
                && !matches!(Node::opcode(node), IrOpcodeValue::DeadValue)
                && !matches!(Node::opcode(node), IrOpcodeValue::StateValues)
                && !matches!(Node::opcode(node), IrOpcodeValue::FrameState)
                && !matches!(Node::opcode(node), IrOpcodeValue::Phi)
            {
                rt::object!(
                    SmallVector<*mut Node, 2>,
                    dead_inputs = <SmallVector<*mut Node, 2>>::construct::<{ INLINE_SIZE_2 }>()
                );
                let mut i: i32 = 0;
                while i < Operator::value_input_count(Node::op(node)) {
                    let input = Node::input_at(node, i);
                    if Self::type_of(this, input).is_none() {
                        SmallVector::push_back(dead_inputs, input);
                    }
                    i += 1;
                }
                if SmallVector::size(dead_inputs) > 0 {
                    let input_count = SmallVector::size(dead_inputs) as i32;
                    for i in 0..input_count {
                        Node::replace_input(node, i, *SmallVector::index_mut(dead_inputs, i as usize));
                    }
                    Node::trim_input_count(node, input_count);
                    Self::change_op(
                        this,
                        node,
                        CommonOperatorBuilder::dead_value(
                            Self::common(this),
                            RepresentationSelectorNodeInfo::representation(Self::get_info(this, node)),
                            input_count,
                        ),
                    );
                    RepresentationSelectorNodeInfo::set_feedback_type(Self::get_info(this, node), Type::none());
                    return;
                }
            } else {
                // If any of the node's inputs is Type::None(), we turn it into an
                // Unreachable, but keep all value inputs.
                rt::object!(
                    SmallVector<*mut Node, 2>,
                    dead_inputs = <SmallVector<*mut Node, 2>>::construct::<{ INLINE_SIZE_2 }>()
                );
                if Operator::value_output_count(Node::op(node)) > 0
                    && Operator::control_output_count(Node::op(node)) == 0
                    && !matches!(Node::opcode(node), IrOpcodeValue::Phi)
                    && !matches!(Node::opcode(node), IrOpcodeValue::DeadValue)
                    && !matches!(Node::opcode(node), IrOpcodeValue::StateValues)
                    && !matches!(Node::opcode(node), IrOpcodeValue::FrameState)
                {
                    let mut i: i32 = 0;
                    while i < Operator::value_input_count(Node::op(node)) {
                        let input = Node::input_at(node, i);
                        if Self::type_of(this, input).is_none() {
                            SmallVector::push_back(dead_inputs, input);
                        }
                        i += 1;
                    }
                    let dead_input_count = SmallVector::size(dead_inputs) as i32;
                    if dead_input_count > 0 {
                        // This node is already unreachable, so handle it depending on
                        // control edge.
                        if Operator::control_input_count(Node::op(node)) > 0 {
                            let effect_input = NodeProperties::get_effect_input(node, 0);
                            let control_input = NodeProperties::get_control_input(node, 0);
                            let unreachable = TFGraph::new_node_with_2_nodes(
                                Self::graph(this),
                                CommonOperatorBuilder::unreachable(Self::common(this)),
                                effect_input,
                                control_input,
                            );
                            replace_effect_control_uses(node, unreachable, control_input);
                            // Now turn this node into a DeadValue.
                            for i in 0..dead_input_count {
                                Node::replace_input(node, i, *SmallVector::index_mut(dead_inputs, i as usize));
                            }
                            Node::trim_input_count(node, dead_input_count);
                            Self::change_op(
                                this,
                                node,
                                CommonOperatorBuilder::dead_value(
                                    Self::common(this),
                                    RepresentationSelectorNodeInfo::representation(Self::get_info(this, node)),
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
        if Operator::value_input_count(Node::op(node)) > 0
            && Operator::has_property(Node::op(node), OperatorProperty::Pure)
            && truncation.is_unused()
        {
            Self::visit_unused::<{ Phase::RETYPE as u32 }>(this, node, UseInfo::none());
            return;
        }
        match Node::opcode(node) {
            // ------------------------------------------------------------------
            // Common operators.
            // ------------------------------------------------------------------
            IrOpcodeValue::Start => {
                // We use Start as a terminator for the frame state chain, so even
                // tho Start doesn't really produce a value, we have to say Tagged
                // here, otherwise the input conversion will fail.
                Self::visit_leaf::<{ Phase::RETYPE as u32 }>(this, node, MachineRepresentation::Tagged);
            }
            IrOpcodeValue::Parameter => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::none(),
                    Linkage::get_parameter_type(Self::linkage(this), parameter_index_of(Node::op(node)))
                        .representation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::Int32Constant => {
                // DCHECK_EQ(0, node->InputCount());
                Self::set_output_retype(this, node, MachineRepresentation::Word32, Type::any());
                // DCHECK(NodeProperties::GetType(node).Is(Type::machine()));
                if Self::verification_enabled(this) {
                    // During lowering, SimplifiedLowering generates Int32Constants which
                    // need to be treated differently by the verifier than the
                    // Int32Constants introduced explicitly in machine graphs. To be able
                    // to distinguish them, we record those that are being visited here
                    // because they were generated before SimplifiedLowering.
                    if Self::propagate::<{ Phase::RETYPE as u32 }>() {
                        SimplifiedLoweringVerifier::record_machine_uses_of_constant(
                            (*this).verifier,
                            node,
                            Node::uses(node),
                        );
                    }
                }
            }
            IrOpcodeValue::Int64Constant => {
                Self::visit_leaf::<{ Phase::RETYPE as u32 }>(this, node, MachineRepresentation::Word64);
            }
            IrOpcodeValue::ExternalConstant => {
                Self::visit_leaf::<{ Phase::RETYPE as u32 }>(this, node, MachineType::PointerRepresentation());
            }
            IrOpcodeValue::NumberConstant => {
                let value = *op_parameter::<f64, OpEqualToF64, OpHashF64>(Node::op(node));
                let mut value_as_int: i32 = 0;
                if double_to_smi_integer(value, &raw mut value_as_int) {
                    Self::visit_leaf::<{ Phase::RETYPE as u32 }>(this, node, MachineRepresentation::TaggedSigned);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        let smi = bit_cast::<isize, _>(&Smi::from_int(value_as_int));
                        let constant = Self::insert_type_override_for_verifier(
                            this,
                            &NodeProperties::get_type(node),
                            MachineGraph::int_ptr_constant(
                                SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                smi,
                            ),
                        );
                        Self::defer_replacement(this, node, constant);
                    }
                    return;
                }
                Self::visit_leaf::<{ Phase::RETYPE as u32 }>(this, node, MachineRepresentation::Tagged);
            }
            IrOpcodeValue::HeapConstant => {
                Self::visit_leaf::<{ Phase::RETYPE as u32 }>(this, node, MachineRepresentation::TaggedPointer);
            }
            IrOpcodeValue::TrustedHeapConstant => {
                Self::visit_leaf::<{ Phase::RETYPE as u32 }>(this, node, MachineRepresentation::TaggedPointer);
            }
            IrOpcodeValue::PointerConstant => {
                Self::visit_leaf::<{ Phase::RETYPE as u32 }>(this, node, MachineType::PointerRepresentation());
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    let value = *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(Node::op(node));
                    Self::defer_replacement(
                        this,
                        node,
                        MachineGraph::int_ptr_constant(
                            SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                            value,
                        ),
                    );
                }
            }
            IrOpcodeValue::Branch => {
                let p = branch_parameters_of(Node::op(node));
                if matches!((*p).semantics(), BranchSemantics::Machine) {
                    // If this is a machine branch, the condition is a machine operator,
                    // so we enter machine branch here.
                    Self::process_input_retype(this, node, 0, UseInfo::any());
                } else {
                    // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
                    Self::process_input_retype(this, node, 0, UseInfo::bool());
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            CommonOperatorBuilder::branch(Self::common(this), (*p).hint(), BranchSemantics::Machine),
                        );
                    }
                }
                Self::enqueue_input(this, node, NodeProperties::first_control_index(node));
            }
            IrOpcodeValue::Switch => {
                Self::process_input_retype(this, node, 0, UseInfo::truncating_word32());
                Self::enqueue_input(this, node, NodeProperties::first_control_index(node));
            }
            IrOpcodeValue::Select => {
                let p = select_parameters_of(Node::op(node));
                if matches!((*p).semantics(), BranchSemantics::Machine) {
                    // If this is a machine select, all inputs are machine operators.
                    Self::process_input_retype(this, node, 0, UseInfo::any());
                    Self::process_input_retype(this, node, 1, UseInfo::any());
                    Self::process_input_retype(this, node, 2, UseInfo::any());
                    Self::set_output_retype(this, node, (*p).representation(), Type::any());
                } else {
                    Self::visit_select::<{ Phase::RETYPE as u32 }>(this, node, truncation, lowering);
                }
            }
            IrOpcodeValue::Phi => {
                Self::visit_phi::<{ Phase::RETYPE as u32 }>(this, node, truncation, lowering);
            }
            IrOpcodeValue::Call => {
                Self::visit_call::<{ Phase::RETYPE as u32 }>(this, node, lowering);
            }
            IrOpcodeValue::Assert => {
                let p = assert_parameters_of(Node::op(node));
                if matches!(AssertParameters::semantics(p), BranchSemantics::Machine) {
                    // If this is a machine condition already, we don't need to do
                    // anything.
                    Self::process_input_retype(this, node, 0, UseInfo::any());
                } else {
                    // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
                    Self::process_input_retype(this, node, 0, UseInfo::bool());
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            CommonOperatorBuilder::assert(
                                Self::common(this),
                                BranchSemantics::Machine,
                                AssertParameters::condition_string(p),
                                AssertParameters::file(p),
                                AssertParameters::line(p),
                            ),
                        );
                    }
                }
                Self::enqueue_input(this, node, NodeProperties::first_control_index(node));
            }
            // ------------------------------------------------------------------
            // JavaScript operators.
            // ------------------------------------------------------------------
            IrOpcodeValue::JSToNumber | IrOpcodeValue::JSToNumberConvertBigInt | IrOpcodeValue::JSToNumeric => {
                // DCHECK(NodeProperties::GetType(node).Is(Type::Union(Type::BigInt(), Type::number_or_oddball(),
                //     graph()->zone())));
                // TODO(bmeurer): Optimize somewhat based on input type?
                if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                    Self::set_output_retype(this, node, MachineRepresentation::Word32, Type::any());
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        SimplifiedLowering::do_js_to_number_or_numeric_truncates_to_word32(lowering, node, this);
                    }
                } else if truncation.truncates_oddball_and_bigint_to_number() {
                    Self::set_output_retype(this, node, MachineRepresentation::Float64, Type::any());
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        SimplifiedLowering::do_js_to_number_or_numeric_truncates_to_float64(lowering, node, this);
                    }
                } else {
                    Self::set_output_retype(this, node, MachineRepresentation::Tagged, Type::any());
                }
            }
            IrOpcodeValue::JSToBigInt | IrOpcodeValue::JSToBigIntConvertNumber => {
                Self::set_output_retype(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            // ------------------------------------------------------------------
            // Simplified operators.
            // ------------------------------------------------------------------
            IrOpcodeValue::ToBoolean => {
                if truncation.is_used_as_bool() {
                    Self::process_input_retype(this, node, 0, UseInfo::bool());
                    Self::set_output_retype(this, node, MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    Self::set_output_retype(this, node, MachineRepresentation::TaggedPointer, Type::any());
                }
            }
            IrOpcodeValue::BooleanNot => {
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    let input_info = Self::get_info(this, Node::input_at(node, 0));
                    if matches!(RepresentationSelectorNodeInfo::representation(input_info), MachineRepresentation::Bit)
                    {
                        // boolean_not(x: kRepBit) => Word32Equal(x, #0)
                        Node::append_input(
                            node,
                            MachineGraph::zone((*this).jsgraph as *const MachineGraph),
                            MachineGraph::int32_constant((*this).jsgraph as *mut MachineGraph, 0),
                        );
                        Self::change_op(
                            this,
                            node,
                            MachineOperatorBuilder::word32_equal(SimplifiedLowering::machine(lowering)),
                        );
                    } else if can_be_tagged_pointer(RepresentationSelectorNodeInfo::representation(input_info)) {
                        // boolean_not(x: kRepTagged) => TaggedEqual(x, #false)
                        Node::append_input(
                            node,
                            MachineGraph::zone((*this).jsgraph as *const MachineGraph),
                            JSGraph::false_constant((*this).jsgraph).to_node_ptr(),
                        );
                        Self::change_op(
                            this,
                            node,
                            MachineOperatorBuilder::tagged_equal(SimplifiedLowering::machine(lowering)),
                        );
                    } else {
                        // DCHECK(type_of(node->input_at(0)).is_none());
                        Self::defer_replacement(
                            this,
                            node,
                            MachineGraph::int32_constant(SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph, 0),
                        );
                    }
                } else {
                    // No input representation requirement; adapt during lowering.
                    Self::process_input_retype(this, node, 0, UseInfo::any_truncating_to_bool());
                    Self::set_output_retype(this, node, MachineRepresentation::Bit, Type::any());
                }
            }
            IrOpcodeValue::NumberEqual => {
                let lhs_type = Self::type_of(this, Node::input_at(node, 0));
                let rhs_type = Self::type_of(this, Node::input_at(node, 1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass IdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                // For equality we also handle the case that one side is non-zero, in
                // which case we allow to truncate NaN to 0 on the other side.
                if (Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero())
                    && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero()))
                    || (Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero_or_nan())
                        && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero_or_nan())
                        && Self::one_input_cannot_be(this, node, (*(*this).type_cache).zeroish))
                {
                    // => unsigned Int32Cmp
                    Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_op(this, node, Self::uint32_op(this, node));
                    }
                    return;
                }
                if (Type::is(&raw const lhs_type, Type::signed32_or_minus_zero())
                    && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero()))
                    || (Type::is(&raw const lhs_type, Type::signed32_or_minus_zero_or_nan())
                        && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero_or_nan())
                        && Self::one_input_cannot_be(this, node, (*(*this).type_cache).zeroish))
                {
                    // => signed Int32Cmp
                    Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_op(this, node, Self::int32_op(this, node));
                    }
                    return;
                }
                if Type::is(&raw const lhs_type, Type::boolean()) && Type::is(&raw const rhs_type, Type::boolean()) {
                    Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::bool(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            MachineOperatorBuilder::word32_equal(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                // => Float64Cmp
                Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::change_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberLessThan | IrOpcodeValue::NumberLessThanOrEqual => {
                let lhs_type = Self::type_of(this, Node::input_at(node, 0));
                let rhs_type = Self::type_of(this, Node::input_at(node, 1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass IdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                if Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero())
                    && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero())
                {
                    // => unsigned Int32Cmp
                    Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_op(this, node, Self::uint32_op(this, node));
                    }
                } else if Type::is(&raw const lhs_type, Type::signed32_or_minus_zero())
                    && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero())
                {
                    // => signed Int32Cmp
                    Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_op(this, node, Self::int32_op(this, node));
                    }
                } else {
                    // => Float64Cmp
                    Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_op(this, node, Self::float64_op(this, node));
                    }
                }
            }
            IrOpcodeValue::SpeculativeSmallIntegerAdd | IrOpcodeValue::SpeculativeSmallIntegerSubtract => {
                Self::visit_speculative_small_integer_additive_op::<{ Phase::RETYPE as u32 }>(
                    this, node, truncation, lowering,
                );
            }
            IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract
            | IrOpcodeValue::SpeculativeNumberAdd
            | IrOpcodeValue::SpeculativeNumberSubtract => {
                Self::visit_speculative_additive_op::<{ Phase::RETYPE as u32 }>(this, node, truncation, lowering);
            }
            IrOpcodeValue::SpeculativeNumberLessThan
            | IrOpcodeValue::SpeculativeNumberLessThanOrEqual
            | IrOpcodeValue::SpeculativeNumberEqual => {
                let lhs_type = Self::type_of(this, Node::input_at(node, 0));
                let rhs_type = Self::type_of(this, Node::input_at(node, 1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass IdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                if Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero())
                    && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero())
                {
                    // => unsigned Int32Cmp
                    Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::uint32_op(this, node));
                    }
                    return;
                } else if Type::is(&raw const lhs_type, Type::signed32_or_minus_zero())
                    && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero())
                {
                    // => signed Int32Cmp
                    Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                    }
                    return;
                } else if Type::is(&raw const lhs_type, Type::boolean())
                    && Type::is(&raw const rhs_type, Type::boolean())
                {
                    Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::bool(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                    }
                    return;
                }
                // Try to use type feedback.
                let hint = number_operation_hint_of(Node::op(node));
                match hint {
                    NumberOperationHint::SignedSmall => {
                        if Self::propagate::<{ Phase::RETYPE as u32 }>() {
                            Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                                this,
                                node,
                                checked_use_info_as_word32_from_hint(
                                    hint,
                                    IdentifyZeros::IdentifyZeros,
                                    &FeedbackSource::new(),
                                ),
                                MachineRepresentation::Bit,
                                Type::any(),
                            );
                        } else if Self::retype::<{ Phase::RETYPE as u32 }>() {
                            Self::set_output_retype(this, node, MachineRepresentation::Bit, Type::any());
                        } else {
                            // DCHECK(lower<T>());
                            let lhs = Node::input_at(node, 0);
                            let rhs = Node::input_at(node, 1);
                            if Self::is_node_representation_tagged(this, lhs)
                                && Self::is_node_representation_tagged(this, rhs)
                            {
                                Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                                    this,
                                    node,
                                    UseInfo::checked_signed_small_as_tagged_signed(
                                        FeedbackSource::new(),
                                        IdentifyZeros::IdentifyZeros,
                                    ),
                                    MachineRepresentation::Bit,
                                    Type::any(),
                                );
                                Self::change_to_pure_op(
                                    this,
                                    node,
                                    RepresentationChanger::tagged_signed_operator_for(
                                        (*this).changer,
                                        Node::opcode(node),
                                    ),
                                );
                            } else {
                                Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                                    this,
                                    node,
                                    checked_use_info_as_word32_from_hint(
                                        hint,
                                        IdentifyZeros::IdentifyZeros,
                                        &FeedbackSource::new(),
                                    ),
                                    MachineRepresentation::Bit,
                                    Type::any(),
                                );
                                Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                            }
                        }
                    }
                    NumberOperationHint::SignedSmallInputs | NumberOperationHint::AdditiveSafeInteger => {
                        // This doesn't make sense for compare operations.
                        unreachable!();
                    }
                    NumberOperationHint::NumberOrOddball
                    | NumberOperationHint::NumberOrBoolean
                    | NumberOperationHint::Number => {
                        if hint == NumberOperationHint::NumberOrOddball {
                            // Abstract and strict equality don't perform ToNumber conversions
                            // on Oddballs, so make sure we don't accidentially sneak in a
                            // hint with Oddball feedback here.
                            // DCHECK_NE(IrOpcode::SpeculativeNumberEqual, node->opcode());
                        }
                        Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            checked_use_info_as_float64_from_hint(
                                hint,
                                &FeedbackSource::new(),
                                IdentifyZeros::IdentifyZeros,
                            ),
                            MachineRepresentation::Bit,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::NumberAdd | IrOpcodeValue::NumberSubtract => {
                if Type::is(
                    &Self::type_of(this, Node::input_at(node, 0)),
                    (*(*this).type_cache).additive_safe_integer_or_minus_zero,
                ) && Type::is(
                    &Self::type_of(this, Node::input_at(node, 1)),
                    (*(*this).type_cache).additive_safe_integer_or_minus_zero,
                ) && (Type::is(&Self::type_of(this, node), Type::signed32())
                    || Type::is(&Self::type_of(this, node), Type::unsigned32())
                    || truncation.is_used_as_word32())
                {
                    // => Int32Add/Sub
                    Self::visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(this, node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                    }
                } else if MachineOperatorBuilder::is64(MachineGraph::machine((*this).jsgraph as *const MachineGraph))
                    && Self::both_inputs_are(this, node, (*(*this).type_cache).safe_integer)
                    && Type::is(&Self::get_upper_bound(this, node), (*(*this).type_cache).safe_integer)
                {
                    // => Int64Add/Sub
                    Self::visit_int64_binop::<{ Phase::RETYPE as u32 }>(this, node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int64_op(this, node));
                    }
                } else {
                    // => Float64Add/Sub
                    Self::visit_float64_binop::<{ Phase::RETYPE as u32 }>(this, node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                    }
                }
            }
            IrOpcodeValue::SpeculativeNumberMultiply => {
                if Self::both_inputs_are(this, node, Type::integral32())
                    && (Type::is(&NodeProperties::get_type(node), Type::signed32())
                        || Type::is(&NodeProperties::get_type(node), Type::unsigned32())
                        || (truncation.is_used_as_word32()
                            && Type::is(
                                &NodeProperties::get_type(node),
                                (*(*this).type_cache).safe_integer_or_minus_zero,
                            )))
                {
                    // Multiply reduces to Int32Mul if the inputs are integers, and
                    // (a) the output is either known to be Signed32, or
                    // (b) the output is known to be Unsigned32, or
                    // (c) the uses are truncating and the result is in the safe
                    //     integer range.
                    Self::visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(this, node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                    }
                    return;
                }
                // Try to use type feedback.
                let hint = number_operation_hint_of(Node::op(node));
                let input0_type = Self::type_of(this, Node::input_at(node, 0));
                let input1_type = Self::type_of(this, Node::input_at(node, 1));
                // Handle the case when no int32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if Self::both_inputs_are(this, node, Type::signed32()) {
                    // If both inputs and feedback are int32, use the overflow op.
                    if matches!(hint, NumberOperationHint::SignedSmall) {
                        Self::visit_for_checked_int32_mul::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            truncation,
                            input0_type,
                            input1_type,
                            UseInfo::truncating_word32(),
                        );
                        return;
                    }
                }
                if matches!(hint, NumberOperationHint::SignedSmall) {
                    Self::visit_for_checked_int32_mul::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        truncation,
                        input0_type,
                        input1_type,
                        checked_use_info_as_word32_from_hint(
                            hint,
                            IdentifyZeros::DistinguishZeros,
                            &FeedbackSource::new(),
                        ),
                    );
                    return;
                }
                // Checked float64 x float64 => float64
                Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::checked_number_or_oddball_as_float64(
                        IdentifyZeros::DistinguishZeros,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberMultiply => {
                if Type::is(&Self::type_of(this, Node::input_at(node, 0)), Type::integral32())
                    && Type::is(&Self::type_of(this, Node::input_at(node, 1)), Type::integral32())
                    && (Type::is(&Self::type_of(this, node), Type::signed32())
                        || Type::is(&Self::type_of(this, node), Type::unsigned32())
                        || (truncation.is_used_as_word32()
                            && Type::is(&Self::type_of(this, node), (*(*this).type_cache).safe_integer_or_minus_zero)))
                {
                    // Multiply reduces to Int32Mul if the inputs are integers, and
                    // (a) the output is either known to be Signed32, or
                    // (b) the output is known to be Unsigned32, or
                    // (c) the uses are truncating and the result is in the safe
                    //     integer range.
                    Self::visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(this, node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                    }
                    return;
                }
                // Number x Number => Float64Mul
                Self::visit_float64_binop::<{ Phase::RETYPE as u32 }>(this, node);
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::SpeculativeNumberDivide => {
                // Int32Div/Uint32Div silently return 0 for div-by-zero (instead of
                // producing ±Infinity/NaN). That is fine for a plain word32
                // truncation, but NOT when the caller requested a safe-integer
                // check: such a caller expects to see the non-integer result so it
                // can deopt. Gate the integer shortcut on !check_safe_integer() when
                // the trigger is the truncation alone.
                if Self::both_inputs_are_unsigned32(this, node)
                    && truncation.is_used_as_word32()
                    && !truncation.check_safe_integer()
                {
                    // => unsigned Uint32Div
                    Self::visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(this, node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::uint32_div(lowering, node));
                    }
                    return;
                }
                if Self::both_inputs_are_signed32(this, node) {
                    if Type::is(&NodeProperties::get_type(node), Type::signed32()) {
                        // => signed Int32Div
                        Self::visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(this, node);
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::defer_replacement(this, node, SimplifiedLowering::int32_div(lowering, node));
                        }
                        return;
                    }
                    if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                        // => signed Int32Div
                        Self::visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(this, node);
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::defer_replacement(this, node, SimplifiedLowering::int32_div(lowering, node));
                        }
                        return;
                    }
                }
                // Try to use type feedback.
                let hint = number_operation_hint_of(Node::op(node));
                // Handle the case when no uint32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if Self::both_inputs_are_unsigned32(this, node) {
                    if matches!(hint, NumberOperationHint::SignedSmall) {
                        Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            UseInfo::truncating_word32(),
                            MachineRepresentation::Word32,
                            Type::unsigned32(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::change_to_uint32_overflow_op(this, node);
                        }
                        return;
                    }
                }
                // Handle the case when no int32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if Self::both_inputs_are_signed32(this, node) {
                    // If both the inputs the feedback are int32, use the overflow op.
                    if matches!(hint, NumberOperationHint::SignedSmall) {
                        Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            UseInfo::truncating_word32(),
                            MachineRepresentation::Word32,
                            Type::signed32(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::change_to_int32_overflow_op(this, node);
                        }
                        return;
                    }
                }
                if matches!(hint, NumberOperationHint::SignedSmall | NumberOperationHint::SignedSmallInputs) {
                    // If the result is truncated, we only need to check the inputs.
                    if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                        Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            checked_use_info_as_word32_from_hint(
                                hint,
                                IdentifyZeros::DistinguishZeros,
                                &FeedbackSource::new(),
                            ),
                            MachineRepresentation::Word32,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::replace_with_value_node(this, node, SimplifiedLowering::int32_div(lowering, node));
                        }
                        return;
                    } else if !matches!(hint, NumberOperationHint::SignedSmallInputs) {
                        Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            checked_use_info_as_word32_from_hint(
                                hint,
                                IdentifyZeros::DistinguishZeros,
                                &FeedbackSource::new(),
                            ),
                            MachineRepresentation::Word32,
                            Type::signed32(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::change_to_int32_overflow_op(this, node);
                        }
                        return;
                    }
                }
                // default case => Float64Div
                Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::checked_number_or_oddball_as_float64(
                        IdentifyZeros::DistinguishZeros,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberDivide => {
                // See speculative_number_divide: Int32Div/Uint32Div map div-by-zero to
                // 0, losing ±Infinity/NaN, which is only acceptable for a plain
                // word32 truncation — not when a safe-integer check is required.
                if Type::is(&Self::type_of(this, Node::input_at(node, 0)), Type::unsigned32())
                    && Type::is(&Self::type_of(this, Node::input_at(node, 1)), Type::unsigned32())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || Type::is(&Self::type_of(this, node), Type::unsigned32()))
                {
                    // => unsigned Uint32Div
                    Self::visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(this, node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::uint32_div(lowering, node));
                    }
                    return;
                }
                if Type::is(&Self::type_of(this, Node::input_at(node, 0)), Type::signed32())
                    && Type::is(&Self::type_of(this, Node::input_at(node, 1)), Type::signed32())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || Type::is(&Self::type_of(this, node), Type::signed32()))
                {
                    // => signed Int32Div
                    Self::visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(this, node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::int32_div(lowering, node));
                    }
                    return;
                }
                // Number x Number => Float64Div
                Self::visit_float64_binop::<{ Phase::RETYPE as u32 }>(this, node);
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::Unsigned32Divide => {
                check!(
                    Type::is(&Self::type_of(this, Node::input_at(node, 0)), Type::unsigned32()),
                    c"TypeOf(node->InputAt(0)).Is(Type::Unsigned32())"
                );
                check!(
                    Type::is(&Self::type_of(this, Node::input_at(node, 1)), Type::unsigned32()),
                    c"TypeOf(node->InputAt(1)).Is(Type::Unsigned32())"
                );
                // => unsigned Uint32Div
                Self::visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(this, node);
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::defer_replacement(this, node, SimplifiedLowering::uint32_div(lowering, node));
                }
            }
            IrOpcodeValue::SpeculativeNumberModulus => {
                Self::visit_speculative_number_modulus::<{ Phase::RETYPE as u32 }>(this, node, truncation, lowering);
            }
            IrOpcodeValue::NumberModulus => {
                let lhs_type = Self::type_of(this, Node::input_at(node, 0));
                let rhs_type = Self::type_of(this, Node::input_at(node, 1));
                // Int32Mod/Uint32Mod silently return 0 for mod-by-zero. That is fine
                // for a plain word32 truncation (NaN | 0 == 0), but NOT when the
                // caller requested a safe-integer check: such a caller expects to see
                // NaN so it can deopt. Gate the integer shortcut on
                // !check_safe_integer() when the trigger is the truncation alone.
                if Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero_or_nan())
                    && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero_or_nan())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || Type::is(&Self::type_of(this, node), Type::unsigned32()))
                {
                    // => unsigned Uint32Mod
                    Self::visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(this, node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::uint32_mod(lowering, node));
                    }
                    return;
                }
                if Type::is(&raw const lhs_type, Type::signed32_or_minus_zero_or_nan())
                    && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero_or_nan())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || Type::is(&Self::type_of(this, node), Type::signed32())
                        || (truncation.identifies_zero_and_minus_zero()
                            && Type::is(&Self::type_of(this, node), Type::signed32_or_minus_zero())))
                {
                    // => signed Int32Mod
                    Self::visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(this, node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::int32_mod(lowering, node));
                    }
                    return;
                }
                // => Float64Mod
                // For the left hand side we just propagate the identify zeros
                // mode of the {truncation}; and for modulus the sign of the
                // right hand side doesn't matter anyways, so in particular there's
                // no observable difference between a 0 and a -0 then.
                let lhs_use = UseInfo::truncating_float64(truncation.identify_zeros());
                let rhs_use = UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros);
                Self::visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    lhs_use,
                    rhs_use,
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberBitwiseOr | IrOpcodeValue::NumberBitwiseXor | IrOpcodeValue::NumberBitwiseAnd => {
                Self::visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(this, node);
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::change_op(this, node, Self::int32_op(this, node));
                }
            }
            IrOpcodeValue::SpeculativeNumberBitwiseOr
            | IrOpcodeValue::SpeculativeNumberBitwiseXor
            | IrOpcodeValue::SpeculativeNumberBitwiseAnd => {
                Self::visit_speculative_int32_binop::<{ Phase::RETYPE as u32 }>(this, node);
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::int32_op(this, node));
                }
            }
            IrOpcodeValue::NumberShiftLeft => {
                let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                Self::visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::mask_shift_operand(this, node, rhs_type);
                    Self::change_to_pure_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_shl(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::SpeculativeNumberShiftLeft => {
                if Self::both_inputs_are(this, node, Type::number_or_oddball()) {
                    let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                    Self::visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::mask_shift_operand(this, node, rhs_type);
                        Self::change_to_pure_op(
                            this,
                            node,
                            MachineOperatorBuilder::word32_shl(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                let hint = number_operation_hint_of(Node::op(node));
                let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    checked_use_info_as_word32_from_hint(hint, IdentifyZeros::IdentifyZeros, &FeedbackSource::new()),
                    MachineRepresentation::Word32,
                    Type::signed32(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::mask_shift_operand(this, node, rhs_type);
                    Self::change_to_pure_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_shl(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::NumberShiftRight => {
                let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                Self::visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::mask_shift_operand(this, node, rhs_type);
                    Self::change_to_pure_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_sar(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::SpeculativeNumberShiftRight => {
                if Self::both_inputs_are(this, node, Type::number_or_oddball()) {
                    let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                    Self::visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::mask_shift_operand(this, node, rhs_type);
                        Self::change_to_pure_op(
                            this,
                            node,
                            MachineOperatorBuilder::word32_sar(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                let hint = number_operation_hint_of(Node::op(node));
                let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    checked_use_info_as_word32_from_hint(hint, IdentifyZeros::IdentifyZeros, &FeedbackSource::new()),
                    MachineRepresentation::Word32,
                    Type::signed32(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::mask_shift_operand(this, node, rhs_type);
                    Self::change_to_pure_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_sar(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::NumberShiftRightLogical => {
                let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                Self::visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::mask_shift_operand(this, node, rhs_type);
                    Self::change_to_pure_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_shr(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::SpeculativeNumberShiftRightLogical => {
                let hint = number_operation_hint_of(Node::op(node));
                let rhs_type = Self::get_upper_bound(this, Node::input_at(node, 1));
                if Type::is(&raw const rhs_type, (*(*this).type_cache).zeroish)
                    && matches!(hint, NumberOperationHint::SignedSmall)
                    && !truncation.is_used_as_word32()
                {
                    // The signed_small or Signed32 feedback means that the results that we
                    // have seen so far were of type Unsigned31.  We speculate that this
                    // will continue to hold.  Moreover, since the RHS is 0, the result
                    // will just be the (converted) LHS.
                    Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        checked_use_info_as_word32_from_hint(
                            hint,
                            IdentifyZeros::IdentifyZeros,
                            &FeedbackSource::new(),
                        ),
                        MachineRepresentation::Word32,
                        Type::unsigned31(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Node::remove_input(node, 1);
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::checked_uint32_to_int32(
                                Self::simplified(this),
                                &FeedbackSource::new(),
                            ),
                        );
                    }
                    return;
                }
                if Self::both_inputs_are(this, node, Type::number_or_oddball()) {
                    Self::visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::mask_shift_operand(this, node, rhs_type);
                        Self::change_to_pure_op(
                            this,
                            node,
                            MachineOperatorBuilder::word32_shr(SimplifiedLowering::machine(lowering)),
                        );
                    }
                    return;
                }
                Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    checked_use_info_as_word32_from_hint(hint, IdentifyZeros::IdentifyZeros, &FeedbackSource::new()),
                    MachineRepresentation::Word32,
                    Type::unsigned32(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::mask_shift_operand(this, node, rhs_type);
                    Self::change_to_pure_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_shr(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::NumberAbs => {
                // number_abs maps both 0 and -0 to 0, so we can generally
                // pass the IdentifyZeros truncation to its input, and
                // choose to ignore minus zero in all cases.
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::unsigned32_or_minus_zero()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Type::intersect(input_type, Type::unsigned32(), Self::zone(this)),
                                Node::input_at(node, 0),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, Type::signed32_or_minus_zero()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Type::intersect(input_type, Type::unsigned32(), Self::zone(this)),
                                SimplifiedLowering::int32_abs(lowering, node),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, (*(*this).type_cache).positive_integer_or_nan) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_op(this, node, Self::float64_op(this, node));
                    }
                }
            }
            IrOpcodeValue::NumberClz32 => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::change_op(this, node, Self::uint32_op(this, node));
                }
            }
            IrOpcodeValue::NumberImul => {
                Self::visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::change_op(this, node, Self::uint32_op(this, node));
                }
            }
            IrOpcodeValue::NumberFround => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::change_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberMax => {
                // It is safe to use the feedback types for left and right hand side
                // here, since we can only narrow those types and thus we can only
                // promise a more specific truncation.
                // For NumberMax we generally propagate whether the truncation
                // identifies zeros to the inputs, and we choose to ignore minus
                // zero in those cases.
                let lhs_type = Self::type_of(this, Node::input_at(node, 0));
                let rhs_type = Self::type_of(this, Node::input_at(node, 1));
                if (Type::is(&raw const lhs_type, Type::unsigned32())
                    && Type::is(&raw const rhs_type, Type::unsigned32()))
                    || (Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero())
                        && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    Self::visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(this, node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        SimplifiedLowering::do_max(
                            lowering,
                            node,
                            MachineOperatorBuilder::uint32_less_than(SimplifiedLowering::machine(lowering)),
                            MachineRepresentation::Word32,
                        );
                    }
                } else if (Type::is(&raw const lhs_type, Type::signed32())
                    && Type::is(&raw const rhs_type, Type::signed32()))
                    || (Type::is(&raw const lhs_type, Type::signed32_or_minus_zero())
                        && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    Self::visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(this, node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        SimplifiedLowering::do_max(
                            lowering,
                            node,
                            MachineOperatorBuilder::int32_less_than(SimplifiedLowering::machine(lowering)),
                            MachineRepresentation::Word32,
                        );
                    }
                } else if MachineOperatorBuilder::is64(MachineGraph::machine((*this).jsgraph as *const MachineGraph))
                    && Type::is(&raw const lhs_type, (*(*this).type_cache).safe_integer)
                    && Type::is(&raw const rhs_type, (*(*this).type_cache).safe_integer)
                {
                    Self::visit_int64_binop::<{ Phase::RETYPE as u32 }>(this, node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        SimplifiedLowering::do_max(
                            lowering,
                            node,
                            MachineOperatorBuilder::int64_less_than(SimplifiedLowering::machine(lowering)),
                            MachineRepresentation::Word64,
                        );
                    }
                } else {
                    Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(truncation.identify_zeros()),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        // If the right hand side is not NaN, and the left hand side
                        // is not NaN (or -0 if the difference between the zeros is
                        // observed), we can do a simple floating point comparison here.
                        if Type::is(
                            &raw const lhs_type,
                            if truncation.identifies_zero_and_minus_zero() {
                                Type::ordered_number()
                            } else {
                                Type::plain_number()
                            },
                        ) && Type::is(&raw const rhs_type, Type::ordered_number())
                        {
                            SimplifiedLowering::do_max(
                                lowering,
                                node,
                                MachineOperatorBuilder::float64_less_than(SimplifiedLowering::machine(lowering)),
                                MachineRepresentation::Float64,
                            );
                        } else {
                            Self::change_op(this, node, Self::float64_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::NumberMin => {
                // It is safe to use the feedback types for left and right hand side
                // here, since we can only narrow those types and thus we can only
                // promise a more specific truncation.
                // For NumberMin we generally propagate whether the truncation
                // identifies zeros to the inputs, and we choose to ignore minus
                // zero in those cases.
                let lhs_type = Self::type_of(this, Node::input_at(node, 0));
                let rhs_type = Self::type_of(this, Node::input_at(node, 1));
                if (Type::is(&raw const lhs_type, Type::unsigned32())
                    && Type::is(&raw const rhs_type, Type::unsigned32()))
                    || (Type::is(&raw const lhs_type, Type::unsigned32_or_minus_zero())
                        && Type::is(&raw const rhs_type, Type::unsigned32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    Self::visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(this, node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        SimplifiedLowering::do_min(
                            lowering,
                            node,
                            MachineOperatorBuilder::uint32_less_than(SimplifiedLowering::machine(lowering)),
                            MachineRepresentation::Word32,
                        );
                    }
                } else if (Type::is(&raw const lhs_type, Type::signed32())
                    && Type::is(&raw const rhs_type, Type::signed32()))
                    || (Type::is(&raw const lhs_type, Type::signed32_or_minus_zero())
                        && Type::is(&raw const rhs_type, Type::signed32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    Self::visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(this, node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        SimplifiedLowering::do_min(
                            lowering,
                            node,
                            MachineOperatorBuilder::int32_less_than(SimplifiedLowering::machine(lowering)),
                            MachineRepresentation::Word32,
                        );
                    }
                } else if MachineOperatorBuilder::is64(MachineGraph::machine((*this).jsgraph as *const MachineGraph))
                    && Type::is(&raw const lhs_type, (*(*this).type_cache).safe_integer)
                    && Type::is(&raw const rhs_type, (*(*this).type_cache).safe_integer)
                {
                    Self::visit_int64_binop::<{ Phase::RETYPE as u32 }>(this, node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        SimplifiedLowering::do_min(
                            lowering,
                            node,
                            MachineOperatorBuilder::int64_less_than(SimplifiedLowering::machine(lowering)),
                            MachineRepresentation::Word64,
                        );
                    }
                } else {
                    Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(truncation.identify_zeros()),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        // If the left hand side is not NaN, and the right hand side
                        // is not NaN (or -0 if the difference between the zeros is
                        // observed), we can do a simple floating point comparison here.
                        if Type::is(&raw const lhs_type, Type::ordered_number())
                            && Type::is(
                                &raw const rhs_type,
                                if truncation.identifies_zero_and_minus_zero() {
                                    Type::ordered_number()
                                } else {
                                    Type::plain_number()
                                },
                            )
                        {
                            SimplifiedLowering::do_min(
                                lowering,
                                node,
                                MachineOperatorBuilder::float64_less_than_or_equal(SimplifiedLowering::machine(
                                    lowering,
                                )),
                                MachineRepresentation::Float64,
                            );
                        } else {
                            Self::change_op(this, node, Self::float64_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeNumberPow => {
                // Checked float64 ** float64 => float64
                Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::checked_number_or_oddball_as_float64(
                        IdentifyZeros::DistinguishZeros,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::change_to_pure_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberAtan2 | IrOpcodeValue::NumberPow => {
                Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::change_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberCeil
            | IrOpcodeValue::NumberFloor
            | IrOpcodeValue::NumberRound
            | IrOpcodeValue::NumberTrunc => {
                // For number_ceil, number_floor, number_round and number_trunc we propagate
                // the zero identification part of the truncation, and we turn them into
                // no-ops if we figure out (late) that their input is already an
                // integer, NaN or -0.
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(truncation.identify_zeros()),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    if Type::is(&raw const input_type, (*(*this).type_cache).integer_or_minus_zero_or_nan) {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    } else if matches!(Node::opcode(node), IrOpcodeValue::NumberRound) {
                        Self::defer_replacement(this, node, SimplifiedLowering::float64_round(lowering, node));
                    } else {
                        Self::change_op(this, node, Self::float64_op(this, node));
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntAsIntN | IrOpcodeValue::SpeculativeBigIntAsUintN => {
                let is_asuintn = matches!(Node::opcode(node), IrOpcodeValue::SpeculativeBigIntAsUintN);
                let p = *speculative_bigint_as_n_parameters_of(Node::op(node));
                // DCHECK_LE(0, p.bits());
                // DCHECK_LE(p.bits(), 64);
                Self::process_input_retype(
                    this,
                    node,
                    0,
                    UseInfo::checked_bigint_truncating_word64(*SpeculativeBigIntAsNParameters::feedback(&raw const p)),
                );
                Self::set_output_retype(
                    this,
                    node,
                    MachineRepresentation::Word64,
                    if is_asuintn { Type::unsigned_bigint64() } else { Type::signed_bigint64() },
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    if SpeculativeBigIntAsNParameters::bits(&raw const p) == 0 {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Type::unsigned_bigint63(),
                                MachineGraph::int64_constant((*this).jsgraph as *mut MachineGraph, 0),
                            ),
                        );
                    } else if SpeculativeBigIntAsNParameters::bits(&raw const p) == 64 {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &if is_asuintn { Type::unsigned_bigint64() } else { Type::signed_bigint64() },
                                Node::input_at(node, 0),
                            ),
                        );
                    } else if is_asuintn {
                        let mask = 1u64
                            .wrapping_shl(SpeculativeBigIntAsNParameters::bits(&raw const p) as u32)
                            .wrapping_sub(1) as usize;
                        Self::change_unary_to_pure_binary_op(
                            this,
                            node,
                            MachineOperatorBuilder::word64_and(SimplifiedLowering::machine(lowering)),
                            1,
                            MachineGraph::int64_constant((*this).jsgraph as *mut MachineGraph, mask as isize),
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
                        let value = Node::input_at(node, 0);
                        let shifted = TFGraph::new_node_with_2_nodes(
                            Self::graph(this),
                            MachineOperatorBuilder::word64_shl(SimplifiedLowering::machine(lowering)),
                            value,
                            MachineGraph::uint64_constant((*this).jsgraph as *mut MachineGraph, shift),
                        );
                        let unshifted = TFGraph::new_node_with_2_nodes(
                            Self::graph(this),
                            MachineOperatorBuilder::word64_sar(SimplifiedLowering::machine(lowering)),
                            shifted,
                            MachineGraph::uint64_constant((*this).jsgraph as *mut MachineGraph, shift),
                        );
                        Self::replace_with_pure_node(this, node, unshifted);
                    }
                }
            }
            IrOpcodeValue::NumberAcos
            | IrOpcodeValue::NumberAcosh
            | IrOpcodeValue::NumberAsin
            | IrOpcodeValue::NumberAsinh
            | IrOpcodeValue::NumberAtan
            | IrOpcodeValue::NumberAtanh
            | IrOpcodeValue::NumberCos
            | IrOpcodeValue::NumberCosh
            | IrOpcodeValue::NumberExp
            | IrOpcodeValue::NumberExpm1
            | IrOpcodeValue::NumberLog
            | IrOpcodeValue::NumberLog1p
            | IrOpcodeValue::NumberLog2
            | IrOpcodeValue::NumberLog10
            | IrOpcodeValue::NumberCbrt
            | IrOpcodeValue::NumberSin
            | IrOpcodeValue::NumberSinh
            | IrOpcodeValue::NumberTan
            | IrOpcodeValue::NumberTanh => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::change_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberSign => {
                if Self::input_is(this, node, Type::signed32()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::int32_sign(lowering, node));
                    }
                } else {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(this, node, SimplifiedLowering::float64_sign(lowering, node));
                    }
                }
            }
            IrOpcodeValue::NumberSilenceNaN => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::ordered_number()) {
                    // No need to silence anything if the input cannot be NaN.
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    let mode = silence_nan_mode_of(Node::op(node));
                    if matches!(mode, SilenceNanMode::PreserveUndefined)
                        && Type::maybe(&raw const input_type, Type::undefined())
                    {
                        Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            UseInfo::truncating_float64_or_undefined(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        // We preserve number_silence_nan here and lower in graph builder.
                    } else {
                        Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::change_op(this, node, Self::float64_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::NumberSqrt => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::change_op(this, node, Self::float64_op(this, node));
                }
            }
            IrOpcodeValue::NumberToBoolean => {
                // For number_to_boolean we don't care whether the input is 0 or
                // -0, since both of them are mapped to false anyways, so we
                // can generally pass IdentifyZeros truncation.
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::integral32_or_minus_zero_or_nan()) {
                    // 0, -0 and NaN all map to false, so we can safely truncate
                    // all of them to zero here.
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        SimplifiedLowering::do_integral32_to_bit(lowering, node);
                    }
                } else if Type::is(&raw const input_type, Type::ordered_number()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        SimplifiedLowering::do_ordered_number_to_bit(lowering, node);
                    }
                } else {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        SimplifiedLowering::do_number_to_bit(lowering, node);
                    }
                }
            }
            IrOpcodeValue::NumberToInt32 => {
                // Just change representation if necessary.
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::NumberToString => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::NumberToUint32 => {
                // Just change representation if necessary.
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::NumberToUint8Clamped => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, (*(*this).type_cache).uint8_or_minus_zero_or_nan) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else if Type::is(&raw const input_type, Type::unsigned32_or_minus_zero_or_nan()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        SimplifiedLowering::do_unsigned32_to_uint8_clamped(lowering, node);
                    }
                } else if Type::is(&raw const input_type, Type::signed32_or_minus_zero_or_nan()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        SimplifiedLowering::do_signed32_to_uint8_clamped(lowering, node);
                    }
                } else if Type::is(&raw const input_type, (*(*this).type_cache).integer_or_minus_zero_or_nan) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        SimplifiedLowering::do_integer_to_uint8_clamped(lowering, node);
                    }
                } else {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        SimplifiedLowering::do_number_to_uint8_clamped(lowering, node);
                    }
                }
            }
            IrOpcodeValue::Integral32OrMinusZeroToBigInt => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::word64(IdentifyZeros::IdentifyZeros),
                    MachineRepresentation::Word64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::defer_replacement(
                        this,
                        node,
                        Self::insert_type_override_for_verifier(
                            this,
                            &NodeProperties::get_type(node),
                            Node::input_at(node, 0),
                        ),
                    );
                }
            }
            IrOpcodeValue::ReferenceEqual => {
                Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::change_op(
                        this,
                        node,
                        MachineOperatorBuilder::word32_equal(SimplifiedLowering::machine(lowering)),
                    );
                }
            }
            IrOpcodeValue::SameValueNumbersOnly => {
                Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::SameValue => {
                if truncation.is_unused() {
                    Self::visit_unused::<{ Phase::RETYPE as u32 }>(this, node, UseInfo::none());
                    return;
                }
                if Self::both_inputs_are(this, node, Type::number()) {
                    Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::number_same_value(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::TypeOf => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::NewConsString => {
                Self::process_input_retype(this, node, 0, UseInfo::truncating_word32()); // length
                Self::process_input_retype(this, node, 1, UseInfo::any_tagged()); // first
                Self::process_input_retype(this, node, 2, UseInfo::any_tagged()); // second
                Self::set_output_retype(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::SpeculativeBigIntAdd
            | IrOpcodeValue::SpeculativeBigIntSubtract
            | IrOpcodeValue::SpeculativeBigIntMultiply => {
                if truncation.is_unused() && Self::both_inputs_are(this, node, Type::bigint()) {
                    Self::visit_unused::<{ Phase::RETYPE as u32 }>(this, node, UseInfo::none());
                    return;
                }
                if is64() && truncation.is_used_as_word64() {
                    Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int64_op(this, node));
                    }
                    return;
                }
                let hint = bigint_operation_hint_of(Node::op(node));
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Word64,
                            Type::signed_bigint64(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::change_op(this, node, Self::int64_overflow_op(this, node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::change_op(this, node, Self::bigint_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntDivide | IrOpcodeValue::SpeculativeBigIntModulus => {
                if truncation.is_unused() && Self::both_inputs_are(this, node, Type::bigint()) {
                    Self::visit_unused::<{ Phase::RETYPE as u32 }>(this, node, UseInfo::none());
                    return;
                }
                let hint = bigint_operation_hint_of(Node::op(node));
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Word64,
                            Type::signed_bigint64(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::change_op(this, node, Self::int64_overflow_op(this, node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::change_op(this, node, Self::bigint_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntBitwiseAnd
            | IrOpcodeValue::SpeculativeBigIntBitwiseOr
            | IrOpcodeValue::SpeculativeBigIntBitwiseXor => {
                if truncation.is_unused() && Self::both_inputs_are(this, node, Type::bigint()) {
                    Self::visit_unused::<{ Phase::RETYPE as u32 }>(this, node, UseInfo::none());
                    return;
                }
                if is64() && truncation.is_used_as_word64() {
                    Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_to_pure_op(this, node, Self::int64_op(this, node));
                    }
                    return;
                }
                let hint = bigint_operation_hint_of(Node::op(node));
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Word64,
                            Type::signed_bigint64(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::change_to_pure_op(this, node, Self::int64_op(this, node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::change_op(this, node, Self::bigint_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntShiftLeft | IrOpcodeValue::SpeculativeBigIntShiftRight => {
                if truncation.is_unused() && Self::both_inputs_are(this, node, Type::bigint()) {
                    Self::visit_unused::<{ Phase::RETYPE as u32 }>(this, node, UseInfo::none());
                    return;
                }
                if is64()
                    && Self::try_optimize_bigint64_shift::<{ Phase::RETYPE as u32 }>(this, node, truncation, lowering)
                {
                    return;
                }
                // DCHECK_EQ(bigint_operation_hint_of(node->op()), BigIntOperationHint::kBigInt);
                Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::change_op(this, node, Self::bigint_op(this, node));
                }
            }
            IrOpcodeValue::SpeculativeBigIntEqual
            | IrOpcodeValue::SpeculativeBigIntLessThan
            | IrOpcodeValue::SpeculativeBigIntLessThanOrEqual => {
                // Loose equality can throw a type_error when failing to cast an object
                // operand to primitive.
                if truncation.is_unused() && Self::both_inputs_are(this, node, Type::bigint()) {
                    Self::visit_unused::<{ Phase::RETYPE as u32 }>(this, node, UseInfo::none());
                    return;
                }
                let hint = bigint_operation_hint_of(Node::op(node));
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Bit,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::change_to_pure_op(this, node, Self::int64_op(this, node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::change_to_pure_op(this, node, Self::bigint_op(this, node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntNegate => {
                // NOTE: If truncation is Unused, we still need to preserve at least the
                // BigInt type check (see http://crbug.com/1431713 for some details).
                // We can use the standard lowering to word64 operations and have
                // following phases remove the unused truncation and subtraction
                // operations.
                if is64() && truncation.is_used_as_word64() {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_unary_to_pure_binary_op(
                            this,
                            node,
                            MachineOperatorBuilder::int64_sub(SimplifiedLowering::machine(lowering)),
                            0,
                            MachineGraph::int64_constant((*this).jsgraph as *mut MachineGraph, 0),
                        );
                    }
                } else {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_to_pure_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::bigint_negate(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                }
            }
            IrOpcodeValue::StringConcat => {
                // TODO(turbofan): We currently depend on having this first length input
                // to make sure that the overflow check is properly scheduled before the
                // actual string concatenation. We should also use the length to pass it
                // to the builtin or decide in optimized code how to construct the
                // resulting string (i.e. cons string or sequential string).
                Self::process_input_retype(this, node, 0, UseInfo::tagged_signed()); // length
                Self::process_input_retype(this, node, 1, UseInfo::any_tagged()); // first
                Self::process_input_retype(this, node, 2, UseInfo::any_tagged()); // second
                Self::set_output_retype(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::StringEqual
            | IrOpcodeValue::StringLessThan
            | IrOpcodeValue::StringLessThanOrEqual
            | IrOpcodeValue::StringOrOddballStrictEqual => {
                Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringCharCodeAt => {
                Self::visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::word(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringCodePointAt => {
                Self::visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::word(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringFromSingleCharCode => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringFromSingleCodePoint => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringFromCodePointAt => {
                Self::visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::word(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringIndexOf => {
                Self::process_input_retype(this, node, 0, UseInfo::any_tagged());
                Self::process_input_retype(this, node, 1, UseInfo::any_tagged());
                Self::process_input_retype(this, node, 2, UseInfo::tagged_signed());
                Self::set_output_retype(this, node, MachineRepresentation::TaggedSigned, Type::any());
            }
            IrOpcodeValue::StringLength | IrOpcodeValue::StringWrapperLength => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::tagged_pointer(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
            }
            IrOpcodeValue::TypedArrayLength => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineType::PointerRepresentation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::StringSubstring => {
                Self::process_input_retype(this, node, 0, UseInfo::any_tagged());
                Self::process_input_retype(this, node, 1, UseInfo::truncating_word32());
                Self::process_input_retype(this, node, 2, UseInfo::truncating_word32());
                Self::set_output_retype(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::StringToLowerCaseIntl | IrOpcodeValue::StringToUpperCaseIntl => {
                Self::process_input_retype(this, node, 0, UseInfo::any_tagged());
                Self::process_input_retype(this, node, 1, UseInfo::tagged_pointer());
                Self::process_input_retype(this, node, 2, UseInfo::tagged_pointer());
                Self::set_output_retype(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::StringLocaleCompareIntl => {
                Self::process_input_retype(this, node, 0, UseInfo::any_tagged()); // localeCompareFn
                Self::process_input_retype(this, node, 1, UseInfo::any_tagged()); // left
                Self::process_input_retype(this, node, 2, UseInfo::any_tagged()); // right
                Self::process_input_retype(this, node, 3, UseInfo::any_tagged()); // locales
                Self::process_input_retype(this, node, 4, UseInfo::tagged_pointer()); // context
                Self::process_input_retype(this, node, 5, UseInfo::tagged_pointer()); // frame_state
                Self::set_output_retype(this, node, MachineRepresentation::TaggedSigned, Type::any());
            }
            IrOpcodeValue::CheckBounds => {
                Self::visit_check_bounds::<{ Phase::RETYPE as u32 }>(this, node, lowering);
            }
            IrOpcodeValue::CheckHeapObject => {
                if Self::input_cannot_be(this, node, Type::signed_small()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                } else {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::CheckIf => {
                Self::process_input_retype(this, node, 0, UseInfo::bool());
                Self::set_output_retype(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::CheckInternalizedString => {
                Self::visit_check::<{ Phase::RETYPE as u32 }>(this, node, Type::internalized_string(), lowering);
            }
            IrOpcodeValue::CheckNumber => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::number()) {
                    Self::visit_noop::<{ Phase::RETYPE as u32 }>(this, node, truncation, Type::any());
                } else {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckNumberOrUndefined => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                let output_type = Type::intersect(input_type, Type::number_or_undefined(), Self::zone(this));
                if Type::is(&raw const input_type, Type::number_or_undefined()) {
                    if truncation.is_unused() {
                        Self::visit_unused::<{ Phase::RETYPE as u32 }>(this, node, UseInfo::none());
                    } else if truncation.truncates_boolean_and_null_and_bigint_to_number() {
                        Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            UseInfo::truncating_float64_or_undefined(truncation.identify_zeros()),
                            MachineRepresentation::Float64,
                            output_type,
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::defer_replacement(this, node, Node::input_at(node, 0));
                        }
                    } else {
                        Self::visit_noop::<{ Phase::RETYPE as u32 }>(this, node, truncation, output_type);
                    }
                } else {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        output_type,
                    );
                }
            }
            IrOpcodeValue::CheckNumberFitsInt32 => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::signed32()) {
                    Self::visit_noop::<{ Phase::RETYPE as u32 }>(this, node, truncation, Type::any());
                } else {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckReceiver => {
                Self::visit_check::<{ Phase::RETYPE as u32 }>(this, node, Type::receiver(), lowering);
            }
            IrOpcodeValue::CheckReceiverOrNullOrUndefined => {
                Self::visit_check::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    Type::receiver_or_null_or_undefined(),
                    lowering,
                );
            }
            IrOpcodeValue::CheckSmi => {
                let params = check_parameters_of(Node::op(node));
                if smi_values_are32_bits() && truncation.is_used_as_word32() {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::checked_signed_small_as_word32(
                            IdentifyZeros::DistinguishZeros,
                            *CheckParameters::feedback(params),
                        ),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                } else {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::checked_signed_small_as_tagged_signed(
                            *CheckParameters::feedback(params),
                            IdentifyZeros::DistinguishZeros,
                        ),
                        MachineRepresentation::TaggedSigned,
                        Type::any(),
                    );
                }
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::CheckString => {
                let params = check_parameters_of(Node::op(node));
                if Self::input_is(this, node, Type::string()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(*CheckParameters::feedback(params)),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckStringOrStringWrapper => {
                let params = check_parameters_of(Node::op(node));
                if Self::input_is(this, node, Type::string_or_string_wrapper()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(*CheckParameters::feedback(params)),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckStringOrOddball => {
                let params = check_parameters_of(Node::op(node));
                if Self::input_is(this, node, Type::string_or_oddball()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(*CheckParameters::feedback(params)),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckSymbol => {
                Self::visit_check::<{ Phase::RETYPE as u32 }>(this, node, Type::symbol(), lowering);
            }
            IrOpcodeValue::Allocate => {
                Self::process_input_retype(this, node, 0, UseInfo::word());
                Self::set_output_retype(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::LoadFramePointer => {
                Self::set_output_retype(this, node, MachineType::PointerRepresentation(), Type::any());
            }
            IrOpcodeValue::LoadStackPointer => {
                Self::set_output_retype(this, node, MachineType::PointerRepresentation(), Type::any());
            }
            IrOpcodeValue::SetStackPointer => {
                Self::set_output_retype(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::LoadMessage => {
                if truncation.is_unused() {
                    Self::visit_unused::<{ Phase::RETYPE as u32 }>(this, node, UseInfo::none());
                    return;
                }
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::word(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::StoreMessage => {
                Self::process_input_retype(this, node, 0, UseInfo::word());
                Self::process_input_retype(this, node, 1, UseInfo::any_tagged());
                Self::set_output_retype(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::LoadFieldByIndex => {
                if truncation.is_unused() {
                    Self::visit_unused::<{ Phase::RETYPE as u32 }>(this, node, UseInfo::none());
                    return;
                }
                Self::visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::LoadDictionaryField => {
                Self::process_input_retype(this, node, 0, UseInfo::any_tagged()); // lookup start object
                Self::process_input_retype(this, node, 1, UseInfo::any_tagged()); // receiver
                Self::process_input_retype(this, node, 2, UseInfo::any_tagged()); // context
                Self::process_input_retype(this, node, 3, UseInfo::any_tagged()); // frame state
                Self::set_output_retype(this, node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::LoadField => {
                if truncation.is_unused() {
                    Self::visit_unused::<{ Phase::RETYPE as u32 }>(this, node, UseInfo::none());
                    return;
                }
                let mut access = *field_access_of(Node::op(node));
                let representation = access.machine_type.representation();
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    use_info_for_base_pointer(&raw const access),
                    representation,
                    Type::any(),
                );
            }
            IrOpcodeValue::StoreField => {
                let mut access = *field_access_of(Node::op(node));
                let value_node = Node::input_at(node, 1);
                let input_info = Self::get_info(this, value_node);
                let mut field_representation = access.machine_type.representation();
                // Convert to Smi if possible, such that we can avoid a write barrier.
                if matches!(field_representation, MachineRepresentation::Tagged)
                    && Type::is(&Self::type_of(this, value_node), Type::signed_small())
                {
                    field_representation = MachineRepresentation::TaggedSigned;
                }
                let write_barrier_kind = Self::write_barrier_kind_for_i32(
                    this,
                    access.base_is_tagged,
                    field_representation,
                    access.offset,
                    access.type_,
                    RepresentationSelectorNodeInfo::representation(input_info),
                    value_node,
                );
                Self::process_input_retype(this, node, 0, use_info_for_base_pointer(&raw const access));
                Self::process_input_retype(
                    this,
                    node,
                    1,
                    truncating_use_info_from_representation(field_representation, &Type::any()),
                );
                Self::set_output_retype(this, node, MachineRepresentation::None, Type::any());
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    if (write_barrier_kind as i32) < access.write_barrier_kind as i32 {
                        access.write_barrier_kind = write_barrier_kind;
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::store_field(
                                JSGraph::simplified((*this).jsgraph),
                                &raw const access,
                                true,
                            ),
                        );
                    }
                }
            }
            IrOpcodeValue::LoadElement => {
                if truncation.is_unused() {
                    Self::visit_unused::<{ Phase::RETYPE as u32 }>(this, node, UseInfo::none());
                    return;
                }
                let mut access = *element_access_of(Node::op(node));
                Self::visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    use_info_for_base_pointer_element_access(&raw const access),
                    UseInfo::word(),
                    access.machine_type.representation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::LoadStackArgument => {
                if truncation.is_unused() {
                    Self::visit_unused::<{ Phase::RETYPE as u32 }>(this, node, UseInfo::none());
                    return;
                }
                Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::word(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::StoreElement => {
                let mut access = *element_access_of(Node::op(node));
                let value_node = Node::input_at(node, 2);
                let input_info = Self::get_info(this, value_node);
                let mut element_representation = access.machine_type.representation();
                // Convert to Smi if possible, such that we can avoid a write barrier.
                if matches!(element_representation, MachineRepresentation::Tagged)
                    && Type::is(&Self::type_of(this, value_node), Type::signed_small())
                {
                    element_representation = MachineRepresentation::TaggedSigned;
                }
                let write_barrier_kind = Self::write_barrier_kind_for(
                    this,
                    access.base_is_tagged,
                    element_representation,
                    access.type_,
                    RepresentationSelectorNodeInfo::representation(input_info),
                    value_node,
                );
                Self::process_input_retype(this, node, 0, use_info_for_base_pointer_element_access(&raw const access)); // base
                Self::process_input_retype(this, node, 1, UseInfo::word()); // index
                Self::process_input_retype(
                    this,
                    node,
                    2,
                    truncating_use_info_from_representation(element_representation, &raw const access.type_),
                ); // value
                Self::set_output_retype(this, node, MachineRepresentation::None, Type::any());
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    if (write_barrier_kind as i32) < access.write_barrier_kind as i32 {
                        access.write_barrier_kind = write_barrier_kind;
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::store_element(
                                JSGraph::simplified((*this).jsgraph),
                                &raw const access,
                            ),
                        );
                    }
                }
            }
            IrOpcodeValue::NumberIsFloat64Hole => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::TransitionAndStoreElement => {
                let value_type = Self::type_of(this, Node::input_at(node, 2));
                Self::process_input_retype(this, node, 0, UseInfo::any_tagged()); // array
                Self::process_input_retype(this, node, 1, UseInfo::word()); // index
                if Type::is(&raw const value_type, Type::signed_small()) {
                    Self::process_input_retype(this, node, 2, UseInfo::truncating_word32()); // value
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::store_signed_small_element(Self::simplified(this)),
                        );
                    }
                } else if Type::is(&raw const value_type, Type::number()) {
                    Self::process_input_retype(
                        this,
                        node,
                        2,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    ); // value
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        let double_map = double_map_parameter_of(Node::op(node));
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::transition_and_store_number_element(
                                Self::simplified(this),
                                double_map,
                            ),
                        );
                    }
                } else if Type::is(&raw const value_type, Type::non_number()) {
                    Self::process_input_retype(this, node, 2, UseInfo::any_tagged()); // value
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        let fast_map = fast_map_parameter_of(Node::op(node));
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::transition_and_store_non_number_element(
                                Self::simplified(this),
                                fast_map,
                                value_type,
                            ),
                        );
                    }
                } else {
                    Self::process_input_retype(this, node, 2, UseInfo::any_tagged()); // value
                }
                Self::set_output_retype(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::LoadTypedElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(Node::op(node)));
                Self::process_input_retype(this, node, 0, UseInfo::any_tagged()); // buffer
                Self::process_input_retype(this, node, 1, UseInfo::any_tagged()); // base pointer
                Self::process_input_retype(this, node, 2, UseInfo::word()); // external pointer
                Self::process_input_retype(this, node, 3, UseInfo::word()); // index
                Self::set_output_retype(this, node, rep, Type::any());
            }
            IrOpcodeValue::LoadDataViewElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(Node::op(node)));
                Self::process_input_retype(this, node, 0, UseInfo::any_tagged()); // object
                Self::process_input_retype(this, node, 1, UseInfo::word()); // base
                Self::process_input_retype(this, node, 2, UseInfo::word()); // index
                Self::process_input_retype(this, node, 3, UseInfo::bool()); // little-endian
                Self::set_output_retype(this, node, rep, Type::any());
            }
            IrOpcodeValue::StoreTypedElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(Node::op(node)));
                Self::process_input_retype(this, node, 0, UseInfo::any_tagged()); // buffer
                Self::process_input_retype(this, node, 1, UseInfo::any_tagged()); // base pointer
                Self::process_input_retype(this, node, 2, UseInfo::word()); // external pointer
                Self::process_input_retype(this, node, 3, UseInfo::word()); // index
                Self::process_input_retype(this, node, 4, truncating_use_info_from_representation(rep, &Type::any())); // value
                Self::set_output_retype(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::StoreDataViewElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(Node::op(node)));
                Self::process_input_retype(this, node, 0, UseInfo::any_tagged()); // object
                Self::process_input_retype(this, node, 1, UseInfo::word()); // base
                Self::process_input_retype(this, node, 2, UseInfo::word()); // index
                Self::process_input_retype(this, node, 3, truncating_use_info_from_representation(rep, &Type::any())); // value
                Self::process_input_retype(this, node, 4, UseInfo::bool()); // little-endian
                Self::set_output_retype(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::ConvertReceiver => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                Self::process_input_retype(this, node, 0, UseInfo::any_tagged()); // object
                Self::process_input_retype(this, node, 1, UseInfo::any_tagged()); // native_context
                Self::process_input_retype(this, node, 2, UseInfo::any_tagged()); // global_proxy
                Self::set_output_retype(this, node, MachineRepresentation::TaggedPointer, Type::any());
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    // Try to optimize the {node} based on the input type.
                    if Type::is(&raw const input_type, Type::receiver()) {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    } else if Type::is(&raw const input_type, Type::null_or_undefined()) {
                        Self::defer_replacement(this, node, Node::input_at(node, 2));
                    } else if !Type::maybe(&raw const input_type, Type::null_or_undefined()) {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::convert_receiver(
                                SimplifiedLowering::simplified(lowering),
                                ConvertReceiverMode::NotNullOrUndefined,
                            ),
                        );
                    }
                }
            }
            IrOpcodeValue::PlainPrimitiveToNumber => {
                if Self::input_is(this, node, Type::boolean()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::bool(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_semantics_hint_for_verifier(this, Node::op(node), Node::input_at(node, 0)),
                        );
                    }
                } else if Self::input_is(this, node, Type::string()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::string_to_number(Self::simplified(this)),
                        );
                    }
                } else if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                    if Self::input_is(this, node, Type::number_or_oddball()) {
                        Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            UseInfo::truncating_word32(),
                            MachineRepresentation::Word32,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::defer_replacement(
                                this,
                                node,
                                Self::insert_semantics_hint_for_verifier(this, Node::op(node), Node::input_at(node, 0)),
                            );
                        }
                    } else {
                        Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            UseInfo::any_tagged(),
                            MachineRepresentation::Word32,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::change_op(
                                this,
                                node,
                                SimplifiedOperatorBuilder::plain_primitive_to_word32(Self::simplified(this)),
                            );
                        }
                    }
                } else if truncation.truncates_oddball_and_bigint_to_number() {
                    if Self::input_is(this, node, Type::number_or_oddball()) {
                        Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::defer_replacement(
                                this,
                                node,
                                Self::insert_semantics_hint_for_verifier(this, Node::op(node), Node::input_at(node, 0)),
                            );
                        }
                    } else {
                        Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            UseInfo::any_tagged(),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::change_op(
                                this,
                                node,
                                SimplifiedOperatorBuilder::plain_primitive_to_float64(Self::simplified(this)),
                            );
                        }
                    }
                } else {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::SpeculativeToNumber => {
                let p = number_operation_parameters_of(Node::op(node));
                match NumberOperationParameters::hint(p) {
                    NumberOperationHint::SignedSmall | NumberOperationHint::SignedSmallInputs => {
                        Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            checked_use_info_as_word32_from_hint(
                                NumberOperationParameters::hint(p),
                                IdentifyZeros::DistinguishZeros,
                                NumberOperationParameters::feedback(p),
                            ),
                            MachineRepresentation::Word32,
                            Type::signed32(),
                        );
                    }
                    NumberOperationHint::AdditiveSafeInteger
                    | NumberOperationHint::Number
                    | NumberOperationHint::NumberOrBoolean
                    | NumberOperationHint::NumberOrOddball => {
                        Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            checked_use_info_as_float64_from_hint(
                                NumberOperationParameters::hint(p),
                                NumberOperationParameters::feedback(p),
                                IdentifyZeros::DistinguishZeros,
                            ),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                    }
                }
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::SpeculativeToBigInt => {
                if truncation.is_unused() && Self::input_is(this, node, Type::bigint()) {
                    Self::visit_unused::<{ Phase::RETYPE as u32 }>(this, node, UseInfo::none());
                    return;
                }
                if is64() && truncation.is_used_as_word64() {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                } else {
                    let p = bigint_operation_parameters_of(Node::op(node));
                    match BigIntOperationParameters::hint(p) {
                        BigIntOperationHint::BigInt64 => {
                            Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                                this,
                                node,
                                UseInfo::checked_bigint64_as_word64(*BigIntOperationParameters::feedback(p)),
                                MachineRepresentation::Word64,
                                Type::any(),
                            );
                        }
                        BigIntOperationHint::BigInt => {
                            Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                                this,
                                node,
                                UseInfo::checked_bigint_as_tagged_pointer(*BigIntOperationParameters::feedback(p)),
                                MachineRepresentation::TaggedPointer,
                                Type::any(),
                            );
                        }
                    }
                }
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::ObjectIsArrayBufferView => {
                // TODO(turbofan): Introduce a Type::ArrayBufferView?
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsBigInt => {
                Self::visit_object_is::<{ Phase::RETYPE as u32 }>(this, node, Type::bigint(), lowering);
            }
            IrOpcodeValue::ObjectIsCallable => {
                Self::visit_object_is::<{ Phase::RETYPE as u32 }>(this, node, Type::callable(), lowering);
            }
            IrOpcodeValue::ObjectIsConstructor => {
                // TODO(turbofan): Introduce a Type::Constructor?
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsDetectableCallable => {
                Self::visit_object_is::<{ Phase::RETYPE as u32 }>(this, node, Type::detectable_callable(), lowering);
            }
            IrOpcodeValue::ObjectIsFiniteNumber => {
                let input_type = Self::get_upper_bound(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, (*(*this).type_cache).safe_integer) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::maybe(&raw const input_type, Type::number()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, Type::number()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::number_is_finite(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::NumberIsFinite => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsSafeInteger => {
                let input_type = Self::get_upper_bound(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, (*(*this).type_cache).safe_integer) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::maybe(&raw const input_type, Type::number()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, Type::number()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::number_is_safe_integer(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::NumberIsSafeInteger => {
                unreachable!();
            }
            IrOpcodeValue::ObjectIsInteger => {
                let input_type = Self::get_upper_bound(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, (*(*this).type_cache).safe_integer) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::maybe(&raw const input_type, Type::number()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, Type::number()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::number_is_integer(SimplifiedLowering::simplified(lowering)),
                        );
                    }
                } else {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::NumberIsInteger => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsMinusZero => {
                let input_type = Self::get_upper_bound(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::minus_zero()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::maybe(&raw const input_type, Type::minus_zero()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, Type::number()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::number_is_minus_zero(Self::simplified(this)),
                        );
                    }
                } else {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::ObjectIsNaN => {
                let input_type = Self::get_upper_bound(this, Node::input_at(node, 0));
                if Type::is(&raw const input_type, Type::nan()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::true_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    1,
                                ),
                            ),
                        );
                    }
                } else if !Type::maybe(&raw const input_type, Type::nan()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(
                            this,
                            node,
                            Self::insert_type_override_for_verifier(
                                this,
                                &Self::false_type(this),
                                MachineGraph::int32_constant(
                                    SimplifiedLowering::jsgraph(lowering) as *mut MachineGraph,
                                    0,
                                ),
                            ),
                        );
                    }
                } else if Type::is(&raw const input_type, Type::number()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_op(this, node, SimplifiedOperatorBuilder::number_is_nan(Self::simplified(this)));
                    }
                } else {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::NumberIsNaN => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsNonCallable => {
                Self::visit_object_is::<{ Phase::RETYPE as u32 }>(this, node, Type::non_callable(), lowering);
            }
            IrOpcodeValue::ObjectIsNumber => {
                Self::visit_object_is::<{ Phase::RETYPE as u32 }>(this, node, Type::number(), lowering);
            }
            IrOpcodeValue::ObjectIsReceiver => {
                Self::visit_object_is::<{ Phase::RETYPE as u32 }>(this, node, Type::receiver(), lowering);
            }
            IrOpcodeValue::ObjectIsSmi => {
                // TODO(turbofan): Optimize based on input representation.
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsString => {
                Self::visit_object_is::<{ Phase::RETYPE as u32 }>(this, node, Type::string(), lowering);
            }
            IrOpcodeValue::ObjectIsSymbol => {
                Self::visit_object_is::<{ Phase::RETYPE as u32 }>(this, node, Type::symbol(), lowering);
            }
            IrOpcodeValue::ObjectIsUndetectable => {
                Self::visit_object_is::<{ Phase::RETYPE as u32 }>(this, node, Type::undetectable(), lowering);
            }
            IrOpcodeValue::ArgumentsLength | IrOpcodeValue::RestLength => {
                Self::set_output_retype(this, node, MachineRepresentation::TaggedSigned, Type::any());
            }
            IrOpcodeValue::NewDoubleElements | IrOpcodeValue::NewSmiOrObjectElements => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::word(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::NewArgumentsElements => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::tagged_signed(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckFloat64Hole => {
                let input_type = Self::type_of(this, Node::input_at(node, 0));
                let mode = CheckFloat64HoleParameters::mode(check_float64_hole_parameters_of(Node::op(node)));
                if matches!(mode, CheckFloat64HoleMode::AllowReturnHole) {
                    // If {mode} is allow-return-hole _and_ the {truncation}
                    // identifies NaN and undefined, we can just pass along
                    // the {truncation} and completely wipe the {node}.
                    if truncation.is_unused() {
                        Self::visit_unused::<{ Phase::RETYPE as u32 }>(this, node, UseInfo::none());
                        return;
                    }
                    if truncation.truncates_oddball_and_bigint_to_number() {
                        Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                            this,
                            node,
                            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            Self::defer_replacement(this, node, Node::input_at(node, 0));
                        }
                        return;
                    }
                }
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::new(
                        MachineRepresentation::Float64,
                        Truncation::any(IdentifyZeros::DistinguishZeros, false),
                        TypeCheckKind::None,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() && Type::is(&raw const input_type, Type::number()) {
                    Self::defer_replacement(this, node, Node::input_at(node, 0));
                }
            }
            IrOpcodeValue::ChangeFloat64HoleToTagged => {
                // If the {truncation} identifies NaN and undefined, we can just pass
                // along the {truncation} and completely wipe the {node}.
                if truncation.is_unused() {
                    Self::visit_unused::<{ Phase::RETYPE as u32 }>(this, node, UseInfo::none());
                    return;
                }
                if truncation.truncates_oddball_and_bigint_to_number() {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                    return;
                }
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::new(
                        MachineRepresentation::Float64,
                        Truncation::any(IdentifyZeros::DistinguishZeros, false),
                        TypeCheckKind::None,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::ChangeFloat64OrUndefinedOrHoleToTagged => {
                // TODO(nicohartmann): Consider using truncation.
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::new(
                        MachineRepresentation::Float64,
                        Truncation::boolean_and_null_and_bigint_to_number(IdentifyZeros::DistinguishZeros),
                        TypeCheckKind::None,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckNotTaggedHole => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckClosure => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::ConvertTaggedHoleToUndefined => {
                if Self::input_is(this, node, Type::number_or_hole())
                    && truncation.is_used_as_word32()
                    && !truncation.check_safe_integer()
                {
                    // Propagate the Word32 truncation.
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else if Self::input_is(this, node, Type::number_or_hole())
                    && truncation.truncates_oddball_and_bigint_to_number()
                {
                    // Propagate the Float64 truncation.
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else if Self::input_is(this, node, Type::number_or_undefined_or_hole())
                    && truncation.truncates_boolean_and_null_and_bigint_to_number()
                {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                } else if Self::input_is(this, node, Type::non_internal()) {
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::defer_replacement(this, node, Node::input_at(node, 0));
                    }
                } else {
                    // TODO(turbofan): Add a (Tagged) truncation that identifies hole
                    // and undefined, i.e. for a[i] === obj cases.
                    Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckEqualsSymbol | IrOpcodeValue::CheckEqualsInternalizedString => {
                Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::MapGuard => {
                // Eliminate map_guard nodes here.
                Self::visit_unused::<{ Phase::RETYPE as u32 }>(this, node, UseInfo::none());
            }
            IrOpcodeValue::CheckMaps => {
                let p = check_maps_parameters_of(Node::op(node));
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(*CheckMapsParameters::feedback(p)),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckHomomorphic => {
                let p = check_homomorphic_parameters_of(Node::op(node));
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(*CheckHomomorphicParameters::feedback(p)),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::TransitionElementsKind => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::TransitionElementsKindOrCheckMap => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::CompareMaps => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::EnsureWritableFastElements => {
                Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::MaybeGrowFastElements => {
                Self::process_input_retype(this, node, 0, UseInfo::any_tagged()); // object
                Self::process_input_retype(this, node, 1, UseInfo::any_tagged()); // elements
                Self::process_input_retype(this, node, 2, UseInfo::truncating_word32()); // index
                Self::process_input_retype(this, node, 3, UseInfo::truncating_word32()); // length
                Self::set_output_retype(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::DateNow => {
                Self::set_output_retype(this, node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::DoubleArrayMax => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::DoubleArrayMin => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::FrameState => {
                Self::visit_frame_state::<{ Phase::RETYPE as u32 }>(this, FrameState::new(node));
            }
            IrOpcodeValue::StateValues => {
                Self::visit_state_values::<{ Phase::RETYPE as u32 }>(this, node);
            }
            IrOpcodeValue::ObjectState => {
                Self::visit_object_state::<{ Phase::RETYPE as u32 }>(this, node);
            }
            IrOpcodeValue::ObjectId => {
                Self::set_output_retype(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::TypeGuard => {
                if truncation.is_unused() {
                    Self::visit_unused::<{ Phase::RETYPE as u32 }>(this, node, UseInfo::none());
                    return;
                }
                // We just get rid of the sigma here, choosing the best representation
                // for the sigma's type.
                let type_ = Self::type_of(this, node);
                let representation = Self::get_output_info_for_phi(this, type_, truncation);
                // Here we pretend that the input has the sigma's type for the
                // conversion.
                let use_ = UseInfo::new(representation, truncation, TypeCheckKind::None, FeedbackSource::new());
                if !Self::propagate::<{ Phase::RETYPE as u32 }>() {
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::convert_input(this, node, 0, use_, type_);
                    }
                }
                Self::set_output_retype(this, node, representation, Type::any());
            }
            IrOpcodeValue::FinishRegion => {
                // Assume the output is tagged pointer.
                Self::set_output_retype(this, node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::Return => {
                Self::visit_return::<{ Phase::RETYPE as u32 }>(this, node);
                // Assume the output is tagged.
                Self::set_output_retype(this, node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::FindOrderedHashMapEntry => {
                let key_type = Self::type_of(this, Node::input_at(node, 1));
                if Type::is(&raw const key_type, Type::signed32_or_minus_zero()) {
                    Self::visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        UseInfo::truncating_word32(),
                        MachineType::PointerRepresentation(),
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::find_ordered_hash_map_entry_for_int32_key(
                                SimplifiedLowering::simplified(lowering),
                            ),
                        );
                    }
                } else {
                    Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                        this,
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedSigned,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::FindOrderedHashSetEntry => {
                Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedSigned,
                    Type::any(),
                );
            }
            IrOpcodeValue::WeakCollectionGet => {
                Self::visit_binop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::FastApiCall => {
                Self::visit_fast_api_call::<{ Phase::RETYPE as u32 }>(this, node, lowering);
            }
            // Operators with all inputs tagged and no or tagged output have uniform
            // handling.
            IrOpcodeValue::End
            | IrOpcodeValue::IfSuccess
            | IrOpcodeValue::IfException
            | IrOpcodeValue::IfTrue
            | IrOpcodeValue::IfFalse
            | IrOpcodeValue::IfValue
            | IrOpcodeValue::IfDefault
            | IrOpcodeValue::Deoptimize
            | IrOpcodeValue::EffectPhi
            | IrOpcodeValue::Terminate
            | IrOpcodeValue::Checkpoint
            | IrOpcodeValue::Loop
            | IrOpcodeValue::Merge
            | IrOpcodeValue::Throw
            | IrOpcodeValue::BeginRegion
            | IrOpcodeValue::Projection
            | IrOpcodeValue::OsrValue
            | IrOpcodeValue::ArgumentsElementsState
            | IrOpcodeValue::ArgumentsLengthState
            | IrOpcodeValue::Unreachable
            | IrOpcodeValue::RuntimeAbort
            | IrOpcodeValue::JSEqual
            | IrOpcodeValue::JSStrictEqual
            | IrOpcodeValue::JSLessThan
            | IrOpcodeValue::JSGreaterThan
            | IrOpcodeValue::JSLessThanOrEqual
            | IrOpcodeValue::JSGreaterThanOrEqual
            | IrOpcodeValue::JSBitwiseOr
            | IrOpcodeValue::JSBitwiseXor
            | IrOpcodeValue::JSBitwiseAnd
            | IrOpcodeValue::JSShiftLeft
            | IrOpcodeValue::JSShiftRight
            | IrOpcodeValue::JSShiftRightLogical
            | IrOpcodeValue::JSAdd
            | IrOpcodeValue::JSSubtract
            | IrOpcodeValue::JSMultiply
            | IrOpcodeValue::JSDivide
            | IrOpcodeValue::JSModulus
            | IrOpcodeValue::JSExponentiate
            | IrOpcodeValue::JSHasInPrototypeChain
            | IrOpcodeValue::JSInstanceOf
            | IrOpcodeValue::JSOrdinaryHasInstance
            | IrOpcodeValue::JSCloneObject
            | IrOpcodeValue::JSCreate
            | IrOpcodeValue::JSCreateArguments
            | IrOpcodeValue::JSCreateArray
            | IrOpcodeValue::JSCreateArrayFromIterable
            | IrOpcodeValue::JSCreateArrayIterator
            | IrOpcodeValue::JSCreateAsyncFunctionObject
            | IrOpcodeValue::JSCreateBoundFunction
            | IrOpcodeValue::JSCreateClosure
            | IrOpcodeValue::JSCreateCollectionIterator
            | IrOpcodeValue::JSCreateEmptyLiteralArray
            | IrOpcodeValue::JSCreateEmptyLiteralObject
            | IrOpcodeValue::JSCreateGeneratorObject
            | IrOpcodeValue::JSCreateIterResultObject
            | IrOpcodeValue::JSCreateKeyValueArray
            | IrOpcodeValue::JSCreateLiteralArray
            | IrOpcodeValue::JSCreateLiteralObject
            | IrOpcodeValue::JSCreateLiteralRegExp
            | IrOpcodeValue::JSCreateObject
            | IrOpcodeValue::JSCreateStringWrapper
            | IrOpcodeValue::JSCreatePromise
            | IrOpcodeValue::JSCreateStringIterator
            | IrOpcodeValue::JSCreateTypedArray
            | IrOpcodeValue::JSGetTemplateObject
            | IrOpcodeValue::JSLoadProperty
            | IrOpcodeValue::JSLoadNamed
            | IrOpcodeValue::JSLoadNamedFromSuper
            | IrOpcodeValue::JSLoadGlobal
            | IrOpcodeValue::JSSetKeyedProperty
            | IrOpcodeValue::JSDefineKeyedOwnProperty
            | IrOpcodeValue::JSSetNamedProperty
            | IrOpcodeValue::JSSetPrototypeProperties
            | IrOpcodeValue::JSDefineNamedOwnProperty
            | IrOpcodeValue::JSStoreGlobal
            | IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral
            | IrOpcodeValue::JSStoreInArrayLiteral
            | IrOpcodeValue::JSDeleteProperty
            | IrOpcodeValue::JSHasProperty
            | IrOpcodeValue::JSGetSuperConstructor
            | IrOpcodeValue::JSFindNonDefaultConstructorOrConstruct
            | IrOpcodeValue::JSHasContextExtension
            | IrOpcodeValue::JSLoadContextNoCell
            | IrOpcodeValue::JSLoadContext
            | IrOpcodeValue::JSStoreContextNoCell
            | IrOpcodeValue::JSStoreContext
            | IrOpcodeValue::JSCreateFunctionContext
            | IrOpcodeValue::JSCreateCatchContext
            | IrOpcodeValue::JSCreateWithContext
            | IrOpcodeValue::JSCreateBlockContext
            | IrOpcodeValue::JSCall
            | IrOpcodeValue::JSCallForwardVarargs
            | IrOpcodeValue::JSCallWithArrayLike
            | IrOpcodeValue::JSCallWithSpread
            | IrOpcodeValue::JSWasmCall
            | IrOpcodeValue::JSConstructForwardVarargs
            | IrOpcodeValue::JSConstructForwardAllArgs
            | IrOpcodeValue::JSConstruct
            | IrOpcodeValue::JSConstructWithArrayLike
            | IrOpcodeValue::JSConstructWithSpread
            | IrOpcodeValue::JSAsyncFunctionAwait
            | IrOpcodeValue::JSAsyncFunctionEnter
            | IrOpcodeValue::JSAsyncFunctionReject
            | IrOpcodeValue::JSAsyncFunctionResolve
            | IrOpcodeValue::JSCallRuntime
            | IrOpcodeValue::JSDetachContextCell
            | IrOpcodeValue::JSForInEnumerate
            | IrOpcodeValue::JSForInNext
            | IrOpcodeValue::JSForInPrepare
            | IrOpcodeValue::JSGetIterator
            | IrOpcodeValue::JSForOfNext
            | IrOpcodeValue::JSLoadMessage
            | IrOpcodeValue::JSStoreMessage
            | IrOpcodeValue::JSLoadModule
            | IrOpcodeValue::JSStoreModule
            | IrOpcodeValue::JSGetImportMeta
            | IrOpcodeValue::JSGeneratorStore
            | IrOpcodeValue::JSGeneratorRestoreContinuation
            | IrOpcodeValue::JSGeneratorRestoreContextNoCell
            | IrOpcodeValue::JSGeneratorRestoreRegister
            | IrOpcodeValue::JSGeneratorRestoreInputOrDebugPos
            | IrOpcodeValue::JSFulfillPromise
            | IrOpcodeValue::JSPerformPromiseThen
            | IrOpcodeValue::JSPromiseResolve
            | IrOpcodeValue::JSRejectPromise
            | IrOpcodeValue::JSResolvePromise
            | IrOpcodeValue::JSStackCheck
            | IrOpcodeValue::JSObjectIsArray
            | IrOpcodeValue::JSRegExpTest
            | IrOpcodeValue::JSDebugger
            | IrOpcodeValue::JSBitwiseNot
            | IrOpcodeValue::JSDecrement
            | IrOpcodeValue::JSIncrement
            | IrOpcodeValue::JSNegate
            | IrOpcodeValue::JSToLength
            | IrOpcodeValue::JSToName
            | IrOpcodeValue::JSToObject
            | IrOpcodeValue::JSToString
            | IrOpcodeValue::JSParseInt => {
                if matches!(Node::opcode(node), IrOpcodeValue::JSWasmCall) {
                    Self::visit_js_wasm_call::<{ Phase::RETYPE as u32 }>(this, node, lowering);
                    return;
                }
                // Assume the output is tagged.
                Self::set_output_retype(this, node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::DeadValue => {
                Self::process_input_retype(this, node, 0, UseInfo::any());
                Self::set_output_retype(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::MemoryBarrier => {
                Self::set_output_retype(this, node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::MajorGCForCompilerTesting => {
                Self::set_output_retype(this, node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::StaticAssert => {
                // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::bool(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::AssertType => {
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::VerifyType => {
                let input_type_2 = Self::type_of(this, Node::input_at(node, 0));
                Self::visit_unop::<{ Phase::RETYPE as u32 }>(
                    this,
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    input_type_2,
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    if Type::can_be_asserted(&raw const input_type_2) {
                        Self::change_op(
                            this,
                            node,
                            SimplifiedOperatorBuilder::assert_type(Self::simplified(this), input_type_2),
                        );
                    } else {
                        if !V8_FLAGS.fuzzing.to_value() {
                            fatal!(c"%%VerifyType: unsupported type");
                        }
                        Self::disconnect_from_effect_and_control(this, node);
                    }
                }
            }
            IrOpcodeValue::CheckTurboshaftTypeOf => {
                let info = Self::get_info(this, Node::input_at(node, 0));
                let input_rep = RepresentationSelectorNodeInfo::representation(info);
                Self::process_input_retype(
                    this,
                    node,
                    0,
                    UseInfo::new(input_rep, Truncation::none(), TypeCheckKind::None, FeedbackSource::new()),
                );
                Self::process_input_retype(this, node, 1, UseInfo::any());
                Self::set_output_retype(this, node, input_rep, Type::any());
            }
            IrOpcodeValue::DebugBreak => {}
            // Nodes from machine graphs.
            IrOpcodeValue::EnterMachineGraph => {
                // DCHECK_EQ(1, node->op()->value_input_count());
                let use_info = *op_parameter::<UseInfo, OpEqualTo<UseInfo>, OpHash<UseInfo>>(Node::op(node));
                Self::process_input_retype(this, node, 0, use_info);
                Self::set_output_retype(this, node, UseInfo::representation(&raw const use_info), Type::any());
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::defer_replacement(
                        this,
                        node,
                        Self::insert_type_override_for_verifier(this, &Type::machine(), Node::input_at(node, 0)),
                    );
                }
            }
            IrOpcodeValue::ExitMachineGraph => {
                // DCHECK_EQ(1, node->op()->value_input_count());
                Self::process_input_retype(this, node, 0, UseInfo::any());
                let p = exit_machine_graph_parameters_of(Node::op(node));
                Self::set_output_retype(
                    this,
                    node,
                    (*p).output_representation(),
                    *ExitMachineGraphParameters::output_type(p),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    Self::defer_replacement(
                        this,
                        node,
                        Self::insert_type_override_for_verifier(
                            this,
                            ExitMachineGraphParameters::output_type(p),
                            Node::input_at(node, 0),
                        ),
                    );
                }
            }
            IrOpcodeValue::Int32Add
            | IrOpcodeValue::Int32LessThanOrEqual
            | IrOpcodeValue::Int32Sub
            | IrOpcodeValue::Uint32LessThan
            | IrOpcodeValue::Uint32LessThanOrEqual
            | IrOpcodeValue::Uint64LessThan
            | IrOpcodeValue::Uint64LessThanOrEqual
            | IrOpcodeValue::Uint32Div
            | IrOpcodeValue::Word32And
            | IrOpcodeValue::Word32Equal
            | IrOpcodeValue::Word32Or
            | IrOpcodeValue::Word32Shl
            | IrOpcodeValue::Word32Shr => {
                let mut i: i32 = 0;
                while i < Node::input_count(node) {
                    Self::process_input_retype(this, node, i, UseInfo::any());
                    i += 1;
                }
                Self::set_output_retype(this, node, MachineRepresentation::Word32, Type::any());
            }
            IrOpcodeValue::Int64Add
            | IrOpcodeValue::Int64Sub
            | IrOpcodeValue::Uint64Div
            | IrOpcodeValue::Word64And
            | IrOpcodeValue::Word64Shl
            | IrOpcodeValue::Word64Shr
            | IrOpcodeValue::ChangeUint32ToUint64 => {
                let mut i: i32 = 0;
                while i < Node::input_count(node) {
                    Self::process_input_retype(this, node, i, UseInfo::any());
                    i += 1;
                }
                Self::set_output_retype(this, node, MachineRepresentation::Word64, Type::any());
            }
            IrOpcodeValue::Load => {
                let mut i: i32 = 0;
                while i < Node::input_count(node) {
                    Self::process_input_retype(this, node, i, UseInfo::any());
                    i += 1;
                }
                Self::set_output_retype(
                    this,
                    node,
                    load_representation_of(Node::op(node)).representation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::GetContinuationPreservedEmbedderData => {
                Self::set_output_retype(this, node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::SetContinuationPreservedEmbedderData => {
                Self::process_input_retype(this, node, 0, UseInfo::any_tagged());
                Self::set_output_retype(this, node, MachineRepresentation::None, Type::any());
            }
            _ => {
                v8_fatal(
                    c"Representation inference: unsupported opcode %i (%s), node #%i\n.".as_ptr(),
                    rt::va!(Node::opcode(node) as i32, Operator::mnemonic(Node::op(node)), Node::id(node)),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn disconnect_from_effect_and_control(this: *mut Self, node: *mut Node) {
        if Operator::effect_input_count(Node::op(node)) == 1 {
            let control: *mut Node = if Operator::control_input_count(Node::op(node)) == 1 {
                NodeProperties::get_control_input(node, 0)
            } else {
                ptr::null_mut()
            };
            let effect = NodeProperties::get_effect_input(node, 0);
            replace_effect_control_uses(node, effect, control);
            // DCHECK_EQ(0, node->op()->effect_input_count());
            // DCHECK_EQ(0, node->op()->control_output_count());
            // DCHECK_EQ(0, node->op()->effect_output_count());
        }
    }

    #[inline]
    pub unsafe fn defer_replacement(this: *mut Self, node: *mut Node, replacement: *mut Node) {
        if FlagValues::TRACE_REPRESENTATION.to_value() {
            printf(
                c"defer replacement #%d:%s with #%d:%s\n".as_ptr(),
                rt::va!(
                    Node::id(node),
                    Operator::mnemonic(Node::op(node)),
                    Node::id(replacement),
                    Operator::mnemonic(Node::op(replacement))
                ),
            );
        }
        Self::disconnect_from_effect_and_control(this, node);
        Node::null_all_inputs(node); // Node is now dead.
        NodeVector::push_back_copy(&raw mut (*this).replacements, &raw const node);
        NodeVector::push_back_copy(&raw mut (*this).replacements, &raw const replacement);
        Self::notify_node_replaced(this, node, replacement);
    }

    #[inline]
    pub unsafe fn insert_type_override_for_verifier(
        this: *mut Self,
        type_: *const Type,
        mut node: *mut Node,
    ) -> *mut Node {
        if Self::verification_enabled(this) {
            rt::dcheck!(!(*type_).is_invalid());
            node = TFGraph::new_node_with_node(
                Self::graph(this),
                CommonOperatorBuilder::sl_verifier_hint(
                    Self::common(this),
                    ptr::null(),
                    &optional::from_value_2(*type_),
                ),
                node,
            );
            SimplifiedLoweringVerifier::record_hint((*this).verifier, node);
        }
        node
    }

    #[inline]
    pub unsafe fn insert_unconditional_deopt(
        this: *mut Self,
        node: *mut Node,
        reason: DeoptimizeReason,
        feedback: *const FeedbackSource,
    ) -> *mut Node {
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        effect = TFGraph::new_node_with_3_nodes(
            MachineGraph::graph((*this).jsgraph as *const MachineGraph),
            SimplifiedOperatorBuilder::check_if(Self::simplified(this), reason, feedback),
            MachineGraph::int32_constant((*this).jsgraph as *mut MachineGraph, 0),
            effect,
            control,
        );
        effect = TFGraph::new_node_with_2_nodes(
            MachineGraph::graph((*this).jsgraph as *const MachineGraph),
            CommonOperatorBuilder::unreachable(MachineGraph::common((*this).jsgraph as *const MachineGraph)),
            effect,
            control,
        );
        let unreachable = effect;
        NodeProperties::replace_effect_input(node, effect, 0);
        unreachable
    }

    #[inline]
    pub unsafe fn insert_semantics_hint_for_verifier(
        this: *mut Self,
        semantics: *const Operator,
        mut node: *mut Node,
    ) -> *mut Node {
        if Self::verification_enabled(this) {
            node = TFGraph::new_node_with_node(
                Self::graph(this),
                CommonOperatorBuilder::sl_verifier_hint(Self::common(this), semantics, &optional::<Type>::new()),
                node,
            );
            SimplifiedLoweringVerifier::record_hint((*this).verifier, node);
        }
        node
    }

    #[inline]
    pub unsafe fn change_op(this: *mut Self, node: *mut Node, new_op: *const Operator) {
        NodeProperties::change_op(node, new_op);
        if !(*this).observe_node_manager.is_null() {
            ObserveNodeManager::on_node_changed(
                (*this).observe_node_manager,
                *SIMPLIFIED_LOWERING_REDUCER_NAME.p(),
                node,
                node,
            );
        }
    }

    #[inline]
    pub unsafe fn notify_node_replaced(this: *mut Self, node: *mut Node, replacement: *mut Node) {
        if !(*this).observe_node_manager.is_null() {
            ObserveNodeManager::on_node_changed(
                (*this).observe_node_manager,
                *SIMPLIFIED_LOWERING_REDUCER_NAME.p(),
                node,
                replacement,
            );
        }
    }

    #[inline]
    pub unsafe fn true_type(this: *const Self) -> Type { (*this).singleton_true }

    #[inline]
    pub unsafe fn false_type(this: *const Self) -> Type { (*this).singleton_false }

    #[inline]
    // DCHECK(node->id() < count);
    pub unsafe fn get_info(this: *mut Self, node: *mut Node) -> *mut RepresentationSelectorNodeInfo {
        ZoneVector::index_mut(&raw mut (*this).info, Node::id(node) as usize)
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn graph_zone(this: *mut Self) -> *mut Zone {
        MachineGraph::zone((*this).jsgraph as *const MachineGraph)
    }

    #[inline]
    pub unsafe fn linkage(this: *mut Self) -> *mut Linkage { (*this).linkage }
}

impl rt::Destroy for RepresentationSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut RepresentationSelector) { RepresentationSelector::destroy(this) }
}

rt::forward!(RepresentationSelectorNodeInfo as New: new() -> Self = Self::new);
rt::forward!(RepresentationSelector as ProcessRemainingInputs<{ Phase::LOWER as u32 }>: process_remaining_inputs(this: *mut Self, node: *mut Node, index: i32) = Self::process_remaining_inputs);
rt::forward!(RepresentationSelector as ProcessRemainingInputs<{ Phase::RETYPE as u32 }>: process_remaining_inputs(this: *mut Self, node: *mut Node, index: i32) = Self::process_remaining_inputs);

pub trait ProcessInput<const T: u32>: Sized {
    unsafe fn process_input(this: *mut RepresentationSelector, node: *mut Node, index: i32, use_: UseInfo);
}

rt::forward!(RepresentationSelector as VisitUnused<{ Phase::LOWER as u32 }>: visit_unused(this: *mut Self, node: *mut Node, use_: UseInfo) = Self::visit_unused::<{ Phase::LOWER as u32 }>);
rt::forward!(RepresentationSelector as VisitUnused<{ Phase::RETYPE as u32 }>: visit_unused(this: *mut Self, node: *mut Node, use_: UseInfo) = Self::visit_unused::<{ Phase::RETYPE as u32 }>);
rt::forward!(RepresentationSelector as VisitUnused<{ Phase::PROPAGATE as u32 }>: visit_unused(this: *mut Self, node: *mut Node, use_: UseInfo) = Self::visit_unused_propagate);

pub trait VisitUnused<const T: u32>: Sized {
    unsafe fn visit_unused(this: *mut RepresentationSelector, node: *mut Node, use_: UseInfo);
}

pub trait VisitUnop<const T: u32>: Sized {
    unsafe fn visit_unop(
        this: *mut RepresentationSelector,
        node: *mut Node,
        input_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    );
}

pub trait SetOutput<const T: u32>: Sized {
    unsafe fn set_output(
        this: *mut RepresentationSelector,
        node: *mut Node,
        representation: MachineRepresentation,
        restriction_type: Type,
    );
}

rt::forward!(RepresentationSelector as VisitBinop<{ Phase::LOWER as u32 }>: visit_binop(this: *mut Self, node: *mut Node, left_use: UseInfo, right_use: UseInfo, output: MachineRepresentation, restriction_type: Type) = Self::visit_binop_use_info::<{ Phase::LOWER as u32 }>);
rt::forward!(RepresentationSelector as VisitBinop<{ Phase::RETYPE as u32 }>: visit_binop(this: *mut Self, node: *mut Node, left_use: UseInfo, right_use: UseInfo, output: MachineRepresentation, restriction_type: Type) = Self::visit_binop_use_info::<{ Phase::RETYPE as u32 }>);
rt::forward!(RepresentationSelector as VisitBinop<{ Phase::PROPAGATE as u32 }>: visit_binop(this: *mut Self, node: *mut Node, left_use: UseInfo, right_use: UseInfo, output: MachineRepresentation, restriction_type: Type) = Self::visit_binop_use_info_propagate);

pub trait VisitBinop<const T: u32>: Sized {
    unsafe fn visit_binop(
        this: *mut RepresentationSelector,
        node: *mut Node,
        left_use: UseInfo,
        right_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    );
}

rt::forward!(RepresentationSelector as VisitUnop<{ Phase::LOWER as u32 }>: visit_unop(this: *mut Self, node: *mut Node, input_use: UseInfo, output: MachineRepresentation, restriction_type: Type) = Self::visit_unop::<{ Phase::LOWER as u32 }>);
rt::forward!(RepresentationSelector as VisitUnop<{ Phase::RETYPE as u32 }>: visit_unop(this: *mut Self, node: *mut Node, input_use: UseInfo, output: MachineRepresentation, restriction_type: Type) = Self::visit_unop::<{ Phase::RETYPE as u32 }>);
rt::forward!(RepresentationSelector as VisitUnop<{ Phase::PROPAGATE as u32 }>: visit_unop(this: *mut Self, node: *mut Node, input_use: UseInfo, output: MachineRepresentation, restriction_type: Type) = Self::visit_unop_propagate);

pub trait ProcessRemainingInputs<const T: u32>: Sized {
    unsafe fn process_remaining_inputs(this: *mut RepresentationSelector, node: *mut Node, index: i32);
}

impl RepresentationSelector {
    // Template specializations

    /// Enqueue {use_node}'s {index} input if the {use_info} contains new information
    /// for that input node.
    pub unsafe fn enqueue_input_with_use_info(this: *mut Self, use_node: *mut Node, index: i32, use_info: UseInfo) {
        let node = Node::input_at(use_node, index);
        let info = Self::get_info(this, node);
        if RepresentationSelectorNodeInfo::unvisited(info) {
            RepresentationSelectorNodeInfo::add_use(info, use_info);
            trace!(
                c"  initial #%i: %s\n".as_ptr(),
                Node::id(node),
                Truncation::description(&RepresentationSelectorNodeInfo::truncation(info))
            );
            return;
        }
        trace!(
            c"   queue #%i?: %s\n".as_ptr(),
            Node::id(node),
            Truncation::description(&RepresentationSelectorNodeInfo::truncation(info))
        );
        if RepresentationSelectorNodeInfo::add_use(info, use_info) {
            // New usage information for the node is available.
            if !RepresentationSelectorNodeInfo::queued(info) {
                rt::dcheck!(RepresentationSelectorNodeInfo::visited(info));
                queue::<*mut Node, NodeDeque>::push_copy(&raw mut (*this).revisit_queue.base, &raw const node);
                RepresentationSelectorNodeInfo::set_queued(info);
                if FlagValues::TRACE_REPRESENTATION.to_value() {
                    printf(
                        c"   added: %s\n".as_ptr(),
                        rt::va!(Truncation::description(&RepresentationSelectorNodeInfo::truncation(info))),
                    );
                }
            } else if FlagValues::TRACE_REPRESENTATION.to_value() {
                printf(
                    c" inqueue: %s\n".as_ptr(),
                    rt::va!(Truncation::description(&RepresentationSelectorNodeInfo::truncation(info))),
                );
            }
        }
    }

    pub unsafe fn set_output(
        this: *mut Self,
        node: *mut Node,
        representation: MachineRepresentation,
        restriction_type: Type,
    ) {
        let info = Self::get_info(this, node);
        RepresentationSelectorNodeInfo::set_restriction_type(info, restriction_type);
    }
}

rt::forward!(RepresentationSelector as SetOutput<{ Phase::PROPAGATE as u32 }>: set_output(this: *mut Self, node: *mut Node, representation: MachineRepresentation, restriction_type: Type) = Self::set_output);

impl RepresentationSelector {
    pub unsafe fn set_output_retype(
        this: *mut Self,
        node: *mut Node,
        representation: MachineRepresentation,
        restriction_type: Type,
    ) {
        let info = Self::get_info(this, node);
        NodeProperties::get_type_or_any(node);
        // DCHECK(Type::intersect(restriction_type, node_static_type, zone) .Is(info->restriction_type()));
        RepresentationSelectorNodeInfo::set_output(info, representation);
    }
}

rt::forward!(RepresentationSelector as SetOutput<{ Phase::RETYPE as u32 }>: set_output(this: *mut Self, node: *mut Node, representation: MachineRepresentation, restriction_type: Type) = Self::set_output_retype);

impl RepresentationSelector {
    pub unsafe fn set_output_lower(
        this: *mut Self,
        node: *mut Node,
        representation: MachineRepresentation,
        restriction_type: Type,
    ) {
        NodeProperties::get_type_or_any(node);
        // DCHECK_EQ(info->representation(), representation);
        // DCHECK(Type::intersect(restriction_type, node_static_type, zone) .Is(info->restriction_type()));
    }
}

rt::forward!(RepresentationSelector as SetOutput<{ Phase::LOWER as u32 }>: set_output(this: *mut Self, node: *mut Node, representation: MachineRepresentation, restriction_type: Type) = Self::set_output_lower);

impl RepresentationSelector {
    pub unsafe fn process_input(this: *mut Self, node: *mut Node, index: i32, use_: UseInfo) {
        rt::dcheck!(
            !!matches!(UseInfo::type_check(&raw const use_), TypeCheckKind::None)
                || (!Operator::has_property(Node::op(node), OperatorProperty::NoDeopt)
                    && Operator::effect_input_count(Node::op(node)) > 0)
        );
        Self::enqueue_input_with_use_info(this, node, index, use_);
    }
}

rt::forward!(RepresentationSelector as ProcessInput<{ Phase::PROPAGATE as u32 }>: process_input(this: *mut Self, node: *mut Node, index: i32, use_: UseInfo) = Self::process_input);

impl RepresentationSelector {
    // DCHECK_IMPLIES(use.type_check() != TypeCheckKind::kNone, !node->op()->has_property(Operator::NoDeopt) &&
    //     node->op()->effect_input_count() > 0);
    pub unsafe fn process_input_retype(this: *mut Self, node: *mut Node, index: i32, use_: UseInfo) {}
}

rt::forward!(RepresentationSelector as ProcessInput<{ Phase::RETYPE as u32 }>: process_input(this: *mut Self, node: *mut Node, index: i32, use_: UseInfo) = Self::process_input_retype);

impl RepresentationSelector {
    pub unsafe fn process_input_lower(this: *mut Self, node: *mut Node, index: i32, use_: UseInfo) {
        rt::dcheck!(
            !!matches!(UseInfo::type_check(&raw const use_), TypeCheckKind::None)
                || (!Operator::has_property(Node::op(node), OperatorProperty::NoDeopt)
                    && Operator::effect_input_count(Node::op(node)) > 0)
        );
        Self::convert_input(this, node, index, use_, Type::invalid());
    }
}

rt::forward!(RepresentationSelector as ProcessInput<{ Phase::LOWER as u32 }>: process_input(this: *mut Self, node: *mut Node, index: i32, use_: UseInfo) = Self::process_input_lower);

impl RepresentationSelector {
    pub unsafe fn process_remaining_inputs_propagate(this: *mut Self, node: *mut Node, index: i32) {
        rt::dcheck!(index >= NodeProperties::past_context_index(node));
        // Enqueue other inputs (effects, control).
        let mut i = index.max(NodeProperties::first_effect_index(node));
        while i < Node::input_count(node) {
            Self::enqueue_input_with_use_info(this, node, i, UseInfo::none());
            i += 1;
        }
    }
}

rt::forward!(RepresentationSelector as ProcessRemainingInputs<{ Phase::PROPAGATE as u32 }>: process_remaining_inputs(this: *mut Self, node: *mut Node, index: i32) = Self::process_remaining_inputs_propagate);

impl RepresentationSelector {
    /// The default, most general visitation case. For {node}, process all value,
    /// context, frame state, effect, and control inputs, assuming that value
    /// inputs should have {kRepTagged} representation and can observe all output
    /// values {kTypeAny}.
    pub unsafe fn visit_inputs(this: *mut Self, node: *mut Node) {
        let first_effect_index = NodeProperties::first_effect_index(node);
        // Visit value, context and frame state inputs as tagged.
        for i in 0..first_effect_index {
            Self::process_input(this, node, i, UseInfo::any_tagged());
        }
        // Only enqueue other inputs (effects, control).
        let mut i = first_effect_index;
        while i < Node::input_count(node) {
            Self::enqueue_input_with_use_info(this, node, i, UseInfo::none());
            i += 1;
        }
    }

    pub unsafe fn visit_inputs_lower(this: *mut Self, node: *mut Node) {
        let first_effect_index = NodeProperties::first_effect_index(node);
        // Visit value, context and frame state inputs as tagged.
        for i in 0..first_effect_index {
            Self::process_input_lower(this, node, i, UseInfo::any_tagged());
        }
    }

    pub unsafe fn insert_unreachable_if_necessary(this: *mut Self, node: *mut Node) {
        let control: *mut Node = if Operator::control_output_count(Node::op(node)) > 0 {
            NodeProperties::find_successful_control_projection(node)
        } else if Operator::control_input_count(Node::op(node)) > 0 {
            NodeProperties::get_control_input(node, 0)
        } else {
            // Without a control edge, we cannot insert an unreachable node.
            return;
        };
        // If the node is effectful and it produces an impossible value, then we
        // insert Unreachable node after it.
        if Operator::value_output_count(Node::op(node)) > 0
            && Operator::effect_output_count(Node::op(node)) > 0
            && !matches!(Node::opcode(node), IrOpcodeValue::Unreachable)
            && Self::type_of(this, node).is_none()
        {
            let unreachable = TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                CommonOperatorBuilder::unreachable(Self::common(this)),
                node,
                control,
            );
            // Insert unreachable node and replace all the effect uses of the {node}
            // with the new unreachable node.
            let range = Node::use_edges(node);
            let mut begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                'next: {
                    let mut edge = begin.deref();
                    if !NodeProperties::is_effect_edge(edge) {
                        break 'next;
                    }
                    // Make sure to not overwrite the unreachable node's input. That would
                    // create a cycle.
                    if edge.from() == unreachable {
                        break 'next;
                    }
                    // Avoid messing up the exceptional path.
                    if matches!(Node::opcode(edge.from()), IrOpcodeValue::IfException) {
                        rt::dcheck!(!Operator::has_property(Node::op(node), OperatorProperty::NoThrow));
                        rt::dcheck!(NodeProperties::get_control_input(edge.from(), 0) == node);
                        break 'next;
                    }
                    Edge::update_to(&raw mut edge, unreachable);
                }
                UseEdgesIterator::inc(&raw mut begin);
            }
        }
    }
}

impl SimplifiedLowering {
    pub unsafe fn construct(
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
        (*this).jsgraph = jsgraph;
        (*this).broker = broker;
        (*this).zone = zone;
        (*this).type_cache = TypeCache::get();
        (*this).to_number_code = SetOncePointer::<Node, *mut Node>::new();
        (*this).to_number_convert_big_int_code = SetOncePointer::<Node, *mut Node>::new();
        (*this).to_numeric_code = SetOncePointer::<Node, *mut Node>::new();
        (*this).to_number_operator = <SetOncePointer<Operator>>::new();
        (*this).to_number_convert_big_int_operator = <SetOncePointer<Operator>>::new();
        (*this).to_numeric_operator = <SetOncePointer<Operator>>::new();
        (*this).source_positions = source_positions;
        (*this).node_origins = node_origins;
        (*this).tick_counter = tick_counter;
        (*this).linkage = linkage;
        (*this).info = info;
        (*this).observe_node_manager = observe_node_manager;
    }

    pub unsafe fn lower_all_nodes(this: *mut Self) {
        let mut verifier: *mut SimplifiedLoweringVerifier = ptr::null_mut();
        if V8_FLAGS.verify_simplified_lowering.to_value() {
            verifier = Zone::make_simplified_lowering_verifier((*this).zone, (*this).zone, Self::graph(this));
        }
        rt::local!(changer = RepresentationChanger::construct(Self::jsgraph(this), (*this).broker, verifier));
        rt::object!(
            selector = RepresentationSelector::construct(
                Self::jsgraph(this),
                (*this).broker,
                (*this).zone,
                changer,
                (*this).source_positions,
                (*this).node_origins,
                (*this).tick_counter,
                (*this).linkage,
                (*this).observe_node_manager,
                verifier
            )
        );
        RepresentationSelector::run(selector, this);
    }

    pub unsafe fn do_js_to_number_or_numeric_truncates_to_float64(
        this: *mut Self,
        node: *mut Node,
        selector: *mut RepresentationSelector,
    ) {
        rt::dcheck!(
            matches!(Node::opcode(node), IrOpcodeValue::JSToNumber)
                || matches!(Node::opcode(node), IrOpcodeValue::JSToNumberConvertBigInt)
                || matches!(Node::opcode(node), IrOpcodeValue::JSToNumeric)
        );
        let mut value = Node::input_at(node, 0);
        let context = Node::input_at(node, 1);
        let frame_state = Node::input_at(node, 2);
        let mut effect = Node::input_at(node, 3);
        let mut control = Node::input_at(node, 4);
        let check0 = TFGraph::new_node_with_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_smi(Self::simplified(this)),
            value,
        );
        let branch0 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Machine),
            check0,
            control,
        );
        let if_true0 =
            TFGraph::new_node_with_node(Self::graph(this), CommonOperatorBuilder::if_true(Self::common(this)), branch0);
        let etrue0 = effect;
        let mut vtrue0 = TFGraph::new_node_with_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::change_tagged_signed_to_int32(Self::simplified(this)),
            value,
        );
        vtrue0 = TFGraph::new_node_with_node(
            Self::graph(this),
            MachineOperatorBuilder::change_int32_to_float64(Self::machine(this)),
            vtrue0,
        );
        let mut if_false0 = TFGraph::new_node_with_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch0,
        );
        let mut efalse0 = effect;
        let op: *const Operator = if matches!(Node::opcode(node), IrOpcodeValue::JSToNumber) {
            if matches!(Node::opcode(node), IrOpcodeValue::JSToNumberConvertBigInt) {
                Self::to_number_convert_bigint_operator(this)
            } else {
                Self::to_number_operator(this)
            }
        } else {
            Self::to_numeric_operator(this)
        };
        let code: *mut Node = if matches!(Node::opcode(node), IrOpcodeValue::JSToNumber) {
            Self::to_number_code(this)
        } else if matches!(Node::opcode(node), IrOpcodeValue::JSToNumberConvertBigInt) {
            Self::to_number_convert_bigint_code(this)
        } else {
            Self::to_numeric_code(this)
        };
        if_false0 = TFGraph::new_node_with_6_nodes(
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
        // Update potential {if_exception} uses of {node} to point to the above
        // stub call node instead.
        let mut on_exception: *mut Node = ptr::null_mut();
        if NodeProperties::is_exceptional_call(node, &raw mut on_exception) {
            NodeProperties::replace_control_input(on_exception, vfalse0, 0);
            NodeProperties::replace_effect_input(on_exception, efalse0, 0);
            if_false0 = TFGraph::new_node_with_node(
                Self::graph(this),
                CommonOperatorBuilder::if_success(Self::common(this)),
                vfalse0,
            );
        }
        let check1 = TFGraph::new_node_with_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_smi(Self::simplified(this)),
            vfalse0,
        );
        let branch1 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Machine),
            check1,
            if_false0,
        );
        let if_true1 =
            TFGraph::new_node_with_node(Self::graph(this), CommonOperatorBuilder::if_true(Self::common(this)), branch1);
        let etrue1 = efalse0;
        let mut vtrue1 = TFGraph::new_node_with_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::change_tagged_signed_to_int32(Self::simplified(this)),
            vfalse0,
        );
        vtrue1 = TFGraph::new_node_with_node(
            Self::graph(this),
            MachineOperatorBuilder::change_int32_to_float64(Self::machine(this)),
            vtrue1,
        );
        let if_false1 = TFGraph::new_node_with_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch1,
        );
        let mut efalse1 = efalse0;
        efalse1 = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_heap_number_value()),
            efalse0,
            efalse1,
            if_false1,
        );
        let vfalse1 = efalse1;
        if_false0 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::merge(Self::common(this), 2),
            if_true1,
            if_false1,
        );
        efalse0 = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            CommonOperatorBuilder::effect_phi(Self::common(this), 2),
            etrue1,
            efalse1,
            if_false0,
        );
        vfalse0 = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Float64, 2),
            vtrue1,
            vfalse1,
            if_false0,
        );
        control = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::merge(Self::common(this), 2),
            if_true0,
            if_false0,
        );
        effect = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            CommonOperatorBuilder::effect_phi(Self::common(this), 2),
            etrue0,
            efalse0,
            control,
        );
        value = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Float64, 2),
            vtrue0,
            vfalse0,
            control,
        );
        // Replace effect and control uses appropriately.
        let range = Node::use_edges(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let mut edge = begin.deref();
            if NodeProperties::is_control_edge(edge) {
                if matches!(Node::opcode(edge.from()), IrOpcodeValue::IfSuccess) {
                    Node::replace_uses(edge.from(), control);
                    Node::kill(edge.from());
                } else {
                    rt::dcheck!(!matches!(Node::opcode(edge.from()), IrOpcodeValue::IfException));
                    Edge::update_to(&raw mut edge, control);
                }
            } else if NodeProperties::is_effect_edge(edge) {
                Edge::update_to(&raw mut edge, effect);
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
        RepresentationSelector::defer_replacement(selector, node, value);
    }

    pub unsafe fn do_js_to_number_or_numeric_truncates_to_word32(
        this: *mut Self,
        node: *mut Node,
        selector: *mut RepresentationSelector,
    ) {
        rt::dcheck!(
            matches!(Node::opcode(node), IrOpcodeValue::JSToNumber)
                || matches!(Node::opcode(node), IrOpcodeValue::JSToNumberConvertBigInt)
                || matches!(Node::opcode(node), IrOpcodeValue::JSToNumeric)
        );
        let mut value = Node::input_at(node, 0);
        let context = Node::input_at(node, 1);
        let frame_state = Node::input_at(node, 2);
        let mut effect = Node::input_at(node, 3);
        let mut control = Node::input_at(node, 4);
        let check0 = TFGraph::new_node_with_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_smi(Self::simplified(this)),
            value,
        );
        let branch0 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Machine),
            check0,
            control,
        );
        let if_true0 =
            TFGraph::new_node_with_node(Self::graph(this), CommonOperatorBuilder::if_true(Self::common(this)), branch0);
        let etrue0 = effect;
        let vtrue0 = TFGraph::new_node_with_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::change_tagged_signed_to_int32(Self::simplified(this)),
            value,
        );
        let mut if_false0 = TFGraph::new_node_with_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch0,
        );
        let mut efalse0 = effect;
        let op: *const Operator = if matches!(Node::opcode(node), IrOpcodeValue::JSToNumber) {
            if matches!(Node::opcode(node), IrOpcodeValue::JSToNumberConvertBigInt) {
                Self::to_number_convert_bigint_operator(this)
            } else {
                Self::to_number_operator(this)
            }
        } else {
            Self::to_numeric_operator(this)
        };
        let code: *mut Node = if matches!(Node::opcode(node), IrOpcodeValue::JSToNumber) {
            Self::to_number_code(this)
        } else if matches!(Node::opcode(node), IrOpcodeValue::JSToNumberConvertBigInt) {
            Self::to_number_convert_bigint_code(this)
        } else {
            Self::to_numeric_code(this)
        };
        if_false0 = TFGraph::new_node_with_6_nodes(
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
        // Update potential {if_exception} uses of {node} to point to the above
        // stub call node instead.
        let mut on_exception: *mut Node = ptr::null_mut();
        if NodeProperties::is_exceptional_call(node, &raw mut on_exception) {
            NodeProperties::replace_control_input(on_exception, vfalse0, 0);
            NodeProperties::replace_effect_input(on_exception, efalse0, 0);
            if_false0 = TFGraph::new_node_with_node(
                Self::graph(this),
                CommonOperatorBuilder::if_success(Self::common(this)),
                vfalse0,
            );
        }
        let check1 = TFGraph::new_node_with_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::object_is_smi(Self::simplified(this)),
            vfalse0,
        );
        let branch1 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Machine),
            check1,
            if_false0,
        );
        let if_true1 =
            TFGraph::new_node_with_node(Self::graph(this), CommonOperatorBuilder::if_true(Self::common(this)), branch1);
        let etrue1 = efalse0;
        let vtrue1 = TFGraph::new_node_with_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::change_tagged_signed_to_int32(Self::simplified(this)),
            vfalse0,
        );
        let if_false1 = TFGraph::new_node_with_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch1,
        );
        let mut efalse1 = efalse0;
        efalse1 = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), &AccessBuilder::for_heap_number_value()),
            efalse0,
            efalse1,
            if_false1,
        );
        let mut vfalse1 = efalse1;
        vfalse1 = TFGraph::new_node_with_node(
            Self::graph(this),
            MachineOperatorBuilder::truncate_float64_to_word32(Self::machine(this)),
            vfalse1,
        );
        if_false0 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::merge(Self::common(this), 2),
            if_true1,
            if_false1,
        );
        efalse0 = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            CommonOperatorBuilder::effect_phi(Self::common(this), 2),
            etrue1,
            efalse1,
            if_false0,
        );
        vfalse0 = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Word32, 2),
            vtrue1,
            vfalse1,
            if_false0,
        );
        control = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::merge(Self::common(this), 2),
            if_true0,
            if_false0,
        );
        effect = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            CommonOperatorBuilder::effect_phi(Self::common(this), 2),
            etrue0,
            efalse0,
            control,
        );
        value = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Word32, 2),
            vtrue0,
            vfalse0,
            control,
        );
        // Replace effect and control uses appropriately.
        let range = Node::use_edges(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let mut edge = begin.deref();
            if NodeProperties::is_control_edge(edge) {
                if matches!(Node::opcode(edge.from()), IrOpcodeValue::IfSuccess) {
                    Node::replace_uses(edge.from(), control);
                    Node::kill(edge.from());
                } else {
                    rt::dcheck!(!matches!(Node::opcode(edge.from()), IrOpcodeValue::IfException));
                    Edge::update_to(&raw mut edge, control);
                }
            } else if NodeProperties::is_effect_edge(edge) {
                Edge::update_to(&raw mut edge, effect);
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
        RepresentationSelector::defer_replacement(selector, node, value);
    }

    pub unsafe fn float64_round(this: *mut Self, node: *mut Node) -> *mut Node {
        let one = MachineGraph::float64_constant(Self::jsgraph(this) as *mut MachineGraph, 1.0);
        let one_half = MachineGraph::float64_constant(Self::jsgraph(this) as *mut MachineGraph, 0.5);
        let input = Node::input_at(node, 0);
        // Round up towards Infinity, and adjust if the difference exceeds 0.5.
        let result = TFGraph::new_node_with_node(
            Self::graph(this),
            MachineOperatorBuilder::float64_round_up(Self::machine(this)).placeholder(),
            Node::input_at(node, 0),
        );
        TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            CommonOperatorBuilder::select(
                Self::common(this),
                MachineRepresentation::Float64,
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                MachineOperatorBuilder::float64_less_than_or_equal(Self::machine(this)),
                TFGraph::new_node_with_2_nodes(
                    Self::graph(this),
                    MachineOperatorBuilder::float64_sub(Self::machine(this)),
                    result,
                    one_half,
                ),
                input,
            ),
            result,
            TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                MachineOperatorBuilder::float64_sub(Self::machine(this)),
                result,
                one,
            ),
        )
    }

    pub unsafe fn float64_sign(this: *mut Self, node: *mut Node) -> *mut Node {
        let minus_one = MachineGraph::float64_constant(Self::jsgraph(this) as *mut MachineGraph, -1.0);
        let zero = MachineGraph::float64_constant(Self::jsgraph(this) as *mut MachineGraph, 0.0);
        let one = MachineGraph::float64_constant(Self::jsgraph(this) as *mut MachineGraph, 1.0);
        let input = Node::input_at(node, 0);
        TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            CommonOperatorBuilder::select(
                Self::common(this),
                MachineRepresentation::Float64,
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                MachineOperatorBuilder::float64_less_than(Self::machine(this)),
                input,
                zero,
            ),
            minus_one,
            TFGraph::new_node_with_3_nodes(
                Self::graph(this),
                CommonOperatorBuilder::select(
                    Self::common(this),
                    MachineRepresentation::Float64,
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                TFGraph::new_node_with_2_nodes(
                    Self::graph(this),
                    MachineOperatorBuilder::float64_less_than(Self::machine(this)),
                    zero,
                    input,
                ),
                one,
                input,
            ),
        )
    }

    pub unsafe fn int32_abs(this: *mut Self, node: *mut Node) -> *mut Node {
        let input = Node::input_at(node, 0);
        // Generate case for absolute integer value.
        //
        //    let sign = input >> 31 in
        //    (input ^ sign) - sign

        let sign = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            MachineOperatorBuilder::word32_sar(Self::machine(this)),
            input,
            MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, 31),
        );
        TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            MachineOperatorBuilder::int32_sub(Self::machine(this)),
            TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                MachineOperatorBuilder::word32_xor(Self::machine(this)),
                input,
                sign,
            ),
            sign,
        )
    }

    pub unsafe fn int32_div(this: *mut Self, node: *mut Node) -> *mut Node {
        rt::local!(m = Int32BinopMatcher::construct(node));
        let zero = MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, 0);
        let minus_one = MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, -1);
        let lhs = (*Int32BinopMatcher::left(m)).base.base.node();
        let rhs = (*Int32BinopMatcher::right(m)).base.base.node();
        if Int32Matcher::is(Int32BinopMatcher::right(m), &-1) {
            return TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                MachineOperatorBuilder::int32_sub(Self::machine(this)),
                zero,
                lhs,
            );
        } else if Int32Matcher::is(Int32BinopMatcher::right(m), &0) {
            return zero;
        } else if MachineOperatorBuilder::int32_div_is_safe(Self::machine(this))
            || (*Int32BinopMatcher::right(m)).base.has_resolved_value_2()
        {
            return TFGraph::new_node_with_3_nodes(
                Self::graph(this),
                MachineOperatorBuilder::int32_div(Self::machine(this)),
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
        let merge_op = CommonOperatorBuilder::merge(Self::common(this), 2);
        let phi_op = CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Word32, 2);
        let check0 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            MachineOperatorBuilder::int32_less_than(Self::machine(this)),
            zero,
            rhs,
        );
        let branch0 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Machine),
            check0,
            TFGraph::start(Self::graph(this)),
        );
        let if_true0 =
            TFGraph::new_node_with_node(Self::graph(this), CommonOperatorBuilder::if_true(Self::common(this)), branch0);
        let true0 = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            MachineOperatorBuilder::int32_div(Self::machine(this)),
            lhs,
            rhs,
            if_true0,
        );
        let mut if_false0 = TFGraph::new_node_with_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch0,
        );
        let check1 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            MachineOperatorBuilder::int32_less_than(Self::machine(this)),
            rhs,
            minus_one,
        );
        let branch1 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Machine),
            check1,
            if_false0,
        );
        let if_true1 =
            TFGraph::new_node_with_node(Self::graph(this), CommonOperatorBuilder::if_true(Self::common(this)), branch1);
        let true1 = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            MachineOperatorBuilder::int32_div(Self::machine(this)),
            lhs,
            rhs,
            if_true1,
        );
        let mut if_false1 = TFGraph::new_node_with_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch1,
        );
        let check2 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            MachineOperatorBuilder::word32_equal(Self::machine(this)),
            rhs,
            zero,
        );
        let branch2 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Machine),
            check2,
            if_false1,
        );
        let if_true2 =
            TFGraph::new_node_with_node(Self::graph(this), CommonOperatorBuilder::if_true(Self::common(this)), branch2);
        let true2 = zero;
        let if_false2 = TFGraph::new_node_with_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch2,
        );
        let false2 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            MachineOperatorBuilder::int32_sub(Self::machine(this)),
            zero,
            lhs,
        );
        if_false1 = TFGraph::new_node_with_2_nodes(Self::graph(this), merge_op, if_true2, if_false2);
        let false1 = TFGraph::new_node_with_3_nodes(Self::graph(this), phi_op, true2, false2, if_false1);
        if_false0 = TFGraph::new_node_with_2_nodes(Self::graph(this), merge_op, if_true1, if_false1);
        let false0 = TFGraph::new_node_with_3_nodes(Self::graph(this), phi_op, true1, false1, if_false0);
        let merge0 = TFGraph::new_node_with_2_nodes(Self::graph(this), merge_op, if_true0, if_false0);
        TFGraph::new_node_with_3_nodes(Self::graph(this), phi_op, true0, false0, merge0)
    }

    pub unsafe fn int32_mod(this: *mut Self, node: *mut Node) -> *mut Node {
        rt::local!(m = Int32BinopMatcher::construct(node));
        let zero = MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, 0);
        let minus_one = MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, -1);
        let lhs = (*Int32BinopMatcher::left(m)).base.base.node();
        let rhs = (*Int32BinopMatcher::right(m)).base.base.node();
        if Int32Matcher::is(Int32BinopMatcher::right(m), &-1) || Int32Matcher::is(Int32BinopMatcher::right(m), &0) {
            return zero;
        } else if (*Int32BinopMatcher::right(m)).base.has_resolved_value_2() {
            return TFGraph::new_node_with_3_nodes(
                Self::graph(this),
                MachineOperatorBuilder::int32_mod(Self::machine(this)),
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
        let merge_op = CommonOperatorBuilder::merge(Self::common(this), 2);
        let phi_op = CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Word32, 2);
        let check0 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            MachineOperatorBuilder::int32_less_than(Self::machine(this)),
            zero,
            rhs,
        );
        let branch0 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Machine),
            check0,
            TFGraph::start(Self::graph(this)),
        );
        let mut if_true0 =
            TFGraph::new_node_with_node(Self::graph(this), CommonOperatorBuilder::if_true(Self::common(this)), branch0);
        let msk = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            MachineOperatorBuilder::int32_add(Self::machine(this)),
            rhs,
            minus_one,
        );
        let check1 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            MachineOperatorBuilder::word32_and(Self::machine(this)),
            rhs,
            msk,
        );
        let branch1 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Machine),
            check1,
            if_true0,
        );
        let if_true1 =
            TFGraph::new_node_with_node(Self::graph(this), CommonOperatorBuilder::if_true(Self::common(this)), branch1);
        let true1 = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            MachineOperatorBuilder::int32_mod(Self::machine(this)),
            lhs,
            rhs,
            if_true1,
        );
        let mut if_false1 = TFGraph::new_node_with_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch1,
        );
        let check2 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            MachineOperatorBuilder::int32_less_than(Self::machine(this)),
            lhs,
            zero,
        );
        let branch2 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::False, BranchSemantics::Machine),
            check2,
            if_false1,
        );
        let if_true2 =
            TFGraph::new_node_with_node(Self::graph(this), CommonOperatorBuilder::if_true(Self::common(this)), branch2);
        let true2 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            MachineOperatorBuilder::int32_sub(Self::machine(this)),
            zero,
            TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                MachineOperatorBuilder::word32_and(Self::machine(this)),
                TFGraph::new_node_with_2_nodes(
                    Self::graph(this),
                    MachineOperatorBuilder::int32_sub(Self::machine(this)),
                    zero,
                    lhs,
                ),
                msk,
            ),
        );
        let if_false2 = TFGraph::new_node_with_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch2,
        );
        let false2 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            MachineOperatorBuilder::word32_and(Self::machine(this)),
            lhs,
            msk,
        );
        if_false1 = TFGraph::new_node_with_2_nodes(Self::graph(this), merge_op, if_true2, if_false2);
        let false1 = TFGraph::new_node_with_3_nodes(Self::graph(this), phi_op, true2, false2, if_false1);
        if_true0 = TFGraph::new_node_with_2_nodes(Self::graph(this), merge_op, if_true1, if_false1);
        let true0 = TFGraph::new_node_with_3_nodes(Self::graph(this), phi_op, true1, false1, if_true0);
        let mut if_false0 = TFGraph::new_node_with_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch0,
        );
        let check1 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            MachineOperatorBuilder::int32_less_than(Self::machine(this)),
            rhs,
            minus_one,
        );
        let branch1 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::True, BranchSemantics::Machine),
            check1,
            if_false0,
        );
        let if_true1 =
            TFGraph::new_node_with_node(Self::graph(this), CommonOperatorBuilder::if_true(Self::common(this)), branch1);
        let true1 = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            MachineOperatorBuilder::int32_mod(Self::machine(this)),
            lhs,
            rhs,
            if_true1,
        );
        let mut if_false1 = TFGraph::new_node_with_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch1,
        );
        let false1 = zero;
        if_false0 = TFGraph::new_node_with_2_nodes(Self::graph(this), merge_op, if_true1, if_false1);
        let false0 = TFGraph::new_node_with_3_nodes(Self::graph(this), phi_op, true1, false1, if_false0);
        let merge0 = TFGraph::new_node_with_2_nodes(Self::graph(this), merge_op, if_true0, if_false0);
        TFGraph::new_node_with_3_nodes(Self::graph(this), phi_op, true0, false0, merge0)
    }

    pub unsafe fn int32_sign(this: *mut Self, node: *mut Node) -> *mut Node {
        let minus_one = MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, -1);
        let zero = MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, 0);
        let one = MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, 1);
        let input = Node::input_at(node, 0);
        TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            CommonOperatorBuilder::select(
                Self::common(this),
                MachineRepresentation::Word32,
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                MachineOperatorBuilder::int32_less_than(Self::machine(this)),
                input,
                zero,
            ),
            minus_one,
            TFGraph::new_node_with_3_nodes(
                Self::graph(this),
                CommonOperatorBuilder::select(
                    Self::common(this),
                    MachineRepresentation::Word32,
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                TFGraph::new_node_with_2_nodes(
                    Self::graph(this),
                    MachineOperatorBuilder::int32_less_than(Self::machine(this)),
                    zero,
                    input,
                ),
                one,
                zero,
            ),
        )
    }

    pub unsafe fn uint32_div(this: *mut Self, node: *mut Node) -> *mut Node {
        rt::local!(m = Uint32BinopMatcher::construct(node));
        let zero = MachineGraph::uint32_constant(Self::jsgraph(this) as *mut MachineGraph, 0);
        let lhs = (*Uint32BinopMatcher::left(m)).base.base.node();
        let rhs = (*Uint32BinopMatcher::right(m)).base.base.node();
        if Uint32Matcher::is(Uint32BinopMatcher::right(m), &0) {
            return zero;
        } else if MachineOperatorBuilder::uint32_div_is_safe(Self::machine(this))
            || (*Uint32BinopMatcher::right(m)).base.has_resolved_value_2()
        {
            return TFGraph::new_node_with_3_nodes(
                Self::graph(this),
                MachineOperatorBuilder::uint32_div(Self::machine(this)),
                lhs,
                rhs,
                TFGraph::start(Self::graph(this)),
            );
        }
        let check = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            MachineOperatorBuilder::word32_equal(Self::machine(this)),
            rhs,
            zero,
        );
        let mut d =
            Diamond::new(Self::graph(this), Self::common(this), check, BranchHint::False, BranchSemantics::Machine);
        let div = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            MachineOperatorBuilder::uint32_div(Self::machine(this)),
            lhs,
            rhs,
            d.if_false,
        );
        Diamond::phi(&raw mut d, MachineRepresentation::Word32, zero, div)
    }

    pub unsafe fn uint32_mod(this: *mut Self, node: *mut Node) -> *mut Node {
        rt::local!(m = Uint32BinopMatcher::construct(node));
        let minus_one = MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, -1);
        let zero = MachineGraph::uint32_constant(Self::jsgraph(this) as *mut MachineGraph, 0);
        let lhs = (*Uint32BinopMatcher::left(m)).base.base.node();
        let rhs = (*Uint32BinopMatcher::right(m)).base.base.node();
        if Uint32Matcher::is(Uint32BinopMatcher::right(m), &0) {
            return zero;
        } else if (*Uint32BinopMatcher::right(m)).base.has_resolved_value_2() {
            return TFGraph::new_node_with_3_nodes(
                Self::graph(this),
                MachineOperatorBuilder::uint32_mod(Self::machine(this)),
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
        let merge_op = CommonOperatorBuilder::merge(Self::common(this), 2);
        let phi_op = CommonOperatorBuilder::phi(Self::common(this), MachineRepresentation::Word32, 2);
        let check0 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            MachineOperatorBuilder::word32_equal(Self::machine(this)),
            rhs,
            zero,
        );
        let branch0 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::False, BranchSemantics::Machine),
            check0,
            TFGraph::start(Self::graph(this)),
        );
        let if_true0 =
            TFGraph::new_node_with_node(Self::graph(this), CommonOperatorBuilder::if_true(Self::common(this)), branch0);
        let true0 = zero;
        let mut if_false0 = TFGraph::new_node_with_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch0,
        );
        let msk = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            MachineOperatorBuilder::int32_add(Self::machine(this)),
            rhs,
            minus_one,
        );
        let check1 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            MachineOperatorBuilder::word32_and(Self::machine(this)),
            rhs,
            msk,
        );
        let branch1 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            CommonOperatorBuilder::branch(Self::common(this), BranchHint::None, BranchSemantics::Machine),
            check1,
            if_false0,
        );
        let if_true1 =
            TFGraph::new_node_with_node(Self::graph(this), CommonOperatorBuilder::if_true(Self::common(this)), branch1);
        let true1 = TFGraph::new_node_with_3_nodes(
            Self::graph(this),
            MachineOperatorBuilder::uint32_mod(Self::machine(this)),
            lhs,
            rhs,
            if_true1,
        );
        let if_false1 = TFGraph::new_node_with_node(
            Self::graph(this),
            CommonOperatorBuilder::if_false(Self::common(this)),
            branch1,
        );
        let false1 = TFGraph::new_node_with_2_nodes(
            Self::graph(this),
            MachineOperatorBuilder::word32_and(Self::machine(this)),
            lhs,
            msk,
        );
        if_false0 = TFGraph::new_node_with_2_nodes(Self::graph(this), merge_op, if_true1, if_false1);
        let false0 = TFGraph::new_node_with_3_nodes(Self::graph(this), phi_op, true1, false1, if_false0);
        let merge0 = TFGraph::new_node_with_2_nodes(Self::graph(this), merge_op, if_true0, if_false0);
        TFGraph::new_node_with_3_nodes(Self::graph(this), phi_op, true0, false0, merge0)
    }

    pub unsafe fn do_max(this: *mut Self, node: *mut Node, op: *const Operator, rep: MachineRepresentation) {
        let lhs = Node::input_at(node, 0);
        let rhs = Node::input_at(node, 1);
        Node::replace_input(node, 0, TFGraph::new_node_with_2_nodes(Self::graph(this), op, lhs, rhs));
        rt::dcheck!(rhs == Node::input_at(node, 1));
        Node::append_input(node, TFGraph::zone(Self::graph(this)), lhs);
        Self::change_op(
            this,
            node,
            CommonOperatorBuilder::select(Self::common(this), rep, BranchHint::None, BranchSemantics::Unspecified),
        );
    }

    pub unsafe fn do_min(this: *mut Self, node: *mut Node, op: *const Operator, rep: MachineRepresentation) {
        let lhs = Node::input_at(node, 0);
        let rhs = Node::input_at(node, 1);
        Node::insert_input(
            node,
            TFGraph::zone(Self::graph(this)),
            0,
            TFGraph::new_node_with_2_nodes(Self::graph(this), op, lhs, rhs),
        );
        rt::dcheck!(lhs == Node::input_at(node, 1));
        rt::dcheck!(rhs == Node::input_at(node, 2));
        Self::change_op(
            this,
            node,
            CommonOperatorBuilder::select(Self::common(this), rep, BranchHint::None, BranchSemantics::Unspecified),
        );
    }

    pub unsafe fn do_integral32_to_bit(this: *mut Self, node: *mut Node) {
        let input = Node::input_at(node, 0);
        let zero = MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, 0);
        let op = MachineOperatorBuilder::word32_equal(Self::machine(this));
        Node::replace_input(node, 0, TFGraph::new_node_with_2_nodes(Self::graph(this), op, input, zero));
        Node::append_input(node, TFGraph::zone(Self::graph(this)), zero);
        Self::change_op(this, node, op);
    }

    pub unsafe fn do_ordered_number_to_bit(this: *mut Self, node: *mut Node) {
        let input = Node::input_at(node, 0);
        Node::replace_input(
            node,
            0,
            TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                MachineOperatorBuilder::float64_equal(Self::machine(this)),
                input,
                MachineGraph::float64_constant(Self::jsgraph(this) as *mut MachineGraph, 0.0),
            ),
        );
        Node::append_input(
            node,
            TFGraph::zone(Self::graph(this)),
            MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, 0),
        );
        Self::change_op(this, node, MachineOperatorBuilder::word32_equal(Self::machine(this)));
    }

    pub unsafe fn do_number_to_bit(this: *mut Self, node: *mut Node) {
        let input = Node::input_at(node, 0);
        Node::replace_input(node, 0, MachineGraph::float64_constant(Self::jsgraph(this) as *mut MachineGraph, 0.0));
        Node::append_input(
            node,
            TFGraph::zone(Self::graph(this)),
            TFGraph::new_node_with_node(
                Self::graph(this),
                MachineOperatorBuilder::float64_abs(Self::machine(this)),
                input,
            ),
        );
        Self::change_op(this, node, MachineOperatorBuilder::float64_less_than(Self::machine(this)));
    }

    pub unsafe fn do_integer_to_uint8_clamped(this: *mut Self, node: *mut Node) {
        let input = Node::input_at(node, 0);
        let min = MachineGraph::float64_constant(Self::jsgraph(this) as *mut MachineGraph, 0.0);
        let max = MachineGraph::float64_constant(Self::jsgraph(this) as *mut MachineGraph, 255.0);
        Node::replace_input(
            node,
            0,
            TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                MachineOperatorBuilder::float64_less_than(Self::machine(this)),
                min,
                input,
            ),
        );
        Node::append_input(
            node,
            TFGraph::zone(Self::graph(this)),
            TFGraph::new_node_with_3_nodes(
                Self::graph(this),
                CommonOperatorBuilder::select(
                    Self::common(this),
                    MachineRepresentation::Float64,
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                TFGraph::new_node_with_2_nodes(
                    Self::graph(this),
                    MachineOperatorBuilder::float64_less_than(Self::machine(this)),
                    input,
                    max,
                ),
                input,
                max,
            ),
        );
        Node::append_input(node, TFGraph::zone(Self::graph(this)), min);
        Self::change_op(
            this,
            node,
            CommonOperatorBuilder::select(
                Self::common(this),
                MachineRepresentation::Float64,
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
        );
    }

    pub unsafe fn do_number_to_uint8_clamped(this: *mut Self, node: *mut Node) {
        let input = Node::input_at(node, 0);
        let min = MachineGraph::float64_constant(Self::jsgraph(this) as *mut MachineGraph, 0.0);
        let max = MachineGraph::float64_constant(Self::jsgraph(this) as *mut MachineGraph, 255.0);
        Node::replace_input(
            node,
            0,
            TFGraph::new_node_with_3_nodes(
                Self::graph(this),
                CommonOperatorBuilder::select(
                    Self::common(this),
                    MachineRepresentation::Float64,
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                TFGraph::new_node_with_2_nodes(
                    Self::graph(this),
                    MachineOperatorBuilder::float64_less_than(Self::machine(this)),
                    min,
                    input,
                ),
                TFGraph::new_node_with_3_nodes(
                    Self::graph(this),
                    CommonOperatorBuilder::select(
                        Self::common(this),
                        MachineRepresentation::Float64,
                        BranchHint::None,
                        BranchSemantics::Unspecified,
                    ),
                    TFGraph::new_node_with_2_nodes(
                        Self::graph(this),
                        MachineOperatorBuilder::float64_less_than(Self::machine(this)),
                        input,
                        max,
                    ),
                    input,
                    max,
                ),
                min,
            ),
        );
        Self::change_op(this, node, MachineOperatorBuilder::float64_round_ties_even(Self::machine(this)).placeholder());
    }

    pub unsafe fn do_signed32_to_uint8_clamped(this: *mut Self, node: *mut Node) {
        let input = Node::input_at(node, 0);
        let min = MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, 0);
        let max = MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, 255);
        Node::replace_input(
            node,
            0,
            TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                MachineOperatorBuilder::int32_less_than_or_equal(Self::machine(this)),
                input,
                max,
            ),
        );
        Node::append_input(
            node,
            TFGraph::zone(Self::graph(this)),
            TFGraph::new_node_with_3_nodes(
                Self::graph(this),
                CommonOperatorBuilder::select(
                    Self::common(this),
                    MachineRepresentation::Word32,
                    BranchHint::None,
                    BranchSemantics::Unspecified,
                ),
                TFGraph::new_node_with_2_nodes(
                    Self::graph(this),
                    MachineOperatorBuilder::int32_less_than(Self::machine(this)),
                    input,
                    min,
                ),
                min,
                input,
            ),
        );
        Node::append_input(node, TFGraph::zone(Self::graph(this)), max);
        Self::change_op(
            this,
            node,
            CommonOperatorBuilder::select(
                Self::common(this),
                MachineRepresentation::Word32,
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
        );
    }

    pub unsafe fn do_unsigned32_to_uint8_clamped(this: *mut Self, node: *mut Node) {
        let input = Node::input_at(node, 0);
        let max = MachineGraph::uint32_constant(Self::jsgraph(this) as *mut MachineGraph, 255);
        Node::replace_input(
            node,
            0,
            TFGraph::new_node_with_2_nodes(
                Self::graph(this),
                MachineOperatorBuilder::uint32_less_than_or_equal(Self::machine(this)),
                input,
                max,
            ),
        );
        Node::append_input(node, TFGraph::zone(Self::graph(this)), input);
        Node::append_input(node, TFGraph::zone(Self::graph(this)), max);
        Self::change_op(
            this,
            node,
            CommonOperatorBuilder::select(
                Self::common(this),
                MachineRepresentation::Word32,
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
        );
    }

    pub unsafe fn to_number_code(this: *mut Self) -> *mut Node {
        if !(*this).to_number_code.is_set() {
            let callable = Builtins::CallableFor(Self::isolate(this), builtin::ToNumber);
            SetOncePointer::set(
                &raw mut (*this).to_number_code,
                JSGraph::heap_constant_no_hole(Self::jsgraph(this), Handle::from_handle(callable.code())),
            );
        }
        (*this).to_number_code.get()
    }

    pub unsafe fn to_number_convert_bigint_code(this: *mut Self) -> *mut Node {
        if !(*this).to_number_convert_big_int_code.is_set() {
            let callable = Builtins::CallableFor(Self::isolate(this), builtin::ToNumberConvertBigInt);
            SetOncePointer::set(
                &raw mut (*this).to_number_convert_big_int_code,
                JSGraph::heap_constant_no_hole(Self::jsgraph(this), Handle::from_handle(callable.code())),
            );
        }
        (*this).to_number_convert_big_int_code.get()
    }

    pub unsafe fn to_numeric_code(this: *mut Self) -> *mut Node {
        if !(*this).to_numeric_code.is_set() {
            let callable = Builtins::CallableFor(Self::isolate(this), builtin::ToNumeric);
            SetOncePointer::set(
                &raw mut (*this).to_numeric_code,
                JSGraph::heap_constant_no_hole(Self::jsgraph(this), Handle::from_handle(callable.code())),
            );
        }
        (*this).to_numeric_code.get()
    }

    pub unsafe fn to_number_operator(this: *mut Self) -> *const Operator {
        if !(*this).to_number_operator.is_set() {
            let callable = Builtins::CallableFor(Self::isolate(this), builtin::ToNumber);
            let flags =
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState);
            let call_descriptor = Linkage::get_stub_call_descriptor(
                TFGraph::zone(Self::graph(this)),
                &callable.descriptor(),
                callable.descriptor().get_stack_parameter_count(),
                flags,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                StubCallMode::CallCodeObject,
            );
            SetOncePointer::set(
                &raw mut (*this).to_number_operator,
                CommonOperatorBuilder::call(Self::common(this), call_descriptor),
            );
        }
        (*this).to_number_operator.get()
    }

    pub unsafe fn to_number_convert_bigint_operator(this: *mut Self) -> *const Operator {
        if !(*this).to_number_convert_big_int_operator.is_set() {
            let callable = Builtins::CallableFor(Self::isolate(this), builtin::ToNumberConvertBigInt);
            let flags =
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState);
            let call_descriptor = Linkage::get_stub_call_descriptor(
                TFGraph::zone(Self::graph(this)),
                &callable.descriptor(),
                callable.descriptor().get_stack_parameter_count(),
                flags,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                StubCallMode::CallCodeObject,
            );
            SetOncePointer::set(
                &raw mut (*this).to_number_convert_big_int_operator,
                CommonOperatorBuilder::call(Self::common(this), call_descriptor),
            );
        }
        (*this).to_number_convert_big_int_operator.get()
    }

    pub unsafe fn to_numeric_operator(this: *mut Self) -> *const Operator {
        if !(*this).to_numeric_operator.is_set() {
            let callable = Builtins::CallableFor(Self::isolate(this), builtin::ToNumeric);
            let flags =
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState);
            let call_descriptor = Linkage::get_stub_call_descriptor(
                TFGraph::zone(Self::graph(this)),
                &callable.descriptor(),
                callable.descriptor().get_stack_parameter_count(),
                flags,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                StubCallMode::CallCodeObject,
            );
            SetOncePointer::set(
                &raw mut (*this).to_numeric_operator,
                CommonOperatorBuilder::call(Self::common(this), call_descriptor),
            );
        }
        (*this).to_numeric_operator.get()
    }

    pub unsafe fn change_op(this: *mut Self, node: *mut Node, new_op: *const Operator) {
        NodeProperties::change_op(node, new_op);
        if !(*this).observe_node_manager.is_null() {
            ObserveNodeManager::on_node_changed(
                (*this).observe_node_manager,
                *SIMPLIFIED_LOWERING_REDUCER_NAME.p(),
                node,
                node,
            );
        }
    }
}
