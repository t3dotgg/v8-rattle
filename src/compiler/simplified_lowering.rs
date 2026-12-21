// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/simplified-lowering.cc, src/compiler/simplified-lowering.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_fast_api_calls::{CTypeInfo, Int64Representation, c_type_info_flags, c_type_info_type};
use crate::include::v8_internal::{is64, smi_values_are32_bits};
use crate::include::v8_maybe::New;
use crate::lib::functional::less;
use crate::lib::ios::ios_base;
use crate::lib::iterator::ne;
use crate::lib::map::eq;
use crate::lib::optional::optional_3;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::unordered_map::{UnorderedMapNodeVector, eq_hash_const_iterator};
use crate::lib::utility::pair;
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
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::common::globals::{
    BranchHint, ConvertReceiverMode, EXTERNAL_BIGINT64_ARRAY, EXTERNAL_BIG_UINT64_ARRAY, EXTERNAL_FLOAT16_ARRAY,
    EXTERNAL_FLOAT32_ARRAY, EXTERNAL_FLOAT64_ARRAY, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY, EXTERNAL_INT8_ARRAY,
    EXTERNAL_UINT16_ARRAY, EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY, EXTERNAL_UINT8_CLAMPED_ARRAY,
    ExternalArrayType, MAX_INT, MIN_INT, SilenceNanMode, StubCallMode,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::common_operator::{
    BranchSemantics, CommonOperatorBuilder, FrameState, SparseInputMask, assert_parameters_of, branch_parameters_of,
    call_descriptor_of, exit_machine_graph_parameters_of, object_id_of, parameter_index_of, phi_representation_of,
    select_parameters_of, sparse_input_mask_of,
};
use crate::src::compiler::compiler_source_position_table::{SourcePositionTable, SourcePositionTableScope};
use crate::src::compiler::diamond::Diamond;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::FrameStateType;
use crate::src::compiler::globals::{BaseTaggedness, CheckForMinusZeroMode};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, UnparkedScopeIfNeeded};
use crate::src::compiler::js_operator::{JSCallOrConstructNode, JSWasmCallNode};
use crate::src::compiler::linkage::{CallDescriptorFlag, Linkage};
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, load_representation_of};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_matchers::{Int32BinopMatcher, NumberMatcher, Uint32BinopMatcher, ValueMatcher};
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
    BigIntOperationHint, CheckFloat64HoleMode, ElementAccess, FastApiCallNode, FieldAccess, NumberOperationHint,
    SimplifiedOperatorBuilder, bigint_operation_hint_of, bigint_operation_parameters_of, check_bounds_flag,
    check_bounds_parameters_of, check_float64_hole_parameters_of, check_homomorphic_parameters_of,
    check_maps_parameters_of, check_parameters_of, double_map_parameter_of, element_access_of, external_array_type_of,
    fast_api_call_parameters_of, fast_map_parameter_of, field_access_of, number_operation_hint_of,
    number_operation_parameters_of, silence_nan_mode_of, speculative_bigint_as_n_parameters_of,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_graph_visualizer::{JSONGraphWriter, TurboJsonFile};
use crate::src::compiler::turbofan_types::{Type, print_type};
use crate::src::compiler::type_cache::TypeCache;
use crate::src::compiler::use_info::{IdentifyZeros, Truncation, TypeCheckKind, UseInfo};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle_2;
use crate::src::numbers::conversions::{double_to_smi_integer, is_smi_double};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::{SetOncePointer, printf};
use crate::src::wasm::canonical_types::get_type_canonicalizer;
use crate::src::wasm::value_type::{CanonicalValueType, ValueKind};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{NodeVector, ZoneMap, ZoneQueue, ZoneStack, ZoneVector};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLowering {
    pub jsgraph: Ptr<JSGraph>,
    pub broker: Ptr<JSHeapBroker>,
    pub zone: Ptr<Zone>,
    pub type_cache: Ptr<TypeCache>,
    pub to_number_code: SetOncePointer<Node>,
    pub to_number_convert_big_int_code: SetOncePointer<Node>,
    pub to_numeric_code: SetOncePointer<Node>,
    pub to_number_operator: SetOncePointer<Operator>,
    pub to_number_convert_big_int_operator: SetOncePointer<Operator>,
    pub to_numeric_operator: SetOncePointer<Operator>,
    /// TODO(danno): SimplifiedLowering shouldn't know anything about the source
    /// positions table, but must for now since there currently is no other way to
    /// pass down source position information to nodes created during
    /// lowering. Once this phase becomes a vanilla reducer, it should get source
    /// position information via the SourcePositionWrapper like all other reducers.
    pub source_positions: Ptr<SourcePositionTable>,
    pub node_origins: Ptr<NodeOriginTable>,
    pub tick_counter: Ptr<TickCounter>,
    pub linkage: Ptr<Linkage>,
    pub info: Ptr<OptimizedCompilationInfo>,
    pub observe_node_manager: Ptr<ObserveNodeManager>,
}

impl SimplifiedLowering {
    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.jsgraph.isolate() }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph().graph() }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.jsgraph().common() }

    #[inline]
    pub unsafe fn machine(&self) -> Ptr<MachineOperatorBuilder> { self.jsgraph().machine() }

    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.jsgraph().simplified() }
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

pub static SIMPLIFIED_LOWERING_REDUCER_NAME: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"SimplifiedLowering".as_ptr()));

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
    feedback: Ptr<FeedbackSource>,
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
    feedback: Ptr<FeedbackSource>,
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

pub unsafe fn truncating_use_info_from_representation(rep: MachineRepresentation, type_hint: Ptr<Type>) -> UseInfo {
    match rep {
        MachineRepresentation::TaggedSigned => UseInfo::tagged_signed(),
        MachineRepresentation::TaggedPointer => UseInfo::tagged_pointer(),
        MachineRepresentation::Tagged | MachineRepresentation::TrustedPointer | MachineRepresentation::MapWord => {
            UseInfo::any_tagged()
        }
        MachineRepresentation::Float64 => {
            if type_hint.maybe(Type::undefined()) {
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

pub unsafe fn use_info_for_base_pointer(access: Ptr<FieldAccess>) -> UseInfo {
    if access.tag() != 0 { UseInfo::any_tagged() } else { UseInfo::word() }
}

pub unsafe fn use_info_for_base_pointer_element_access(access: Ptr<ElementAccess>) -> UseInfo {
    if access.tag() != 0 { UseInfo::any_tagged() } else { UseInfo::word() }
}

pub unsafe fn replace_effect_control_uses(node: Ptr<Node>, effect: Ptr<Node>, control: Ptr<Node>) {
    let range = node.use_edges();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let edge = begin.deref();
        if NodeProperties::is_control_edge(edge) {
            edge.update_to(control);
        } else if NodeProperties::is_effect_edge(edge) {
            edge.update_to(effect);
            // DCHECK(NodeProperties::is_value_edge(edge) || NodeProperties::is_context_edge(edge));
        }
        begin.inc();
    }
}

pub unsafe fn can_overflow_signed32(
    op: Ptr<Operator>,
    mut left: Type,
    mut right: Type,
    type_cache: Ptr<TypeCache>,
    type_zone: Ptr<Zone>,
) -> bool {
    // We assume the inputs are checked Signed32 (or known statically to be
    // Signed32). Technically, the inputs could also be minus zero, which we treat
    // as 0 for the purpose of this function.
    if left.maybe(Type::minus_zero()) {
        left = Type::union_(left, type_cache.singleton_zero, type_zone);
    }
    if right.maybe(Type::minus_zero()) {
        right = Type::union_(right, type_cache.singleton_zero, type_zone);
    }
    left = Type::intersect(left, Type::signed32(), type_zone);
    right = Type::intersect(right, Type::signed32(), type_zone);
    if left.is_none() || right.is_none() {
        return false;
    }
    match IrOpcodeValue::try_from_raw(op.opcode() as u32) {
        Some(IrOpcodeValue::SpeculativeSmallIntegerAdd) => {
            left.max() + right.max() > MAX_INT as f64 || left.min() + right.min() < MIN_INT as f64
        }
        Some(IrOpcodeValue::SpeculativeSmallIntegerSubtract) => {
            left.max() - right.min() > MAX_INT as f64 || left.min() - right.max() < MIN_INT as f64
        }
        _ => unreachable!(),
    }
}

pub unsafe fn is_some_positive_ordered_number(type_: Type) -> bool {
    type_.is(Type::ordered_number()) && (type_.is_none() || type_.min() > 0.0)
}

#[inline]
pub unsafe fn is_large_bigint(type_: Type) -> bool {
    type_.is(Type::bigint()) && !type_.is(Type::signed_bigint64()) && !type_.is(Type::unsigned_bigint64())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONGraphWriterWithVerifierTypes {
    pub base: JSONGraphWriter,
    pub verifier: Ptr<SimplifiedLoweringVerifier>,
}

rt::derives!(JSONGraphWriterWithVerifierTypes, base: JSONGraphWriter);

impl JSONGraphWriterWithVerifierTypes {
    #[inline]
    pub unsafe fn construct(
        &self,
        os: Ptr<ostream>,
        graph: Ptr<TFGraph>,
        positions: Ptr<SourcePositionTable>,
        origins: Ptr<NodeOriginTable>,
        verifier: Ptr<SimplifiedLoweringVerifier>,
    ) {
        JSONGraphWriter::construct(self, os, graph, positions, origins);
        self.m().vptr = Ptr::new(rt::table!(JSON_GRAPH_WRITER_WITH_VERIFIER_TYPES_VTABLE));
        self.m().verifier = verifier;
    }

    #[inline]
    pub unsafe fn get_type(&self, node: Ptr<Node>) -> optional_3<Type> { self.verifier.get_type(node) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONGraphWriterWithVerifierTypesVtable {
    pub get_type: unsafe fn(*mut JSONGraphWriterWithVerifierTypes, *mut Node) -> optional_3<Type>,
}

pub static JSON_GRAPH_WRITER_WITH_VERIFIER_TYPES_VTABLE: rt::Const<(
    rt::VTable<JSONGraphWriterWithVerifierTypesVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSONGraphWriterWithVerifierTypesVtable { get_type: |p0, p1| unsafe { (*p0).get_type(Ptr::new(p1)) } },
},));

pub unsafe fn is_load_float16_array_element(node: Ptr<Node>) -> bool {
    let opcode = node.op().opcode();
    (opcode as i32 == IrOpcodeValue::LoadTypedElement as i32
        || opcode as i32 == IrOpcodeValue::LoadDataViewElement as i32)
        && external_array_type_of(node.op()) == EXTERNAL_FLOAT16_ARRAY
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationSelector {
    pub jsgraph: Ptr<JSGraph>,
    pub broker: Ptr<JSHeapBroker>,
    /// Temporary zone.
    pub zone: Ptr<Zone>,
    /// Map from node to its uses that might need to be revisited.
    pub might_need_revisit: ZoneMap<Ptr<Node>, NodeVector, less<Ptr<Node>>>,
    /// number of nodes in the graph
    pub count: usize,
    /// node id -> usage information
    pub info: ZoneVector<RepresentationSelectorNodeInfo>,
    /// replacements to be done after lowering
    pub replacements: NodeVector,
    /// for inserting representation changes
    pub changer: Ptr<RepresentationChanger>,
    /// Queue for revisiting nodes.
    pub revisit_queue: ZoneQueue<Ptr<Node>>,
    /// Order in which to traverse the nodes.
    pub traversal_nodes: NodeVector,
    /// TODO(danno): RepresentationSelector shouldn't know anything about the
    /// source positions table, but must for now since there currently is no other
    /// way to pass down source position information to nodes created during
    /// lowering. Once this phase becomes a vanilla reducer, it should get source
    /// position information via the SourcePositionWrapper like all other reducers.
    pub source_positions: Ptr<SourcePositionTable>,
    pub node_origins: Ptr<NodeOriginTable>,
    pub type_cache: Ptr<TypeCache>,
    /// helper for the feedback typer
    pub op_typer: OperationTyper,
    pub singleton_true: Type,
    pub singleton_false: Type,
    pub tick_counter: Ptr<TickCounter>,
    pub linkage: Ptr<Linkage>,
    pub observe_node_manager: Ptr<ObserveNodeManager>,
    /// Used to verify output graph.
    pub verifier: Ptr<SimplifiedLoweringVerifier>,
}

impl RepresentationSelector {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.revisit_queue.destroy::<64, 64>();
        self.might_need_revisit.destroy();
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
    pub unsafe fn add_use(&self, info: UseInfo) -> bool {
        let old_truncation = self.truncation;
        self.m().truncation = Truncation::generalize(self.truncation, info.truncation());
        self.truncation.ne(old_truncation)
    }

    #[inline]
    pub unsafe fn set_queued(&self) { self.m().state = NodeInfoState::Queued; }

    #[inline]
    pub unsafe fn set_visited(&self) { self.m().state = NodeInfoState::Visited; }

    #[inline]
    pub unsafe fn set_pushed(&self) { self.m().state = NodeInfoState::Pushed; }

    #[inline]
    pub unsafe fn reset_state(&self) { self.m().state = NodeInfoState::Unvisited; }

    #[inline]
    pub unsafe fn visited(&self) -> bool { matches!(self.state, NodeInfoState::Visited) }

    #[inline]
    pub unsafe fn queued(&self) -> bool { matches!(self.state, NodeInfoState::Queued) }

    #[inline]
    pub unsafe fn pushed(&self) -> bool { matches!(self.state, NodeInfoState::Pushed) }

    #[inline]
    pub unsafe fn unvisited(&self) -> bool { matches!(self.state, NodeInfoState::Unvisited) }

    #[inline]
    pub unsafe fn truncation(&self) -> Truncation { self.truncation }

    #[inline]
    pub unsafe fn set_output(&self, output: MachineRepresentation) { self.m().representation = output; }

    #[inline]
    pub unsafe fn representation(&self) -> MachineRepresentation { self.representation }

    /// Helpers for feedback typing.
    #[inline]
    pub unsafe fn set_feedback_type(&self, type_: Type) { self.m().feedback_type = type_; }

    #[inline]
    pub unsafe fn feedback_type(&self) -> Type { self.feedback_type }

    #[inline]
    pub unsafe fn set_weakened(&self) { self.m().weakened = true; }

    #[inline]
    pub unsafe fn weakened(&self) -> bool { self.weakened }

    #[inline]
    pub unsafe fn set_restriction_type(&self, type_: Type) { self.m().restriction_type = type_; }

    #[inline]
    pub unsafe fn restriction_type(&self) -> Type { self.restriction_type }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RepresentationSelectorNodeState {
    pub node: Ptr<Node>,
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
        &self,
        jsgraph: Ptr<JSGraph>,
        broker: Ptr<JSHeapBroker>,
        zone: Ptr<Zone>,
        changer: Ptr<RepresentationChanger>,
        source_positions: Ptr<SourcePositionTable>,
        node_origins: Ptr<NodeOriginTable>,
        tick_counter: Ptr<TickCounter>,
        linkage: Ptr<Linkage>,
        observe_node_manager: Ptr<ObserveNodeManager>,
        verifier: Ptr<SimplifiedLoweringVerifier>,
    ) {
        self.m().jsgraph = jsgraph;
        self.m().broker = broker;
        self.m().zone = zone;
        self.might_need_revisit.construct(zone);
        self.m().count = jsgraph.graph().node_count();
        self.m().info = ZoneVector::<RepresentationSelectorNodeInfo>::with_size(self.count, zone);
        self.m().replacements = NodeVector::new(zone);
        self.m().changer = changer;
        self.m().revisit_queue = ZoneQueue::<Ptr<Node>>::new(zone);
        self.m().traversal_nodes = NodeVector::new(zone);
        self.m().source_positions = source_positions;
        self.m().node_origins = node_origins;
        self.m().type_cache = TypeCache::get();
        self.op_typer.construct(broker, self.graph_zone());
        self.m().singleton_true = Type::new();
        self.m().singleton_false = Type::new();
        self.m().tick_counter = tick_counter;
        self.m().linkage = linkage;
        self.m().observe_node_manager = observe_node_manager;
        self.m().verifier = verifier;
        self.m().singleton_true =
            Type::constant_js_heap_broker_object_ref(broker, broker.true_value().base, self.graph_zone());
        self.m().singleton_false =
            Type::constant_js_heap_broker_object_ref(broker, broker.false_value().base, self.graph_zone());
    }

    #[inline]
    pub unsafe fn verification_enabled(&self) -> bool { !self.verifier.is_null() }

    #[inline]
    pub unsafe fn reset_node_info_state(&self) {
        // Clean up for the next phase.
        for info in rt::each(self.info.begin_mut(), self.info.end_mut()) {
            info.reset_state();
        }
    }

    #[inline]
    pub unsafe fn type_of(&self, node: Ptr<Node>) -> Type {
        let type_ = self.get_info(node).feedback_type();
        if type_.is_invalid() { NodeProperties::get_type(node) } else { type_ }
    }

    #[inline]
    pub unsafe fn feedback_type_of(&self, node: Ptr<Node>) -> Type {
        let type_ = self.get_info(node).feedback_type();
        if type_.is_invalid() { Type::none() } else { type_ }
    }

    #[inline]
    pub unsafe fn type_phi(&self, node: Ptr<Node>) -> Type {
        let arity = node.op().value_input_count();
        let mut type_ = self.feedback_type_of(node.input_at(0));
        for i in 1..arity {
            type_ = self.op_typer.merge(type_, self.feedback_type_of(node.input_at(i)));
        }
        type_
    }

    #[inline]
    pub unsafe fn type_select(&self, node: Ptr<Node>) -> Type {
        self.op_typer.merge(self.feedback_type_of(node.input_at(1)), self.feedback_type_of(node.input_at(2)))
    }

    #[inline]
    pub unsafe fn update_feedback_type(&self, node: Ptr<Node>) -> bool {
        if node.op().value_output_count() == 0 {
            return false;
        }
        // DCHECK(NodeProperties::GetType(node).Is(Type::machine()));
        if (IrOpcode::is_machine_opcode(node.opcode()) || IrOpcode::is_machine_constant_opcode(node.opcode()))
            && !matches!(node.opcode(), IrOpcodeValue::LoadFramePointer)
        {}
        // For any non-phi node just wait until we get all inputs typed. We only
        // allow untyped inputs for phi nodes because phis are the only places
        // where cycles need to be broken.
        if !matches!(node.opcode(), IrOpcodeValue::Phi) {
            for i in 0..node.op().value_input_count() {
                if self.get_info(node.input_at(i)).feedback_type().is_invalid() {
                    return false;
                }
            }
        }
        let info = self.get_info(node);
        let type_ = info.feedback_type();
        // We preload these values here to avoid increasing the binary size too
        // much, which happens if we inline the calls into the macros below.
        let mut input0_type = Type::new();
        if node.input_count() > 0 {
            input0_type = self.feedback_type_of(node.input_at(0));
        }
        let mut input1_type = Type::new();
        if node.input_count() > 1 {
            input1_type = self.feedback_type_of(node.input_at(1));
        }
        let mut new_type: Type;
        match node.opcode() {
            IrOpcodeValue::NumberAdd => {
                new_type = self.op_typer.number_add(input0_type, input1_type);
            }
            IrOpcodeValue::NumberSubtract => {
                new_type = self.op_typer.number_subtract(input0_type, input1_type);
            }
            IrOpcodeValue::NumberMultiply => {
                new_type = self.op_typer.number_multiply(input0_type, input1_type);
            }
            IrOpcodeValue::NumberDivide => {
                new_type = self.op_typer.number_divide(input0_type, input1_type);
            }
            IrOpcodeValue::NumberModulus => {
                new_type = self.op_typer.number_modulus(input0_type, input1_type);
            }
            IrOpcodeValue::NumberBitwiseOr => {
                new_type = self.op_typer.number_bitwise_or(input0_type, input1_type);
            }
            IrOpcodeValue::NumberBitwiseXor => {
                new_type = self.op_typer.number_bitwise_xor(input0_type, input1_type);
            }
            IrOpcodeValue::NumberBitwiseAnd => {
                new_type = self.op_typer.number_bitwise_and(input0_type, input1_type);
            }
            IrOpcodeValue::NumberShiftLeft => {
                new_type = self.op_typer.number_shift_left(input0_type, input1_type);
            }
            IrOpcodeValue::NumberShiftRight => {
                new_type = self.op_typer.number_shift_right(input0_type, input1_type);
            }
            IrOpcodeValue::NumberShiftRightLogical => {
                new_type = self.op_typer.number_shift_right_logical(input0_type, input1_type);
            }
            IrOpcodeValue::NumberAtan2 => {
                new_type = self.op_typer.number_atan2(input0_type, input1_type);
            }
            IrOpcodeValue::NumberImul => {
                new_type = self.op_typer.number_imul(input0_type, input1_type);
            }
            IrOpcodeValue::NumberMax => {
                new_type = self.op_typer.number_max(input0_type, input1_type);
            }
            IrOpcodeValue::NumberMin => {
                new_type = self.op_typer.number_min(input0_type, input1_type);
            }
            IrOpcodeValue::NumberPow => {
                new_type = self.op_typer.number_pow(input0_type, input1_type);
            }
            IrOpcodeValue::SameValue => {
                new_type = self.op_typer.same_value(input0_type, input1_type);
            }
            IrOpcodeValue::SpeculativeNumberAdd => {
                new_type = Type::intersect(
                    self.op_typer.speculative_number_add(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeNumberSubtract => {
                new_type = Type::intersect(
                    self.op_typer.speculative_number_subtract(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeNumberMultiply => {
                new_type = Type::intersect(
                    self.op_typer.speculative_number_multiply(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeNumberPow => {
                new_type = Type::intersect(
                    self.op_typer.speculative_number_pow(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeNumberDivide => {
                new_type = Type::intersect(
                    self.op_typer.speculative_number_divide(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeNumberModulus => {
                new_type = Type::intersect(
                    self.op_typer.speculative_number_modulus(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeNumberBitwiseAnd => {
                new_type = Type::intersect(
                    self.op_typer.speculative_number_bitwise_and(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeNumberBitwiseOr => {
                new_type = Type::intersect(
                    self.op_typer.speculative_number_bitwise_or(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeNumberBitwiseXor => {
                new_type = Type::intersect(
                    self.op_typer.speculative_number_bitwise_xor(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeNumberShiftLeft => {
                new_type = Type::intersect(
                    self.op_typer.speculative_number_shift_left(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeNumberShiftRight => {
                new_type = Type::intersect(
                    self.op_typer.speculative_number_shift_right(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeNumberShiftRightLogical => {
                new_type = Type::intersect(
                    self.op_typer.speculative_number_shift_right_logical(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd => {
                new_type = Type::intersect(
                    self.op_typer.speculative_additive_safe_integer_add(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract => {
                new_type = Type::intersect(
                    self.op_typer.speculative_additive_safe_integer_subtract(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeSmallIntegerAdd => {
                new_type = Type::intersect(
                    self.op_typer.speculative_small_integer_add(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeSmallIntegerSubtract => {
                new_type = Type::intersect(
                    self.op_typer.speculative_small_integer_subtract(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeBigIntAdd => {
                new_type = Type::intersect(
                    self.op_typer.speculative_bigint_add(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeBigIntSubtract => {
                new_type = Type::intersect(
                    self.op_typer.speculative_bigint_subtract(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeBigIntMultiply => {
                new_type = Type::intersect(
                    self.op_typer.speculative_bigint_multiply(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeBigIntDivide => {
                new_type = Type::intersect(
                    self.op_typer.speculative_bigint_divide(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeBigIntModulus => {
                new_type = Type::intersect(
                    self.op_typer.speculative_bigint_modulus(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeBigIntBitwiseAnd => {
                new_type = Type::intersect(
                    self.op_typer.speculative_bigint_bitwise_and(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeBigIntBitwiseOr => {
                new_type = Type::intersect(
                    self.op_typer.speculative_bigint_bitwise_or(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeBigIntBitwiseXor => {
                new_type = Type::intersect(
                    self.op_typer.speculative_bigint_bitwise_xor(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeBigIntShiftLeft => {
                new_type = Type::intersect(
                    self.op_typer.speculative_bigint_shift_left(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::SpeculativeBigIntShiftRight => {
                new_type = Type::intersect(
                    self.op_typer.speculative_bigint_shift_right(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::NumberAbs => {
                new_type = self.op_typer.number_abs(input0_type);
            }
            IrOpcodeValue::NumberAcos => {
                new_type = self.op_typer.number_acos(input0_type);
            }
            IrOpcodeValue::NumberAcosh => {
                new_type = self.op_typer.number_acosh(input0_type);
            }
            IrOpcodeValue::NumberAsin => {
                new_type = self.op_typer.number_asin(input0_type);
            }
            IrOpcodeValue::NumberAsinh => {
                new_type = self.op_typer.number_asinh(input0_type);
            }
            IrOpcodeValue::NumberAtan => {
                new_type = self.op_typer.number_atan(input0_type);
            }
            IrOpcodeValue::NumberAtanh => {
                new_type = self.op_typer.number_atanh(input0_type);
            }
            IrOpcodeValue::NumberCbrt => {
                new_type = self.op_typer.number_cbrt(input0_type);
            }
            IrOpcodeValue::NumberCeil => {
                new_type = self.op_typer.number_ceil(input0_type);
            }
            IrOpcodeValue::NumberClz32 => {
                new_type = self.op_typer.number_clz32(input0_type);
            }
            IrOpcodeValue::NumberCos => {
                new_type = self.op_typer.number_cos(input0_type);
            }
            IrOpcodeValue::NumberCosh => {
                new_type = self.op_typer.number_cosh(input0_type);
            }
            IrOpcodeValue::NumberExp => {
                new_type = self.op_typer.number_exp(input0_type);
            }
            IrOpcodeValue::NumberExpm1 => {
                new_type = self.op_typer.number_expm1(input0_type);
            }
            IrOpcodeValue::NumberFloor => {
                new_type = self.op_typer.number_floor(input0_type);
            }
            IrOpcodeValue::NumberFround => {
                new_type = self.op_typer.number_fround(input0_type);
            }
            IrOpcodeValue::NumberLog => {
                new_type = self.op_typer.number_log(input0_type);
            }
            IrOpcodeValue::NumberLog1p => {
                new_type = self.op_typer.number_log1p(input0_type);
            }
            IrOpcodeValue::NumberLog2 => {
                new_type = self.op_typer.number_log2(input0_type);
            }
            IrOpcodeValue::NumberLog10 => {
                new_type = self.op_typer.number_log10(input0_type);
            }
            IrOpcodeValue::NumberRound => {
                new_type = self.op_typer.number_round(input0_type);
            }
            IrOpcodeValue::NumberSign => {
                new_type = self.op_typer.number_sign(input0_type);
            }
            IrOpcodeValue::NumberSin => {
                new_type = self.op_typer.number_sin(input0_type);
            }
            IrOpcodeValue::NumberSinh => {
                new_type = self.op_typer.number_sinh(input0_type);
            }
            IrOpcodeValue::NumberSqrt => {
                new_type = self.op_typer.number_sqrt(input0_type);
            }
            IrOpcodeValue::NumberTan => {
                new_type = self.op_typer.number_tan(input0_type);
            }
            IrOpcodeValue::NumberTanh => {
                new_type = self.op_typer.number_tanh(input0_type);
            }
            IrOpcodeValue::NumberTrunc => {
                new_type = self.op_typer.number_trunc(input0_type);
            }
            IrOpcodeValue::NumberToBoolean => {
                new_type = self.op_typer.number_to_boolean(input0_type);
            }
            IrOpcodeValue::NumberToInt32 => {
                new_type = self.op_typer.number_to_int32(input0_type);
            }
            IrOpcodeValue::NumberToString => {
                new_type = self.op_typer.number_to_string(input0_type);
            }
            IrOpcodeValue::NumberToUint32 => {
                new_type = self.op_typer.number_to_uint32(input0_type);
            }
            IrOpcodeValue::NumberToUint8Clamped => {
                new_type = self.op_typer.number_to_uint8_clamped(input0_type);
            }
            IrOpcodeValue::Integral32OrMinusZeroToBigInt => {
                new_type = self.op_typer.integral32_or_minus_zero_to_bigint(input0_type);
            }
            IrOpcodeValue::NumberSilenceNaN => {
                new_type = self.op_typer.number_silence_nan(input0_type);
            }
            IrOpcodeValue::SpeculativeToNumber => {
                new_type = Type::intersect(
                    self.op_typer.speculative_to_number(input0_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::ConvertReceiver => {
                new_type = self.op_typer.convert_receiver(input0_type);
            }
            IrOpcodeValue::PlainPrimitiveToNumber => {
                new_type = self.op_typer.to_number(input0_type);
            }
            IrOpcodeValue::CheckBounds => {
                new_type = Type::intersect(
                    self.op_typer.check_bounds(input0_type, input1_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::CheckFloat64Hole => {
                new_type = Type::intersect(
                    self.op_typer.check_float64_hole(input0_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::CheckNumber => {
                new_type = Type::intersect(
                    self.op_typer.check_number(input0_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::CheckNumberOrUndefined => {
                new_type = Type::intersect(
                    self.op_typer.check_number_or_undefined(input0_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::CheckNumberFitsInt32 => {
                new_type = Type::intersect(
                    self.op_typer.check_number_fits_int32(input0_type),
                    info.restriction_type(),
                    self.graph_zone(),
                );
            }
            IrOpcodeValue::Phi => {
                new_type = self.type_phi(node);
                if !type_.is_invalid() {
                    new_type = self.weaken(node, type_, new_type);
                }
            }
            IrOpcodeValue::ConvertTaggedHoleToUndefined => {
                new_type = self.op_typer.convert_tagged_hole_to_undefined(self.feedback_type_of(node.input_at(0)));
            }
            IrOpcodeValue::TypeGuard => {
                new_type = self.op_typer.type_type_guard(node.op(), self.feedback_type_of(node.input_at(0)));
            }
            IrOpcodeValue::Select => {
                let p = select_parameters_of(node.op());
                if matches!(p.semantics(), BranchSemantics::Machine) {
                    if type_.is_invalid() {
                        self.get_info(node).set_feedback_type(NodeProperties::get_type(node));
                        return true;
                    }
                    return false;
                }
                new_type = self.type_select(node);
            }
            _ => {
                // Shortcut for operations that we do not handle.
                if type_.is_invalid() {
                    self.get_info(node).set_feedback_type(NodeProperties::get_type(node));
                    return true;
                }
                return false;
            }
        }
        // We need to guarantee that the feedback type is a subtype of the upper
        // bound. Naively that should hold, but weakening can actually produce
        // a bigger type if we are unlucky with ordering of phi typing. To be
        // really sure, just intersect the upper bound with the feedback type.
        new_type = Type::intersect(self.get_upper_bound(node), new_type, self.graph_zone());
        if !type_.is_invalid() && new_type.is(type_) {
            return false;
        }
        self.get_info(node).set_feedback_type(new_type);
        if FlagValues::TRACE_REPRESENTATION.to_value() {
            self.print_node_feedback_type(node);
        }
        true
    }

    #[inline]
    pub unsafe fn print_node_feedback_type(&self, n: Ptr<Node>) {
        rt::object!(os = StdoutStream::construct());
        print_str(
            print_operator(print_str(print_str(os.cast(), c"#".p()).shl_u32(n.id()), c":".p()), n.op()),
            c"(".p(),
        );
        let mut j: i32 = 0;
        let range = n.inputs();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let is = j > 0;
            j = j.wrapping_add(1);
            if is {
                print_str(os.cast(), c", ".p());
            }
            print_str(print_str(print_str(os.cast(), c"#".p()).shl_u32(i.id()), c":".p()), i.op().mnemonic());
            begin.inc();
        }
        print_str(os.cast(), c")".p());
        if NodeProperties::is_typed(n) {
            let static_type = NodeProperties::get_type(n);
            print_type(print_str(os.cast(), c"  [Static type: ".p()), static_type);
            let feedback_type = self.get_info(n).feedback_type();
            if !feedback_type.is_invalid() && feedback_type.ne(static_type) {
                print_type(print_str(os.cast(), c", Feedback type: ".p()), feedback_type);
            }
            print_str(os.cast(), c"]".p());
        }
        os.cast::<ostream>().shl(Some(endl_plain));
    }

    #[inline]
    pub unsafe fn weaken(&self, node: Ptr<Node>, previous_type: Type, current_type: Type) -> Type {
        // If the types have nothing to do with integers, return the types.
        let integer = self.type_cache.integer;
        if !previous_type.maybe(integer) {
            return current_type;
        }
        rt::dcheck!(current_type.maybe(integer));
        let current_integer = Type::intersect(current_type, integer, self.graph_zone());
        rt::dcheck!(!current_integer.is_none());
        let previous_integer = Type::intersect(previous_type, integer, self.graph_zone());
        rt::dcheck!(!previous_integer.is_none());
        // Once we start weakening a node, we should always weaken.
        if !self.get_info(node).weakened() {
            // Only weaken if there is range involved; we should converge quickly
            // for all other types (the exception is a union of many constants,
            // but we currently do not increase the number of constants in unions).
            let previous = previous_integer.get_range();
            let current = current_integer.get_range();
            if current.is_invalid() || previous.is_invalid() {
                return current_type;
            }
            // Range is involved => we are weakening.
            self.get_info(node).set_weakened();
        }
        Type::union_(current_type, self.op_typer.weaken_range(previous_integer, current_integer), self.graph_zone())
    }

    /// Generates a pre-order traversal of the nodes, starting with End.
    #[inline]
    pub unsafe fn generate_traversal(&self) {
        // Reset previous state.
        self.reset_node_info_state();
        self.traversal_nodes.clear();
        self.m().count = self.graph().node_count();
        self.info.resize(self.count);
        rt::scoped!(
            ZoneStack<RepresentationSelectorNodeState>,
            stack = ZoneStack::<RepresentationSelectorNodeState>::new(self.zone)
        );
        stack.push_move(Ptr::to(&mut RepresentationSelectorNodeState { node: self.graph().end(), input_index: 0 }));
        self.get_info(self.graph().end()).set_pushed();
        while !stack.empty() {
            let current = stack.top_mut_2();
            let node = current.node;
            // If there is an unvisited input, push it and continue with that node.
            let mut pushed_unvisited = false;
            while current.input_index < node.input_count() {
                let input = node.input_at(current.input_index);
                let input_info = self.get_info(input);
                current.m().input_index = current.input_index.wrapping_add(1);
                if input_info.unvisited() {
                    input_info.set_pushed();
                    stack.push_move(Ptr::to(&mut RepresentationSelectorNodeState { node: input, input_index: 0 }));
                    pushed_unvisited = true;
                    break;
                } else if input_info.pushed() {
                    // Optimization for the Retype phase.
                    // If we had already pushed (and not visited) an input, it means that
                    // the current node will be visited in the Retype phase before one of
                    // its inputs. If this happens, the current node might need to be
                    // revisited.
                    self.mark_as_possible_revisit(node, input);
                }
            }
            if pushed_unvisited {
                continue;
            }
            stack.pop::<32>();
            let info = self.get_info(node);
            info.set_visited();
            // Generate the traversal
            self.traversal_nodes.push_back_copy(node.p());
        }
    }

    #[inline]
    pub unsafe fn push_node_to_revisit_if_visited(&self, node: Ptr<Node>) {
        let info = self.get_info(node);
        if info.visited() {
            trace!(c" QUEUEING #%d: %s\n".p(), node.id(), node.op().mnemonic());
            info.set_queued();
            self.revisit_queue.push_copy(node.p());
        }
    }

    /// Tries to update the feedback type of the node, as well as setting its
    /// machine representation (in visit_node). Returns true iff updating the
    /// feedback type is successful.
    #[inline]
    pub unsafe fn retype_node(&self, node: Ptr<Node>) -> bool {
        let info = self.get_info(node);
        info.set_visited();
        let updated = self.update_feedback_type(node);
        trace!(c" visit #%d: %s\n".p(), node.id(), node.op().mnemonic());
        self.visit_node_retype(node, info.truncation(), Ptr::null());
        if FlagValues::TRACE_REPRESENTATION.to_value() {
            printf(c"  ==> output %s\n".p(), rt::va!(machine_repr_to_string(info.representation())));
        }
        updated
    }

    /// Visits the node and marks it as visited. Inside of visit_node, we might
    /// change the truncation of one of our inputs (see enqueue_input<PROPAGATE> for
    /// this). If we change the truncation of an already visited node, we will add
    /// it to the revisit queue.
    #[inline]
    pub unsafe fn propagate_truncation(&self, node: Ptr<Node>) {
        let info = self.get_info(node);
        info.set_visited();
        if FlagValues::TRACE_REPRESENTATION.to_value() {
            printf(
                c" visit #%d: %s (trunc: %s)\n".p(),
                rt::va!(node.id(), node.op().mnemonic(), info.truncation().description()),
            );
        }
        self.visit_node_propagate(node, info.truncation(), Ptr::null());
    }

    /// Backward propagation of truncations to a fixpoint.
    #[inline]
    pub unsafe fn run_propagate_phase(&self) {
        trace!(c"--{Propagate phase}--\n".p());
        self.reset_node_info_state();
        // DCHECK(revisit_queue.empty());
        // Process nodes in reverse post order, with End as the root.
        let range = reversed(self.traversal_nodes.p());
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            let node = *begin.deref();
            self.propagate_truncation(node);
            while !self.revisit_queue.empty() {
                let revisited_node = *self.revisit_queue.front();
                self.revisit_queue.pop();
                self.propagate_truncation(revisited_node);
            }
            begin.inc();
        }
    }

    /// Forward propagation of types from type feedback to a fixpoint.
    #[inline]
    pub unsafe fn run_retype_phase(&self) {
        trace!(c"--{Retype phase}--\n".p());
        self.reset_node_info_state();
        // DCHECK(revisit_queue.empty());
        let mut it = self.traversal_nodes.cbegin();
        while it != self.traversal_nodes.cend() {
            'next: {
                let node = *it;
                if !self.retype_node(node) {
                    break 'next;
                }
                let revisit_it = self.might_need_revisit.find_mut(node.p());
                if eq(revisit_it, self.might_need_revisit.end_mut()) {
                    break 'next;
                }
                let range = revisit_it.arrow().second.p();
                for user in rt::values(range.begin_mut(), range.end_mut()) {
                    self.push_node_to_revisit_if_visited(user);
                }
                // Process the revisit queue.
                while !self.revisit_queue.empty() {
                    let revisit_node = *self.revisit_queue.front();
                    self.revisit_queue.pop();
                    if !self.retype_node(revisit_node) {
                        continue;
                    }
                    // Here we need to check all uses since we can't easily know which
                    // nodes will need to be revisited due to having an input which was
                    // a revisited node.
                    let range_2 = revisit_node.uses();
                    let begin = range_2.begin();
                    let end = range_2.end();
                    while begin.ne(end) {
                        let user = begin.deref();
                        self.push_node_to_revisit_if_visited(user);
                        begin.inc();
                    }
                }
            }
            it = it.add(1);
        }
    }

    /// Lowering and change insertion phase.
    #[inline]
    pub unsafe fn run_lower_phase(&self, lowering: Ptr<SimplifiedLowering>) {
        trace!(c"--{Lower phase}--\n".p());
        let mut it = self.traversal_nodes.cbegin();
        while it != self.traversal_nodes.cend() {
            {
                let node = *it;
                let info = self.get_info(node);
                trace!(c" visit #%d: %s\n".p(), node.id(), node.op().mnemonic());
                // Reuse {visit_node()} so the representation rules are in one place.
                let _scope = rt::scoped(SourcePositionTableScope::new(
                    self.source_positions,
                    self.source_positions.get_source_position(node),
                ));
                let _origin_scope =
                    rt::scoped(NodeOriginTableScope::new(self.node_origins, c"simplified lowering".p(), node));
                self.visit_node_lower(node, info.truncation(), lowering);
            }
            it = it.add(1);
        }
        // Perform the final replacements.
        let mut i = self.replacements.begin_mut();
        while i != self.replacements.end_mut() {
            let node = *i;
            i = i.add(1);
            let replacement = *i;
            node.replace_uses(replacement);
            node.kill();
            // We also need to replace the node in the rest of the vector.
            let mut j = i.add(1);
            while j != self.replacements.end_mut() {
                j = j.add(1);
                if *j == node {
                    *j.m() = replacement;
                }
                j = j.add(1);
            }
            i = i.add(1);
        }
    }

    #[inline]
    pub unsafe fn run_verify_phase(&self, compilation_info: Ptr<OptimizedCompilationInfo>) {
        rt::dcheck!(!self.verifier.is_null());
        trace!(c"--{Verify Phase}--\n".p());
        // Patch pending type overrides.
        let range = self.verifier.machine_uses_of_constants();
        let begin = UnorderedMapNodeVector::begin(&*range);
        let end = UnorderedMapNodeVector::end(&*range);
        while !eq_hash_const_iterator(begin, end) {
            let parts = begin.deref();
            let constant = parts.first.p();
            let uses = parts.second.p();
            let typed_constant = self.insert_type_override_for_verifier(Ptr::to(&mut Type::machine()), *constant);
            for use_ in rt::values(uses.begin(), uses.end()) {
                let mut i: i32 = 0;
                while i < use_.input_count() {
                    if use_.input_at(i) == *constant {
                        use_.replace_input(i, typed_constant);
                    }
                    i += 1;
                }
            }
            begin.inc();
        }
        // Generate a new traversal containing all the new nodes created during
        // lowering.
        self.generate_traversal();
        // Set node types to the refined types computed during retyping.
        for node in rt::values(self.traversal_nodes.begin_mut(), self.traversal_nodes.end_mut()) {
            let info = self.get_info(node);
            if !info.feedback_type().is_invalid() {
                NodeProperties::set_type(node, info.feedback_type());
            }
        }
        // Print graph.
        if !compilation_info.is_null() && compilation_info.trace_turbo_json() {
            rt::object!(scope = UnparkedScopeIfNeeded::construct(self.broker, true));
            rt::object!(json_of = TurboJsonFile::construct(compilation_info, ios_base::APP));
            rt::local!(
                writer =
                    JSONGraphWriter::construct(json_of.cast(), self.graph(), self.source_positions, self.node_origins)
            );
            writer.print_phase(c"V8.TFSimplifiedLowering [after lower]".p());
        }
        // Verify all nodes.
        for node in rt::values(self.traversal_nodes.begin_mut(), self.traversal_nodes.end_mut()) {
            self.verifier.visit_node(node, self.op_typer.p());
        }
        // Print graph.
        if !compilation_info.is_null() && compilation_info.trace_turbo_json() {
            rt::object!(scope = UnparkedScopeIfNeeded::construct(self.broker, true));
            rt::object!(json_of = TurboJsonFile::construct(compilation_info, ios_base::APP));
            rt::local!(
                writer = JSONGraphWriterWithVerifierTypes::construct(
                    json_of.cast(),
                    self.graph(),
                    self.source_positions,
                    self.node_origins,
                    self.verifier
                )
            );
            writer.print_phase(c"V8.TFSimplifiedLowering [after verify]".p());
        }
        // Eliminate all introduced hints.
        let range_2 = self.verifier.inserted_hints();
        for node in rt::values(range_2.begin(), range_2.end()) {
            let input = node.input_at(0);
            node.replace_uses(input);
            node.kill();
        }
    }

    #[inline]
    pub unsafe fn run(&self, lowering: Ptr<SimplifiedLowering>) {
        self.generate_traversal();
        self.run_propagate_phase();
        self.run_retype_phase();
        self.run_lower_phase(lowering);
        if self.verification_enabled() {
            self.run_verify_phase(lowering.info);
        }
    }

    /// Just assert for Retype and Lower. Propagate specialized below.
    #[inline]
    pub unsafe fn enqueue_input(&self, use_node: Ptr<Node>, index: i32) {}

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
    pub unsafe fn process_remaining_inputs(&self, node: Ptr<Node>, index: i32) {}

    #[inline]
    pub unsafe fn visit_return<const T: u32>(&self, node: Ptr<Node>)
    where
        Self: ProcessInput<T>,
    {
        let first_effect_index = NodeProperties::first_effect_index(node);
        // Visit integer slot count to pop
        <Self as ProcessInput<T>>::process_input(self, node, 0, UseInfo::truncating_word32());
        // Visit value, context and frame state inputs as tagged.
        for i in 1..first_effect_index {
            <Self as ProcessInput<T>>::process_input(self, node, i, UseInfo::any_tagged());
        }
        // Only enqueue other inputs (effects, control).
    }

    /// Helper for an unused node. If the operation still needs to guarantee valid
    /// inputs, it can propate its input {use}.
    #[inline]
    pub unsafe fn visit_unused<const T: u32>(&self, node: Ptr<Node>, use_: UseInfo)
    where
        Self: ProcessInput<T>,
    {
        let first_effect_index = NodeProperties::first_effect_index(node);
        for i in 0..first_effect_index {
            <Self as ProcessInput<T>>::process_input(self, node, i, use_);
        }
        if Self::lower::<T>() {
            trace!(c"disconnecting unused #%d:%s\n".p(), node.id(), node.op().mnemonic());
            self.disconnect_from_effect_and_control(node);
            node.null_all_inputs(); // Node is now dead.
            self.defer_replacement(node, self.graph().new_node_2(self.common().plug()));
        }
    }

    /// Helper for no-op node.
    #[inline]
    pub unsafe fn visit_noop<const T: u32>(&self, node: Ptr<Node>, truncation: Truncation, restriction_type: Type)
    where
        Self: VisitUnused<T> + VisitUnop<T>,
    {
        if truncation.is_unused() {
            <Self as VisitUnused<T>>::visit_unused(self, node, UseInfo::none());
            return;
        }
        let representation = self.get_output_info_for_phi(self.type_of(node), truncation);
        <Self as VisitUnop<T>>::visit_unop(
            self,
            node,
            UseInfo::new(representation, truncation, TypeCheckKind::None, FeedbackSource::new()),
            representation,
            restriction_type,
        );
        if Self::lower::<T>() {
            self.defer_replacement(node, node.input_at(0));
        }
    }

    /// Helper for binops of the R x L -> O variety.
    #[inline]
    pub unsafe fn visit_binop_use_info<const T: u32>(
        &self,
        node: Ptr<Node>,
        left_use: UseInfo,
        right_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    ) where
        Self: ProcessInput<T> + SetOutput<T>,
    {
        // DCHECK_EQ(2, node->op()->value_input_count());
        <Self as ProcessInput<T>>::process_input(self, node, 0, left_use);
        <Self as ProcessInput<T>>::process_input(self, node, 1, right_use);
        <Self as SetOutput<T>>::set_output(self, node, output, restriction_type);
    }

    /// Helper for binops of the I x I -> O variety.
    #[inline]
    pub unsafe fn visit_binop<const T: u32>(
        &self,
        node: Ptr<Node>,
        input_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    ) where
        Self: VisitBinop<T>,
    {
        <Self as VisitBinop<T>>::visit_binop(self, node, input_use, input_use, output, restriction_type);
    }

    #[inline]
    pub unsafe fn visit_speculative_int32_binop<const T: u32>(&self, node: Ptr<Node>)
    where
        Self: VisitBinop<T>,
    {
        // DCHECK_EQ(2, node->op()->value_input_count());
        if self.both_inputs_are(node, Type::number_or_oddball()) {
            self.visit_binop::<T>(node, UseInfo::truncating_word32(), MachineRepresentation::Word32, Type::any());
            return;
        }
        let hint = number_operation_hint_of(node.op());
        self.visit_binop::<T>(
            node,
            checked_use_info_as_word32_from_hint(
                hint,
                IdentifyZeros::IdentifyZeros,
                Ptr::to(&mut FeedbackSource::new()),
            ),
            MachineRepresentation::Word32,
            Type::any(),
        );
    }

    /// Helper for unops of the I -> O variety.
    #[inline]
    pub unsafe fn visit_unop<const T: u32>(
        &self,
        node: Ptr<Node>,
        input_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    ) where
        Self: ProcessInput<T> + SetOutput<T>,
    {
        // DCHECK_EQ(1, node->op()->value_input_count());
        <Self as ProcessInput<T>>::process_input(self, node, 0, input_use);
        <Self as SetOutput<T>>::set_output(self, node, output, restriction_type);
    }

    /// Helper for leaf nodes.
    #[inline]
    pub unsafe fn visit_leaf<const T: u32>(&self, node: Ptr<Node>, output: MachineRepresentation)
    where
        Self: SetOutput<T>,
    {
        // DCHECK_EQ(0, node->InputCount());
        <Self as SetOutput<T>>::set_output(self, node, output, Type::any());
    }

    // Helpers for specific types of binops.

    #[inline]
    pub unsafe fn visit_float64_binop<const T: u32>(&self, node: Ptr<Node>)
    where
        Self: VisitBinop<T>,
    {
        self.visit_binop::<T>(
            node,
            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
            MachineRepresentation::Float64,
            Type::any(),
        );
    }

    #[inline]
    pub unsafe fn visit_int64_binop<const T: u32>(&self, node: Ptr<Node>)
    where
        Self: VisitBinop<T>,
    {
        self.visit_binop::<T>(
            node,
            UseInfo::word64(IdentifyZeros::DistinguishZeros),
            MachineRepresentation::Word64,
            Type::any(),
        );
    }

    #[inline]
    pub unsafe fn visit_word32_truncating_binop<const T: u32>(&self, node: Ptr<Node>)
    where
        Self: VisitBinop<T>,
    {
        self.visit_binop::<T>(node, UseInfo::truncating_word32(), MachineRepresentation::Word32, Type::any());
    }

    /// Helper for handling selects.
    #[inline]
    pub unsafe fn visit_select<const T: u32>(
        &self,
        node: Ptr<Node>,
        truncation: Truncation,
        lowering: Ptr<SimplifiedLowering>,
    ) where
        Self: ProcessInput<T> + SetOutput<T>,
    {
        // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
        <Self as ProcessInput<T>>::process_input(self, node, 0, UseInfo::bool());
        let output = self.get_output_info_for_phi(self.type_of(node), truncation);
        <Self as SetOutput<T>>::set_output(self, node, output, Type::any());
        if Self::lower::<T>() {
            // Update the select operator.
            let p = *select_parameters_of(node.op());
            if output != p.representation() {
                self.change_op(node, lowering.common().select(output, p.hint(), BranchSemantics::Unspecified));
            }
        }
        // Convert inputs to the output representation of this phi, pass the
        // truncation truncation along.
        let input_use = UseInfo::new(output, truncation, TypeCheckKind::None, FeedbackSource::new());
        <Self as ProcessInput<T>>::process_input(self, node, 1, input_use);
        <Self as ProcessInput<T>>::process_input(self, node, 2, input_use);
    }

    /// Helper for handling phis.
    #[inline]
    pub unsafe fn visit_phi<const T: u32>(
        &self,
        node: Ptr<Node>,
        truncation: Truncation,
        lowering: Ptr<SimplifiedLowering>,
    ) where
        Self: SetOutput<T> + ProcessInput<T>,
    {
        // If we already have a non-tagged representation set in the Phi node, it
        // does come from subgraphs using machine operators we introduced early in
        // the pipeline. In this case, we just keep the representation.
        let mut output = phi_representation_of(node.op());
        if matches!(output, MachineRepresentation::Tagged) {
            output = self.get_output_info_for_phi(self.type_of(node), truncation);
        }
        // Only set the output representation if not running with type
        // feedback. (Feedback typing will set the representation.)
        <Self as SetOutput<T>>::set_output(self, node, output, Type::any());
        let values = node.op().value_input_count();
        if Self::lower::<T>() {
            // Update the phi operator.
            if output != phi_representation_of(node.op()) {
                self.change_op(node, lowering.common().phi(output, values));
            }
        }
        // Convert inputs to the output representation of this phi, pass the
        // truncation along.
        let input_use = UseInfo::new(output, truncation, TypeCheckKind::None, FeedbackSource::new());
        let mut i: i32 = 0;
        while i < node.input_count() {
            <Self as ProcessInput<T>>::process_input(
                self,
                node,
                i,
                if i < values { input_use } else { UseInfo::none() },
            );
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn visit_object_is<const T: u32>(&self, node: Ptr<Node>, type_: Type, lowering: Ptr<SimplifiedLowering>)
    where
        Self: VisitUnop<T>,
    {
        let input_type = self.type_of(node.input_at(0));
        if input_type.is(type_) {
            <Self as VisitUnop<T>>::visit_unop(self, node, UseInfo::none(), MachineRepresentation::Bit, Type::any());
            if Self::lower::<T>() {
                self.defer_replacement(
                    node,
                    self.insert_type_override_for_verifier(
                        Ptr::to(&mut self.true_type()),
                        lowering.jsgraph().int32_constant(1),
                    ),
                );
            }
        } else {
            <Self as VisitUnop<T>>::visit_unop(
                self,
                node,
                UseInfo::any_tagged(),
                MachineRepresentation::Bit,
                Type::any(),
            );
            if Self::lower::<T>() && !input_type.maybe(type_) {
                self.defer_replacement(
                    node,
                    self.insert_type_override_for_verifier(
                        Ptr::to(&mut self.false_type()),
                        lowering.jsgraph().int32_constant(0),
                    ),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn visit_check<const T: u32>(&self, node: Ptr<Node>, type_: Type, lowering: Ptr<SimplifiedLowering>)
    where
        Self: VisitUnop<T>,
    {
        if self.input_is(node, type_) {
            <Self as VisitUnop<T>>::visit_unop(
                self,
                node,
                UseInfo::any_tagged(),
                MachineRepresentation::TaggedPointer,
                Type::any(),
            );
            if Self::lower::<T>() {
                self.defer_replacement(node, node.input_at(0));
            }
        } else {
            <Self as VisitUnop<T>>::visit_unop(
                self,
                node,
                UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                MachineRepresentation::TaggedPointer,
                Type::any(),
            );
        }
    }

    #[inline]
    pub unsafe fn visit_call<const T: u32>(&self, node: Ptr<Node>, lowering: Ptr<SimplifiedLowering>)
    where
        Self: ProcessInput<T> + SetOutput<T>,
    {
        let call_descriptor = call_descriptor_of(node.op());
        let params = call_descriptor.parameter_count() as i32;
        let value_input_count = node.op().value_input_count();
        // DCHECK_GT(value_input_count, 0);
        // DCHECK_GE(value_input_count, params);
        // The target of the call.
        <Self as ProcessInput<T>>::process_input(self, node, 0, UseInfo::any());
        // For the parameters (indexes [1, ..., params]), propagate representation
        // information from call descriptor.
        let mut i: i32 = 1;
        while i <= params {
            <Self as ProcessInput<T>>::process_input(
                self,
                node,
                i,
                truncating_use_info_from_representation(
                    call_descriptor.get_input_type(i as usize).representation(),
                    Ptr::to(&mut Type::any()),
                ),
            );
            i = i.wrapping_add(1);
        }
        // Rest of the value inputs.
        for i in params.wrapping_add(1)..value_input_count {
            <Self as ProcessInput<T>>::process_input(self, node, i, UseInfo::any_tagged());
        }
        // Effect and Control.
        if call_descriptor.return_count() > 0 {
            <Self as SetOutput<T>>::set_output(
                self,
                node,
                call_descriptor.get_return_type(0).representation(),
                Type::any(),
            );
        } else {
            <Self as SetOutput<T>>::set_output(self, node, MachineRepresentation::Tagged, Type::any());
        }
    }

    #[inline]
    pub unsafe fn visit_state_values<const T: u32>(&self, node: Ptr<Node>)
    where
        Self: SetOutput<T>,
    {
        // If the state_values' first input is the receiver, it needs to be converted
        // to tagged, such that we don't need to allocate when computing stack
        // traces.
        // TODO(nicohartmann): This is only relevant for lazy frames, but there is
        // currently no easy way to tell if a frame is eager or lazy; fix.
        let mut first_input_is_receiver = false;
        let range = node.uses();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            if matches!(use_.opcode(), IrOpcodeValue::FrameState) {
                let frame_state = FrameState::new(use_);
                match frame_state.frame_state_info().type_() {
                    FrameStateType::UnoptimizedFunction
                    | FrameStateType::JavaScriptBuiltinContinuation
                    | FrameStateType::JavaScriptBuiltinContinuationWithCatch => {
                        if use_.input_count() > FrameState::FRAME_STATE_PARAMETERS_INPUT
                            && use_.input_at(FrameState::FRAME_STATE_PARAMETERS_INPUT) == node
                        {
                            first_input_is_receiver = true;
                        }
                    }
                    _ => {}
                }
            }
            begin.inc();
        }
        if Self::propagate::<T>() {
            let mut i: i32 = 0;
            if first_input_is_receiver {
                i = i.wrapping_add(1);
            }
            while i < node.input_count() {
                if is_large_bigint(self.type_of(node.input_at(i))) {
                    // BigInt64s are rematerialized in deoptimization. The other BigInts
                    // must be rematerialized before deoptimization. By propagating an
                    // any_tagged use, the RepresentationChanger is going to insert the
                    // necessary conversions.
                } else if is_load_float16_array_element(node.input_at(i)) {
                    // Loads from Float16Arrays are raw bits as word16s but have the
                    // Number type, since not all archs have native float16
                    // representation. Rematerialize them as float64s in deoptimization.
                }
                i += 1;
            }
        } else if Self::lower::<T>() {
            let zone = self.jsgraph.zone();
            let types = zone.make(ZoneVector::<MachineType>::with_size(node.input_count() as usize, zone));
            let mut i: i32 = 0;
            if first_input_is_receiver {
                let receiver = node.input_at(0);
                self.convert_input(node, 0, UseInfo::any_tagged(), Type::invalid());
                *types.index_mut(i as usize).m() =
                    Self::deopt_machine_type_of(MachineRepresentation::Tagged, self.type_of(receiver));
                i = i.wrapping_add(1);
            }
            while i < node.input_count() {
                let input = node.input_at(i);
                let mut input_rep = self.get_info(input).representation();
                if is_large_bigint(self.type_of(input)) {
                    self.convert_input(node, i, UseInfo::any_tagged(), Type::invalid());
                } else if is_load_float16_array_element(input) {
                    self.convert_input(node, i, UseInfo::float64(), Type::invalid());
                    input_rep = MachineRepresentation::Float64;
                }
                *types.index_mut(i as usize).m() = Self::deopt_machine_type_of(input_rep, self.type_of(input));
                i += 1;
            }
            let mask = sparse_input_mask_of(node.op());
            self.change_op(node, self.common().typed_state_values(types, mask));
        }
        <Self as SetOutput<T>>::set_output(self, node, MachineRepresentation::Tagged, Type::any());
    }

    #[inline]
    pub unsafe fn visit_frame_state<const T: u32>(&self, node: FrameState)
    where
        Self: ProcessInput<T> + SetOutput<T>,
    {
        // DCHECK_EQ(5, node->op()->value_input_count());
        // DCHECK_EQ(1, OperatorProperties::get_frame_state_input_count(node->op()));
        // DCHECK_EQ(FrameState::kFrameStateInputCount, node->InputCount());
        <Self as ProcessInput<T>>::process_input(
            self,
            node.to_node_ptr(),
            FrameState::FRAME_STATE_PARAMETERS_INPUT,
            UseInfo::any_tagged(),
        );
        <Self as ProcessInput<T>>::process_input(
            self,
            node.to_node_ptr(),
            FrameState::FRAME_STATE_LOCALS_INPUT,
            UseInfo::any_tagged(),
        );
        // Accumulator is a special flower - we need to remember its type in
        // a singleton typed-state-values node (as if it was a singleton
        // state-values node).
        let mut accumulator = node.stack();
        if Self::propagate::<T>() {
            if !is_large_bigint(self.type_of(accumulator)) {
                is_load_float16_array_element(accumulator);
            }
        } else if Self::lower::<T>() {
            let mut accumulator_rep = self.get_info(accumulator).representation();
            let accumulator_type = self.type_of(accumulator);
            if is_large_bigint(accumulator_type) {
                self.convert_input(
                    node.to_node_ptr(),
                    FrameState::FRAME_STATE_STACK_INPUT,
                    UseInfo::any_tagged(),
                    Type::invalid(),
                );
                accumulator = node.stack();
            } else if is_load_float16_array_element(accumulator) {
                self.convert_input(
                    node.to_node_ptr(),
                    FrameState::FRAME_STATE_STACK_INPUT,
                    UseInfo::float64(),
                    Type::invalid(),
                );
                accumulator = node.stack();
                accumulator_rep = MachineRepresentation::Float64;
            }
            let zone = self.jsgraph.zone();
            if accumulator == self.jsgraph.optimized_out_constant().to_node_ptr() {
                node.base.base.replace_input(
                    FrameState::FRAME_STATE_STACK_INPUT,
                    self.jsgraph.single_dead_typed_state_values().to_node_ptr(),
                );
            } else {
                let types = zone.make(ZoneVector::<MachineType>::with_size(1, zone));
                *types.index_mut(0).m() = Self::deopt_machine_type_of(accumulator_rep, accumulator_type);
                node.base.base.replace_input(
                    FrameState::FRAME_STATE_STACK_INPUT,
                    self.jsgraph.graph().new_node_with_node(
                        self.common().typed_state_values(types, SparseInputMask::dense()),
                        node.stack(),
                    ),
                );
            }
        }
        <Self as ProcessInput<T>>::process_input(
            self,
            node.to_node_ptr(),
            FrameState::FRAME_STATE_CONTEXT_INPUT,
            UseInfo::any_tagged(),
        );
        <Self as ProcessInput<T>>::process_input(
            self,
            node.to_node_ptr(),
            FrameState::FRAME_STATE_FUNCTION_INPUT,
            UseInfo::any_tagged(),
        );
        <Self as ProcessInput<T>>::process_input(
            self,
            node.to_node_ptr(),
            FrameState::FRAME_STATE_OUTER_STATE_INPUT,
            UseInfo::any_tagged(),
        );
        <Self as SetOutput<T>>::set_output(self, node.to_node_ptr(), MachineRepresentation::Tagged, Type::any());
    }

    #[inline]
    pub unsafe fn visit_object_state<const T: u32>(&self, node: Ptr<Node>)
    where
        Self: SetOutput<T>,
    {
        if Self::propagate::<T>() {
            let mut i: i32 = 0;
            while i < node.input_count() {
                if !is_large_bigint(self.type_of(node.input_at(i))) {
                    is_load_float16_array_element(node.input_at(i));
                }
                i += 1;
            }
        } else if Self::lower::<T>() {
            let zone = self.jsgraph.zone();
            let types = zone.make(ZoneVector::<MachineType>::with_size(node.input_count() as usize, zone));
            let mut i: i32 = 0;
            while i < node.input_count() {
                let input = node.input_at(i);
                let mut input_rep = self.get_info(input).representation();
                if is_large_bigint(self.type_of(input)) {
                    self.convert_input(node, i, UseInfo::any_tagged(), Type::invalid());
                } else if is_load_float16_array_element(input) {
                    self.convert_input(node, i, UseInfo::float64(), Type::invalid());
                    input_rep = MachineRepresentation::Float64;
                }
                *types.index_mut(i as usize).m() = Self::deopt_machine_type_of(input_rep, self.type_of(input));
                i += 1;
            }
            self.change_op(node, self.common().typed_object_state(object_id_of(node.op()), types));
        }
        <Self as SetOutput<T>>::set_output(self, node, MachineRepresentation::Tagged, Type::any());
    }

    #[inline]
    pub unsafe fn visit_for_checked_int32_mul<const T: u32>(
        &self,
        node: Ptr<Node>,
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
        self.visit_binop::<T>(node, input_use, MachineRepresentation::Word32, restriction);
        if Self::lower::<T>() {
            self.change_op(node, self.simplified().checked_int32_mul(mz_mode));
        }
    }

    #[inline]
    pub unsafe fn visit_speculative_small_integer_additive_op<const T: u32>(
        &self,
        node: Ptr<Node>,
        truncation: Truncation,
        lowering: Ptr<SimplifiedLowering>,
    ) where
        Self: VisitUnused<T> + VisitBinop<T>,
    {
        let left_upper = self.get_upper_bound(node.input_at(0));
        let right_upper = self.get_upper_bound(node.input_at(1));
        if left_upper.is(self.type_cache.additive_safe_integer_or_minus_zero)
            && right_upper.is(self.type_cache.additive_safe_integer_or_minus_zero)
        {
            // Only eliminate the node if its typing rule can be satisfied, namely
            // that a safe integer is produced.
            if truncation.is_unused() {
                <Self as VisitUnused<T>>::visit_unused(self, node, UseInfo::none());
                return;
            }
            // If we know how to interpret the result or if the users only care
            // about the low 32-bits, we can truncate to Word32 do a wrapping
            // addition.
            if self.get_upper_bound(node).is(Type::signed32())
                || self.get_upper_bound(node).is(Type::unsigned32())
                || truncation.is_used_as_word32()
            {
                // => Int32Add/Sub
                self.visit_word32_truncating_binop::<T>(node);
                if Self::lower::<T>() {
                    self.change_to_pure_op(node, self.int32_op(node));
                }
                return;
            }
        }
        // Try to use type feedback.
        let hint = NumberOperationHint::SignedSmall;
        // DCHECK_EQ(hint, number_operation_hint_of(node->op()));
        let left_feedback_type = self.type_of(node.input_at(0));
        let right_feedback_type = self.type_of(node.input_at(1));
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
        let left_constraint_type: Type = if matches!(node.opcode(), IrOpcodeValue::SpeculativeSmallIntegerAdd) {
            Type::signed32_or_minus_zero()
        } else {
            Type::signed32()
        };
        if left_upper.is(left_constraint_type)
            && right_upper.is(Type::signed32_or_minus_zero())
            && (left_upper.is(Type::signed32()) || right_upper.is(Type::signed32()))
        {
            self.visit_binop::<T>(node, UseInfo::truncating_word32(), MachineRepresentation::Word32, restriction);
        } else {
            // If the output's truncation is identify-zeros, we can pass it
            // along. Moreover, if the operation is addition and we know the
            // right-hand side is not minus zero, we do not have to distinguish
            // between 0 and -0.
            let mut left_identify_zeros = truncation.identify_zeros();
            if matches!(node.opcode(), IrOpcodeValue::SpeculativeSmallIntegerAdd)
                && !right_feedback_type.maybe(Type::minus_zero())
            {
                left_identify_zeros = IdentifyZeros::IdentifyZeros;
            }
            let left_use =
                checked_use_info_as_word32_from_hint(hint, left_identify_zeros, Ptr::to(&mut FeedbackSource::new()));
            // For checked_int32_add and checked_int32_sub, we don't need to do
            // a minus zero check for the right hand side, since we already
            // know that the left hand side is a proper Signed32 value,
            // potentially guarded by a check.
            let right_use = checked_use_info_as_word32_from_hint(
                hint,
                IdentifyZeros::IdentifyZeros,
                Ptr::to(&mut FeedbackSource::new()),
            );
            <Self as VisitBinop<T>>::visit_binop(
                self,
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
                    node.op(),
                    left_feedback_type,
                    right_feedback_type,
                    self.type_cache,
                    self.graph_zone(),
                )
            {
                self.change_to_pure_op(node, self.int32_op(node));
            } else {
                self.change_to_int32_overflow_op(node);
            }
        }
    }

    #[inline]
    pub unsafe fn visit_speculative_additive_op<const T: u32>(
        &self,
        node: Ptr<Node>,
        truncation: Truncation,
        lowering: Ptr<SimplifiedLowering>,
    ) where
        Self: VisitBinop<T> + VisitUnused<T>,
    {
        if self.both_inputs_are(node, Type::integral32())
            || (self.both_inputs_are(node, Type::integral32_or_minus_zero())
                && truncation.identifies_zero_and_minus_zero())
        {
            if self.get_upper_bound(node).is(Type::signed32())
                || self.get_upper_bound(node).is(Type::unsigned32())
                || truncation.is_used_as_word32()
            {
                // => Int32Add/Sub
                self.visit_binop::<T>(node, UseInfo::truncating_word32(), MachineRepresentation::Word32, Type::any());
                if Self::lower::<T>() {
                    self.change_to_pure_op(node, self.int32_op(node));
                }
                return;
            }
        }
        if self.can_speculate_additive_safe_integer(node) {
            if truncation.is_unused() {
                if Self::lower::<T>() && self.type_of(node).is_none() {
                    self.defer_replacement(
                        node,
                        self.insert_unconditional_deopt(
                            node,
                            DeoptimizeReason::NotAdditiveSafeInteger,
                            Ptr::to(&mut FeedbackSource::new()),
                        ),
                    );
                    <Self as VisitUnused<T>>::visit_unused(self, node, UseInfo::none());
                    return;
                }
                <Self as VisitUnused<T>>::visit_unused(
                    self,
                    node,
                    UseInfo::checked_safe_int_truncating_word32(FeedbackSource::new()),
                );
                return;
            }
            if truncation.is_used_as_word32() && !self.type_of(node).is_none() {
                // This case handles addition where the result might be truncated to
                // word32. Even if the inputs might be larger than 2^32, we can safely
                // perform 32-bit addition *here* if the inputs are in the additive
                // safe range. We *must* propagate the checked_safe_int_truncating_word32
                // information. This is because we need to ensure that we deoptimize
                // if either input is not an integer, or not in the range.
                // => Int32Add/Sub
                self.visit_binop::<T>(
                    node,
                    UseInfo::checked_safe_int_truncating_word32(FeedbackSource::new()),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<T>() {
                    self.change_to_pure_op(node, self.int32_op(node));
                }
                return;
            }
            // The Word64 path is only profitable when at least one operand is
            // statically in the AdditiveSafeInteger range; otherwise the
            // checked_safe_int_as_word64 input conversion (range check + deopt) is
            // more expensive than a Float64 add. Use the static (pre-RETYPE)
            // type so the decision is consistent across PROPAGATE/RETYPE/LOWER.
            let lhs_type = NodeProperties::get_type(node.input_at(0));
            let rhs_type = NodeProperties::get_type(node.input_at(1));
            if lhs_type.is(self.type_cache.additive_safe_integer) || rhs_type.is(self.type_cache.additive_safe_integer)
            {
                // => AdditiveSafeIntegerAdd/Sub
                self.visit_binop::<T>(
                    node,
                    UseInfo::checked_safe_int_as_word64(FeedbackSource::new()),
                    MachineRepresentation::Word64,
                    self.type_cache.additive_safe_integer_feedback,
                );
                if Self::lower::<T>() {
                    self.change_op(node, self.additive_safe_integer_overflow_op(node));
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
            self.visit_binop::<T>(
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
                self.change_to_pure_op(node, self.float64_op(node));
            }
            return;
        }
        // Default case => Float64Add/Sub
        self.visit_binop::<T>(
            node,
            UseInfo::checked_number_or_oddball_as_float64(IdentifyZeros::DistinguishZeros, FeedbackSource::new()),
            MachineRepresentation::Float64,
            Type::number(),
        );
        if Self::lower::<T>() {
            self.change_to_pure_op(node, self.float64_op(node));
        }
    }

    #[inline]
    pub unsafe fn visit_speculative_number_modulus<const T: u32>(
        &self,
        node: Ptr<Node>,
        truncation: Truncation,
        lowering: Ptr<SimplifiedLowering>,
    ) where
        Self: VisitBinop<T>,
    {
        // Int32Mod/Uint32Mod silently return 0 for mod-by-zero. That is fine for
        // a plain word32 truncation (NaN | 0 == 0), but NOT when the caller
        // requested a safe-integer check: such a caller expects to see NaN so it
        // can deopt. Gate the integer shortcut on !check_safe_integer() when the
        // trigger is the truncation alone.
        if self.both_inputs_are(node, Type::unsigned32_or_minus_zero_or_nan())
            && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                || NodeProperties::get_type(node).is(Type::unsigned32()))
        {
            // => unsigned Uint32Mod
            self.visit_word32_truncating_binop::<T>(node);
            if Self::lower::<T>() {
                self.defer_replacement(node, lowering.uint32_mod(node));
            }
            return;
        }
        if self.both_inputs_are(node, Type::signed32_or_minus_zero_or_nan())
            && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                || NodeProperties::get_type(node).is(Type::signed32()))
        {
            // => signed Int32Mod
            self.visit_word32_truncating_binop::<T>(node);
            if Self::lower::<T>() {
                self.defer_replacement(node, lowering.int32_mod(node));
            }
            return;
        }
        // Try to use type feedback.
        let hint = number_operation_hint_of(node.op());
        // Handle the case when no uint32 checks on inputs are necessary
        // (but an overflow check is needed on the output).
        if self.both_inputs_are_unsigned32(node) {
            if matches!(hint, NumberOperationHint::SignedSmall) {
                self.visit_binop::<T>(
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::unsigned32(),
                );
                if Self::lower::<T>() {
                    self.change_to_uint32_overflow_op(node);
                }
                return;
            }
        }
        // Handle the case when no int32 checks on inputs are necessary
        // (but an overflow check is needed on the output).
        if self.both_inputs_are(node, Type::signed32()) {
            // If both the inputs the feedback are int32, use the overflow op.
            if matches!(hint, NumberOperationHint::SignedSmall) {
                self.visit_binop::<T>(
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::signed32(),
                );
                if Self::lower::<T>() {
                    self.change_to_int32_overflow_op(node);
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
            let lhs_use = checked_use_info_as_word32_from_hint(
                hint,
                truncation.identify_zeros(),
                Ptr::to(&mut FeedbackSource::new()),
            );
            let rhs_use = checked_use_info_as_word32_from_hint(
                hint,
                IdentifyZeros::IdentifyZeros,
                Ptr::to(&mut FeedbackSource::new()),
            );
            if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                <Self as VisitBinop<T>>::visit_binop(
                    self,
                    node,
                    lhs_use,
                    rhs_use,
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<T>() {
                    self.replace_with_value_node(node, lowering.int32_mod(node));
                }
            } else if self.both_inputs_are(node, Type::unsigned32_or_minus_zero_or_nan()) {
                let restriction: Type = if truncation.identifies_zero_and_minus_zero()
                    && self.type_of(node.input_at(0)).maybe(Type::minus_zero())
                {
                    Type::unsigned32_or_minus_zero()
                } else {
                    Type::unsigned32()
                };
                <Self as VisitBinop<T>>::visit_binop(
                    self,
                    node,
                    lhs_use,
                    rhs_use,
                    MachineRepresentation::Word32,
                    restriction,
                );
                if Self::lower::<T>() {
                    self.change_to_uint32_overflow_op(node);
                }
            } else {
                let restriction: Type = if truncation.identifies_zero_and_minus_zero()
                    && self.type_of(node.input_at(0)).maybe(Type::minus_zero())
                {
                    Type::signed32_or_minus_zero()
                } else {
                    Type::signed32()
                };
                <Self as VisitBinop<T>>::visit_binop(
                    self,
                    node,
                    lhs_use,
                    rhs_use,
                    MachineRepresentation::Word32,
                    restriction,
                );
                if Self::lower::<T>() {
                    self.change_to_int32_overflow_op(node);
                }
            }
            return;
        }
        if self.type_of(node.input_at(0)).is(Type::unsigned32())
            && self.type_of(node.input_at(1)).is(Type::unsigned32())
            && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                || NodeProperties::get_type(node).is(Type::unsigned32()))
        {
            self.visit_binop::<T>(node, UseInfo::truncating_word32(), MachineRepresentation::Word32, Type::number());
            if Self::lower::<T>() {
                self.defer_replacement(node, lowering.uint32_mod(node));
            }
            return;
        }
        if self.type_of(node.input_at(0)).is(Type::signed32())
            && self.type_of(node.input_at(1)).is(Type::signed32())
            && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                || NodeProperties::get_type(node).is(Type::signed32()))
        {
            self.visit_binop::<T>(node, UseInfo::truncating_word32(), MachineRepresentation::Word32, Type::number());
            if Self::lower::<T>() {
                self.defer_replacement(node, lowering.int32_mod(node));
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
            self,
            node,
            lhs_use,
            rhs_use,
            MachineRepresentation::Float64,
            Type::number(),
        );
        if Self::lower::<T>() {
            self.change_to_pure_op(node, self.float64_op(node));
        }
    }

    #[inline]
    pub unsafe fn visit_check_bounds<const T: u32>(&self, node: Ptr<Node>, lowering: Ptr<SimplifiedLowering>)
    where
        Self: VisitBinop<T>,
    {
        let p = check_bounds_parameters_of(node.op());
        let feedback = p.check_parameters().feedback();
        let index_type = self.type_of(node.input_at(0));
        let length_type = self.type_of(node.input_at(1));
        let allow_64_bit = bitand_4(p.flags(), check_bounds_flag::ALLOW64_BIT_BOUNDS).to_mask_type() != 0;
        // Conversions, if requested and needed, will be handled by the
        // representation changer, not by the lower-level Checked*Bounds operators.
        let new_flags =
            p.flags().without(BytecodeGraphBuilderFlags::from_flag(check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO));
        if length_type.is(Type::unsigned31()) {
            if index_type.is(Type::integral32())
                || (index_type.is(Type::integral32_or_minus_zero())
                    && bitand_4(p.flags(), check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO).to_mask_type() != 0)
            {
                // Map the values in the [-2^31,-1] range to the [2^31,2^32-1] range,
                // which will be considered out-of-bounds because the {length_type} is
                // limited to Unsigned31. This also converts -0 to 0.
                self.visit_binop::<T>(node, UseInfo::truncating_word32(), MachineRepresentation::Word32, Type::any());
                if Self::lower::<T>() {
                    if index_type.is_none()
                        || length_type.is_none()
                        || (index_type.min() >= 0.0 && index_type.max() < length_type.min())
                    {
                        // The bounds check is redundant if we already know that
                        // the index is within the bounds of [0.0, length[.
                        // TODO(neis): Move this into TypedOptimization?
                        if FlagValues::TURBO_TYPER_HARDENING.to_value() {
                            new_flags.bitor_assign(check_bounds_flag::ABORT_ON_OUT_OF_BOUNDS);
                        } else {
                            self.defer_replacement(node, NodeProperties::get_value_input(node, 0));
                            return;
                        }
                    }
                    self.change_op(node, self.simplified().checked_uint32_bounds(feedback, new_flags));
                }
            } else if bitand_4(p.flags(), check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO).to_mask_type() != 0 {
                if self.jsgraph.machine().is64() {
                    let index_use = UseInfo::checked_tagged_as_array_index(*feedback);
                    let bound_use: UseInfo = if allow_64_bit {
                        UseInfo::word64(IdentifyZeros::DistinguishZeros)
                    } else {
                        UseInfo::truncating_word32()
                    };
                    <Self as VisitBinop<T>>::visit_binop(
                        self,
                        node,
                        index_use,
                        bound_use,
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<T>() {
                        if allow_64_bit {
                            self.change_op(node, self.simplified().checked_uint64_bounds(feedback, new_flags));
                        } else {
                            let bound = node.input_at(1);
                            let zero_extended =
                                self.graph().new_node_with_node(lowering.machine().change_uint32_to_uint64(), bound);
                            node.replace_input(1, zero_extended);
                            self.change_op(node, self.simplified().checked_uint64_bounds(feedback, new_flags));
                        }
                    }
                } else {
                    <Self as VisitBinop<T>>::visit_binop(
                        self,
                        node,
                        UseInfo::checked_tagged_as_array_index(*feedback),
                        UseInfo::word(),
                        MachineType::PointerRepresentation(),
                        Type::any(),
                    );
                    if Self::lower::<T>() {
                        self.change_op(node, self.simplified().checked_uint32_bounds(feedback, new_flags));
                    }
                }
            } else {
                <Self as VisitBinop<T>>::visit_binop(
                    self,
                    node,
                    UseInfo::checked_signed32_as_word32(IdentifyZeros::DistinguishZeros, *feedback),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<T>() {
                    self.change_op(node, self.simplified().checked_uint32_bounds(feedback, new_flags));
                }
            }
        } else {
            check!(
                length_type.is(self.type_cache.positive_safe_integer),
                c"length_type.Is(type_cache_->kPositiveSafeInteger)"
            );
            check!(allow_64_bit, c"allow_64_bit");
            let zero_handling: IdentifyZeros =
                if bitand_4(p.flags(), check_bounds_flag::CONVERT_STRING_AND_MINUS_ZERO).to_mask_type() != 0 {
                    IdentifyZeros::IdentifyZeros
                } else {
                    IdentifyZeros::DistinguishZeros
                };
            <Self as VisitBinop<T>>::visit_binop(
                self,
                node,
                UseInfo::checked_signed64_as_word64(zero_handling, *feedback),
                UseInfo::word64(IdentifyZeros::DistinguishZeros),
                MachineRepresentation::Word64,
                Type::any(),
            );
            if Self::lower::<T>() {
                self.change_op(node, self.simplified().checked_uint64_bounds(feedback, new_flags));
            }
        }
    }

    #[inline]
    pub unsafe fn visit_fast_api_call<const T: u32>(&self, node: Ptr<Node>, lowering: Ptr<SimplifiedLowering>)
    where
        Self: ProcessInput<T> + SetOutput<T>,
    {
        let op_params = fast_api_call_parameters_of(node.op());
        // We only consider the first function signature here. In case of function
        // overloads, we only support the case of two functions that differ for one
        // argument, which must be a JSArray in one function and a TypedArray in the
        // other function, and both JSArrays and TypedArrays have the same UseInfo
        // UseInfo::any_tagged(). All the other argument types must match.
        let c_signature = op_params.c_function().signature;
        let c_arg_count = c_signature.argument_count() as i32;
        let call_descriptor = op_params.descriptor();
        // Arguments for CallApiCallbackOptimizedXXX builtin (including context)
        // plus JS arguments (including receiver).
        let slow_arg_count = call_descriptor.parameter_count() as i32;
        let value_input_count = node.op().value_input_count();
        check_eq!(
            FastApiCallNode::arity_for_argc(c_arg_count, slow_arg_count),
            value_input_count,
            c"FastApiCallNode::ArityForArgc(c_arg_count, slow_arg_count) == value_input_count"
        );
        FastApiCallNode::new(node);
        // Propagate representation information from TypeInfo.
        let mut cursor: i32 = 0;
        for i in 0..c_arg_count {
            let use_info = self.use_info_for_fast_api_call_argument(
                *c_signature.argument_info(i as u32),
                c_signature.get_int64_representation(),
                op_params.feedback(),
            );
            <Self as ProcessInput<T>>::process_input(self, node, cursor, use_info);
            cursor = cursor.wrapping_add(1);
        }
        // Callback data for fast call.
        // DCHECK_EQ(n.callback_data_index(), cursor);
        <Self as ProcessInput<T>>::process_input(self, node, cursor, UseInfo::any_tagged());
        cursor = cursor.wrapping_add(1);
        // The call code for the slow call.
        <Self as ProcessInput<T>>::process_input(self, node, cursor, UseInfo::any_tagged());
        cursor = cursor.wrapping_add(1);
        // For the slow builtin parameters (indexes [1, ..., params]), propagate
        // representation information from call descriptor.
        let mut i: i32 = 1;
        while i <= slow_arg_count {
            <Self as ProcessInput<T>>::process_input(
                self,
                node,
                cursor,
                truncating_use_info_from_representation(
                    call_descriptor.get_input_type(i as usize).representation(),
                    Ptr::to(&mut Type::any()),
                ),
            );
            cursor = cursor.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        // Visit frame state input as tagged.
        // DCHECK_EQ(n.FrameStateIndex(), cursor);
        <Self as ProcessInput<T>>::process_input(self, node, cursor, UseInfo::any_tagged());
        cursor = cursor.wrapping_add(1);
        // DCHECK_EQ(cursor, value_input_count);
        // Effect and Control.
        let return_type = *op_params.c_function().signature.return_info();
        match return_type.get_type() {
            c_type_info_type::BOOL => {
                <Self as SetOutput<T>>::set_output(self, node, MachineRepresentation::Bit, Type::any());
            }
            c_type_info_type::FLOAT32 => {
                <Self as SetOutput<T>>::set_output(self, node, MachineRepresentation::Float32, Type::any());
            }
            c_type_info_type::FLOAT64 => {
                <Self as SetOutput<T>>::set_output(self, node, MachineRepresentation::Float64, Type::any());
            }
            c_type_info_type::INT32 => {
                <Self as SetOutput<T>>::set_output(self, node, MachineRepresentation::Word32, Type::any());
            }
            c_type_info_type::INT64 | c_type_info_type::UINT64 => {
                if matches!(c_signature.get_int64_representation(), Int64Representation::BigInt) {
                    <Self as SetOutput<T>>::set_output(self, node, MachineRepresentation::Word64, Type::any());
                    return;
                }
                // DCHECK_EQ(c_signature->get_int64_representation(), CFunctionInfo::Int64Representation::kNumber);
                <Self as SetOutput<T>>::set_output(self, node, MachineRepresentation::Float64, Type::any());
            }
            c_type_info_type::SEQ_ONE_BYTE_STRING => {
                <Self as SetOutput<T>>::set_output(self, node, MachineRepresentation::Tagged, Type::any());
            }
            c_type_info_type::UINT32 => {
                <Self as SetOutput<T>>::set_output(self, node, MachineRepresentation::Word32, Type::any());
            }
            c_type_info_type::UINT8 => {
                <Self as SetOutput<T>>::set_output(self, node, MachineRepresentation::Word8, Type::any());
            }
            c_type_info_type::ANY => {
                // This type is only supposed to be used for parameters, not returns.
                unreachable!();
            }
            c_type_info_type::POINTER
            | c_type_info_type::API_OBJECT
            | c_type_info_type::V8_VALUE
            | c_type_info_type::VOID => {
                <Self as SetOutput<T>>::set_output(self, node, MachineRepresentation::Tagged, Type::any());
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn try_optimize_bigint64_shift<const T: u32>(
        &self,
        node: Ptr<Node>,
        truncation: Truncation,
        lowering: Ptr<SimplifiedLowering>,
    ) -> bool
    where
        Self: VisitBinop<T>,
    {
        // DCHECK(Is64());
        if !truncation.is_used_as_word64() {
            return false;
        }
        let input_type = self.get_upper_bound(node.input_at(0));
        let shift_amount_type = self.get_upper_bound(node.input_at(1));
        if !shift_amount_type.is_heap_constant() {
            return false;
        }
        let ref_ = shift_amount_type.as_heap_constant().ref_();
        if !ref_.is_bigint() {
            return false;
        }
        let bigint = ref_.as_bigint();
        let mut lossless = false;
        let mut shift_amount = bigint.as_int64(lossless.p());
        // We bail out if we cannot represent the shift amount correctly.
        if !lossless {
            return false;
        }
        // Canonicalize {shift_amount}.
        let mut is_shift_left = matches!(node.opcode(), IrOpcodeValue::SpeculativeBigIntShiftLeft);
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
                self,
                node,
                UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                UseInfo::any(),
                MachineRepresentation::Word64,
                Type::any(),
            );
            if Self::lower::<T>() {
                if shift_amount > 63 {
                    self.defer_replacement(node, self.jsgraph.int64_constant(0));
                } else if shift_amount == 0 {
                    self.defer_replacement(node, node.input_at(0));
                } else {
                    // DCHECK_GE(shift_amount, 1);
                    // DCHECK_LE(shift_amount, 63);
                    self.replace_with_pure_node(
                        node,
                        self.graph().new_node_with_2_nodes(
                            lowering.machine().word64_shl(),
                            node.input_at(0),
                            self.jsgraph.int64_constant(shift_amount),
                        ),
                    );
                }
            }
            return true;
        } else if input_type.is(Type::signed_bigint64()) {
            <Self as VisitBinop<T>>::visit_binop(
                self,
                node,
                UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                UseInfo::any(),
                MachineRepresentation::Word64,
                Type::any(),
            );
            if Self::lower::<T>() {
                if shift_amount > 63 {
                    self.replace_with_pure_node(
                        node,
                        self.graph().new_node_with_2_nodes(
                            lowering.machine().word64_sar(),
                            node.input_at(0),
                            self.jsgraph.int64_constant(63),
                        ),
                    );
                } else if shift_amount == 0 {
                    self.defer_replacement(node, node.input_at(0));
                } else {
                    // DCHECK_GE(shift_amount, 1);
                    // DCHECK_LE(shift_amount, 63);
                    self.replace_with_pure_node(
                        node,
                        self.graph().new_node_with_2_nodes(
                            lowering.machine().word64_sar(),
                            node.input_at(0),
                            self.jsgraph.int64_constant(shift_amount),
                        ),
                    );
                }
            }
            return true;
        } else if input_type.is(Type::unsigned_bigint64()) {
            <Self as VisitBinop<T>>::visit_binop(
                self,
                node,
                UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                UseInfo::any(),
                MachineRepresentation::Word64,
                Type::any(),
            );
            if Self::lower::<T>() {
                if shift_amount > 63 {
                    self.defer_replacement(node, self.jsgraph.int64_constant(0));
                } else if shift_amount == 0 {
                    self.defer_replacement(node, node.input_at(0));
                } else {
                    // DCHECK_GE(shift_amount, 1);
                    // DCHECK_LE(shift_amount, 63);
                    self.replace_with_pure_node(
                        node,
                        self.graph().new_node_with_2_nodes(
                            lowering.machine().word64_shr(),
                            node.input_at(0),
                            self.jsgraph.int64_constant(shift_amount),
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
    pub unsafe fn visit_js_wasm_call<const T: u32>(&self, node: Ptr<Node>, lowering: Ptr<SimplifiedLowering>)
    where
        Self: ProcessInput<T> + ProcessRemainingInputs<T> + SetOutput<T>,
    {
        // DCHECK_EQ(JSWasmCallNode::target_index(), 0);
        // DCHECK_EQ(JSWasmCallNode::receiver_index(), 1);
        // DCHECK_EQ(JSWasmCallNode::first_argument_index(), 2);
        let n = JSWasmCallNode::new(node);
        let params = n.parameters();
        let wasm_module = params.native_module().module();
        let wasm_signature = get_type_canonicalizer().lookup_function_signature(
            wasm_module.canonical_sig_id(wasm_module.functions.index(params.function_index() as usize).sig_index),
        );
        let wasm_arg_count = wasm_signature.parameter_count() as i32;
        // DCHECK_EQ(wasm_arg_count, params.arity_without_implicit_args());
        // DCHECK_EQ(wasm_arg_count, n.argument_count());
        // Visit JSFunction and Receiver nodes.
        <Self as ProcessInput<T>>::process_input(self, node, JSWasmCallNode::target_index(), UseInfo::any());
        <Self as ProcessInput<T>>::process_input(self, node, JSWasmCallNode::receiver_index(), UseInfo::any());
        // Propagate representation information from TypeInfo.
        for i in 0..wasm_arg_count {
            let input = n.argument(i);
            // DCHECK_NOT_NULL(input);
            let use_info = self.use_info_for_js_wasm_call_argument(
                input.to_node_ptr(),
                wasm_signature.get_param(i as usize),
                params.feedback(),
            );
            <Self as ProcessInput<T>>::process_input(self, node, JSCallOrConstructNode::argument_index(i), use_info);
        }
        // Visit value, context and frame state inputs as tagged.
        let first_effect_index = NodeProperties::first_effect_index(node);
        // DCHECK(first_effect_index > JSWasmCallNode::first_argument_index() + wasm_arg_count);
        let mut i = JSCallOrConstructNode::first_argument_index().wrapping_add(wasm_arg_count);
        while i < first_effect_index {
            <Self as ProcessInput<T>>::process_input(self, node, i, UseInfo::any_tagged());
            i += 1;
        }
        // Effect and Control.
        <Self as ProcessRemainingInputs<T>>::process_remaining_inputs(
            self,
            node,
            NodeProperties::first_effect_index(node),
        );
        if wasm_signature.return_count() == 1 {
            let return_type = wasm_signature.get_return(0);
            // DCHECK_IMPLIES(return_type.is_ref(), return_type.is_reference_to(wasm::GenericKind::EXTERN));
            let machine_type = Self::machine_type_for_wasm_return_type(return_type);
            <Self as SetOutput<T>>::set_output(
                self,
                node,
                machine_type.representation(),
                JSWasmCallNode::type_for_wasm_return_kind(return_type.kind()),
            );
        } else {
            // DCHECK_EQ(wasm_signature->return_count(), 0);
            <Self as SetOutput<T>>::set_output(self, node, MachineRepresentation::Tagged, Type::any());
        }
        // The actual lowering of JSWasmCall nodes happens later, in the subsequent
        // "wasm-inlining" phase.
    }

    #[inline]
    pub unsafe fn get_upper_bound(&self, node: Ptr<Node>) -> Type { NodeProperties::get_type(node) }

    #[inline]
    // DCHECK_EQ(1, node->op()->value_input_count());
    pub unsafe fn input_cannot_be(&self, node: Ptr<Node>, type_: Type) -> bool {
        !self.get_upper_bound(node.input_at(0)).maybe(type_)
    }

    #[inline]
    // DCHECK_EQ(1, node->op()->value_input_count());
    pub unsafe fn input_is(&self, node: Ptr<Node>, type_: Type) -> bool {
        self.get_upper_bound(node.input_at(0)).is(type_)
    }

    #[inline]
    pub unsafe fn both_inputs_are_signed32(&self, node: Ptr<Node>) -> bool {
        self.both_inputs_are(node, Type::signed32())
    }

    #[inline]
    pub unsafe fn both_inputs_are_unsigned32(&self, node: Ptr<Node>) -> bool {
        self.both_inputs_are(node, Type::unsigned32())
    }

    #[inline]
    // DCHECK_EQ(2, node->op()->value_input_count());
    pub unsafe fn both_inputs_are(&self, node: Ptr<Node>, type_: Type) -> bool {
        self.get_upper_bound(node.input_at(0)).is(type_) && self.get_upper_bound(node.input_at(1)).is(type_)
    }

    #[inline]
    pub unsafe fn is_node_representation_tagged(&self, node: Ptr<Node>) -> bool {
        let representation = self.get_info(node).representation();
        is_any_tagged(representation)
    }

    #[inline]
    // DCHECK_EQ(2, node->op()->value_input_count());
    pub unsafe fn one_input_cannot_be(&self, node: Ptr<Node>, type_: Type) -> bool {
        !self.get_upper_bound(node.input_at(0)).maybe(type_) || !self.get_upper_bound(node.input_at(1)).maybe(type_)
    }

    #[inline]
    pub unsafe fn change_to_dead_value(&self, node: Ptr<Node>, mut effect: Ptr<Node>, control: Ptr<Node>) {
        rt::dcheck!(self.type_of(node).is_none());
        // If the node is unreachable, insert an Unreachable node and mark the
        // value dead.
        // TODO(jarin,turbofan) Find a way to unify/merge this insertion with
        // insert_unreachable_if_necessary.
        effect = self.graph().new_node_with_2_nodes(self.common().unreachable(), effect, control);
        let unreachable = effect;
        let dead_value = self.common().dead_value(self.get_info(node).representation(), 1);
        node.replace_input(0, unreachable);
        node.trim_input_count(dead_value.value_input_count());
        replace_effect_control_uses(node, effect, control);
        self.change_op(node, dead_value);
    }

    /// This function is a generalization of change_to_pure_op. It can be used to
    /// replace a node that is part of the effect and control chain by a value-only
    /// node (one without effect or control outputs).
    #[inline]
    pub unsafe fn replace_with_value_node(&self, node: Ptr<Node>, replacement: Ptr<Node>) {
        rt::dcheck!(0 == replacement.op().effect_output_count());
        rt::dcheck!(0 == replacement.op().control_output_count());
        if node.op().effect_input_count() > 0 {
            rt::dcheck!(0 < node.op().control_input_count());
            if self.type_of(node).is_none() {
                self.change_to_dead_value(
                    node,
                    NodeProperties::get_effect_input(node, 0),
                    NodeProperties::get_control_input(node, 0),
                );
                return;
            }
            // DCHECK_EQ(0, node->op()->control_input_count());
        }
        self.defer_replacement(node, replacement);
    }

    #[inline]
    pub unsafe fn replace_with_pure_node(&self, node: Ptr<Node>, pure_node: Ptr<Node>) {
        rt::dcheck!(pure_node.op().has_property(OperatorProperty::Pure));
        self.replace_with_value_node(node, pure_node);
    }

    #[inline]
    pub unsafe fn change_to_pure_op(&self, node: Ptr<Node>, new_op: Ptr<Operator>) {
        rt::dcheck!(new_op.has_property(OperatorProperty::Pure));
        rt::dcheck!(new_op.value_input_count() == node.op().value_input_count());
        if node.op().effect_input_count() > 0 {
            rt::dcheck!(0 < node.op().control_input_count());
            let control = NodeProperties::get_control_input(node, 0);
            let effect = NodeProperties::get_effect_input(node, 0);
            if self.type_of(node).is_none() {
                self.change_to_dead_value(node, effect, control);
                return;
            }
            // Rewire the effect and control chains.
            node.trim_input_count(new_op.value_input_count());
            replace_effect_control_uses(node, effect, control);
            // DCHECK_EQ(0, node->op()->control_input_count());
        }
        self.change_op(node, new_op);
    }

    #[inline]
    pub unsafe fn change_unary_to_pure_binary_op(
        &self,
        node: Ptr<Node>,
        new_op: Ptr<Operator>,
        new_input_index: i32,
        new_input: Ptr<Node>,
    ) {
        rt::dcheck!(new_op.has_property(OperatorProperty::Pure));
        rt::dcheck!(new_op.value_input_count() == 2);
        rt::dcheck!(node.op().value_input_count() == 1);
        rt::dcheck!(0 <= new_input_index);
        rt::dcheck!(new_input_index <= 1);
        if node.op().effect_input_count() > 0 {
            rt::dcheck!(0 < node.op().control_input_count());
            let control = NodeProperties::get_control_input(node, 0);
            let effect = NodeProperties::get_effect_input(node, 0);
            if self.type_of(node).is_none() {
                self.change_to_dead_value(node, effect, control);
                return;
            }
            node.trim_input_count(node.op().value_input_count());
            replace_effect_control_uses(node, effect, control);
            // DCHECK_EQ(0, node->op()->control_input_count());
        }
        if new_input_index == 0 {
            node.insert_input(self.jsgraph.zone(), 0, new_input);
        } else {
            rt::dcheck!(new_input_index == 1);
            rt::dcheck!(node.input_count() == 1);
            node.append_input(self.jsgraph.zone(), new_input);
        }
        self.change_op(node, new_op);
    }

    /// Converts input {index} of {node} according to given UseInfo {use},
    /// assuming the type of the input is {input_type}. If {input_type} is null,
    /// it takes the input from the input node {type_of(node->input_at(index))}.
    #[inline]
    pub unsafe fn convert_input(&self, node: Ptr<Node>, index: i32, use_: UseInfo, mut input_type: Type) {
        // In the change phase, insert a change before the use if necessary.
        if matches!(use_.representation(), MachineRepresentation::None) {
            // No input requirement on the use.
            return;
        }
        let mut input = node.input_at(index);
        rt::dcheck!(!input.is_null());
        let input_info = self.get_info(input);
        let input_rep = input_info.representation();
        if input_rep != use_.representation() || !matches!(use_.type_check(), TypeCheckKind::None) {
            // Output representation doesn't match usage.
            if FlagValues::TRACE_REPRESENTATION.to_value() {
                printf(
                    c"  change: #%d:%s(@%d #%d:%s) ".p(),
                    rt::va!(node.id(), node.op().mnemonic(), index, input.id(), input.op().mnemonic()),
                );
            }
            if FlagValues::TRACE_REPRESENTATION.to_value() {
                printf(
                    c"from %s to %s:%s\n".p(),
                    rt::va!(
                        machine_repr_to_string(input_info.representation()),
                        machine_repr_to_string(use_.representation()),
                        use_.truncation().description()
                    ),
                );
            }
            if input_type.is_invalid() {
                input_type = self.type_of(input);
            } else {
                // This case is reached when convert_input is called for type_guard nodes
                // which explicitly set the {input_type} for their input. In order to
                // correctly verify the resulting graph, we have to preserve this
                // forced type for the verifier.
                rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::TypeGuard));
                input = self.insert_type_override_for_verifier(input_type.p(), input);
            }
            let n = self.changer.get_representation_for(input, input_rep, input_type, node, use_);
            node.replace_input(index, n);
        }
    }

    /// Marks node as a possible revisit since it is a use of input that will be
    /// visited before input is visited.
    #[inline]
    pub unsafe fn mark_as_possible_revisit(&self, node: Ptr<Node>, input: Ptr<Node>) {
        let mut it = self.might_need_revisit.find_mut(input.p());
        if eq(it, self.might_need_revisit.end_mut()) {
            rt::local!(t, pair<Ptr<Node>, NodeVector>);
            let mut t_2 = rt::room!(NodeVector);
            it = self
                .might_need_revisit
                .insert_pair_3({
                    t.construct_with_u1(input, {
                        t_2 = NodeVector::new(self.zone());
                        t_2.p()
                    });
                    t
                })
                .first;
        }
        it.arrow().second.push_back_copy(node.p());
        if FlagValues::TRACE_REPRESENTATION.to_value() {
            printf(
                c" Marking #%d: %s as needing revisit due to #%d: %s\n".p(),
                rt::va!(node.id(), node.op().mnemonic(), input.id(), input.op().mnemonic()),
            );
        }
    }

    #[inline]
    pub unsafe fn visit_return_propagate(&self, node: Ptr<Node>) {
        let first_effect_index = NodeProperties::first_effect_index(node);
        // Visit integer slot count to pop
        self.process_input(node, 0, UseInfo::truncating_word32());
        // Visit value, context and frame state inputs as tagged.
        for i in 1..first_effect_index {
            self.process_input(node, i, UseInfo::any_tagged());
        }
        // Only enqueue other inputs (effects, control).
        let mut i = first_effect_index;
        while i < node.input_count() {
            self.enqueue_input_with_use_info(node, i, UseInfo::none());
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn visit_unused_propagate(&self, node: Ptr<Node>, use_: UseInfo) {
        let first_effect_index = NodeProperties::first_effect_index(node);
        for i in 0..first_effect_index {
            self.process_input(node, i, use_);
        }
        self.process_remaining_inputs_propagate(node, first_effect_index);
        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
            trace!(c"disconnecting unused #%d:%s\n".p(), node.id(), node.op().mnemonic());
            self.disconnect_from_effect_and_control(node);
            node.null_all_inputs(); // Node is now dead.
            self.defer_replacement(node, self.graph().new_node_2(self.common().plug()));
        }
    }

    #[inline]
    pub unsafe fn visit_binop_use_info_propagate(
        &self,
        node: Ptr<Node>,
        left_use: UseInfo,
        right_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    ) {
        // DCHECK_EQ(2, node->op()->value_input_count());
        self.process_input(node, 0, left_use);
        self.process_input(node, 1, right_use);
        let mut i: i32 = 2;
        while i < node.input_count() {
            self.enqueue_input_with_use_info(node, i, UseInfo::none());
            i += 1;
        }
        self.set_output(node, output, restriction_type);
    }

    #[inline]
    pub unsafe fn visit_unop_propagate(
        &self,
        node: Ptr<Node>,
        input_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    ) {
        // DCHECK_EQ(1, node->op()->value_input_count());
        self.process_input(node, 0, input_use);
        self.process_remaining_inputs_propagate(node, 1);
        self.set_output(node, output, restriction_type);
    }

    /// Infer representation for phi-like nodes.
    #[inline]
    pub unsafe fn get_output_info_for_phi(&self, type_: Type, use_: Truncation) -> MachineRepresentation {
        // Compute the representation.
        if type_.is(Type::none()) {
            return MachineRepresentation::None;
        } else if type_.is(Type::signed32()) || type_.is(Type::unsigned32()) {
            return MachineRepresentation::Word32;
        } else if type_.is(Type::number_or_oddball()) && use_.is_used_as_word32() && !use_.check_safe_integer() {
            return MachineRepresentation::Word32;
        } else if type_.is(Type::boolean()) {
            return MachineRepresentation::Bit;
        } else if type_.is(Type::number_or_oddball()) && use_.truncates_oddball_and_bigint_to_number() {
            return MachineRepresentation::Float64;
        } else if type_.is(Type::union_(Type::signed_small(), Type::nan(), self.zone())) {
            // TODO(turbofan): For Phis that return either NaN or some Smi, it's
            // beneficial to not go all the way to double, unless the uses are
            // double uses. For tagging that just means some potentially expensive
            // allocation code; we might want to do the same for -0 as well?
            return MachineRepresentation::Tagged;
        } else if type_.is(TypeCache::get().additive_safe_integer_feedback) && is64() && use_.check_safe_integer() {
            return MachineRepresentation::Word64;
        } else if type_.is(Type::number()) {
            return MachineRepresentation::Float64;
        } else if type_.is(Type::bigint()) && is64() && use_.is_used_as_word64() {
            return MachineRepresentation::Word64;
        } else if type_.is(Type::external_pointer()) || type_.is(Type::sandboxed_pointer()) {
            return MachineType::PointerRepresentation();
        }
        MachineRepresentation::Tagged
    }

    #[inline]
    pub unsafe fn visit_call_propagate(&self, node: Ptr<Node>, lowering: Ptr<SimplifiedLowering>) {
        let call_descriptor = call_descriptor_of(node.op());
        let params = call_descriptor.parameter_count() as i32;
        let value_input_count = node.op().value_input_count();
        // DCHECK_GT(value_input_count, 0);
        // DCHECK_GE(value_input_count, params);
        // The target of the call.
        self.process_input(node, 0, UseInfo::any());
        // For the parameters (indexes [1, ..., params]), propagate representation
        // information from call descriptor.
        let mut i: i32 = 1;
        while i <= params {
            self.process_input(
                node,
                i,
                truncating_use_info_from_representation(
                    call_descriptor.get_input_type(i as usize).representation(),
                    Ptr::to(&mut Type::any()),
                ),
            );
            i = i.wrapping_add(1);
        }
        // Rest of the value inputs.
        for i in params.wrapping_add(1)..value_input_count {
            self.process_input(node, i, UseInfo::any_tagged());
        }
        // Effect and Control.
        self.process_remaining_inputs_propagate(node, value_input_count);
        if call_descriptor.return_count() > 0 {
            self.set_output(node, call_descriptor.get_return_type(0).representation(), Type::any());
        } else {
            self.set_output(node, MachineRepresentation::Tagged, Type::any());
        }
    }

    #[inline]
    pub unsafe fn mask_shift_operand(&self, node: Ptr<Node>, rhs_type: Type) {
        if !rhs_type.is(self.type_cache.zero_to_thirty_one) {
            let rhs = NodeProperties::get_value_input(node, 1);
            node.replace_input(
                1,
                self.graph().new_node_with_2_nodes(
                    self.jsgraph.machine().word32_and(),
                    rhs,
                    self.jsgraph.int32_constant(0x1F),
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn deopt_value_semantic_of(type_: Type) -> MachineSemantic {
        // We only need signedness to do deopt correctly.
        if type_.is(Type::signed32()) {
            MachineSemantic::Int32
        } else if type_.is(Type::unsigned32()) {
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
            if type_.is(Type::signed_bigint64()) {
                return MachineType::SignedBigInt64();
            }
            if type_.is(Type::unsigned_bigint64()) {
                return MachineType::UnsignedBigInt64();
            }
            if type_.is(Type::bigint()) {
                return MachineType::AnyTagged();
            }
            rt::dcheck!(type_.is(TypeCache::get().safe_integer));
            return MachineType::with_representation(rep, MachineSemantic::Int64);
        }
        let machine_type = MachineType::with_representation(rep, Self::deopt_value_semantic_of(type_));
        rt::dcheck!(
            !matches!(machine_type.representation(), MachineRepresentation::Word32)
                || (matches!(machine_type.semantic(), MachineSemantic::Int32)
                    || matches!(machine_type.semantic(), MachineSemantic::Uint32))
        );
        rt::dcheck!(!matches!(machine_type.representation(), MachineRepresentation::Bit) || type_.is(Type::boolean()));
        machine_type
    }

    #[inline]
    pub unsafe fn visit_state_values_propagate(&self, node: Ptr<Node>) {
        // If the state_values' first input is the receiver, it needs to be converted
        // to tagged, such that we don't need to allocate when computing stack
        // traces.
        // TODO(nicohartmann): This is only relevant for lazy frames, but there is
        // currently no easy way to tell if a frame is eager or lazy; fix.
        let mut first_input_is_receiver = false;
        let range = node.uses();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            if matches!(use_.opcode(), IrOpcodeValue::FrameState) {
                let frame_state = FrameState::new(use_);
                match frame_state.frame_state_info().type_() {
                    FrameStateType::UnoptimizedFunction
                    | FrameStateType::JavaScriptBuiltinContinuation
                    | FrameStateType::JavaScriptBuiltinContinuationWithCatch => {
                        if use_.input_count() > FrameState::FRAME_STATE_PARAMETERS_INPUT
                            && use_.input_at(FrameState::FRAME_STATE_PARAMETERS_INPUT) == node
                        {
                            first_input_is_receiver = true;
                        }
                    }
                    _ => {}
                }
            }
            begin.inc();
        }
        if Self::propagate::<{ Phase::PROPAGATE as u32 }>() {
            let mut i: i32 = 0;
            if first_input_is_receiver {
                self.enqueue_input_with_use_info(node, i, UseInfo::any_tagged());
                i = i.wrapping_add(1);
            }
            while i < node.input_count() {
                if is_large_bigint(self.type_of(node.input_at(i))) {
                    // BigInt64s are rematerialized in deoptimization. The other BigInts
                    // must be rematerialized before deoptimization. By propagating an
                    // any_tagged use, the RepresentationChanger is going to insert the
                    // necessary conversions.
                    self.enqueue_input_with_use_info(node, i, UseInfo::any_tagged());
                } else if is_load_float16_array_element(node.input_at(i)) {
                    // Loads from Float16Arrays are raw bits as word16s but have the
                    // Number type, since not all archs have native float16
                    // representation. Rematerialize them as float64s in deoptimization.
                    self.enqueue_input_with_use_info(node, i, UseInfo::float64());
                } else {
                    self.enqueue_input_with_use_info(node, i, UseInfo::any());
                }
                i += 1;
            }
        } else if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
            let zone = self.jsgraph.zone();
            let types = zone.make(ZoneVector::<MachineType>::with_size(node.input_count() as usize, zone));
            let mut i: i32 = 0;
            if first_input_is_receiver {
                let receiver = node.input_at(0);
                self.convert_input(node, 0, UseInfo::any_tagged(), Type::invalid());
                *types.index_mut(i as usize).m() =
                    Self::deopt_machine_type_of(MachineRepresentation::Tagged, self.type_of(receiver));
                i = i.wrapping_add(1);
            }
            while i < node.input_count() {
                let input = node.input_at(i);
                let mut input_rep = self.get_info(input).representation();
                if is_large_bigint(self.type_of(input)) {
                    self.convert_input(node, i, UseInfo::any_tagged(), Type::invalid());
                } else if is_load_float16_array_element(input) {
                    self.convert_input(node, i, UseInfo::float64(), Type::invalid());
                    input_rep = MachineRepresentation::Float64;
                }
                *types.index_mut(i as usize).m() = Self::deopt_machine_type_of(input_rep, self.type_of(input));
                i += 1;
            }
            let mask = sparse_input_mask_of(node.op());
            self.change_op(node, self.common().typed_state_values(types, mask));
        }
        self.set_output(node, MachineRepresentation::Tagged, Type::any());
    }

    #[inline]
    pub unsafe fn visit_frame_state_propagate(&self, node: FrameState) {
        // DCHECK_EQ(5, node->op()->value_input_count());
        // DCHECK_EQ(1, OperatorProperties::get_frame_state_input_count(node->op()));
        // DCHECK_EQ(FrameState::kFrameStateInputCount, node->InputCount());
        self.process_input(node.to_node_ptr(), FrameState::FRAME_STATE_PARAMETERS_INPUT, UseInfo::any_tagged());
        self.process_input(node.to_node_ptr(), FrameState::FRAME_STATE_LOCALS_INPUT, UseInfo::any_tagged());
        // Accumulator is a special flower - we need to remember its type in
        // a singleton typed-state-values node (as if it was a singleton
        // state-values node).
        let mut accumulator = node.stack();
        if Self::propagate::<{ Phase::PROPAGATE as u32 }>() {
            if is_large_bigint(self.type_of(accumulator)) {
                self.enqueue_input_with_use_info(
                    node.to_node_ptr(),
                    FrameState::FRAME_STATE_STACK_INPUT,
                    UseInfo::any_tagged(),
                );
            } else if is_load_float16_array_element(accumulator) {
                self.enqueue_input_with_use_info(
                    node.to_node_ptr(),
                    FrameState::FRAME_STATE_STACK_INPUT,
                    UseInfo::float64(),
                );
            } else {
                self.enqueue_input_with_use_info(
                    node.to_node_ptr(),
                    FrameState::FRAME_STATE_STACK_INPUT,
                    UseInfo::any(),
                );
            }
        } else if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
            let mut accumulator_rep = self.get_info(accumulator).representation();
            let accumulator_type = self.type_of(accumulator);
            if is_large_bigint(accumulator_type) {
                self.convert_input(
                    node.to_node_ptr(),
                    FrameState::FRAME_STATE_STACK_INPUT,
                    UseInfo::any_tagged(),
                    Type::invalid(),
                );
                accumulator = node.stack();
            } else if is_load_float16_array_element(accumulator) {
                self.convert_input(
                    node.to_node_ptr(),
                    FrameState::FRAME_STATE_STACK_INPUT,
                    UseInfo::float64(),
                    Type::invalid(),
                );
                accumulator = node.stack();
                accumulator_rep = MachineRepresentation::Float64;
            }
            let zone = self.jsgraph.zone();
            if accumulator == self.jsgraph.optimized_out_constant().to_node_ptr() {
                node.base.base.replace_input(
                    FrameState::FRAME_STATE_STACK_INPUT,
                    self.jsgraph.single_dead_typed_state_values().to_node_ptr(),
                );
            } else {
                let types = zone.make(ZoneVector::<MachineType>::with_size(1, zone));
                *types.index_mut(0).m() = Self::deopt_machine_type_of(accumulator_rep, accumulator_type);
                node.base.base.replace_input(
                    FrameState::FRAME_STATE_STACK_INPUT,
                    self.jsgraph.graph().new_node_with_node(
                        self.common().typed_state_values(types, SparseInputMask::dense()),
                        node.stack(),
                    ),
                );
            }
        }
        self.process_input(node.to_node_ptr(), FrameState::FRAME_STATE_CONTEXT_INPUT, UseInfo::any_tagged());
        self.process_input(node.to_node_ptr(), FrameState::FRAME_STATE_FUNCTION_INPUT, UseInfo::any_tagged());
        self.process_input(node.to_node_ptr(), FrameState::FRAME_STATE_OUTER_STATE_INPUT, UseInfo::any_tagged());
        self.set_output(node.to_node_ptr(), MachineRepresentation::Tagged, Type::any());
    }

    #[inline]
    pub unsafe fn visit_object_state_propagate(&self, node: Ptr<Node>) {
        if Self::propagate::<{ Phase::PROPAGATE as u32 }>() {
            let mut i: i32 = 0;
            while i < node.input_count() {
                if is_large_bigint(self.type_of(node.input_at(i))) {
                    self.enqueue_input_with_use_info(node, i, UseInfo::any_tagged());
                } else if is_load_float16_array_element(node.input_at(i)) {
                    self.enqueue_input_with_use_info(node, i, UseInfo::float64());
                } else {
                    self.enqueue_input_with_use_info(node, i, UseInfo::any());
                }
                i += 1;
            }
        } else if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
            let zone = self.jsgraph.zone();
            let types = zone.make(ZoneVector::<MachineType>::with_size(node.input_count() as usize, zone));
            let mut i: i32 = 0;
            while i < node.input_count() {
                let input = node.input_at(i);
                let mut input_rep = self.get_info(input).representation();
                if is_large_bigint(self.type_of(input)) {
                    self.convert_input(node, i, UseInfo::any_tagged(), Type::invalid());
                } else if is_load_float16_array_element(input) {
                    self.convert_input(node, i, UseInfo::float64(), Type::invalid());
                    input_rep = MachineRepresentation::Float64;
                }
                *types.index_mut(i as usize).m() = Self::deopt_machine_type_of(input_rep, self.type_of(input));
                i += 1;
            }
            self.change_op(node, self.common().typed_object_state(object_id_of(node.op()), types));
        }
        self.set_output(node, MachineRepresentation::Tagged, Type::any());
    }

    #[inline]
    pub unsafe fn int32_op(&self, node: Ptr<Node>) -> Ptr<Operator> { self.changer.int32_operator_for(node.opcode()) }

    #[inline]
    pub unsafe fn int32_overflow_op(&self, node: Ptr<Node>) -> Ptr<Operator> {
        self.changer.int32_overflow_operator_for(node.opcode())
    }

    #[inline]
    pub unsafe fn additive_safe_integer_overflow_op(&self, node: Ptr<Node>) -> Ptr<Operator> {
        self.changer.additive_safe_integer_overflow_operator_for(node.opcode())
    }

    #[inline]
    pub unsafe fn int64_op(&self, node: Ptr<Node>) -> Ptr<Operator> { self.changer.int64_operator_for(node.opcode()) }

    #[inline]
    pub unsafe fn int64_overflow_op(&self, node: Ptr<Node>) -> Ptr<Operator> {
        self.changer.int64_overflow_operator_for(node.opcode())
    }

    #[inline]
    pub unsafe fn bigint_op(&self, node: Ptr<Node>) -> Ptr<Operator> { self.changer.bigint_operator_for(node.opcode()) }

    #[inline]
    pub unsafe fn uint32_op(&self, node: Ptr<Node>) -> Ptr<Operator> { self.changer.uint32_operator_for(node.opcode()) }

    #[inline]
    pub unsafe fn uint32_overflow_op(&self, node: Ptr<Node>) -> Ptr<Operator> {
        self.changer.uint32_overflow_operator_for(node.opcode())
    }

    #[inline]
    pub unsafe fn float64_op(&self, node: Ptr<Node>) -> Ptr<Operator> {
        self.changer.float64_operator_for(node.opcode())
    }

    #[inline]
    pub unsafe fn write_barrier_kind_for(
        &self,
        base_taggedness: BaseTaggedness,
        field_representation: MachineRepresentation,
        field_type: Type,
        value_representation: MachineRepresentation,
        value: Ptr<Node>,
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
            if field_type.is(Type::boolean_or_null_or_undefined())
                || value_type.is(Type::boolean_or_null_or_undefined())
            {
                // Write barriers are not necessary when storing true, false, null or
                // undefined, because these special oddballs are always in the root set.
                return WriteBarrierKind::NoWriteBarrier;
            }
            if value_type.is_heap_constant() {
                let mut root_index = RootIndex::UndefinedValue;
                let roots_table = self.jsgraph.isolate().roots_table();
                if roots_table.is_root_handle(value_type.as_heap_constant().value(), root_index.p()) {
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
            if ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(&m) {
                if is_smi_double(*ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(&m)) {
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
        &self,
        base_taggedness: BaseTaggedness,
        field_representation: MachineRepresentation,
        field_offset: i32,
        field_type: Type,
        value_representation: MachineRepresentation,
        value: Ptr<Node>,
    ) -> WriteBarrierKind {
        let mut write_barrier_kind =
            self.write_barrier_kind_for(base_taggedness, field_representation, field_type, value_representation, value);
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
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph.graph() }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.jsgraph.common() }

    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.jsgraph.simplified() }

    #[inline]
    pub unsafe fn change_to_int32_overflow_op(&self, node: Ptr<Node>) {
        self.change_op(node, self.int32_overflow_op(node));
    }

    #[inline]
    pub unsafe fn change_to_uint32_overflow_op(&self, node: Ptr<Node>) {
        self.change_op(node, self.uint32_overflow_op(node));
    }

    #[inline]
    pub unsafe fn can_speculate_additive_safe_integer(&self, node: Ptr<Node>) -> bool {
        if !FlagValues::TURBOFAN_ADDITIVE_SAFE_INT_FEEDBACK.to_value() {
            return false;
        }
        matches!(number_operation_hint_of(node.op()), NumberOperationHint::AdditiveSafeInteger)
    }

    #[inline]
    pub unsafe fn use_info_for_fast_api_call_argument(
        &self,
        type_: CTypeInfo,
        repr: Int64Representation,
        feedback: Ptr<FeedbackSource>,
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
    pub unsafe fn visit_fast_api_call_propagate(&self, node: Ptr<Node>, lowering: Ptr<SimplifiedLowering>) {
        let op_params = fast_api_call_parameters_of(node.op());
        // We only consider the first function signature here. In case of function
        // overloads, we only support the case of two functions that differ for one
        // argument, which must be a JSArray in one function and a TypedArray in the
        // other function, and both JSArrays and TypedArrays have the same UseInfo
        // UseInfo::any_tagged(). All the other argument types must match.
        let c_signature = op_params.c_function().signature;
        let c_arg_count = c_signature.argument_count() as i32;
        let call_descriptor = op_params.descriptor();
        // Arguments for CallApiCallbackOptimizedXXX builtin (including context)
        // plus JS arguments (including receiver).
        let slow_arg_count = call_descriptor.parameter_count() as i32;
        let value_input_count = node.op().value_input_count();
        check_eq!(
            FastApiCallNode::arity_for_argc(c_arg_count, slow_arg_count),
            value_input_count,
            c"FastApiCallNode::ArityForArgc(c_arg_count, slow_arg_count) == value_input_count"
        );
        FastApiCallNode::new(node);
        // Propagate representation information from TypeInfo.
        let mut cursor: i32 = 0;
        for i in 0..c_arg_count {
            let use_info = self.use_info_for_fast_api_call_argument(
                *c_signature.argument_info(i as u32),
                c_signature.get_int64_representation(),
                op_params.feedback(),
            );
            self.process_input(node, cursor, use_info);
            cursor = cursor.wrapping_add(1);
        }
        // Callback data for fast call.
        // DCHECK_EQ(n.callback_data_index(), cursor);
        self.process_input(node, cursor, UseInfo::any_tagged());
        cursor = cursor.wrapping_add(1);
        // The call code for the slow call.
        self.process_input(node, cursor, UseInfo::any_tagged());
        cursor = cursor.wrapping_add(1);
        // For the slow builtin parameters (indexes [1, ..., params]), propagate
        // representation information from call descriptor.
        let mut i: i32 = 1;
        while i <= slow_arg_count {
            self.process_input(
                node,
                cursor,
                truncating_use_info_from_representation(
                    call_descriptor.get_input_type(i as usize).representation(),
                    Ptr::to(&mut Type::any()),
                ),
            );
            cursor = cursor.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        // Visit frame state input as tagged.
        // DCHECK_EQ(n.FrameStateIndex(), cursor);
        self.process_input(node, cursor, UseInfo::any_tagged());
        cursor = cursor.wrapping_add(1);
        // DCHECK_EQ(cursor, value_input_count);
        // Effect and Control.
        self.process_remaining_inputs_propagate(node, value_input_count);
        let return_type = *op_params.c_function().signature.return_info();
        match return_type.get_type() {
            c_type_info_type::BOOL => {
                self.set_output(node, MachineRepresentation::Bit, Type::any());
            }
            c_type_info_type::FLOAT32 => {
                self.set_output(node, MachineRepresentation::Float32, Type::any());
            }
            c_type_info_type::FLOAT64 => {
                self.set_output(node, MachineRepresentation::Float64, Type::any());
            }
            c_type_info_type::INT32 => {
                self.set_output(node, MachineRepresentation::Word32, Type::any());
            }
            c_type_info_type::INT64 | c_type_info_type::UINT64 => {
                if matches!(c_signature.get_int64_representation(), Int64Representation::BigInt) {
                    self.set_output(node, MachineRepresentation::Word64, Type::any());
                    return;
                }
                // DCHECK_EQ(c_signature->get_int64_representation(), CFunctionInfo::Int64Representation::kNumber);
                self.set_output(node, MachineRepresentation::Float64, Type::any());
            }
            c_type_info_type::SEQ_ONE_BYTE_STRING => {
                self.set_output(node, MachineRepresentation::Tagged, Type::any());
            }
            c_type_info_type::UINT32 => {
                self.set_output(node, MachineRepresentation::Word32, Type::any());
            }
            c_type_info_type::UINT8 => {
                self.set_output(node, MachineRepresentation::Word8, Type::any());
            }
            c_type_info_type::ANY => {
                // This type is only supposed to be used for parameters, not returns.
                unreachable!();
            }
            c_type_info_type::POINTER
            | c_type_info_type::API_OBJECT
            | c_type_info_type::V8_VALUE
            | c_type_info_type::VOID => {
                self.set_output(node, MachineRepresentation::Tagged, Type::any());
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn machine_type_for_wasm_return_type(type_: CanonicalValueType) -> MachineType {
        match type_.kind() {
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
        &self,
        input: Ptr<Node>,
        type_: CanonicalValueType,
        feedback: Ptr<FeedbackSource>,
    ) -> UseInfo {
        // If the input type is a Number or Oddball, we can directly convert the
        // input into the Wasm native type of the argument. If not, we return
        // UseInfo::any_tagged to signal that WasmWrapperGraphBuilder will need to
        // add Nodes to perform the conversion (in WasmWrapperGraphBuilder::from_js).
        match type_.kind() {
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
    pub unsafe fn visit_node_lower(&self, node: Ptr<Node>, truncation: Truncation, lowering: Ptr<SimplifiedLowering>) {
        self.tick_counter.tick_and_maybe_enter_safepoint();
        if Self::lower::<{ Phase::LOWER as u32 }>() {
            // Kill non-effectful operations that have a None-type input and are thus
            // dead code. Otherwise we might end up lowering the operation in a way,
            // e.g. by replacing it with a constant, that cuts the dependency on a
            // deopting operation (the producer of the None type), possibly resulting
            // in a nonsense schedule.
            if node.op().effect_output_count() == 0
                && node.op().control_output_count() == 0
                && !matches!(node.opcode(), IrOpcodeValue::DeadValue)
                && !matches!(node.opcode(), IrOpcodeValue::StateValues)
                && !matches!(node.opcode(), IrOpcodeValue::FrameState)
                && !matches!(node.opcode(), IrOpcodeValue::Phi)
            {
                rt::object!(SmallVector<Ptr<Node>, 2>, dead_inputs = <SmallVector<Ptr<Node>, 2>>::construct());
                let mut i: i32 = 0;
                while i < node.op().value_input_count() {
                    let input = node.input_at(i);
                    if self.type_of(input).is_none() {
                        dead_inputs.push_back(input);
                    }
                    i += 1;
                }
                if dead_inputs.size() > 0 {
                    let input_count = dead_inputs.size() as i32;
                    for i in 0..input_count {
                        node.replace_input(i, *dead_inputs.index_mut(i as usize));
                    }
                    node.trim_input_count(input_count);
                    self.change_op(node, self.common().dead_value(self.get_info(node).representation(), input_count));
                    self.get_info(node).set_feedback_type(Type::none());
                    return;
                }
            } else {
                // If any of the node's inputs is Type::None(), we turn it into an
                // Unreachable, but keep all value inputs.
                rt::object!(SmallVector<Ptr<Node>, 2>, dead_inputs = <SmallVector<Ptr<Node>, 2>>::construct());
                if node.op().value_output_count() > 0
                    && node.op().control_output_count() == 0
                    && !matches!(node.opcode(), IrOpcodeValue::Phi)
                    && !matches!(node.opcode(), IrOpcodeValue::DeadValue)
                    && !matches!(node.opcode(), IrOpcodeValue::StateValues)
                    && !matches!(node.opcode(), IrOpcodeValue::FrameState)
                {
                    let mut i: i32 = 0;
                    while i < node.op().value_input_count() {
                        let input = node.input_at(i);
                        if self.type_of(input).is_none() {
                            dead_inputs.push_back(input);
                        }
                        i += 1;
                    }
                    let dead_input_count = dead_inputs.size() as i32;
                    if dead_input_count > 0 {
                        // This node is already unreachable, so handle it depending on
                        // control edge.
                        if node.op().control_input_count() > 0 {
                            let effect_input = NodeProperties::get_effect_input(node, 0);
                            let control_input = NodeProperties::get_control_input(node, 0);
                            let unreachable = self.graph().new_node_with_2_nodes(
                                self.common().unreachable(),
                                effect_input,
                                control_input,
                            );
                            replace_effect_control_uses(node, unreachable, control_input);
                            // Now turn this node into a DeadValue.
                            for i in 0..dead_input_count {
                                node.replace_input(i, *dead_inputs.index_mut(i as usize));
                            }
                            node.trim_input_count(dead_input_count);
                            self.change_op(
                                node,
                                self.common().dead_value(self.get_info(node).representation(), dead_input_count),
                            );
                            return;
                        }
                    }
                }
                self.insert_unreachable_if_necessary(node);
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
        if node.op().value_input_count() > 0 && node.op().has_property(OperatorProperty::Pure) && truncation.is_unused()
        {
            self.visit_unused::<{ Phase::LOWER as u32 }>(node, UseInfo::none());
            return;
        }
        match node.opcode() {
            // ------------------------------------------------------------------
            // Common operators.
            // ------------------------------------------------------------------
            IrOpcodeValue::Start => {
                // We use Start as a terminator for the frame state chain, so even
                // tho Start doesn't really produce a value, we have to say Tagged
                // here, otherwise the input conversion will fail.
                self.visit_leaf::<{ Phase::LOWER as u32 }>(node, MachineRepresentation::Tagged);
            }
            IrOpcodeValue::Parameter => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::none(),
                    self.linkage().get_parameter_type(parameter_index_of(node.op())).representation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::Int32Constant => {
                // DCHECK_EQ(0, node->InputCount());
                self.set_output_lower(node, MachineRepresentation::Word32, Type::any());
                // DCHECK(NodeProperties::GetType(node).Is(Type::machine()));
                if self.verification_enabled() {
                    // During lowering, SimplifiedLowering generates Int32Constants which
                    // need to be treated differently by the verifier than the
                    // Int32Constants introduced explicitly in machine graphs. To be able
                    // to distinguish them, we record those that are being visited here
                    // because they were generated before SimplifiedLowering.
                    if Self::propagate::<{ Phase::LOWER as u32 }>() {
                        self.verifier.record_machine_uses_of_constant(node, node.uses());
                    }
                }
            }
            IrOpcodeValue::Int64Constant => {
                self.visit_leaf::<{ Phase::LOWER as u32 }>(node, MachineRepresentation::Word64);
            }
            IrOpcodeValue::ExternalConstant => {
                self.visit_leaf::<{ Phase::LOWER as u32 }>(node, MachineType::PointerRepresentation());
            }
            IrOpcodeValue::NumberConstant => {
                let value = *op_parameter::<f64, OpEqualToF64, OpHashF64>(node.op());
                let mut value_as_int: i32 = 0;
                if double_to_smi_integer(value, value_as_int.p()) {
                    self.visit_leaf::<{ Phase::LOWER as u32 }>(node, MachineRepresentation::TaggedSigned);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        let smi = bit_cast::<isize, _>(Ptr::to(&mut Smi::from_int(value_as_int)));
                        let constant = self.insert_type_override_for_verifier(
                            Ptr::to(&mut NodeProperties::get_type(node)),
                            lowering.jsgraph().int_ptr_constant(smi),
                        );
                        self.defer_replacement(node, constant);
                    }
                    return;
                }
                self.visit_leaf::<{ Phase::LOWER as u32 }>(node, MachineRepresentation::Tagged);
            }
            IrOpcodeValue::HeapConstant => {
                self.visit_leaf::<{ Phase::LOWER as u32 }>(node, MachineRepresentation::TaggedPointer);
            }
            IrOpcodeValue::TrustedHeapConstant => {
                self.visit_leaf::<{ Phase::LOWER as u32 }>(node, MachineRepresentation::TaggedPointer);
            }
            IrOpcodeValue::PointerConstant => {
                self.visit_leaf::<{ Phase::LOWER as u32 }>(node, MachineType::PointerRepresentation());
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    let value = *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(node.op());
                    self.defer_replacement(node, lowering.jsgraph().int_ptr_constant(value));
                }
            }
            IrOpcodeValue::Branch => {
                let p = branch_parameters_of(node.op());
                if matches!(p.semantics(), BranchSemantics::Machine) {
                    // If this is a machine branch, the condition is a machine operator,
                    // so we enter machine branch here.
                    self.process_input_lower(node, 0, UseInfo::any());
                } else {
                    // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
                    self.process_input_lower(node, 0, UseInfo::bool());
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_op(node, self.common().branch(p.hint(), BranchSemantics::Machine));
                    }
                }
                self.enqueue_input(node, NodeProperties::first_control_index(node));
            }
            IrOpcodeValue::Switch => {
                self.process_input_lower(node, 0, UseInfo::truncating_word32());
                self.enqueue_input(node, NodeProperties::first_control_index(node));
            }
            IrOpcodeValue::Select => {
                let p = select_parameters_of(node.op());
                if matches!(p.semantics(), BranchSemantics::Machine) {
                    // If this is a machine select, all inputs are machine operators.
                    self.process_input_lower(node, 0, UseInfo::any());
                    self.process_input_lower(node, 1, UseInfo::any());
                    self.process_input_lower(node, 2, UseInfo::any());
                    self.set_output_lower(node, p.representation(), Type::any());
                } else {
                    self.visit_select::<{ Phase::LOWER as u32 }>(node, truncation, lowering);
                }
            }
            IrOpcodeValue::Phi => {
                self.visit_phi::<{ Phase::LOWER as u32 }>(node, truncation, lowering);
            }
            IrOpcodeValue::Call => {
                self.visit_call::<{ Phase::LOWER as u32 }>(node, lowering);
            }
            IrOpcodeValue::Assert => {
                let p = assert_parameters_of(node.op());
                if matches!(p.semantics(), BranchSemantics::Machine) {
                    // If this is a machine condition already, we don't need to do
                    // anything.
                    self.process_input_lower(node, 0, UseInfo::any());
                } else {
                    // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
                    self.process_input_lower(node, 0, UseInfo::bool());
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_op(
                            node,
                            self.common().assert(BranchSemantics::Machine, p.condition_string(), p.file(), p.line()),
                        );
                    }
                }
                self.enqueue_input(node, NodeProperties::first_control_index(node));
            }
            // ------------------------------------------------------------------
            // JavaScript operators.
            // ------------------------------------------------------------------
            IrOpcodeValue::JSToNumber | IrOpcodeValue::JSToNumberConvertBigInt | IrOpcodeValue::JSToNumeric => {
                // DCHECK(NodeProperties::GetType(node).Is(Type::Union(Type::BigInt(), Type::number_or_oddball(),
                //     graph()->zone())));
                self.visit_inputs_lower(node);
                // TODO(bmeurer): Optimize somewhat based on input type?
                if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                    self.set_output_lower(node, MachineRepresentation::Word32, Type::any());
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        lowering.do_js_to_number_or_numeric_truncates_to_word32(node, self.p());
                    }
                } else if truncation.truncates_oddball_and_bigint_to_number() {
                    self.set_output_lower(node, MachineRepresentation::Float64, Type::any());
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        lowering.do_js_to_number_or_numeric_truncates_to_float64(node, self.p());
                    }
                } else {
                    self.set_output_lower(node, MachineRepresentation::Tagged, Type::any());
                }
            }
            IrOpcodeValue::JSToBigInt | IrOpcodeValue::JSToBigIntConvertNumber => {
                self.visit_inputs_lower(node);
                self.set_output_lower(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            // ------------------------------------------------------------------
            // Simplified operators.
            // ------------------------------------------------------------------
            IrOpcodeValue::ToBoolean => {
                if truncation.is_used_as_bool() {
                    self.process_input_lower(node, 0, UseInfo::bool());
                    self.set_output_lower(node, MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    self.visit_inputs_lower(node);
                    self.set_output_lower(node, MachineRepresentation::TaggedPointer, Type::any());
                }
            }
            IrOpcodeValue::BooleanNot => {
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    let input_info = self.get_info(node.input_at(0));
                    if matches!(input_info.representation(), MachineRepresentation::Bit) {
                        // boolean_not(x: kRepBit) => Word32Equal(x, #0)
                        node.append_input(self.jsgraph.zone(), self.jsgraph.int32_constant(0));
                        self.change_op(node, lowering.machine().word32_equal());
                    } else if can_be_tagged_pointer(input_info.representation()) {
                        // boolean_not(x: kRepTagged) => TaggedEqual(x, #false)
                        node.append_input(self.jsgraph.zone(), self.jsgraph.false_constant().to_node_ptr());
                        self.change_op(node, lowering.machine().tagged_equal());
                    } else {
                        // DCHECK(type_of(node->input_at(0)).is_none());
                        self.defer_replacement(node, lowering.jsgraph().int32_constant(0));
                    }
                } else {
                    // No input representation requirement; adapt during lowering.
                    self.process_input_lower(node, 0, UseInfo::any_truncating_to_bool());
                    self.set_output_lower(node, MachineRepresentation::Bit, Type::any());
                }
            }
            IrOpcodeValue::NumberEqual => {
                let lhs_type = self.type_of(node.input_at(0));
                let rhs_type = self.type_of(node.input_at(1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass IdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                // For equality we also handle the case that one side is non-zero, in
                // which case we allow to truncate NaN to 0 on the other side.
                if (lhs_type.is(Type::unsigned32_or_minus_zero()) && rhs_type.is(Type::unsigned32_or_minus_zero()))
                    || (lhs_type.is(Type::unsigned32_or_minus_zero_or_nan())
                        && rhs_type.is(Type::unsigned32_or_minus_zero_or_nan())
                        && self.one_input_cannot_be(node, self.type_cache.zeroish))
                {
                    // => unsigned Int32Cmp
                    self.visit_binop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_op(node, self.uint32_op(node));
                    }
                    return;
                }
                if (lhs_type.is(Type::signed32_or_minus_zero()) && rhs_type.is(Type::signed32_or_minus_zero()))
                    || (lhs_type.is(Type::signed32_or_minus_zero_or_nan())
                        && rhs_type.is(Type::signed32_or_minus_zero_or_nan())
                        && self.one_input_cannot_be(node, self.type_cache.zeroish))
                {
                    // => signed Int32Cmp
                    self.visit_binop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_op(node, self.int32_op(node));
                    }
                    return;
                }
                if lhs_type.is(Type::boolean()) && rhs_type.is(Type::boolean()) {
                    self.visit_binop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::bool(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_op(node, lowering.machine().word32_equal());
                    }
                    return;
                }
                // => Float64Cmp
                self.visit_binop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.change_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberLessThan | IrOpcodeValue::NumberLessThanOrEqual => {
                let lhs_type = self.type_of(node.input_at(0));
                let rhs_type = self.type_of(node.input_at(1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass IdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                if lhs_type.is(Type::unsigned32_or_minus_zero()) && rhs_type.is(Type::unsigned32_or_minus_zero()) {
                    // => unsigned Int32Cmp
                    self.visit_binop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_op(node, self.uint32_op(node));
                    }
                } else if lhs_type.is(Type::signed32_or_minus_zero()) && rhs_type.is(Type::signed32_or_minus_zero()) {
                    // => signed Int32Cmp
                    self.visit_binop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_op(node, self.int32_op(node));
                    }
                } else {
                    // => Float64Cmp
                    self.visit_binop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_op(node, self.float64_op(node));
                    }
                }
            }
            IrOpcodeValue::SpeculativeSmallIntegerAdd | IrOpcodeValue::SpeculativeSmallIntegerSubtract => {
                self.visit_speculative_small_integer_additive_op::<{ Phase::LOWER as u32 }>(node, truncation, lowering);
            }
            IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract
            | IrOpcodeValue::SpeculativeNumberAdd
            | IrOpcodeValue::SpeculativeNumberSubtract => {
                self.visit_speculative_additive_op::<{ Phase::LOWER as u32 }>(node, truncation, lowering);
            }
            IrOpcodeValue::SpeculativeNumberLessThan
            | IrOpcodeValue::SpeculativeNumberLessThanOrEqual
            | IrOpcodeValue::SpeculativeNumberEqual => {
                let lhs_type = self.type_of(node.input_at(0));
                let rhs_type = self.type_of(node.input_at(1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass IdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                if lhs_type.is(Type::unsigned32_or_minus_zero()) && rhs_type.is(Type::unsigned32_or_minus_zero()) {
                    // => unsigned Int32Cmp
                    self.visit_binop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_to_pure_op(node, self.uint32_op(node));
                    }
                    return;
                } else if lhs_type.is(Type::signed32_or_minus_zero()) && rhs_type.is(Type::signed32_or_minus_zero()) {
                    // => signed Int32Cmp
                    self.visit_binop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_to_pure_op(node, self.int32_op(node));
                    }
                    return;
                } else if lhs_type.is(Type::boolean()) && rhs_type.is(Type::boolean()) {
                    self.visit_binop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::bool(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_to_pure_op(node, self.int32_op(node));
                    }
                    return;
                }
                // Try to use type feedback.
                let hint = number_operation_hint_of(node.op());
                match hint {
                    NumberOperationHint::SignedSmall => {
                        if Self::propagate::<{ Phase::LOWER as u32 }>() {
                            self.visit_binop::<{ Phase::LOWER as u32 }>(
                                node,
                                checked_use_info_as_word32_from_hint(
                                    hint,
                                    IdentifyZeros::IdentifyZeros,
                                    Ptr::to(&mut FeedbackSource::new()),
                                ),
                                MachineRepresentation::Bit,
                                Type::any(),
                            );
                        } else if Self::retype::<{ Phase::LOWER as u32 }>() {
                            self.set_output_lower(node, MachineRepresentation::Bit, Type::any());
                        } else {
                            // DCHECK(lower<T>());
                            let lhs = node.input_at(0);
                            let rhs = node.input_at(1);
                            if self.is_node_representation_tagged(lhs) && self.is_node_representation_tagged(rhs) {
                                self.visit_binop::<{ Phase::LOWER as u32 }>(
                                    node,
                                    UseInfo::checked_signed_small_as_tagged_signed(
                                        FeedbackSource::new(),
                                        IdentifyZeros::IdentifyZeros,
                                    ),
                                    MachineRepresentation::Bit,
                                    Type::any(),
                                );
                                self.change_to_pure_op(node, self.changer.tagged_signed_operator_for(node.opcode()));
                            } else {
                                self.visit_binop::<{ Phase::LOWER as u32 }>(
                                    node,
                                    checked_use_info_as_word32_from_hint(
                                        hint,
                                        IdentifyZeros::IdentifyZeros,
                                        Ptr::to(&mut FeedbackSource::new()),
                                    ),
                                    MachineRepresentation::Bit,
                                    Type::any(),
                                );
                                self.change_to_pure_op(node, self.int32_op(node));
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
                        self.visit_binop::<{ Phase::LOWER as u32 }>(
                            node,
                            checked_use_info_as_float64_from_hint(
                                hint,
                                Ptr::to(&mut FeedbackSource::new()),
                                IdentifyZeros::IdentifyZeros,
                            ),
                            MachineRepresentation::Bit,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.change_to_pure_op(node, self.float64_op(node));
                        }
                    }
                }
            }
            IrOpcodeValue::NumberAdd | IrOpcodeValue::NumberSubtract => {
                if self.type_of(node.input_at(0)).is(self.type_cache.additive_safe_integer_or_minus_zero)
                    && self.type_of(node.input_at(1)).is(self.type_cache.additive_safe_integer_or_minus_zero)
                    && (self.type_of(node).is(Type::signed32())
                        || self.type_of(node).is(Type::unsigned32())
                        || truncation.is_used_as_word32())
                {
                    // => Int32Add/Sub
                    self.visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_to_pure_op(node, self.int32_op(node));
                    }
                } else if self.jsgraph.machine().is64()
                    && self.both_inputs_are(node, self.type_cache.safe_integer)
                    && self.get_upper_bound(node).is(self.type_cache.safe_integer)
                {
                    // => Int64Add/Sub
                    self.visit_int64_binop::<{ Phase::LOWER as u32 }>(node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_to_pure_op(node, self.int64_op(node));
                    }
                } else {
                    // => Float64Add/Sub
                    self.visit_float64_binop::<{ Phase::LOWER as u32 }>(node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_to_pure_op(node, self.float64_op(node));
                    }
                }
            }
            IrOpcodeValue::SpeculativeNumberMultiply => {
                if self.both_inputs_are(node, Type::integral32())
                    && (NodeProperties::get_type(node).is(Type::signed32())
                        || NodeProperties::get_type(node).is(Type::unsigned32())
                        || (truncation.is_used_as_word32()
                            && NodeProperties::get_type(node).is(self.type_cache.safe_integer_or_minus_zero)))
                {
                    // Multiply reduces to Int32Mul if the inputs are integers, and
                    // (a) the output is either known to be Signed32, or
                    // (b) the output is known to be Unsigned32, or
                    // (c) the uses are truncating and the result is in the safe
                    //     integer range.
                    self.visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_to_pure_op(node, self.int32_op(node));
                    }
                    return;
                }
                // Try to use type feedback.
                let hint = number_operation_hint_of(node.op());
                let input0_type = self.type_of(node.input_at(0));
                let input1_type = self.type_of(node.input_at(1));
                // Handle the case when no int32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if self.both_inputs_are(node, Type::signed32()) {
                    // If both inputs and feedback are int32, use the overflow op.
                    if matches!(hint, NumberOperationHint::SignedSmall) {
                        self.visit_for_checked_int32_mul::<{ Phase::LOWER as u32 }>(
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
                    self.visit_for_checked_int32_mul::<{ Phase::LOWER as u32 }>(
                        node,
                        truncation,
                        input0_type,
                        input1_type,
                        checked_use_info_as_word32_from_hint(
                            hint,
                            IdentifyZeros::DistinguishZeros,
                            Ptr::to(&mut FeedbackSource::new()),
                        ),
                    );
                    return;
                }
                // Checked float64 x float64 => float64
                self.visit_binop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::checked_number_or_oddball_as_float64(
                        IdentifyZeros::DistinguishZeros,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.change_to_pure_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberMultiply => {
                if self.type_of(node.input_at(0)).is(Type::integral32())
                    && self.type_of(node.input_at(1)).is(Type::integral32())
                    && (self.type_of(node).is(Type::signed32())
                        || self.type_of(node).is(Type::unsigned32())
                        || (truncation.is_used_as_word32()
                            && self.type_of(node).is(self.type_cache.safe_integer_or_minus_zero)))
                {
                    // Multiply reduces to Int32Mul if the inputs are integers, and
                    // (a) the output is either known to be Signed32, or
                    // (b) the output is known to be Unsigned32, or
                    // (c) the uses are truncating and the result is in the safe
                    //     integer range.
                    self.visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_to_pure_op(node, self.int32_op(node));
                    }
                    return;
                }
                // Number x Number => Float64Mul
                self.visit_float64_binop::<{ Phase::LOWER as u32 }>(node);
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.change_to_pure_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::SpeculativeNumberDivide => {
                // Int32Div/Uint32Div silently return 0 for div-by-zero (instead of
                // producing ±Infinity/NaN). That is fine for a plain word32
                // truncation, but NOT when the caller requested a safe-integer
                // check: such a caller expects to see the non-integer result so it
                // can deopt. Gate the integer shortcut on !check_safe_integer() when
                // the trigger is the truncation alone.
                if self.both_inputs_are_unsigned32(node)
                    && truncation.is_used_as_word32()
                    && !truncation.check_safe_integer()
                {
                    // => unsigned Uint32Div
                    self.visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(node, lowering.uint32_div(node));
                    }
                    return;
                }
                if self.both_inputs_are_signed32(node) {
                    if NodeProperties::get_type(node).is(Type::signed32()) {
                        // => signed Int32Div
                        self.visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(node);
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.defer_replacement(node, lowering.int32_div(node));
                        }
                        return;
                    }
                    if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                        // => signed Int32Div
                        self.visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(node);
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.defer_replacement(node, lowering.int32_div(node));
                        }
                        return;
                    }
                }
                // Try to use type feedback.
                let hint = number_operation_hint_of(node.op());
                // Handle the case when no uint32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if self.both_inputs_are_unsigned32(node) {
                    if matches!(hint, NumberOperationHint::SignedSmall) {
                        self.visit_binop::<{ Phase::LOWER as u32 }>(
                            node,
                            UseInfo::truncating_word32(),
                            MachineRepresentation::Word32,
                            Type::unsigned32(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.change_to_uint32_overflow_op(node);
                        }
                        return;
                    }
                }
                // Handle the case when no int32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if self.both_inputs_are_signed32(node) {
                    // If both the inputs the feedback are int32, use the overflow op.
                    if matches!(hint, NumberOperationHint::SignedSmall) {
                        self.visit_binop::<{ Phase::LOWER as u32 }>(
                            node,
                            UseInfo::truncating_word32(),
                            MachineRepresentation::Word32,
                            Type::signed32(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.change_to_int32_overflow_op(node);
                        }
                        return;
                    }
                }
                if matches!(hint, NumberOperationHint::SignedSmall | NumberOperationHint::SignedSmallInputs) {
                    // If the result is truncated, we only need to check the inputs.
                    if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                        self.visit_binop::<{ Phase::LOWER as u32 }>(
                            node,
                            checked_use_info_as_word32_from_hint(
                                hint,
                                IdentifyZeros::DistinguishZeros,
                                Ptr::to(&mut FeedbackSource::new()),
                            ),
                            MachineRepresentation::Word32,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.replace_with_value_node(node, lowering.int32_div(node));
                        }
                        return;
                    } else if !matches!(hint, NumberOperationHint::SignedSmallInputs) {
                        self.visit_binop::<{ Phase::LOWER as u32 }>(
                            node,
                            checked_use_info_as_word32_from_hint(
                                hint,
                                IdentifyZeros::DistinguishZeros,
                                Ptr::to(&mut FeedbackSource::new()),
                            ),
                            MachineRepresentation::Word32,
                            Type::signed32(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.change_to_int32_overflow_op(node);
                        }
                        return;
                    }
                }
                // default case => Float64Div
                self.visit_binop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::checked_number_or_oddball_as_float64(
                        IdentifyZeros::DistinguishZeros,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.change_to_pure_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberDivide => {
                // See speculative_number_divide: Int32Div/Uint32Div map div-by-zero to
                // 0, losing ±Infinity/NaN, which is only acceptable for a plain
                // word32 truncation — not when a safe-integer check is required.
                if self.type_of(node.input_at(0)).is(Type::unsigned32())
                    && self.type_of(node.input_at(1)).is(Type::unsigned32())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || self.type_of(node).is(Type::unsigned32()))
                {
                    // => unsigned Uint32Div
                    self.visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(node, lowering.uint32_div(node));
                    }
                    return;
                }
                if self.type_of(node.input_at(0)).is(Type::signed32())
                    && self.type_of(node.input_at(1)).is(Type::signed32())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || self.type_of(node).is(Type::signed32()))
                {
                    // => signed Int32Div
                    self.visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(node, lowering.int32_div(node));
                    }
                    return;
                }
                // Number x Number => Float64Div
                self.visit_float64_binop::<{ Phase::LOWER as u32 }>(node);
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.change_to_pure_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::Unsigned32Divide => {
                check!(
                    self.type_of(node.input_at(0)).is(Type::unsigned32()),
                    c"TypeOf(node->InputAt(0)).Is(Type::Unsigned32())"
                );
                check!(
                    self.type_of(node.input_at(1)).is(Type::unsigned32()),
                    c"TypeOf(node->InputAt(1)).Is(Type::Unsigned32())"
                );
                // => unsigned Uint32Div
                self.visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(node);
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.defer_replacement(node, lowering.uint32_div(node));
                }
            }
            IrOpcodeValue::SpeculativeNumberModulus => {
                self.visit_speculative_number_modulus::<{ Phase::LOWER as u32 }>(node, truncation, lowering);
            }
            IrOpcodeValue::NumberModulus => {
                let lhs_type = self.type_of(node.input_at(0));
                let rhs_type = self.type_of(node.input_at(1));
                // Int32Mod/Uint32Mod silently return 0 for mod-by-zero. That is fine
                // for a plain word32 truncation (NaN | 0 == 0), but NOT when the
                // caller requested a safe-integer check: such a caller expects to see
                // NaN so it can deopt. Gate the integer shortcut on
                // !check_safe_integer() when the trigger is the truncation alone.
                if lhs_type.is(Type::unsigned32_or_minus_zero_or_nan())
                    && rhs_type.is(Type::unsigned32_or_minus_zero_or_nan())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || self.type_of(node).is(Type::unsigned32()))
                {
                    // => unsigned Uint32Mod
                    self.visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(node, lowering.uint32_mod(node));
                    }
                    return;
                }
                if lhs_type.is(Type::signed32_or_minus_zero_or_nan())
                    && rhs_type.is(Type::signed32_or_minus_zero_or_nan())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || self.type_of(node).is(Type::signed32())
                        || (truncation.identifies_zero_and_minus_zero()
                            && self.type_of(node).is(Type::signed32_or_minus_zero())))
                {
                    // => signed Int32Mod
                    self.visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(node, lowering.int32_mod(node));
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
                self.visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    node,
                    lhs_use,
                    rhs_use,
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.change_to_pure_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberBitwiseOr | IrOpcodeValue::NumberBitwiseXor | IrOpcodeValue::NumberBitwiseAnd => {
                self.visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(node);
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.change_op(node, self.int32_op(node));
                }
            }
            IrOpcodeValue::SpeculativeNumberBitwiseOr
            | IrOpcodeValue::SpeculativeNumberBitwiseXor
            | IrOpcodeValue::SpeculativeNumberBitwiseAnd => {
                self.visit_speculative_int32_binop::<{ Phase::LOWER as u32 }>(node);
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.change_to_pure_op(node, self.int32_op(node));
                }
            }
            IrOpcodeValue::NumberShiftLeft => {
                let rhs_type = self.get_upper_bound(node.input_at(1));
                self.visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.mask_shift_operand(node, rhs_type);
                    self.change_to_pure_op(node, lowering.machine().word32_shl());
                }
            }
            IrOpcodeValue::SpeculativeNumberShiftLeft => {
                if self.both_inputs_are(node, Type::number_or_oddball()) {
                    let rhs_type = self.get_upper_bound(node.input_at(1));
                    self.visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.mask_shift_operand(node, rhs_type);
                        self.change_to_pure_op(node, lowering.machine().word32_shl());
                    }
                    return;
                }
                let hint = number_operation_hint_of(node.op());
                let rhs_type = self.get_upper_bound(node.input_at(1));
                self.visit_binop::<{ Phase::LOWER as u32 }>(
                    node,
                    checked_use_info_as_word32_from_hint(
                        hint,
                        IdentifyZeros::IdentifyZeros,
                        Ptr::to(&mut FeedbackSource::new()),
                    ),
                    MachineRepresentation::Word32,
                    Type::signed32(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.mask_shift_operand(node, rhs_type);
                    self.change_to_pure_op(node, lowering.machine().word32_shl());
                }
            }
            IrOpcodeValue::NumberShiftRight => {
                let rhs_type = self.get_upper_bound(node.input_at(1));
                self.visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.mask_shift_operand(node, rhs_type);
                    self.change_to_pure_op(node, lowering.machine().word32_sar());
                }
            }
            IrOpcodeValue::SpeculativeNumberShiftRight => {
                if self.both_inputs_are(node, Type::number_or_oddball()) {
                    let rhs_type = self.get_upper_bound(node.input_at(1));
                    self.visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.mask_shift_operand(node, rhs_type);
                        self.change_to_pure_op(node, lowering.machine().word32_sar());
                    }
                    return;
                }
                let hint = number_operation_hint_of(node.op());
                let rhs_type = self.get_upper_bound(node.input_at(1));
                self.visit_binop::<{ Phase::LOWER as u32 }>(
                    node,
                    checked_use_info_as_word32_from_hint(
                        hint,
                        IdentifyZeros::IdentifyZeros,
                        Ptr::to(&mut FeedbackSource::new()),
                    ),
                    MachineRepresentation::Word32,
                    Type::signed32(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.mask_shift_operand(node, rhs_type);
                    self.change_to_pure_op(node, lowering.machine().word32_sar());
                }
            }
            IrOpcodeValue::NumberShiftRightLogical => {
                let rhs_type = self.get_upper_bound(node.input_at(1));
                self.visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.mask_shift_operand(node, rhs_type);
                    self.change_to_pure_op(node, lowering.machine().word32_shr());
                }
            }
            IrOpcodeValue::SpeculativeNumberShiftRightLogical => {
                let hint = number_operation_hint_of(node.op());
                let rhs_type = self.get_upper_bound(node.input_at(1));
                if rhs_type.is(self.type_cache.zeroish)
                    && matches!(hint, NumberOperationHint::SignedSmall)
                    && !truncation.is_used_as_word32()
                {
                    // The signed_small or Signed32 feedback means that the results that we
                    // have seen so far were of type Unsigned31.  We speculate that this
                    // will continue to hold.  Moreover, since the RHS is 0, the result
                    // will just be the (converted) LHS.
                    self.visit_binop::<{ Phase::LOWER as u32 }>(
                        node,
                        checked_use_info_as_word32_from_hint(
                            hint,
                            IdentifyZeros::IdentifyZeros,
                            Ptr::to(&mut FeedbackSource::new()),
                        ),
                        MachineRepresentation::Word32,
                        Type::unsigned31(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        node.remove_input(1);
                        self.change_op(
                            node,
                            self.simplified().checked_uint32_to_int32(Ptr::to(&mut FeedbackSource::new())),
                        );
                    }
                    return;
                }
                if self.both_inputs_are(node, Type::number_or_oddball()) {
                    self.visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.mask_shift_operand(node, rhs_type);
                        self.change_to_pure_op(node, lowering.machine().word32_shr());
                    }
                    return;
                }
                self.visit_binop::<{ Phase::LOWER as u32 }>(
                    node,
                    checked_use_info_as_word32_from_hint(
                        hint,
                        IdentifyZeros::IdentifyZeros,
                        Ptr::to(&mut FeedbackSource::new()),
                    ),
                    MachineRepresentation::Word32,
                    Type::unsigned32(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.mask_shift_operand(node, rhs_type);
                    self.change_to_pure_op(node, lowering.machine().word32_shr());
                }
            }
            IrOpcodeValue::NumberAbs => {
                // number_abs maps both 0 and -0 to 0, so we can generally
                // pass the IdentifyZeros truncation to its input, and
                // choose to ignore minus zero in all cases.
                let input_type = self.type_of(node.input_at(0));
                if input_type.is(Type::unsigned32_or_minus_zero()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut Type::intersect(input_type, Type::unsigned32(), self.zone())),
                                node.input_at(0),
                            ),
                        );
                    }
                } else if input_type.is(Type::signed32_or_minus_zero()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut Type::intersect(input_type, Type::unsigned32(), self.zone())),
                                lowering.int32_abs(node),
                            ),
                        );
                    }
                } else if input_type.is(self.type_cache.positive_integer_or_nan) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_op(node, self.float64_op(node));
                    }
                }
            }
            IrOpcodeValue::NumberClz32 => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.change_op(node, self.uint32_op(node));
                }
            }
            IrOpcodeValue::NumberImul => {
                self.visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.change_op(node, self.uint32_op(node));
                }
            }
            IrOpcodeValue::NumberFround => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.change_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberMax => {
                // It is safe to use the feedback types for left and right hand side
                // here, since we can only narrow those types and thus we can only
                // promise a more specific truncation.
                // For NumberMax we generally propagate whether the truncation
                // identifies zeros to the inputs, and we choose to ignore minus
                // zero in those cases.
                let lhs_type = self.type_of(node.input_at(0));
                let rhs_type = self.type_of(node.input_at(1));
                if (lhs_type.is(Type::unsigned32()) && rhs_type.is(Type::unsigned32()))
                    || (lhs_type.is(Type::unsigned32_or_minus_zero())
                        && rhs_type.is(Type::unsigned32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    self.visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        lowering.do_max(node, lowering.machine().uint32_less_than(), MachineRepresentation::Word32);
                    }
                } else if (lhs_type.is(Type::signed32()) && rhs_type.is(Type::signed32()))
                    || (lhs_type.is(Type::signed32_or_minus_zero())
                        && rhs_type.is(Type::signed32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    self.visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        lowering.do_max(node, lowering.machine().int32_less_than(), MachineRepresentation::Word32);
                    }
                } else if self.jsgraph.machine().is64()
                    && lhs_type.is(self.type_cache.safe_integer)
                    && rhs_type.is(self.type_cache.safe_integer)
                {
                    self.visit_int64_binop::<{ Phase::LOWER as u32 }>(node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        lowering.do_max(node, lowering.machine().int64_less_than(), MachineRepresentation::Word64);
                    }
                } else {
                    self.visit_binop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_float64(truncation.identify_zeros()),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        // If the right hand side is not NaN, and the left hand side
                        // is not NaN (or -0 if the difference between the zeros is
                        // observed), we can do a simple floating point comparison here.
                        if lhs_type.is(if truncation.identifies_zero_and_minus_zero() {
                            Type::ordered_number()
                        } else {
                            Type::plain_number()
                        }) && rhs_type.is(Type::ordered_number())
                        {
                            lowering.do_max(
                                node,
                                lowering.machine().float64_less_than(),
                                MachineRepresentation::Float64,
                            );
                        } else {
                            self.change_op(node, self.float64_op(node));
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
                let lhs_type = self.type_of(node.input_at(0));
                let rhs_type = self.type_of(node.input_at(1));
                if (lhs_type.is(Type::unsigned32()) && rhs_type.is(Type::unsigned32()))
                    || (lhs_type.is(Type::unsigned32_or_minus_zero())
                        && rhs_type.is(Type::unsigned32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    self.visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        lowering.do_min(node, lowering.machine().uint32_less_than(), MachineRepresentation::Word32);
                    }
                } else if (lhs_type.is(Type::signed32()) && rhs_type.is(Type::signed32()))
                    || (lhs_type.is(Type::signed32_or_minus_zero())
                        && rhs_type.is(Type::signed32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    self.visit_word32_truncating_binop::<{ Phase::LOWER as u32 }>(node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        lowering.do_min(node, lowering.machine().int32_less_than(), MachineRepresentation::Word32);
                    }
                } else if self.jsgraph.machine().is64()
                    && lhs_type.is(self.type_cache.safe_integer)
                    && rhs_type.is(self.type_cache.safe_integer)
                {
                    self.visit_int64_binop::<{ Phase::LOWER as u32 }>(node);
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        lowering.do_min(node, lowering.machine().int64_less_than(), MachineRepresentation::Word64);
                    }
                } else {
                    self.visit_binop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_float64(truncation.identify_zeros()),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        // If the left hand side is not NaN, and the right hand side
                        // is not NaN (or -0 if the difference between the zeros is
                        // observed), we can do a simple floating point comparison here.
                        if lhs_type.is(Type::ordered_number())
                            && rhs_type.is(if truncation.identifies_zero_and_minus_zero() {
                                Type::ordered_number()
                            } else {
                                Type::plain_number()
                            })
                        {
                            lowering.do_min(
                                node,
                                lowering.machine().float64_less_than_or_equal(),
                                MachineRepresentation::Float64,
                            );
                        } else {
                            self.change_op(node, self.float64_op(node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeNumberPow => {
                // Checked float64 ** float64 => float64
                self.visit_binop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::checked_number_or_oddball_as_float64(
                        IdentifyZeros::DistinguishZeros,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.change_to_pure_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberAtan2 | IrOpcodeValue::NumberPow => {
                self.visit_binop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.change_op(node, self.float64_op(node));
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
                let input_type = self.type_of(node.input_at(0));
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::truncating_float64(truncation.identify_zeros()),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    if input_type.is(self.type_cache.integer_or_minus_zero_or_nan) {
                        self.defer_replacement(node, node.input_at(0));
                    } else if matches!(node.opcode(), IrOpcodeValue::NumberRound) {
                        self.defer_replacement(node, lowering.float64_round(node));
                    } else {
                        self.change_op(node, self.float64_op(node));
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntAsIntN | IrOpcodeValue::SpeculativeBigIntAsUintN => {
                let is_asuintn = matches!(node.opcode(), IrOpcodeValue::SpeculativeBigIntAsUintN);
                let p = *speculative_bigint_as_n_parameters_of(node.op());
                // DCHECK_LE(0, p.bits());
                // DCHECK_LE(p.bits(), 64);
                self.process_input_lower(node, 0, UseInfo::checked_bigint_truncating_word64(*p.feedback()));
                self.set_output_lower(
                    node,
                    MachineRepresentation::Word64,
                    if is_asuintn { Type::unsigned_bigint64() } else { Type::signed_bigint64() },
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    if p.bits() == 0 {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut Type::unsigned_bigint63()),
                                self.jsgraph.int64_constant(0),
                            ),
                        );
                    } else if p.bits() == 64 {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut if is_asuintn {
                                    Type::unsigned_bigint64()
                                } else {
                                    Type::signed_bigint64()
                                }),
                                node.input_at(0),
                            ),
                        );
                    } else if is_asuintn {
                        let mask = 1u64.wrapping_shl(p.bits() as u32).wrapping_sub(1) as usize;
                        self.change_unary_to_pure_binary_op(
                            node,
                            lowering.machine().word64_and(),
                            1,
                            self.jsgraph.int64_constant(mask as isize),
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
                        let shift = 64i32.wrapping_sub(p.bits()) as usize;
                        let value = node.input_at(0);
                        let shifted = self.graph().new_node_with_2_nodes(
                            lowering.machine().word64_shl(),
                            value,
                            self.jsgraph.uint64_constant(shift),
                        );
                        let unshifted = self.graph().new_node_with_2_nodes(
                            lowering.machine().word64_sar(),
                            shifted,
                            self.jsgraph.uint64_constant(shift),
                        );
                        self.replace_with_pure_node(node, unshifted);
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
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.change_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberSign => {
                if self.input_is(node, Type::signed32()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(node, lowering.int32_sign(node));
                    }
                } else {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(node, lowering.float64_sign(node));
                    }
                }
            }
            IrOpcodeValue::NumberSilenceNaN => {
                let input_type = self.type_of(node.input_at(0));
                if input_type.is(Type::ordered_number()) {
                    // No need to silence anything if the input cannot be NaN.
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    let mode = silence_nan_mode_of(node.op());
                    if matches!(mode, SilenceNanMode::PreserveUndefined) && input_type.maybe(Type::undefined()) {
                        self.visit_unop::<{ Phase::LOWER as u32 }>(
                            node,
                            UseInfo::truncating_float64_or_undefined(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        // We preserve number_silence_nan here and lower in graph builder.
                    } else {
                        self.visit_unop::<{ Phase::LOWER as u32 }>(
                            node,
                            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.change_op(node, self.float64_op(node));
                        }
                    }
                }
            }
            IrOpcodeValue::NumberSqrt => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.change_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberToBoolean => {
                // For number_to_boolean we don't care whether the input is 0 or
                // -0, since both of them are mapped to false anyways, so we
                // can generally pass IdentifyZeros truncation.
                let input_type = self.type_of(node.input_at(0));
                if input_type.is(Type::integral32_or_minus_zero_or_nan()) {
                    // 0, -0 and NaN all map to false, so we can safely truncate
                    // all of them to zero here.
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        lowering.do_integral32_to_bit(node);
                    }
                } else if input_type.is(Type::ordered_number()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        lowering.do_ordered_number_to_bit(node);
                    }
                } else {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        lowering.do_number_to_bit(node);
                    }
                }
            }
            IrOpcodeValue::NumberToInt32 => {
                // Just change representation if necessary.
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::NumberToString => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::NumberToUint32 => {
                // Just change representation if necessary.
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::NumberToUint8Clamped => {
                let input_type = self.type_of(node.input_at(0));
                if input_type.is(self.type_cache.uint8_or_minus_zero_or_nan) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else if input_type.is(Type::unsigned32_or_minus_zero_or_nan()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        lowering.do_unsigned32_to_uint8_clamped(node);
                    }
                } else if input_type.is(Type::signed32_or_minus_zero_or_nan()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        lowering.do_signed32_to_uint8_clamped(node);
                    }
                } else if input_type.is(self.type_cache.integer_or_minus_zero_or_nan) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        lowering.do_integer_to_uint8_clamped(node);
                    }
                } else {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        lowering.do_number_to_uint8_clamped(node);
                    }
                }
            }
            IrOpcodeValue::Integral32OrMinusZeroToBigInt => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::word64(IdentifyZeros::IdentifyZeros),
                    MachineRepresentation::Word64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.defer_replacement(
                        node,
                        self.insert_type_override_for_verifier(
                            Ptr::to(&mut NodeProperties::get_type(node)),
                            node.input_at(0),
                        ),
                    );
                }
            }
            IrOpcodeValue::ReferenceEqual => {
                self.visit_binop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.change_op(node, lowering.machine().word32_equal());
                }
            }
            IrOpcodeValue::SameValueNumbersOnly => {
                self.visit_binop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::SameValue => {
                if truncation.is_unused() {
                    self.visit_unused::<{ Phase::LOWER as u32 }>(node, UseInfo::none());
                    return;
                }
                if self.both_inputs_are(node, Type::number()) {
                    self.visit_binop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_op(node, lowering.simplified().number_same_value());
                    }
                } else {
                    self.visit_binop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::TypeOf => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::NewConsString => {
                self.process_input_lower(node, 0, UseInfo::truncating_word32()); // length
                self.process_input_lower(node, 1, UseInfo::any_tagged()); // first
                self.process_input_lower(node, 2, UseInfo::any_tagged()); // second
                self.set_output_lower(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::SpeculativeBigIntAdd
            | IrOpcodeValue::SpeculativeBigIntSubtract
            | IrOpcodeValue::SpeculativeBigIntMultiply => {
                if truncation.is_unused() && self.both_inputs_are(node, Type::bigint()) {
                    self.visit_unused::<{ Phase::LOWER as u32 }>(node, UseInfo::none());
                    return;
                }
                if is64() && truncation.is_used_as_word64() {
                    self.visit_binop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_to_pure_op(node, self.int64_op(node));
                    }
                    return;
                }
                let hint = bigint_operation_hint_of(node.op());
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        self.visit_binop::<{ Phase::LOWER as u32 }>(
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Word64,
                            Type::signed_bigint64(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.change_op(node, self.int64_overflow_op(node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        self.visit_binop::<{ Phase::LOWER as u32 }>(
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.change_op(node, self.bigint_op(node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntDivide | IrOpcodeValue::SpeculativeBigIntModulus => {
                if truncation.is_unused() && self.both_inputs_are(node, Type::bigint()) {
                    self.visit_unused::<{ Phase::LOWER as u32 }>(node, UseInfo::none());
                    return;
                }
                let hint = bigint_operation_hint_of(node.op());
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        self.visit_binop::<{ Phase::LOWER as u32 }>(
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Word64,
                            Type::signed_bigint64(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.change_op(node, self.int64_overflow_op(node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        self.visit_binop::<{ Phase::LOWER as u32 }>(
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.change_op(node, self.bigint_op(node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntBitwiseAnd
            | IrOpcodeValue::SpeculativeBigIntBitwiseOr
            | IrOpcodeValue::SpeculativeBigIntBitwiseXor => {
                if truncation.is_unused() && self.both_inputs_are(node, Type::bigint()) {
                    self.visit_unused::<{ Phase::LOWER as u32 }>(node, UseInfo::none());
                    return;
                }
                if is64() && truncation.is_used_as_word64() {
                    self.visit_binop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_to_pure_op(node, self.int64_op(node));
                    }
                    return;
                }
                let hint = bigint_operation_hint_of(node.op());
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        self.visit_binop::<{ Phase::LOWER as u32 }>(
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Word64,
                            Type::signed_bigint64(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.change_to_pure_op(node, self.int64_op(node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        self.visit_binop::<{ Phase::LOWER as u32 }>(
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.change_op(node, self.bigint_op(node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntShiftLeft | IrOpcodeValue::SpeculativeBigIntShiftRight => {
                if truncation.is_unused() && self.both_inputs_are(node, Type::bigint()) {
                    self.visit_unused::<{ Phase::LOWER as u32 }>(node, UseInfo::none());
                    return;
                }
                if is64() && self.try_optimize_bigint64_shift::<{ Phase::LOWER as u32 }>(node, truncation, lowering) {
                    return;
                }
                // DCHECK_EQ(bigint_operation_hint_of(node->op()), BigIntOperationHint::kBigInt);
                self.visit_binop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.change_op(node, self.bigint_op(node));
                }
            }
            IrOpcodeValue::SpeculativeBigIntEqual
            | IrOpcodeValue::SpeculativeBigIntLessThan
            | IrOpcodeValue::SpeculativeBigIntLessThanOrEqual => {
                // Loose equality can throw a type_error when failing to cast an object
                // operand to primitive.
                if truncation.is_unused() && self.both_inputs_are(node, Type::bigint()) {
                    self.visit_unused::<{ Phase::LOWER as u32 }>(node, UseInfo::none());
                    return;
                }
                let hint = bigint_operation_hint_of(node.op());
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        self.visit_binop::<{ Phase::LOWER as u32 }>(
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Bit,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.change_to_pure_op(node, self.int64_op(node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        self.visit_binop::<{ Phase::LOWER as u32 }>(
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.change_to_pure_op(node, self.bigint_op(node));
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
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_unary_to_pure_binary_op(
                            node,
                            lowering.machine().int64_sub(),
                            0,
                            self.jsgraph.int64_constant(0),
                        );
                    }
                } else {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_to_pure_op(node, lowering.simplified().bigint_negate());
                    }
                }
            }
            IrOpcodeValue::StringConcat => {
                // TODO(turbofan): We currently depend on having this first length input
                // to make sure that the overflow check is properly scheduled before the
                // actual string concatenation. We should also use the length to pass it
                // to the builtin or decide in optimized code how to construct the
                // resulting string (i.e. cons string or sequential string).
                self.process_input_lower(node, 0, UseInfo::tagged_signed()); // length
                self.process_input_lower(node, 1, UseInfo::any_tagged()); // first
                self.process_input_lower(node, 2, UseInfo::any_tagged()); // second
                self.set_output_lower(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::StringEqual
            | IrOpcodeValue::StringLessThan
            | IrOpcodeValue::StringLessThanOrEqual
            | IrOpcodeValue::StringOrOddballStrictEqual => {
                self.visit_binop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringCharCodeAt => {
                self.visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::word(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringCodePointAt => {
                self.visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::word(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringFromSingleCharCode => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringFromSingleCodePoint => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringFromCodePointAt => {
                self.visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::word(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringIndexOf => {
                self.process_input_lower(node, 0, UseInfo::any_tagged());
                self.process_input_lower(node, 1, UseInfo::any_tagged());
                self.process_input_lower(node, 2, UseInfo::tagged_signed());
                self.set_output_lower(node, MachineRepresentation::TaggedSigned, Type::any());
            }
            IrOpcodeValue::StringLength | IrOpcodeValue::StringWrapperLength => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::tagged_pointer(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
            }
            IrOpcodeValue::TypedArrayLength => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineType::PointerRepresentation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::StringSubstring => {
                self.process_input_lower(node, 0, UseInfo::any_tagged());
                self.process_input_lower(node, 1, UseInfo::truncating_word32());
                self.process_input_lower(node, 2, UseInfo::truncating_word32());
                self.set_output_lower(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::StringToLowerCaseIntl | IrOpcodeValue::StringToUpperCaseIntl => {
                self.process_input_lower(node, 0, UseInfo::any_tagged());
                self.process_input_lower(node, 1, UseInfo::tagged_pointer());
                self.process_input_lower(node, 2, UseInfo::tagged_pointer());
                self.set_output_lower(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::StringLocaleCompareIntl => {
                self.process_input_lower(node, 0, UseInfo::any_tagged()); // localeCompareFn
                self.process_input_lower(node, 1, UseInfo::any_tagged()); // left
                self.process_input_lower(node, 2, UseInfo::any_tagged()); // right
                self.process_input_lower(node, 3, UseInfo::any_tagged()); // locales
                self.process_input_lower(node, 4, UseInfo::tagged_pointer()); // context
                self.process_input_lower(node, 5, UseInfo::tagged_pointer()); // frame_state
                self.set_output_lower(node, MachineRepresentation::TaggedSigned, Type::any());
            }
            IrOpcodeValue::CheckBounds => {
                self.visit_check_bounds::<{ Phase::LOWER as u32 }>(node, lowering);
            }
            IrOpcodeValue::CheckHeapObject => {
                if self.input_cannot_be(node, Type::signed_small()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                } else {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::CheckIf => {
                self.process_input_lower(node, 0, UseInfo::bool());
                self.set_output_lower(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::CheckInternalizedString => {
                self.visit_check::<{ Phase::LOWER as u32 }>(node, Type::internalized_string(), lowering);
            }
            IrOpcodeValue::CheckNumber => {
                let input_type = self.type_of(node.input_at(0));
                if input_type.is(Type::number()) {
                    self.visit_noop::<{ Phase::LOWER as u32 }>(node, truncation, Type::any());
                } else {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckNumberOrUndefined => {
                let input_type = self.type_of(node.input_at(0));
                let output_type = Type::intersect(input_type, Type::number_or_undefined(), self.zone());
                if input_type.is(Type::number_or_undefined()) {
                    if truncation.is_unused() {
                        self.visit_unused::<{ Phase::LOWER as u32 }>(node, UseInfo::none());
                    } else if truncation.truncates_boolean_and_null_and_bigint_to_number() {
                        self.visit_unop::<{ Phase::LOWER as u32 }>(
                            node,
                            UseInfo::truncating_float64_or_undefined(truncation.identify_zeros()),
                            MachineRepresentation::Float64,
                            output_type,
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.defer_replacement(node, node.input_at(0));
                        }
                    } else {
                        self.visit_noop::<{ Phase::LOWER as u32 }>(node, truncation, output_type);
                    }
                } else {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        output_type,
                    );
                }
            }
            IrOpcodeValue::CheckNumberFitsInt32 => {
                let input_type = self.type_of(node.input_at(0));
                if input_type.is(Type::signed32()) {
                    self.visit_noop::<{ Phase::LOWER as u32 }>(node, truncation, Type::any());
                } else {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckReceiver => {
                self.visit_check::<{ Phase::LOWER as u32 }>(node, Type::receiver(), lowering);
            }
            IrOpcodeValue::CheckReceiverOrNullOrUndefined => {
                self.visit_check::<{ Phase::LOWER as u32 }>(node, Type::receiver_or_null_or_undefined(), lowering);
            }
            IrOpcodeValue::CheckSmi => {
                let params = check_parameters_of(node.op());
                if smi_values_are32_bits() && truncation.is_used_as_word32() {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::checked_signed_small_as_word32(IdentifyZeros::DistinguishZeros, *params.feedback()),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                } else {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::checked_signed_small_as_tagged_signed(
                            *params.feedback(),
                            IdentifyZeros::DistinguishZeros,
                        ),
                        MachineRepresentation::TaggedSigned,
                        Type::any(),
                    );
                }
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::CheckString => {
                let params = check_parameters_of(node.op());
                if self.input_is(node, Type::string()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(*params.feedback()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckStringOrStringWrapper => {
                let params = check_parameters_of(node.op());
                if self.input_is(node, Type::string_or_string_wrapper()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(*params.feedback()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckStringOrOddball => {
                let params = check_parameters_of(node.op());
                if self.input_is(node, Type::string_or_oddball()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(*params.feedback()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckSymbol => {
                self.visit_check::<{ Phase::LOWER as u32 }>(node, Type::symbol(), lowering);
            }
            IrOpcodeValue::Allocate => {
                self.process_input_lower(node, 0, UseInfo::word());
                self.set_output_lower(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::LoadFramePointer => {
                self.set_output_lower(node, MachineType::PointerRepresentation(), Type::any());
            }
            IrOpcodeValue::LoadStackPointer => {
                self.set_output_lower(node, MachineType::PointerRepresentation(), Type::any());
            }
            IrOpcodeValue::SetStackPointer => {
                self.set_output_lower(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::LoadMessage => {
                if truncation.is_unused() {
                    self.visit_unused::<{ Phase::LOWER as u32 }>(node, UseInfo::none());
                    return;
                }
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::word(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::StoreMessage => {
                self.process_input_lower(node, 0, UseInfo::word());
                self.process_input_lower(node, 1, UseInfo::any_tagged());
                self.set_output_lower(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::LoadFieldByIndex => {
                if truncation.is_unused() {
                    self.visit_unused::<{ Phase::LOWER as u32 }>(node, UseInfo::none());
                    return;
                }
                self.visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::LoadDictionaryField => {
                self.process_input_lower(node, 0, UseInfo::any_tagged()); // lookup start object
                self.process_input_lower(node, 1, UseInfo::any_tagged()); // receiver
                self.process_input_lower(node, 2, UseInfo::any_tagged()); // context
                self.process_input_lower(node, 3, UseInfo::any_tagged()); // frame state
                self.set_output_lower(node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::LoadField => {
                if truncation.is_unused() {
                    self.visit_unused::<{ Phase::LOWER as u32 }>(node, UseInfo::none());
                    return;
                }
                let mut access = *field_access_of(node.op());
                let representation = access.machine_type.representation();
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    use_info_for_base_pointer(access.p()),
                    representation,
                    Type::any(),
                );
            }
            IrOpcodeValue::StoreField => {
                let mut access = *field_access_of(node.op());
                let value_node = node.input_at(1);
                let input_info = self.get_info(value_node);
                let mut field_representation = access.machine_type.representation();
                // Convert to Smi if possible, such that we can avoid a write barrier.
                if matches!(field_representation, MachineRepresentation::Tagged)
                    && self.type_of(value_node).is(Type::signed_small())
                {
                    field_representation = MachineRepresentation::TaggedSigned;
                }
                let write_barrier_kind = self.write_barrier_kind_for_i32(
                    access.base_is_tagged,
                    field_representation,
                    access.offset,
                    access.type_,
                    input_info.representation(),
                    value_node,
                );
                self.process_input_lower(node, 0, use_info_for_base_pointer(access.p()));
                self.process_input_lower(
                    node,
                    1,
                    truncating_use_info_from_representation(field_representation, Ptr::to(&mut Type::any())),
                );
                self.set_output_lower(node, MachineRepresentation::None, Type::any());
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    if (write_barrier_kind as i32) < access.write_barrier_kind as i32 {
                        access.write_barrier_kind = write_barrier_kind;
                        self.change_op(node, self.jsgraph.simplified().store_field(access.p(), true));
                    }
                }
            }
            IrOpcodeValue::LoadElement => {
                if truncation.is_unused() {
                    self.visit_unused::<{ Phase::LOWER as u32 }>(node, UseInfo::none());
                    return;
                }
                let mut access = *element_access_of(node.op());
                self.visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                    node,
                    use_info_for_base_pointer_element_access(access.p()),
                    UseInfo::word(),
                    access.machine_type.representation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::LoadStackArgument => {
                if truncation.is_unused() {
                    self.visit_unused::<{ Phase::LOWER as u32 }>(node, UseInfo::none());
                    return;
                }
                self.visit_binop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::word(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::StoreElement => {
                let mut access = *element_access_of(node.op());
                let value_node = node.input_at(2);
                let input_info = self.get_info(value_node);
                let mut element_representation = access.machine_type.representation();
                // Convert to Smi if possible, such that we can avoid a write barrier.
                if matches!(element_representation, MachineRepresentation::Tagged)
                    && self.type_of(value_node).is(Type::signed_small())
                {
                    element_representation = MachineRepresentation::TaggedSigned;
                }
                let write_barrier_kind = self.write_barrier_kind_for(
                    access.base_is_tagged,
                    element_representation,
                    access.type_,
                    input_info.representation(),
                    value_node,
                );
                self.process_input_lower(node, 0, use_info_for_base_pointer_element_access(access.p())); // base
                self.process_input_lower(node, 1, UseInfo::word()); // index
                self.process_input_lower(
                    node,
                    2,
                    truncating_use_info_from_representation(element_representation, access.type_.p()),
                ); // value
                self.set_output_lower(node, MachineRepresentation::None, Type::any());
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    if (write_barrier_kind as i32) < access.write_barrier_kind as i32 {
                        access.write_barrier_kind = write_barrier_kind;
                        self.change_op(node, self.jsgraph.simplified().store_element(access.p()));
                    }
                }
            }
            IrOpcodeValue::NumberIsFloat64Hole => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::TransitionAndStoreElement => {
                let value_type = self.type_of(node.input_at(2));
                self.process_input_lower(node, 0, UseInfo::any_tagged()); // array
                self.process_input_lower(node, 1, UseInfo::word()); // index
                if value_type.is(Type::signed_small()) {
                    self.process_input_lower(node, 2, UseInfo::truncating_word32()); // value
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_op(node, self.simplified().store_signed_small_element());
                    }
                } else if value_type.is(Type::number()) {
                    self.process_input_lower(node, 2, UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros)); // value
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        let double_map = double_map_parameter_of(node.op());
                        self.change_op(node, self.simplified().transition_and_store_number_element(double_map));
                    }
                } else if value_type.is(Type::non_number()) {
                    self.process_input_lower(node, 2, UseInfo::any_tagged()); // value
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        let fast_map = fast_map_parameter_of(node.op());
                        self.change_op(
                            node,
                            self.simplified().transition_and_store_non_number_element(fast_map, value_type),
                        );
                    }
                } else {
                    self.process_input_lower(node, 2, UseInfo::any_tagged()); // value
                }
                self.set_output_lower(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::LoadTypedElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(node.op()));
                self.process_input_lower(node, 0, UseInfo::any_tagged()); // buffer
                self.process_input_lower(node, 1, UseInfo::any_tagged()); // base pointer
                self.process_input_lower(node, 2, UseInfo::word()); // external pointer
                self.process_input_lower(node, 3, UseInfo::word()); // index
                self.set_output_lower(node, rep, Type::any());
            }
            IrOpcodeValue::LoadDataViewElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(node.op()));
                self.process_input_lower(node, 0, UseInfo::any_tagged()); // object
                self.process_input_lower(node, 1, UseInfo::word()); // base
                self.process_input_lower(node, 2, UseInfo::word()); // index
                self.process_input_lower(node, 3, UseInfo::bool()); // little-endian
                self.set_output_lower(node, rep, Type::any());
            }
            IrOpcodeValue::StoreTypedElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(node.op()));
                self.process_input_lower(node, 0, UseInfo::any_tagged()); // buffer
                self.process_input_lower(node, 1, UseInfo::any_tagged()); // base pointer
                self.process_input_lower(node, 2, UseInfo::word()); // external pointer
                self.process_input_lower(node, 3, UseInfo::word()); // index
                self.process_input_lower(
                    node,
                    4,
                    truncating_use_info_from_representation(rep, Ptr::to(&mut Type::any())),
                ); // value
                self.set_output_lower(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::StoreDataViewElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(node.op()));
                self.process_input_lower(node, 0, UseInfo::any_tagged()); // object
                self.process_input_lower(node, 1, UseInfo::word()); // base
                self.process_input_lower(node, 2, UseInfo::word()); // index
                self.process_input_lower(
                    node,
                    3,
                    truncating_use_info_from_representation(rep, Ptr::to(&mut Type::any())),
                ); // value
                self.process_input_lower(node, 4, UseInfo::bool()); // little-endian
                self.set_output_lower(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::ConvertReceiver => {
                let input_type = self.type_of(node.input_at(0));
                self.process_input_lower(node, 0, UseInfo::any_tagged()); // object
                self.process_input_lower(node, 1, UseInfo::any_tagged()); // native_context
                self.process_input_lower(node, 2, UseInfo::any_tagged()); // global_proxy
                self.set_output_lower(node, MachineRepresentation::TaggedPointer, Type::any());
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    // Try to optimize the {node} based on the input type.
                    if input_type.is(Type::receiver()) {
                        self.defer_replacement(node, node.input_at(0));
                    } else if input_type.is(Type::null_or_undefined()) {
                        self.defer_replacement(node, node.input_at(2));
                    } else if !input_type.maybe(Type::null_or_undefined()) {
                        self.change_op(
                            node,
                            lowering.simplified().convert_receiver(ConvertReceiverMode::NotNullOrUndefined),
                        );
                    }
                }
            }
            IrOpcodeValue::PlainPrimitiveToNumber => {
                if self.input_is(node, Type::boolean()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::bool(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_semantics_hint_for_verifier(node.op(), node.input_at(0)),
                        );
                    }
                } else if self.input_is(node, Type::string()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_op(node, self.simplified().string_to_number());
                    }
                } else if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                    if self.input_is(node, Type::number_or_oddball()) {
                        self.visit_unop::<{ Phase::LOWER as u32 }>(
                            node,
                            UseInfo::truncating_word32(),
                            MachineRepresentation::Word32,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.defer_replacement(
                                node,
                                self.insert_semantics_hint_for_verifier(node.op(), node.input_at(0)),
                            );
                        }
                    } else {
                        self.visit_unop::<{ Phase::LOWER as u32 }>(
                            node,
                            UseInfo::any_tagged(),
                            MachineRepresentation::Word32,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.change_op(node, self.simplified().plain_primitive_to_word32());
                        }
                    }
                } else if truncation.truncates_oddball_and_bigint_to_number() {
                    if self.input_is(node, Type::number_or_oddball()) {
                        self.visit_unop::<{ Phase::LOWER as u32 }>(
                            node,
                            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.defer_replacement(
                                node,
                                self.insert_semantics_hint_for_verifier(node.op(), node.input_at(0)),
                            );
                        }
                    } else {
                        self.visit_unop::<{ Phase::LOWER as u32 }>(
                            node,
                            UseInfo::any_tagged(),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.change_op(node, self.simplified().plain_primitive_to_float64());
                        }
                    }
                } else {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::SpeculativeToNumber => {
                let p = number_operation_parameters_of(node.op());
                match p.hint() {
                    NumberOperationHint::SignedSmall | NumberOperationHint::SignedSmallInputs => {
                        self.visit_unop::<{ Phase::LOWER as u32 }>(
                            node,
                            checked_use_info_as_word32_from_hint(
                                p.hint(),
                                IdentifyZeros::DistinguishZeros,
                                p.feedback(),
                            ),
                            MachineRepresentation::Word32,
                            Type::signed32(),
                        );
                    }
                    NumberOperationHint::AdditiveSafeInteger
                    | NumberOperationHint::Number
                    | NumberOperationHint::NumberOrBoolean
                    | NumberOperationHint::NumberOrOddball => {
                        self.visit_unop::<{ Phase::LOWER as u32 }>(
                            node,
                            checked_use_info_as_float64_from_hint(
                                p.hint(),
                                p.feedback(),
                                IdentifyZeros::DistinguishZeros,
                            ),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                    }
                }
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::SpeculativeToBigInt => {
                if truncation.is_unused() && self.input_is(node, Type::bigint()) {
                    self.visit_unused::<{ Phase::LOWER as u32 }>(node, UseInfo::none());
                    return;
                }
                if is64() && truncation.is_used_as_word64() {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                } else {
                    let p = bigint_operation_parameters_of(node.op());
                    match p.hint() {
                        BigIntOperationHint::BigInt64 => {
                            self.visit_unop::<{ Phase::LOWER as u32 }>(
                                node,
                                UseInfo::checked_bigint64_as_word64(*p.feedback()),
                                MachineRepresentation::Word64,
                                Type::any(),
                            );
                        }
                        BigIntOperationHint::BigInt => {
                            self.visit_unop::<{ Phase::LOWER as u32 }>(
                                node,
                                UseInfo::checked_bigint_as_tagged_pointer(*p.feedback()),
                                MachineRepresentation::TaggedPointer,
                                Type::any(),
                            );
                        }
                    }
                }
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::ObjectIsArrayBufferView => {
                // TODO(turbofan): Introduce a Type::ArrayBufferView?
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsBigInt => {
                self.visit_object_is::<{ Phase::LOWER as u32 }>(node, Type::bigint(), lowering);
            }
            IrOpcodeValue::ObjectIsCallable => {
                self.visit_object_is::<{ Phase::LOWER as u32 }>(node, Type::callable(), lowering);
            }
            IrOpcodeValue::ObjectIsConstructor => {
                // TODO(turbofan): Introduce a Type::Constructor?
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsDetectableCallable => {
                self.visit_object_is::<{ Phase::LOWER as u32 }>(node, Type::detectable_callable(), lowering);
            }
            IrOpcodeValue::ObjectIsFiniteNumber => {
                let input_type = self.get_upper_bound(node.input_at(0));
                if input_type.is(self.type_cache.safe_integer) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.true_type()),
                                lowering.jsgraph().int32_constant(1),
                            ),
                        );
                    }
                } else if !input_type.maybe(Type::number()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.false_type()),
                                lowering.jsgraph().int32_constant(0),
                            ),
                        );
                    }
                } else if input_type.is(Type::number()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_op(node, lowering.simplified().number_is_finite());
                    }
                } else {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::NumberIsFinite => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsSafeInteger => {
                let input_type = self.get_upper_bound(node.input_at(0));
                if input_type.is(self.type_cache.safe_integer) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.true_type()),
                                lowering.jsgraph().int32_constant(1),
                            ),
                        );
                    }
                } else if !input_type.maybe(Type::number()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.false_type()),
                                lowering.jsgraph().int32_constant(0),
                            ),
                        );
                    }
                } else if input_type.is(Type::number()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_op(node, lowering.simplified().number_is_safe_integer());
                    }
                } else {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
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
                let input_type = self.get_upper_bound(node.input_at(0));
                if input_type.is(self.type_cache.safe_integer) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.true_type()),
                                lowering.jsgraph().int32_constant(1),
                            ),
                        );
                    }
                } else if !input_type.maybe(Type::number()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.false_type()),
                                lowering.jsgraph().int32_constant(0),
                            ),
                        );
                    }
                } else if input_type.is(Type::number()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_op(node, lowering.simplified().number_is_integer());
                    }
                } else {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::NumberIsInteger => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsMinusZero => {
                let input_type = self.get_upper_bound(node.input_at(0));
                if input_type.is(Type::minus_zero()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.true_type()),
                                lowering.jsgraph().int32_constant(1),
                            ),
                        );
                    }
                } else if !input_type.maybe(Type::minus_zero()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.false_type()),
                                lowering.jsgraph().int32_constant(0),
                            ),
                        );
                    }
                } else if input_type.is(Type::number()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_op(node, self.simplified().number_is_minus_zero());
                    }
                } else {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::ObjectIsNaN => {
                let input_type = self.get_upper_bound(node.input_at(0));
                if input_type.is(Type::nan()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.true_type()),
                                lowering.jsgraph().int32_constant(1),
                            ),
                        );
                    }
                } else if !input_type.maybe(Type::nan()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.false_type()),
                                lowering.jsgraph().int32_constant(0),
                            ),
                        );
                    }
                } else if input_type.is(Type::number()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_op(node, self.simplified().number_is_nan());
                    }
                } else {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::NumberIsNaN => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsNonCallable => {
                self.visit_object_is::<{ Phase::LOWER as u32 }>(node, Type::non_callable(), lowering);
            }
            IrOpcodeValue::ObjectIsNumber => {
                self.visit_object_is::<{ Phase::LOWER as u32 }>(node, Type::number(), lowering);
            }
            IrOpcodeValue::ObjectIsReceiver => {
                self.visit_object_is::<{ Phase::LOWER as u32 }>(node, Type::receiver(), lowering);
            }
            IrOpcodeValue::ObjectIsSmi => {
                // TODO(turbofan): Optimize based on input representation.
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsString => {
                self.visit_object_is::<{ Phase::LOWER as u32 }>(node, Type::string(), lowering);
            }
            IrOpcodeValue::ObjectIsSymbol => {
                self.visit_object_is::<{ Phase::LOWER as u32 }>(node, Type::symbol(), lowering);
            }
            IrOpcodeValue::ObjectIsUndetectable => {
                self.visit_object_is::<{ Phase::LOWER as u32 }>(node, Type::undetectable(), lowering);
            }
            IrOpcodeValue::ArgumentsLength | IrOpcodeValue::RestLength => {
                self.set_output_lower(node, MachineRepresentation::TaggedSigned, Type::any());
            }
            IrOpcodeValue::NewDoubleElements | IrOpcodeValue::NewSmiOrObjectElements => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::word(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::NewArgumentsElements => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::tagged_signed(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckFloat64Hole => {
                let input_type = self.type_of(node.input_at(0));
                let mode = check_float64_hole_parameters_of(node.op()).mode();
                if matches!(mode, CheckFloat64HoleMode::AllowReturnHole) {
                    // If {mode} is allow-return-hole _and_ the {truncation}
                    // identifies NaN and undefined, we can just pass along
                    // the {truncation} and completely wipe the {node}.
                    if truncation.is_unused() {
                        self.visit_unused::<{ Phase::LOWER as u32 }>(node, UseInfo::none());
                        return;
                    }
                    if truncation.truncates_oddball_and_bigint_to_number() {
                        self.visit_unop::<{ Phase::LOWER as u32 }>(
                            node,
                            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::LOWER as u32 }>() {
                            self.defer_replacement(node, node.input_at(0));
                        }
                        return;
                    }
                }
                self.visit_unop::<{ Phase::LOWER as u32 }>(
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
                if Self::lower::<{ Phase::LOWER as u32 }>() && input_type.is(Type::number()) {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::ChangeFloat64HoleToTagged => {
                // If the {truncation} identifies NaN and undefined, we can just pass
                // along the {truncation} and completely wipe the {node}.
                if truncation.is_unused() {
                    self.visit_unused::<{ Phase::LOWER as u32 }>(node, UseInfo::none());
                    return;
                }
                if truncation.truncates_oddball_and_bigint_to_number() {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                    return;
                }
                self.visit_unop::<{ Phase::LOWER as u32 }>(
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
                self.visit_unop::<{ Phase::LOWER as u32 }>(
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
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckClosure => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::ConvertTaggedHoleToUndefined => {
                if self.input_is(node, Type::number_or_hole())
                    && truncation.is_used_as_word32()
                    && !truncation.check_safe_integer()
                {
                    // Propagate the Word32 truncation.
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else if self.input_is(node, Type::number_or_hole())
                    && truncation.truncates_oddball_and_bigint_to_number()
                {
                    // Propagate the Float64 truncation.
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else if self.input_is(node, Type::number_or_undefined_or_hole())
                    && truncation.truncates_boolean_and_null_and_bigint_to_number()
                {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                } else if self.input_is(node, Type::non_internal()) {
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    // TODO(turbofan): Add a (Tagged) truncation that identifies hole
                    // and undefined, i.e. for a[i] === obj cases.
                    self.visit_unop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckEqualsSymbol | IrOpcodeValue::CheckEqualsInternalizedString => {
                self.visit_binop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::MapGuard => {
                // Eliminate map_guard nodes here.
                self.visit_unused::<{ Phase::LOWER as u32 }>(node, UseInfo::none());
            }
            IrOpcodeValue::CheckMaps => {
                let p = check_maps_parameters_of(node.op());
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(*p.feedback()),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckHomomorphic => {
                let p = check_homomorphic_parameters_of(node.op());
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(*p.feedback()),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::TransitionElementsKind => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::TransitionElementsKindOrCheckMap => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::CompareMaps => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::EnsureWritableFastElements => {
                self.visit_binop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::MaybeGrowFastElements => {
                self.process_input_lower(node, 0, UseInfo::any_tagged()); // object
                self.process_input_lower(node, 1, UseInfo::any_tagged()); // elements
                self.process_input_lower(node, 2, UseInfo::truncating_word32()); // index
                self.process_input_lower(node, 3, UseInfo::truncating_word32()); // length
                self.set_output_lower(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::DateNow => {
                self.visit_inputs_lower(node);
                self.set_output_lower(node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::DoubleArrayMax => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::DoubleArrayMin => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::FrameState => {
                self.visit_frame_state::<{ Phase::LOWER as u32 }>(FrameState::new(node));
            }
            IrOpcodeValue::StateValues => {
                self.visit_state_values::<{ Phase::LOWER as u32 }>(node);
            }
            IrOpcodeValue::ObjectState => {
                self.visit_object_state::<{ Phase::LOWER as u32 }>(node);
            }
            IrOpcodeValue::ObjectId => {
                self.set_output_lower(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::TypeGuard => {
                if truncation.is_unused() {
                    self.visit_unused::<{ Phase::LOWER as u32 }>(node, UseInfo::none());
                    return;
                }
                // We just get rid of the sigma here, choosing the best representation
                // for the sigma's type.
                let type_ = self.type_of(node);
                let representation = self.get_output_info_for_phi(type_, truncation);
                // Here we pretend that the input has the sigma's type for the
                // conversion.
                let use_ = UseInfo::new(representation, truncation, TypeCheckKind::None, FeedbackSource::new());
                if !Self::propagate::<{ Phase::LOWER as u32 }>() {
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.convert_input(node, 0, use_, type_);
                    }
                }
                self.set_output_lower(node, representation, Type::any());
            }
            IrOpcodeValue::FinishRegion => {
                self.visit_inputs_lower(node);
                // Assume the output is tagged pointer.
                self.set_output_lower(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::Return => {
                self.visit_return::<{ Phase::LOWER as u32 }>(node);
                // Assume the output is tagged.
                self.set_output_lower(node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::FindOrderedHashMapEntry => {
                let key_type = self.type_of(node.input_at(1));
                if key_type.is(Type::signed32_or_minus_zero()) {
                    self.visit_binop_use_info::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        UseInfo::truncating_word32(),
                        MachineType::PointerRepresentation(),
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::LOWER as u32 }>() {
                        self.change_op(node, lowering.simplified().find_ordered_hash_map_entry_for_int32_key());
                    }
                } else {
                    self.visit_binop::<{ Phase::LOWER as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedSigned,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::FindOrderedHashSetEntry => {
                self.visit_binop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedSigned,
                    Type::any(),
                );
            }
            IrOpcodeValue::WeakCollectionGet => {
                self.visit_binop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::FastApiCall => {
                self.visit_fast_api_call::<{ Phase::LOWER as u32 }>(node, lowering);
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
                if matches!(node.opcode(), IrOpcodeValue::JSWasmCall) {
                    self.visit_js_wasm_call::<{ Phase::LOWER as u32 }>(node, lowering);
                    return;
                }
                self.visit_inputs_lower(node);
                // Assume the output is tagged.
                self.set_output_lower(node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::DeadValue => {
                self.process_input_lower(node, 0, UseInfo::any());
                self.set_output_lower(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::MemoryBarrier => {
                self.set_output_lower(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::MajorGCForCompilerTesting => {
                self.set_output_lower(node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::StaticAssert => {
                // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::bool(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::AssertType => {
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::VerifyType => {
                let input_type_2 = self.type_of(node.input_at(0));
                self.visit_unop::<{ Phase::LOWER as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    input_type_2,
                );
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    if input_type_2.can_be_asserted() {
                        self.change_op(node, self.simplified().assert_type(input_type_2));
                    } else {
                        if !V8_FLAGS.fuzzing.to_value() {
                            fatal!(c"%%VerifyType: unsupported type");
                        }
                        self.disconnect_from_effect_and_control(node);
                    }
                }
            }
            IrOpcodeValue::CheckTurboshaftTypeOf => {
                let info = self.get_info(node.input_at(0));
                let input_rep = info.representation();
                self.process_input_lower(
                    node,
                    0,
                    UseInfo::new(input_rep, Truncation::none(), TypeCheckKind::None, FeedbackSource::new()),
                );
                self.process_input_lower(node, 1, UseInfo::any());
                self.set_output_lower(node, input_rep, Type::any());
            }
            IrOpcodeValue::DebugBreak => {}
            // Nodes from machine graphs.
            IrOpcodeValue::EnterMachineGraph => {
                // DCHECK_EQ(1, node->op()->value_input_count());
                let use_info = *op_parameter::<UseInfo, OpEqualTo<UseInfo>, OpHash<UseInfo>>(node.op());
                self.process_input_lower(node, 0, use_info);
                self.set_output_lower(node, use_info.representation(), Type::any());
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.defer_replacement(
                        node,
                        self.insert_type_override_for_verifier(Ptr::to(&mut Type::machine()), node.input_at(0)),
                    );
                }
            }
            IrOpcodeValue::ExitMachineGraph => {
                // DCHECK_EQ(1, node->op()->value_input_count());
                self.process_input_lower(node, 0, UseInfo::any());
                let p = exit_machine_graph_parameters_of(node.op());
                self.set_output_lower(node, p.output_representation(), *p.output_type());
                if Self::lower::<{ Phase::LOWER as u32 }>() {
                    self.defer_replacement(
                        node,
                        self.insert_type_override_for_verifier(p.output_type(), node.input_at(0)),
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
                while i < node.input_count() {
                    self.process_input_lower(node, i, UseInfo::any());
                    i += 1;
                }
                self.set_output_lower(node, MachineRepresentation::Word32, Type::any());
            }
            IrOpcodeValue::Int64Add
            | IrOpcodeValue::Int64Sub
            | IrOpcodeValue::Uint64Div
            | IrOpcodeValue::Word64And
            | IrOpcodeValue::Word64Shl
            | IrOpcodeValue::Word64Shr
            | IrOpcodeValue::ChangeUint32ToUint64 => {
                let mut i: i32 = 0;
                while i < node.input_count() {
                    self.process_input_lower(node, i, UseInfo::any());
                    i += 1;
                }
                self.set_output_lower(node, MachineRepresentation::Word64, Type::any());
            }
            IrOpcodeValue::Load => {
                let mut i: i32 = 0;
                while i < node.input_count() {
                    self.process_input_lower(node, i, UseInfo::any());
                    i += 1;
                }
                self.set_output_lower(node, load_representation_of(node.op()).representation(), Type::any());
            }
            IrOpcodeValue::GetContinuationPreservedEmbedderData => {
                self.set_output_lower(node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::SetContinuationPreservedEmbedderData => {
                self.process_input_lower(node, 0, UseInfo::any_tagged());
                self.set_output_lower(node, MachineRepresentation::None, Type::any());
            }
            _ => {
                v8_fatal(
                    c"Representation inference: unsupported opcode %i (%s), node #%i\n.".p(),
                    rt::va!(node.opcode() as i32, node.op().mnemonic(), node.id()),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn visit_node_propagate(
        &self,
        node: Ptr<Node>,
        truncation: Truncation,
        lowering: Ptr<SimplifiedLowering>,
    ) {
        self.tick_counter.tick_and_maybe_enter_safepoint();
        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
            // Kill non-effectful operations that have a None-type input and are thus
            // dead code. Otherwise we might end up lowering the operation in a way,
            // e.g. by replacing it with a constant, that cuts the dependency on a
            // deopting operation (the producer of the None type), possibly resulting
            // in a nonsense schedule.
            if node.op().effect_output_count() == 0
                && node.op().control_output_count() == 0
                && !matches!(node.opcode(), IrOpcodeValue::DeadValue)
                && !matches!(node.opcode(), IrOpcodeValue::StateValues)
                && !matches!(node.opcode(), IrOpcodeValue::FrameState)
                && !matches!(node.opcode(), IrOpcodeValue::Phi)
            {
                rt::object!(SmallVector<Ptr<Node>, 2>, dead_inputs = <SmallVector<Ptr<Node>, 2>>::construct());
                let mut i: i32 = 0;
                while i < node.op().value_input_count() {
                    let input = node.input_at(i);
                    if self.type_of(input).is_none() {
                        dead_inputs.push_back(input);
                    }
                    i += 1;
                }
                if dead_inputs.size() > 0 {
                    let input_count = dead_inputs.size() as i32;
                    for i in 0..input_count {
                        node.replace_input(i, *dead_inputs.index_mut(i as usize));
                    }
                    node.trim_input_count(input_count);
                    self.change_op(node, self.common().dead_value(self.get_info(node).representation(), input_count));
                    self.get_info(node).set_feedback_type(Type::none());
                    return;
                }
            } else {
                // If any of the node's inputs is Type::None(), we turn it into an
                // Unreachable, but keep all value inputs.
                rt::object!(SmallVector<Ptr<Node>, 2>, dead_inputs = <SmallVector<Ptr<Node>, 2>>::construct());
                if node.op().value_output_count() > 0
                    && node.op().control_output_count() == 0
                    && !matches!(node.opcode(), IrOpcodeValue::Phi)
                    && !matches!(node.opcode(), IrOpcodeValue::DeadValue)
                    && !matches!(node.opcode(), IrOpcodeValue::StateValues)
                    && !matches!(node.opcode(), IrOpcodeValue::FrameState)
                {
                    let mut i: i32 = 0;
                    while i < node.op().value_input_count() {
                        let input = node.input_at(i);
                        if self.type_of(input).is_none() {
                            dead_inputs.push_back(input);
                        }
                        i += 1;
                    }
                    let dead_input_count = dead_inputs.size() as i32;
                    if dead_input_count > 0 {
                        // This node is already unreachable, so handle it depending on
                        // control edge.
                        if node.op().control_input_count() > 0 {
                            let effect_input = NodeProperties::get_effect_input(node, 0);
                            let control_input = NodeProperties::get_control_input(node, 0);
                            let unreachable = self.graph().new_node_with_2_nodes(
                                self.common().unreachable(),
                                effect_input,
                                control_input,
                            );
                            replace_effect_control_uses(node, unreachable, control_input);
                            // Now turn this node into a DeadValue.
                            for i in 0..dead_input_count {
                                node.replace_input(i, *dead_inputs.index_mut(i as usize));
                            }
                            node.trim_input_count(dead_input_count);
                            self.change_op(
                                node,
                                self.common().dead_value(self.get_info(node).representation(), dead_input_count),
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
        if node.op().value_input_count() > 0 && node.op().has_property(OperatorProperty::Pure) && truncation.is_unused()
        {
            self.visit_unused_propagate(node, UseInfo::none());
            return;
        }
        match node.opcode() {
            // ------------------------------------------------------------------
            // Common operators.
            // ------------------------------------------------------------------
            IrOpcodeValue::Start => {
                // We use Start as a terminator for the frame state chain, so even
                // tho Start doesn't really produce a value, we have to say Tagged
                // here, otherwise the input conversion will fail.
                self.visit_leaf::<{ Phase::PROPAGATE as u32 }>(node, MachineRepresentation::Tagged);
            }
            IrOpcodeValue::Parameter => {
                self.visit_unop_propagate(
                    node,
                    UseInfo::none(),
                    self.linkage().get_parameter_type(parameter_index_of(node.op())).representation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::Int32Constant => {
                // DCHECK_EQ(0, node->InputCount());
                self.set_output(node, MachineRepresentation::Word32, Type::any());
                // DCHECK(NodeProperties::GetType(node).Is(Type::machine()));
                if self.verification_enabled() {
                    // During lowering, SimplifiedLowering generates Int32Constants which
                    // need to be treated differently by the verifier than the
                    // Int32Constants introduced explicitly in machine graphs. To be able
                    // to distinguish them, we record those that are being visited here
                    // because they were generated before SimplifiedLowering.
                    if Self::propagate::<{ Phase::PROPAGATE as u32 }>() {
                        self.verifier.record_machine_uses_of_constant(node, node.uses());
                    }
                }
            }
            IrOpcodeValue::Int64Constant => {
                self.visit_leaf::<{ Phase::PROPAGATE as u32 }>(node, MachineRepresentation::Word64);
            }
            IrOpcodeValue::ExternalConstant => {
                self.visit_leaf::<{ Phase::PROPAGATE as u32 }>(node, MachineType::PointerRepresentation());
            }
            IrOpcodeValue::NumberConstant => {
                let value = *op_parameter::<f64, OpEqualToF64, OpHashF64>(node.op());
                let mut value_as_int: i32 = 0;
                if double_to_smi_integer(value, value_as_int.p()) {
                    self.visit_leaf::<{ Phase::PROPAGATE as u32 }>(node, MachineRepresentation::TaggedSigned);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        let smi = bit_cast::<isize, _>(Ptr::to(&mut Smi::from_int(value_as_int)));
                        let constant = self.insert_type_override_for_verifier(
                            Ptr::to(&mut NodeProperties::get_type(node)),
                            lowering.jsgraph().int_ptr_constant(smi),
                        );
                        self.defer_replacement(node, constant);
                    }
                    return;
                }
                self.visit_leaf::<{ Phase::PROPAGATE as u32 }>(node, MachineRepresentation::Tagged);
            }
            IrOpcodeValue::HeapConstant => {
                self.visit_leaf::<{ Phase::PROPAGATE as u32 }>(node, MachineRepresentation::TaggedPointer);
            }
            IrOpcodeValue::TrustedHeapConstant => {
                self.visit_leaf::<{ Phase::PROPAGATE as u32 }>(node, MachineRepresentation::TaggedPointer);
            }
            IrOpcodeValue::PointerConstant => {
                self.visit_leaf::<{ Phase::PROPAGATE as u32 }>(node, MachineType::PointerRepresentation());
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    let value = *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(node.op());
                    self.defer_replacement(node, lowering.jsgraph().int_ptr_constant(value));
                }
            }
            IrOpcodeValue::Branch => {
                let p = branch_parameters_of(node.op());
                if matches!(p.semantics(), BranchSemantics::Machine) {
                    // If this is a machine branch, the condition is a machine operator,
                    // so we enter machine branch here.
                    self.process_input(node, 0, UseInfo::any());
                } else {
                    // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
                    self.process_input(node, 0, UseInfo::bool());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_op(node, self.common().branch(p.hint(), BranchSemantics::Machine));
                    }
                }
                self.enqueue_input_with_use_info(node, NodeProperties::first_control_index(node), UseInfo::none());
            }
            IrOpcodeValue::Switch => {
                self.process_input(node, 0, UseInfo::truncating_word32());
                self.enqueue_input_with_use_info(node, NodeProperties::first_control_index(node), UseInfo::none());
            }
            IrOpcodeValue::Select => {
                let p = select_parameters_of(node.op());
                if matches!(p.semantics(), BranchSemantics::Machine) {
                    // If this is a machine select, all inputs are machine operators.
                    self.process_input(node, 0, UseInfo::any());
                    self.process_input(node, 1, UseInfo::any());
                    self.process_input(node, 2, UseInfo::any());
                    self.set_output(node, p.representation(), Type::any());
                } else {
                    self.visit_select::<{ Phase::PROPAGATE as u32 }>(node, truncation, lowering);
                }
            }
            IrOpcodeValue::Phi => {
                self.visit_phi::<{ Phase::PROPAGATE as u32 }>(node, truncation, lowering);
            }
            IrOpcodeValue::Call => {
                self.visit_call_propagate(node, lowering);
            }
            IrOpcodeValue::Assert => {
                let p = assert_parameters_of(node.op());
                if matches!(p.semantics(), BranchSemantics::Machine) {
                    // If this is a machine condition already, we don't need to do
                    // anything.
                    self.process_input(node, 0, UseInfo::any());
                } else {
                    // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
                    self.process_input(node, 0, UseInfo::bool());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_op(
                            node,
                            self.common().assert(BranchSemantics::Machine, p.condition_string(), p.file(), p.line()),
                        );
                    }
                }
                self.enqueue_input_with_use_info(node, NodeProperties::first_control_index(node), UseInfo::none());
            }
            // ------------------------------------------------------------------
            // JavaScript operators.
            // ------------------------------------------------------------------
            IrOpcodeValue::JSToNumber | IrOpcodeValue::JSToNumberConvertBigInt | IrOpcodeValue::JSToNumeric => {
                // DCHECK(NodeProperties::GetType(node).Is(Type::Union(Type::BigInt(), Type::number_or_oddball(),
                //     graph()->zone())));
                self.visit_inputs(node);
                // TODO(bmeurer): Optimize somewhat based on input type?
                if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                    self.set_output(node, MachineRepresentation::Word32, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        lowering.do_js_to_number_or_numeric_truncates_to_word32(node, self.p());
                    }
                } else if truncation.truncates_oddball_and_bigint_to_number() {
                    self.set_output(node, MachineRepresentation::Float64, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        lowering.do_js_to_number_or_numeric_truncates_to_float64(node, self.p());
                    }
                } else {
                    self.set_output(node, MachineRepresentation::Tagged, Type::any());
                }
            }
            IrOpcodeValue::JSToBigInt | IrOpcodeValue::JSToBigIntConvertNumber => {
                self.visit_inputs(node);
                self.set_output(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            // ------------------------------------------------------------------
            // Simplified operators.
            // ------------------------------------------------------------------
            IrOpcodeValue::ToBoolean => {
                if truncation.is_used_as_bool() {
                    self.process_input(node, 0, UseInfo::bool());
                    self.set_output(node, MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    self.visit_inputs(node);
                    self.set_output(node, MachineRepresentation::TaggedPointer, Type::any());
                }
            }
            IrOpcodeValue::BooleanNot => {
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    let input_info = self.get_info(node.input_at(0));
                    if matches!(input_info.representation(), MachineRepresentation::Bit) {
                        // boolean_not(x: kRepBit) => Word32Equal(x, #0)
                        node.append_input(self.jsgraph.zone(), self.jsgraph.int32_constant(0));
                        self.change_op(node, lowering.machine().word32_equal());
                    } else if can_be_tagged_pointer(input_info.representation()) {
                        // boolean_not(x: kRepTagged) => TaggedEqual(x, #false)
                        node.append_input(self.jsgraph.zone(), self.jsgraph.false_constant().to_node_ptr());
                        self.change_op(node, lowering.machine().tagged_equal());
                    } else {
                        // DCHECK(type_of(node->input_at(0)).is_none());
                        self.defer_replacement(node, lowering.jsgraph().int32_constant(0));
                    }
                } else {
                    // No input representation requirement; adapt during lowering.
                    self.process_input(node, 0, UseInfo::any_truncating_to_bool());
                    self.set_output(node, MachineRepresentation::Bit, Type::any());
                }
            }
            IrOpcodeValue::NumberEqual => {
                let lhs_type = self.type_of(node.input_at(0));
                let rhs_type = self.type_of(node.input_at(1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass IdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                // For equality we also handle the case that one side is non-zero, in
                // which case we allow to truncate NaN to 0 on the other side.
                if (lhs_type.is(Type::unsigned32_or_minus_zero()) && rhs_type.is(Type::unsigned32_or_minus_zero()))
                    || (lhs_type.is(Type::unsigned32_or_minus_zero_or_nan())
                        && rhs_type.is(Type::unsigned32_or_minus_zero_or_nan())
                        && self.one_input_cannot_be(node, self.type_cache.zeroish))
                {
                    // => unsigned Int32Cmp
                    self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_op(node, self.uint32_op(node));
                    }
                    return;
                }
                if (lhs_type.is(Type::signed32_or_minus_zero()) && rhs_type.is(Type::signed32_or_minus_zero()))
                    || (lhs_type.is(Type::signed32_or_minus_zero_or_nan())
                        && rhs_type.is(Type::signed32_or_minus_zero_or_nan())
                        && self.one_input_cannot_be(node, self.type_cache.zeroish))
                {
                    // => signed Int32Cmp
                    self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_op(node, self.int32_op(node));
                    }
                    return;
                }
                if lhs_type.is(Type::boolean()) && rhs_type.is(Type::boolean()) {
                    self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        node,
                        UseInfo::bool(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_op(node, lowering.machine().word32_equal());
                    }
                    return;
                }
                // => Float64Cmp
                self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.change_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberLessThan | IrOpcodeValue::NumberLessThanOrEqual => {
                let lhs_type = self.type_of(node.input_at(0));
                let rhs_type = self.type_of(node.input_at(1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass IdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                if lhs_type.is(Type::unsigned32_or_minus_zero()) && rhs_type.is(Type::unsigned32_or_minus_zero()) {
                    // => unsigned Int32Cmp
                    self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_op(node, self.uint32_op(node));
                    }
                } else if lhs_type.is(Type::signed32_or_minus_zero()) && rhs_type.is(Type::signed32_or_minus_zero()) {
                    // => signed Int32Cmp
                    self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_op(node, self.int32_op(node));
                    }
                } else {
                    // => Float64Cmp
                    self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_op(node, self.float64_op(node));
                    }
                }
            }
            IrOpcodeValue::SpeculativeSmallIntegerAdd | IrOpcodeValue::SpeculativeSmallIntegerSubtract => {
                self.visit_speculative_small_integer_additive_op::<{ Phase::PROPAGATE as u32 }>(
                    node, truncation, lowering,
                );
            }
            IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract
            | IrOpcodeValue::SpeculativeNumberAdd
            | IrOpcodeValue::SpeculativeNumberSubtract => {
                self.visit_speculative_additive_op::<{ Phase::PROPAGATE as u32 }>(node, truncation, lowering);
            }
            IrOpcodeValue::SpeculativeNumberLessThan
            | IrOpcodeValue::SpeculativeNumberLessThanOrEqual
            | IrOpcodeValue::SpeculativeNumberEqual => {
                let lhs_type = self.type_of(node.input_at(0));
                let rhs_type = self.type_of(node.input_at(1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass IdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                if lhs_type.is(Type::unsigned32_or_minus_zero()) && rhs_type.is(Type::unsigned32_or_minus_zero()) {
                    // => unsigned Int32Cmp
                    self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_to_pure_op(node, self.uint32_op(node));
                    }
                    return;
                } else if lhs_type.is(Type::signed32_or_minus_zero()) && rhs_type.is(Type::signed32_or_minus_zero()) {
                    // => signed Int32Cmp
                    self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_to_pure_op(node, self.int32_op(node));
                    }
                    return;
                } else if lhs_type.is(Type::boolean()) && rhs_type.is(Type::boolean()) {
                    self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        node,
                        UseInfo::bool(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_to_pure_op(node, self.int32_op(node));
                    }
                    return;
                }
                // Try to use type feedback.
                let hint = number_operation_hint_of(node.op());
                match hint {
                    NumberOperationHint::SignedSmall => {
                        if Self::propagate::<{ Phase::PROPAGATE as u32 }>() {
                            self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                                node,
                                checked_use_info_as_word32_from_hint(
                                    hint,
                                    IdentifyZeros::IdentifyZeros,
                                    Ptr::to(&mut FeedbackSource::new()),
                                ),
                                MachineRepresentation::Bit,
                                Type::any(),
                            );
                        } else if Self::retype::<{ Phase::PROPAGATE as u32 }>() {
                            self.set_output(node, MachineRepresentation::Bit, Type::any());
                        } else {
                            // DCHECK(lower<T>());
                            let lhs = node.input_at(0);
                            let rhs = node.input_at(1);
                            if self.is_node_representation_tagged(lhs) && self.is_node_representation_tagged(rhs) {
                                self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                                    node,
                                    UseInfo::checked_signed_small_as_tagged_signed(
                                        FeedbackSource::new(),
                                        IdentifyZeros::IdentifyZeros,
                                    ),
                                    MachineRepresentation::Bit,
                                    Type::any(),
                                );
                                self.change_to_pure_op(node, self.changer.tagged_signed_operator_for(node.opcode()));
                            } else {
                                self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                                    node,
                                    checked_use_info_as_word32_from_hint(
                                        hint,
                                        IdentifyZeros::IdentifyZeros,
                                        Ptr::to(&mut FeedbackSource::new()),
                                    ),
                                    MachineRepresentation::Bit,
                                    Type::any(),
                                );
                                self.change_to_pure_op(node, self.int32_op(node));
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
                        self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            node,
                            checked_use_info_as_float64_from_hint(
                                hint,
                                Ptr::to(&mut FeedbackSource::new()),
                                IdentifyZeros::IdentifyZeros,
                            ),
                            MachineRepresentation::Bit,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.change_to_pure_op(node, self.float64_op(node));
                        }
                    }
                }
            }
            IrOpcodeValue::NumberAdd | IrOpcodeValue::NumberSubtract => {
                if self.type_of(node.input_at(0)).is(self.type_cache.additive_safe_integer_or_minus_zero)
                    && self.type_of(node.input_at(1)).is(self.type_cache.additive_safe_integer_or_minus_zero)
                    && (self.type_of(node).is(Type::signed32())
                        || self.type_of(node).is(Type::unsigned32())
                        || truncation.is_used_as_word32())
                {
                    // => Int32Add/Sub
                    self.visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_to_pure_op(node, self.int32_op(node));
                    }
                } else if self.jsgraph.machine().is64()
                    && self.both_inputs_are(node, self.type_cache.safe_integer)
                    && self.get_upper_bound(node).is(self.type_cache.safe_integer)
                {
                    // => Int64Add/Sub
                    self.visit_int64_binop::<{ Phase::PROPAGATE as u32 }>(node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_to_pure_op(node, self.int64_op(node));
                    }
                } else {
                    // => Float64Add/Sub
                    self.visit_float64_binop::<{ Phase::PROPAGATE as u32 }>(node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_to_pure_op(node, self.float64_op(node));
                    }
                }
            }
            IrOpcodeValue::SpeculativeNumberMultiply => {
                if self.both_inputs_are(node, Type::integral32())
                    && (NodeProperties::get_type(node).is(Type::signed32())
                        || NodeProperties::get_type(node).is(Type::unsigned32())
                        || (truncation.is_used_as_word32()
                            && NodeProperties::get_type(node).is(self.type_cache.safe_integer_or_minus_zero)))
                {
                    // Multiply reduces to Int32Mul if the inputs are integers, and
                    // (a) the output is either known to be Signed32, or
                    // (b) the output is known to be Unsigned32, or
                    // (c) the uses are truncating and the result is in the safe
                    //     integer range.
                    self.visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_to_pure_op(node, self.int32_op(node));
                    }
                    return;
                }
                // Try to use type feedback.
                let hint = number_operation_hint_of(node.op());
                let input0_type = self.type_of(node.input_at(0));
                let input1_type = self.type_of(node.input_at(1));
                // Handle the case when no int32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if self.both_inputs_are(node, Type::signed32()) {
                    // If both inputs and feedback are int32, use the overflow op.
                    if matches!(hint, NumberOperationHint::SignedSmall) {
                        self.visit_for_checked_int32_mul::<{ Phase::PROPAGATE as u32 }>(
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
                    self.visit_for_checked_int32_mul::<{ Phase::PROPAGATE as u32 }>(
                        node,
                        truncation,
                        input0_type,
                        input1_type,
                        checked_use_info_as_word32_from_hint(
                            hint,
                            IdentifyZeros::DistinguishZeros,
                            Ptr::to(&mut FeedbackSource::new()),
                        ),
                    );
                    return;
                }
                // Checked float64 x float64 => float64
                self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    node,
                    UseInfo::checked_number_or_oddball_as_float64(
                        IdentifyZeros::DistinguishZeros,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.change_to_pure_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberMultiply => {
                if self.type_of(node.input_at(0)).is(Type::integral32())
                    && self.type_of(node.input_at(1)).is(Type::integral32())
                    && (self.type_of(node).is(Type::signed32())
                        || self.type_of(node).is(Type::unsigned32())
                        || (truncation.is_used_as_word32()
                            && self.type_of(node).is(self.type_cache.safe_integer_or_minus_zero)))
                {
                    // Multiply reduces to Int32Mul if the inputs are integers, and
                    // (a) the output is either known to be Signed32, or
                    // (b) the output is known to be Unsigned32, or
                    // (c) the uses are truncating and the result is in the safe
                    //     integer range.
                    self.visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_to_pure_op(node, self.int32_op(node));
                    }
                    return;
                }
                // Number x Number => Float64Mul
                self.visit_float64_binop::<{ Phase::PROPAGATE as u32 }>(node);
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.change_to_pure_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::SpeculativeNumberDivide => {
                // Int32Div/Uint32Div silently return 0 for div-by-zero (instead of
                // producing ±Infinity/NaN). That is fine for a plain word32
                // truncation, but NOT when the caller requested a safe-integer
                // check: such a caller expects to see the non-integer result so it
                // can deopt. Gate the integer shortcut on !check_safe_integer() when
                // the trigger is the truncation alone.
                if self.both_inputs_are_unsigned32(node)
                    && truncation.is_used_as_word32()
                    && !truncation.check_safe_integer()
                {
                    // => unsigned Uint32Div
                    self.visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(node, lowering.uint32_div(node));
                    }
                    return;
                }
                if self.both_inputs_are_signed32(node) {
                    if NodeProperties::get_type(node).is(Type::signed32()) {
                        // => signed Int32Div
                        self.visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(node);
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.defer_replacement(node, lowering.int32_div(node));
                        }
                        return;
                    }
                    if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                        // => signed Int32Div
                        self.visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(node);
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.defer_replacement(node, lowering.int32_div(node));
                        }
                        return;
                    }
                }
                // Try to use type feedback.
                let hint = number_operation_hint_of(node.op());
                // Handle the case when no uint32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if self.both_inputs_are_unsigned32(node) {
                    if matches!(hint, NumberOperationHint::SignedSmall) {
                        self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            node,
                            UseInfo::truncating_word32(),
                            MachineRepresentation::Word32,
                            Type::unsigned32(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.change_to_uint32_overflow_op(node);
                        }
                        return;
                    }
                }
                // Handle the case when no int32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if self.both_inputs_are_signed32(node) {
                    // If both the inputs the feedback are int32, use the overflow op.
                    if matches!(hint, NumberOperationHint::SignedSmall) {
                        self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            node,
                            UseInfo::truncating_word32(),
                            MachineRepresentation::Word32,
                            Type::signed32(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.change_to_int32_overflow_op(node);
                        }
                        return;
                    }
                }
                if matches!(hint, NumberOperationHint::SignedSmall | NumberOperationHint::SignedSmallInputs) {
                    // If the result is truncated, we only need to check the inputs.
                    if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                        self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            node,
                            checked_use_info_as_word32_from_hint(
                                hint,
                                IdentifyZeros::DistinguishZeros,
                                Ptr::to(&mut FeedbackSource::new()),
                            ),
                            MachineRepresentation::Word32,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.replace_with_value_node(node, lowering.int32_div(node));
                        }
                        return;
                    } else if !matches!(hint, NumberOperationHint::SignedSmallInputs) {
                        self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            node,
                            checked_use_info_as_word32_from_hint(
                                hint,
                                IdentifyZeros::DistinguishZeros,
                                Ptr::to(&mut FeedbackSource::new()),
                            ),
                            MachineRepresentation::Word32,
                            Type::signed32(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.change_to_int32_overflow_op(node);
                        }
                        return;
                    }
                }
                // default case => Float64Div
                self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    node,
                    UseInfo::checked_number_or_oddball_as_float64(
                        IdentifyZeros::DistinguishZeros,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.change_to_pure_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberDivide => {
                // See speculative_number_divide: Int32Div/Uint32Div map div-by-zero to
                // 0, losing ±Infinity/NaN, which is only acceptable for a plain
                // word32 truncation — not when a safe-integer check is required.
                if self.type_of(node.input_at(0)).is(Type::unsigned32())
                    && self.type_of(node.input_at(1)).is(Type::unsigned32())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || self.type_of(node).is(Type::unsigned32()))
                {
                    // => unsigned Uint32Div
                    self.visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(node, lowering.uint32_div(node));
                    }
                    return;
                }
                if self.type_of(node.input_at(0)).is(Type::signed32())
                    && self.type_of(node.input_at(1)).is(Type::signed32())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || self.type_of(node).is(Type::signed32()))
                {
                    // => signed Int32Div
                    self.visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(node, lowering.int32_div(node));
                    }
                    return;
                }
                // Number x Number => Float64Div
                self.visit_float64_binop::<{ Phase::PROPAGATE as u32 }>(node);
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.change_to_pure_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::Unsigned32Divide => {
                check!(
                    self.type_of(node.input_at(0)).is(Type::unsigned32()),
                    c"TypeOf(node->InputAt(0)).Is(Type::Unsigned32())"
                );
                check!(
                    self.type_of(node.input_at(1)).is(Type::unsigned32()),
                    c"TypeOf(node->InputAt(1)).Is(Type::Unsigned32())"
                );
                // => unsigned Uint32Div
                self.visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(node);
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.defer_replacement(node, lowering.uint32_div(node));
                }
            }
            IrOpcodeValue::SpeculativeNumberModulus => {
                self.visit_speculative_number_modulus::<{ Phase::PROPAGATE as u32 }>(node, truncation, lowering);
            }
            IrOpcodeValue::NumberModulus => {
                let lhs_type = self.type_of(node.input_at(0));
                let rhs_type = self.type_of(node.input_at(1));
                // Int32Mod/Uint32Mod silently return 0 for mod-by-zero. That is fine
                // for a plain word32 truncation (NaN | 0 == 0), but NOT when the
                // caller requested a safe-integer check: such a caller expects to see
                // NaN so it can deopt. Gate the integer shortcut on
                // !check_safe_integer() when the trigger is the truncation alone.
                if lhs_type.is(Type::unsigned32_or_minus_zero_or_nan())
                    && rhs_type.is(Type::unsigned32_or_minus_zero_or_nan())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || self.type_of(node).is(Type::unsigned32()))
                {
                    // => unsigned Uint32Mod
                    self.visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(node, lowering.uint32_mod(node));
                    }
                    return;
                }
                if lhs_type.is(Type::signed32_or_minus_zero_or_nan())
                    && rhs_type.is(Type::signed32_or_minus_zero_or_nan())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || self.type_of(node).is(Type::signed32())
                        || (truncation.identifies_zero_and_minus_zero()
                            && self.type_of(node).is(Type::signed32_or_minus_zero())))
                {
                    // => signed Int32Mod
                    self.visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(node, lowering.int32_mod(node));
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
                self.visit_binop_use_info_propagate(
                    node,
                    lhs_use,
                    rhs_use,
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.change_to_pure_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberBitwiseOr | IrOpcodeValue::NumberBitwiseXor | IrOpcodeValue::NumberBitwiseAnd => {
                self.visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(node);
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.change_op(node, self.int32_op(node));
                }
            }
            IrOpcodeValue::SpeculativeNumberBitwiseOr
            | IrOpcodeValue::SpeculativeNumberBitwiseXor
            | IrOpcodeValue::SpeculativeNumberBitwiseAnd => {
                self.visit_speculative_int32_binop::<{ Phase::PROPAGATE as u32 }>(node);
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.change_to_pure_op(node, self.int32_op(node));
                }
            }
            IrOpcodeValue::NumberShiftLeft => {
                let rhs_type = self.get_upper_bound(node.input_at(1));
                self.visit_binop_use_info_propagate(
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.mask_shift_operand(node, rhs_type);
                    self.change_to_pure_op(node, lowering.machine().word32_shl());
                }
            }
            IrOpcodeValue::SpeculativeNumberShiftLeft => {
                if self.both_inputs_are(node, Type::number_or_oddball()) {
                    let rhs_type = self.get_upper_bound(node.input_at(1));
                    self.visit_binop_use_info_propagate(
                        node,
                        UseInfo::truncating_word32(),
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.mask_shift_operand(node, rhs_type);
                        self.change_to_pure_op(node, lowering.machine().word32_shl());
                    }
                    return;
                }
                let hint = number_operation_hint_of(node.op());
                let rhs_type = self.get_upper_bound(node.input_at(1));
                self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    node,
                    checked_use_info_as_word32_from_hint(
                        hint,
                        IdentifyZeros::IdentifyZeros,
                        Ptr::to(&mut FeedbackSource::new()),
                    ),
                    MachineRepresentation::Word32,
                    Type::signed32(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.mask_shift_operand(node, rhs_type);
                    self.change_to_pure_op(node, lowering.machine().word32_shl());
                }
            }
            IrOpcodeValue::NumberShiftRight => {
                let rhs_type = self.get_upper_bound(node.input_at(1));
                self.visit_binop_use_info_propagate(
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.mask_shift_operand(node, rhs_type);
                    self.change_to_pure_op(node, lowering.machine().word32_sar());
                }
            }
            IrOpcodeValue::SpeculativeNumberShiftRight => {
                if self.both_inputs_are(node, Type::number_or_oddball()) {
                    let rhs_type = self.get_upper_bound(node.input_at(1));
                    self.visit_binop_use_info_propagate(
                        node,
                        UseInfo::truncating_word32(),
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.mask_shift_operand(node, rhs_type);
                        self.change_to_pure_op(node, lowering.machine().word32_sar());
                    }
                    return;
                }
                let hint = number_operation_hint_of(node.op());
                let rhs_type = self.get_upper_bound(node.input_at(1));
                self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    node,
                    checked_use_info_as_word32_from_hint(
                        hint,
                        IdentifyZeros::IdentifyZeros,
                        Ptr::to(&mut FeedbackSource::new()),
                    ),
                    MachineRepresentation::Word32,
                    Type::signed32(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.mask_shift_operand(node, rhs_type);
                    self.change_to_pure_op(node, lowering.machine().word32_sar());
                }
            }
            IrOpcodeValue::NumberShiftRightLogical => {
                let rhs_type = self.get_upper_bound(node.input_at(1));
                self.visit_binop_use_info_propagate(
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.mask_shift_operand(node, rhs_type);
                    self.change_to_pure_op(node, lowering.machine().word32_shr());
                }
            }
            IrOpcodeValue::SpeculativeNumberShiftRightLogical => {
                let hint = number_operation_hint_of(node.op());
                let rhs_type = self.get_upper_bound(node.input_at(1));
                if rhs_type.is(self.type_cache.zeroish)
                    && matches!(hint, NumberOperationHint::SignedSmall)
                    && !truncation.is_used_as_word32()
                {
                    // The signed_small or Signed32 feedback means that the results that we
                    // have seen so far were of type Unsigned31.  We speculate that this
                    // will continue to hold.  Moreover, since the RHS is 0, the result
                    // will just be the (converted) LHS.
                    self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        node,
                        checked_use_info_as_word32_from_hint(
                            hint,
                            IdentifyZeros::IdentifyZeros,
                            Ptr::to(&mut FeedbackSource::new()),
                        ),
                        MachineRepresentation::Word32,
                        Type::unsigned31(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        node.remove_input(1);
                        self.change_op(
                            node,
                            self.simplified().checked_uint32_to_int32(Ptr::to(&mut FeedbackSource::new())),
                        );
                    }
                    return;
                }
                if self.both_inputs_are(node, Type::number_or_oddball()) {
                    self.visit_binop_use_info_propagate(
                        node,
                        UseInfo::truncating_word32(),
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.mask_shift_operand(node, rhs_type);
                        self.change_to_pure_op(node, lowering.machine().word32_shr());
                    }
                    return;
                }
                self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    node,
                    checked_use_info_as_word32_from_hint(
                        hint,
                        IdentifyZeros::IdentifyZeros,
                        Ptr::to(&mut FeedbackSource::new()),
                    ),
                    MachineRepresentation::Word32,
                    Type::unsigned32(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.mask_shift_operand(node, rhs_type);
                    self.change_to_pure_op(node, lowering.machine().word32_shr());
                }
            }
            IrOpcodeValue::NumberAbs => {
                // number_abs maps both 0 and -0 to 0, so we can generally
                // pass the IdentifyZeros truncation to its input, and
                // choose to ignore minus zero in all cases.
                let input_type = self.type_of(node.input_at(0));
                if input_type.is(Type::unsigned32_or_minus_zero()) {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut Type::intersect(input_type, Type::unsigned32(), self.zone())),
                                node.input_at(0),
                            ),
                        );
                    }
                } else if input_type.is(Type::signed32_or_minus_zero()) {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut Type::intersect(input_type, Type::unsigned32(), self.zone())),
                                lowering.int32_abs(node),
                            ),
                        );
                    }
                } else if input_type.is(self.type_cache.positive_integer_or_nan) {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_op(node, self.float64_op(node));
                    }
                }
            }
            IrOpcodeValue::NumberClz32 => {
                self.visit_unop_propagate(
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.change_op(node, self.uint32_op(node));
                }
            }
            IrOpcodeValue::NumberImul => {
                self.visit_binop_use_info_propagate(
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.change_op(node, self.uint32_op(node));
                }
            }
            IrOpcodeValue::NumberFround => {
                self.visit_unop_propagate(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.change_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberMax => {
                // It is safe to use the feedback types for left and right hand side
                // here, since we can only narrow those types and thus we can only
                // promise a more specific truncation.
                // For NumberMax we generally propagate whether the truncation
                // identifies zeros to the inputs, and we choose to ignore minus
                // zero in those cases.
                let lhs_type = self.type_of(node.input_at(0));
                let rhs_type = self.type_of(node.input_at(1));
                if (lhs_type.is(Type::unsigned32()) && rhs_type.is(Type::unsigned32()))
                    || (lhs_type.is(Type::unsigned32_or_minus_zero())
                        && rhs_type.is(Type::unsigned32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    self.visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        lowering.do_max(node, lowering.machine().uint32_less_than(), MachineRepresentation::Word32);
                    }
                } else if (lhs_type.is(Type::signed32()) && rhs_type.is(Type::signed32()))
                    || (lhs_type.is(Type::signed32_or_minus_zero())
                        && rhs_type.is(Type::signed32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    self.visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        lowering.do_max(node, lowering.machine().int32_less_than(), MachineRepresentation::Word32);
                    }
                } else if self.jsgraph.machine().is64()
                    && lhs_type.is(self.type_cache.safe_integer)
                    && rhs_type.is(self.type_cache.safe_integer)
                {
                    self.visit_int64_binop::<{ Phase::PROPAGATE as u32 }>(node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        lowering.do_max(node, lowering.machine().int64_less_than(), MachineRepresentation::Word64);
                    }
                } else {
                    self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        node,
                        UseInfo::truncating_float64(truncation.identify_zeros()),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        // If the right hand side is not NaN, and the left hand side
                        // is not NaN (or -0 if the difference between the zeros is
                        // observed), we can do a simple floating point comparison here.
                        if lhs_type.is(if truncation.identifies_zero_and_minus_zero() {
                            Type::ordered_number()
                        } else {
                            Type::plain_number()
                        }) && rhs_type.is(Type::ordered_number())
                        {
                            lowering.do_max(
                                node,
                                lowering.machine().float64_less_than(),
                                MachineRepresentation::Float64,
                            );
                        } else {
                            self.change_op(node, self.float64_op(node));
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
                let lhs_type = self.type_of(node.input_at(0));
                let rhs_type = self.type_of(node.input_at(1));
                if (lhs_type.is(Type::unsigned32()) && rhs_type.is(Type::unsigned32()))
                    || (lhs_type.is(Type::unsigned32_or_minus_zero())
                        && rhs_type.is(Type::unsigned32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    self.visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        lowering.do_min(node, lowering.machine().uint32_less_than(), MachineRepresentation::Word32);
                    }
                } else if (lhs_type.is(Type::signed32()) && rhs_type.is(Type::signed32()))
                    || (lhs_type.is(Type::signed32_or_minus_zero())
                        && rhs_type.is(Type::signed32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    self.visit_word32_truncating_binop::<{ Phase::PROPAGATE as u32 }>(node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        lowering.do_min(node, lowering.machine().int32_less_than(), MachineRepresentation::Word32);
                    }
                } else if self.jsgraph.machine().is64()
                    && lhs_type.is(self.type_cache.safe_integer)
                    && rhs_type.is(self.type_cache.safe_integer)
                {
                    self.visit_int64_binop::<{ Phase::PROPAGATE as u32 }>(node);
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        lowering.do_min(node, lowering.machine().int64_less_than(), MachineRepresentation::Word64);
                    }
                } else {
                    self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        node,
                        UseInfo::truncating_float64(truncation.identify_zeros()),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        // If the left hand side is not NaN, and the right hand side
                        // is not NaN (or -0 if the difference between the zeros is
                        // observed), we can do a simple floating point comparison here.
                        if lhs_type.is(Type::ordered_number())
                            && rhs_type.is(if truncation.identifies_zero_and_minus_zero() {
                                Type::ordered_number()
                            } else {
                                Type::plain_number()
                            })
                        {
                            lowering.do_min(
                                node,
                                lowering.machine().float64_less_than_or_equal(),
                                MachineRepresentation::Float64,
                            );
                        } else {
                            self.change_op(node, self.float64_op(node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeNumberPow => {
                // Checked float64 ** float64 => float64
                self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    node,
                    UseInfo::checked_number_or_oddball_as_float64(
                        IdentifyZeros::DistinguishZeros,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.change_to_pure_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberAtan2 | IrOpcodeValue::NumberPow => {
                self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.change_op(node, self.float64_op(node));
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
                let input_type = self.type_of(node.input_at(0));
                self.visit_unop_propagate(
                    node,
                    UseInfo::truncating_float64(truncation.identify_zeros()),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    if input_type.is(self.type_cache.integer_or_minus_zero_or_nan) {
                        self.defer_replacement(node, node.input_at(0));
                    } else if matches!(node.opcode(), IrOpcodeValue::NumberRound) {
                        self.defer_replacement(node, lowering.float64_round(node));
                    } else {
                        self.change_op(node, self.float64_op(node));
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntAsIntN | IrOpcodeValue::SpeculativeBigIntAsUintN => {
                let is_asuintn = matches!(node.opcode(), IrOpcodeValue::SpeculativeBigIntAsUintN);
                let p = *speculative_bigint_as_n_parameters_of(node.op());
                // DCHECK_LE(0, p.bits());
                // DCHECK_LE(p.bits(), 64);
                self.process_input(node, 0, UseInfo::checked_bigint_truncating_word64(*p.feedback()));
                self.set_output(
                    node,
                    MachineRepresentation::Word64,
                    if is_asuintn { Type::unsigned_bigint64() } else { Type::signed_bigint64() },
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    if p.bits() == 0 {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut Type::unsigned_bigint63()),
                                self.jsgraph.int64_constant(0),
                            ),
                        );
                    } else if p.bits() == 64 {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut if is_asuintn {
                                    Type::unsigned_bigint64()
                                } else {
                                    Type::signed_bigint64()
                                }),
                                node.input_at(0),
                            ),
                        );
                    } else if is_asuintn {
                        let mask = 1u64.wrapping_shl(p.bits() as u32).wrapping_sub(1) as usize;
                        self.change_unary_to_pure_binary_op(
                            node,
                            lowering.machine().word64_and(),
                            1,
                            self.jsgraph.int64_constant(mask as isize),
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
                        let shift = 64i32.wrapping_sub(p.bits()) as usize;
                        let value = node.input_at(0);
                        let shifted = self.graph().new_node_with_2_nodes(
                            lowering.machine().word64_shl(),
                            value,
                            self.jsgraph.uint64_constant(shift),
                        );
                        let unshifted = self.graph().new_node_with_2_nodes(
                            lowering.machine().word64_sar(),
                            shifted,
                            self.jsgraph.uint64_constant(shift),
                        );
                        self.replace_with_pure_node(node, unshifted);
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
                self.visit_unop_propagate(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.change_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberSign => {
                if self.input_is(node, Type::signed32()) {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(node, lowering.int32_sign(node));
                    }
                } else {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(node, lowering.float64_sign(node));
                    }
                }
            }
            IrOpcodeValue::NumberSilenceNaN => {
                let input_type = self.type_of(node.input_at(0));
                if input_type.is(Type::ordered_number()) {
                    // No need to silence anything if the input cannot be NaN.
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    let mode = silence_nan_mode_of(node.op());
                    if matches!(mode, SilenceNanMode::PreserveUndefined) && input_type.maybe(Type::undefined()) {
                        self.visit_unop_propagate(
                            node,
                            UseInfo::truncating_float64_or_undefined(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        // We preserve number_silence_nan here and lower in graph builder.
                    } else {
                        self.visit_unop_propagate(
                            node,
                            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.change_op(node, self.float64_op(node));
                        }
                    }
                }
            }
            IrOpcodeValue::NumberSqrt => {
                self.visit_unop_propagate(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.change_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberToBoolean => {
                // For number_to_boolean we don't care whether the input is 0 or
                // -0, since both of them are mapped to false anyways, so we
                // can generally pass IdentifyZeros truncation.
                let input_type = self.type_of(node.input_at(0));
                if input_type.is(Type::integral32_or_minus_zero_or_nan()) {
                    // 0, -0 and NaN all map to false, so we can safely truncate
                    // all of them to zero here.
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        lowering.do_integral32_to_bit(node);
                    }
                } else if input_type.is(Type::ordered_number()) {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        lowering.do_ordered_number_to_bit(node);
                    }
                } else {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        lowering.do_number_to_bit(node);
                    }
                }
            }
            IrOpcodeValue::NumberToInt32 => {
                // Just change representation if necessary.
                self.visit_unop_propagate(
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::NumberToString => {
                self.visit_unop_propagate(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::NumberToUint32 => {
                // Just change representation if necessary.
                self.visit_unop_propagate(
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::NumberToUint8Clamped => {
                let input_type = self.type_of(node.input_at(0));
                if input_type.is(self.type_cache.uint8_or_minus_zero_or_nan) {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else if input_type.is(Type::unsigned32_or_minus_zero_or_nan()) {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        lowering.do_unsigned32_to_uint8_clamped(node);
                    }
                } else if input_type.is(Type::signed32_or_minus_zero_or_nan()) {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        lowering.do_signed32_to_uint8_clamped(node);
                    }
                } else if input_type.is(self.type_cache.integer_or_minus_zero_or_nan) {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        lowering.do_integer_to_uint8_clamped(node);
                    }
                } else {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        lowering.do_number_to_uint8_clamped(node);
                    }
                }
            }
            IrOpcodeValue::Integral32OrMinusZeroToBigInt => {
                self.visit_unop_propagate(
                    node,
                    UseInfo::word64(IdentifyZeros::IdentifyZeros),
                    MachineRepresentation::Word64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.defer_replacement(
                        node,
                        self.insert_type_override_for_verifier(
                            Ptr::to(&mut NodeProperties::get_type(node)),
                            node.input_at(0),
                        ),
                    );
                }
            }
            IrOpcodeValue::ReferenceEqual => {
                self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.change_op(node, lowering.machine().word32_equal());
                }
            }
            IrOpcodeValue::SameValueNumbersOnly => {
                self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::SameValue => {
                if truncation.is_unused() {
                    self.visit_unused_propagate(node, UseInfo::none());
                    return;
                }
                if self.both_inputs_are(node, Type::number()) {
                    self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_op(node, lowering.simplified().number_same_value());
                    }
                } else {
                    self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::TypeOf => {
                self.visit_unop_propagate(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::NewConsString => {
                self.process_input(node, 0, UseInfo::truncating_word32()); // length
                self.process_input(node, 1, UseInfo::any_tagged()); // first
                self.process_input(node, 2, UseInfo::any_tagged()); // second
                self.set_output(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::SpeculativeBigIntAdd
            | IrOpcodeValue::SpeculativeBigIntSubtract
            | IrOpcodeValue::SpeculativeBigIntMultiply => {
                if truncation.is_unused() && self.both_inputs_are(node, Type::bigint()) {
                    self.visit_unused_propagate(node, UseInfo::none());
                    return;
                }
                if is64() && truncation.is_used_as_word64() {
                    self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_to_pure_op(node, self.int64_op(node));
                    }
                    return;
                }
                let hint = bigint_operation_hint_of(node.op());
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Word64,
                            Type::signed_bigint64(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.change_op(node, self.int64_overflow_op(node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.change_op(node, self.bigint_op(node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntDivide | IrOpcodeValue::SpeculativeBigIntModulus => {
                if truncation.is_unused() && self.both_inputs_are(node, Type::bigint()) {
                    self.visit_unused_propagate(node, UseInfo::none());
                    return;
                }
                let hint = bigint_operation_hint_of(node.op());
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Word64,
                            Type::signed_bigint64(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.change_op(node, self.int64_overflow_op(node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.change_op(node, self.bigint_op(node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntBitwiseAnd
            | IrOpcodeValue::SpeculativeBigIntBitwiseOr
            | IrOpcodeValue::SpeculativeBigIntBitwiseXor => {
                if truncation.is_unused() && self.both_inputs_are(node, Type::bigint()) {
                    self.visit_unused_propagate(node, UseInfo::none());
                    return;
                }
                if is64() && truncation.is_used_as_word64() {
                    self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_to_pure_op(node, self.int64_op(node));
                    }
                    return;
                }
                let hint = bigint_operation_hint_of(node.op());
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Word64,
                            Type::signed_bigint64(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.change_to_pure_op(node, self.int64_op(node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.change_op(node, self.bigint_op(node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntShiftLeft | IrOpcodeValue::SpeculativeBigIntShiftRight => {
                if truncation.is_unused() && self.both_inputs_are(node, Type::bigint()) {
                    self.visit_unused_propagate(node, UseInfo::none());
                    return;
                }
                if is64() && self.try_optimize_bigint64_shift::<{ Phase::PROPAGATE as u32 }>(node, truncation, lowering)
                {
                    return;
                }
                // DCHECK_EQ(bigint_operation_hint_of(node->op()), BigIntOperationHint::kBigInt);
                self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    node,
                    UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.change_op(node, self.bigint_op(node));
                }
            }
            IrOpcodeValue::SpeculativeBigIntEqual
            | IrOpcodeValue::SpeculativeBigIntLessThan
            | IrOpcodeValue::SpeculativeBigIntLessThanOrEqual => {
                // Loose equality can throw a type_error when failing to cast an object
                // operand to primitive.
                if truncation.is_unused() && self.both_inputs_are(node, Type::bigint()) {
                    self.visit_unused_propagate(node, UseInfo::none());
                    return;
                }
                let hint = bigint_operation_hint_of(node.op());
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Bit,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.change_to_pure_op(node, self.int64_op(node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.change_to_pure_op(node, self.bigint_op(node));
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
                    self.visit_unop_propagate(
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_unary_to_pure_binary_op(
                            node,
                            lowering.machine().int64_sub(),
                            0,
                            self.jsgraph.int64_constant(0),
                        );
                    }
                } else {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_to_pure_op(node, lowering.simplified().bigint_negate());
                    }
                }
            }
            IrOpcodeValue::StringConcat => {
                // TODO(turbofan): We currently depend on having this first length input
                // to make sure that the overflow check is properly scheduled before the
                // actual string concatenation. We should also use the length to pass it
                // to the builtin or decide in optimized code how to construct the
                // resulting string (i.e. cons string or sequential string).
                self.process_input(node, 0, UseInfo::tagged_signed()); // length
                self.process_input(node, 1, UseInfo::any_tagged()); // first
                self.process_input(node, 2, UseInfo::any_tagged()); // second
                self.set_output(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::StringEqual
            | IrOpcodeValue::StringLessThan
            | IrOpcodeValue::StringLessThanOrEqual
            | IrOpcodeValue::StringOrOddballStrictEqual => {
                self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringCharCodeAt => {
                self.visit_binop_use_info_propagate(
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::word(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringCodePointAt => {
                self.visit_binop_use_info_propagate(
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::word(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringFromSingleCharCode => {
                self.visit_unop_propagate(
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringFromSingleCodePoint => {
                self.visit_unop_propagate(
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringFromCodePointAt => {
                self.visit_binop_use_info_propagate(
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::word(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringIndexOf => {
                self.process_input(node, 0, UseInfo::any_tagged());
                self.process_input(node, 1, UseInfo::any_tagged());
                self.process_input(node, 2, UseInfo::tagged_signed());
                self.set_output(node, MachineRepresentation::TaggedSigned, Type::any());
            }
            IrOpcodeValue::StringLength | IrOpcodeValue::StringWrapperLength => {
                self.visit_unop_propagate(node, UseInfo::tagged_pointer(), MachineRepresentation::Word32, Type::any());
            }
            IrOpcodeValue::TypedArrayLength => {
                self.visit_unop_propagate(
                    node,
                    UseInfo::any_tagged(),
                    MachineType::PointerRepresentation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::StringSubstring => {
                self.process_input(node, 0, UseInfo::any_tagged());
                self.process_input(node, 1, UseInfo::truncating_word32());
                self.process_input(node, 2, UseInfo::truncating_word32());
                self.process_remaining_inputs_propagate(node, 3);
                self.set_output(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::StringToLowerCaseIntl | IrOpcodeValue::StringToUpperCaseIntl => {
                self.process_input(node, 0, UseInfo::any_tagged());
                self.process_input(node, 1, UseInfo::tagged_pointer());
                self.process_input(node, 2, UseInfo::tagged_pointer());
                self.process_remaining_inputs_propagate(node, 3);
                self.set_output(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::StringLocaleCompareIntl => {
                self.process_input(node, 0, UseInfo::any_tagged()); // localeCompareFn
                self.process_input(node, 1, UseInfo::any_tagged()); // left
                self.process_input(node, 2, UseInfo::any_tagged()); // right
                self.process_input(node, 3, UseInfo::any_tagged()); // locales
                self.process_input(node, 4, UseInfo::tagged_pointer()); // context
                self.process_input(node, 5, UseInfo::tagged_pointer()); // frame_state
                self.process_remaining_inputs_propagate(node, 6);
                self.set_output(node, MachineRepresentation::TaggedSigned, Type::any());
            }
            IrOpcodeValue::CheckBounds => {
                self.visit_check_bounds::<{ Phase::PROPAGATE as u32 }>(node, lowering);
            }
            IrOpcodeValue::CheckHeapObject => {
                if self.input_cannot_be(node, Type::signed_small()) {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                } else {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::CheckIf => {
                self.process_input(node, 0, UseInfo::bool());
                self.process_remaining_inputs_propagate(node, 1);
                self.set_output(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::CheckInternalizedString => {
                self.visit_check::<{ Phase::PROPAGATE as u32 }>(node, Type::internalized_string(), lowering);
            }
            IrOpcodeValue::CheckNumber => {
                let input_type = self.type_of(node.input_at(0));
                if input_type.is(Type::number()) {
                    self.visit_noop::<{ Phase::PROPAGATE as u32 }>(node, truncation, Type::any());
                } else {
                    self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Tagged, Type::any());
                }
            }
            IrOpcodeValue::CheckNumberOrUndefined => {
                let input_type = self.type_of(node.input_at(0));
                let output_type = Type::intersect(input_type, Type::number_or_undefined(), self.zone());
                if input_type.is(Type::number_or_undefined()) {
                    if truncation.is_unused() {
                        self.visit_unused_propagate(node, UseInfo::none());
                    } else if truncation.truncates_boolean_and_null_and_bigint_to_number() {
                        self.visit_unop_propagate(
                            node,
                            UseInfo::truncating_float64_or_undefined(truncation.identify_zeros()),
                            MachineRepresentation::Float64,
                            output_type,
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.defer_replacement(node, node.input_at(0));
                        }
                    } else {
                        self.visit_noop::<{ Phase::PROPAGATE as u32 }>(node, truncation, output_type);
                    }
                } else {
                    self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Tagged, output_type);
                }
            }
            IrOpcodeValue::CheckNumberFitsInt32 => {
                let input_type = self.type_of(node.input_at(0));
                if input_type.is(Type::signed32()) {
                    self.visit_noop::<{ Phase::PROPAGATE as u32 }>(node, truncation, Type::any());
                } else {
                    self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Tagged, Type::any());
                }
            }
            IrOpcodeValue::CheckReceiver => {
                self.visit_check::<{ Phase::PROPAGATE as u32 }>(node, Type::receiver(), lowering);
            }
            IrOpcodeValue::CheckReceiverOrNullOrUndefined => {
                self.visit_check::<{ Phase::PROPAGATE as u32 }>(node, Type::receiver_or_null_or_undefined(), lowering);
            }
            IrOpcodeValue::CheckSmi => {
                let params = check_parameters_of(node.op());
                if smi_values_are32_bits() && truncation.is_used_as_word32() {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::checked_signed_small_as_word32(IdentifyZeros::DistinguishZeros, *params.feedback()),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                } else {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::checked_signed_small_as_tagged_signed(
                            *params.feedback(),
                            IdentifyZeros::DistinguishZeros,
                        ),
                        MachineRepresentation::TaggedSigned,
                        Type::any(),
                    );
                }
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::CheckString => {
                let params = check_parameters_of(node.op());
                if self.input_is(node, Type::string()) {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(*params.feedback()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckStringOrStringWrapper => {
                let params = check_parameters_of(node.op());
                if self.input_is(node, Type::string_or_string_wrapper()) {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(*params.feedback()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckStringOrOddball => {
                let params = check_parameters_of(node.op());
                if self.input_is(node, Type::string_or_oddball()) {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(*params.feedback()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckSymbol => {
                self.visit_check::<{ Phase::PROPAGATE as u32 }>(node, Type::symbol(), lowering);
            }
            IrOpcodeValue::Allocate => {
                self.process_input(node, 0, UseInfo::word());
                self.process_remaining_inputs_propagate(node, 1);
                self.set_output(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::LoadFramePointer => {
                self.set_output(node, MachineType::PointerRepresentation(), Type::any());
            }
            IrOpcodeValue::LoadStackPointer => {
                self.set_output(node, MachineType::PointerRepresentation(), Type::any());
            }
            IrOpcodeValue::SetStackPointer => {
                self.set_output(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::LoadMessage => {
                if truncation.is_unused() {
                    self.visit_unused_propagate(node, UseInfo::none());
                    return;
                }
                self.visit_unop_propagate(node, UseInfo::word(), MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::StoreMessage => {
                self.process_input(node, 0, UseInfo::word());
                self.process_input(node, 1, UseInfo::any_tagged());
                self.process_remaining_inputs_propagate(node, 2);
                self.set_output(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::LoadFieldByIndex => {
                if truncation.is_unused() {
                    self.visit_unused_propagate(node, UseInfo::none());
                    return;
                }
                self.visit_binop_use_info_propagate(
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::LoadDictionaryField => {
                self.process_input(node, 0, UseInfo::any_tagged()); // lookup start object
                self.process_input(node, 1, UseInfo::any_tagged()); // receiver
                self.process_input(node, 2, UseInfo::any_tagged()); // context
                self.process_input(node, 3, UseInfo::any_tagged()); // frame state
                self.process_remaining_inputs_propagate(node, 4); // effect and control
                self.set_output(node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::LoadField => {
                if truncation.is_unused() {
                    self.visit_unused_propagate(node, UseInfo::none());
                    return;
                }
                let mut access = *field_access_of(node.op());
                let representation = access.machine_type.representation();
                self.visit_unop_propagate(node, use_info_for_base_pointer(access.p()), representation, Type::any());
            }
            IrOpcodeValue::StoreField => {
                let mut access = *field_access_of(node.op());
                let value_node = node.input_at(1);
                let input_info = self.get_info(value_node);
                let mut field_representation = access.machine_type.representation();
                // Convert to Smi if possible, such that we can avoid a write barrier.
                if matches!(field_representation, MachineRepresentation::Tagged)
                    && self.type_of(value_node).is(Type::signed_small())
                {
                    field_representation = MachineRepresentation::TaggedSigned;
                }
                let write_barrier_kind = self.write_barrier_kind_for_i32(
                    access.base_is_tagged,
                    field_representation,
                    access.offset,
                    access.type_,
                    input_info.representation(),
                    value_node,
                );
                self.process_input(node, 0, use_info_for_base_pointer(access.p()));
                self.process_input(
                    node,
                    1,
                    truncating_use_info_from_representation(field_representation, Ptr::to(&mut Type::any())),
                );
                self.process_remaining_inputs_propagate(node, 2);
                self.set_output(node, MachineRepresentation::None, Type::any());
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    if (write_barrier_kind as i32) < access.write_barrier_kind as i32 {
                        access.write_barrier_kind = write_barrier_kind;
                        self.change_op(node, self.jsgraph.simplified().store_field(access.p(), true));
                    }
                }
            }
            IrOpcodeValue::LoadElement => {
                if truncation.is_unused() {
                    self.visit_unused_propagate(node, UseInfo::none());
                    return;
                }
                let mut access = *element_access_of(node.op());
                self.visit_binop_use_info_propagate(
                    node,
                    use_info_for_base_pointer_element_access(access.p()),
                    UseInfo::word(),
                    access.machine_type.representation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::LoadStackArgument => {
                if truncation.is_unused() {
                    self.visit_unused_propagate(node, UseInfo::none());
                    return;
                }
                self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    node,
                    UseInfo::word(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::StoreElement => {
                let mut access = *element_access_of(node.op());
                let value_node = node.input_at(2);
                let input_info = self.get_info(value_node);
                let mut element_representation = access.machine_type.representation();
                // Convert to Smi if possible, such that we can avoid a write barrier.
                if matches!(element_representation, MachineRepresentation::Tagged)
                    && self.type_of(value_node).is(Type::signed_small())
                {
                    element_representation = MachineRepresentation::TaggedSigned;
                }
                let write_barrier_kind = self.write_barrier_kind_for(
                    access.base_is_tagged,
                    element_representation,
                    access.type_,
                    input_info.representation(),
                    value_node,
                );
                self.process_input(node, 0, use_info_for_base_pointer_element_access(access.p())); // base
                self.process_input(node, 1, UseInfo::word()); // index
                self.process_input(
                    node,
                    2,
                    truncating_use_info_from_representation(element_representation, access.type_.p()),
                ); // value
                self.process_remaining_inputs_propagate(node, 3);
                self.set_output(node, MachineRepresentation::None, Type::any());
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    if (write_barrier_kind as i32) < access.write_barrier_kind as i32 {
                        access.write_barrier_kind = write_barrier_kind;
                        self.change_op(node, self.jsgraph.simplified().store_element(access.p()));
                    }
                }
            }
            IrOpcodeValue::NumberIsFloat64Hole => {
                self.visit_unop_propagate(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::TransitionAndStoreElement => {
                let value_type = self.type_of(node.input_at(2));
                self.process_input(node, 0, UseInfo::any_tagged()); // array
                self.process_input(node, 1, UseInfo::word()); // index
                if value_type.is(Type::signed_small()) {
                    self.process_input(node, 2, UseInfo::truncating_word32()); // value
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_op(node, self.simplified().store_signed_small_element());
                    }
                } else if value_type.is(Type::number()) {
                    self.process_input(node, 2, UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros)); // value
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        let double_map = double_map_parameter_of(node.op());
                        self.change_op(node, self.simplified().transition_and_store_number_element(double_map));
                    }
                } else if value_type.is(Type::non_number()) {
                    self.process_input(node, 2, UseInfo::any_tagged()); // value
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        let fast_map = fast_map_parameter_of(node.op());
                        self.change_op(
                            node,
                            self.simplified().transition_and_store_non_number_element(fast_map, value_type),
                        );
                    }
                } else {
                    self.process_input(node, 2, UseInfo::any_tagged()); // value
                }
                self.process_remaining_inputs_propagate(node, 3);
                self.set_output(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::LoadTypedElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(node.op()));
                self.process_input(node, 0, UseInfo::any_tagged()); // buffer
                self.process_input(node, 1, UseInfo::any_tagged()); // base pointer
                self.process_input(node, 2, UseInfo::word()); // external pointer
                self.process_input(node, 3, UseInfo::word()); // index
                self.process_remaining_inputs_propagate(node, 4);
                self.set_output(node, rep, Type::any());
            }
            IrOpcodeValue::LoadDataViewElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(node.op()));
                self.process_input(node, 0, UseInfo::any_tagged()); // object
                self.process_input(node, 1, UseInfo::word()); // base
                self.process_input(node, 2, UseInfo::word()); // index
                self.process_input(node, 3, UseInfo::bool()); // little-endian
                self.process_remaining_inputs_propagate(node, 4);
                self.set_output(node, rep, Type::any());
            }
            IrOpcodeValue::StoreTypedElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(node.op()));
                self.process_input(node, 0, UseInfo::any_tagged()); // buffer
                self.process_input(node, 1, UseInfo::any_tagged()); // base pointer
                self.process_input(node, 2, UseInfo::word()); // external pointer
                self.process_input(node, 3, UseInfo::word()); // index
                self.process_input(node, 4, truncating_use_info_from_representation(rep, Ptr::to(&mut Type::any()))); // value
                self.process_remaining_inputs_propagate(node, 5);
                self.set_output(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::StoreDataViewElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(node.op()));
                self.process_input(node, 0, UseInfo::any_tagged()); // object
                self.process_input(node, 1, UseInfo::word()); // base
                self.process_input(node, 2, UseInfo::word()); // index
                self.process_input(node, 3, truncating_use_info_from_representation(rep, Ptr::to(&mut Type::any()))); // value
                self.process_input(node, 4, UseInfo::bool()); // little-endian
                self.process_remaining_inputs_propagate(node, 5);
                self.set_output(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::ConvertReceiver => {
                let input_type = self.type_of(node.input_at(0));
                self.process_input(node, 0, UseInfo::any_tagged()); // object
                self.process_input(node, 1, UseInfo::any_tagged()); // native_context
                self.process_input(node, 2, UseInfo::any_tagged()); // global_proxy
                self.process_remaining_inputs_propagate(node, 3);
                self.set_output(node, MachineRepresentation::TaggedPointer, Type::any());
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    // Try to optimize the {node} based on the input type.
                    if input_type.is(Type::receiver()) {
                        self.defer_replacement(node, node.input_at(0));
                    } else if input_type.is(Type::null_or_undefined()) {
                        self.defer_replacement(node, node.input_at(2));
                    } else if !input_type.maybe(Type::null_or_undefined()) {
                        self.change_op(
                            node,
                            lowering.simplified().convert_receiver(ConvertReceiverMode::NotNullOrUndefined),
                        );
                    }
                }
            }
            IrOpcodeValue::PlainPrimitiveToNumber => {
                if self.input_is(node, Type::boolean()) {
                    self.visit_unop_propagate(node, UseInfo::bool(), MachineRepresentation::Word32, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_semantics_hint_for_verifier(node.op(), node.input_at(0)),
                        );
                    }
                } else if self.input_is(node, Type::string()) {
                    self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Tagged, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_op(node, self.simplified().string_to_number());
                    }
                } else if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                    if self.input_is(node, Type::number_or_oddball()) {
                        self.visit_unop_propagate(
                            node,
                            UseInfo::truncating_word32(),
                            MachineRepresentation::Word32,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.defer_replacement(
                                node,
                                self.insert_semantics_hint_for_verifier(node.op(), node.input_at(0)),
                            );
                        }
                    } else {
                        self.visit_unop_propagate(
                            node,
                            UseInfo::any_tagged(),
                            MachineRepresentation::Word32,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.change_op(node, self.simplified().plain_primitive_to_word32());
                        }
                    }
                } else if truncation.truncates_oddball_and_bigint_to_number() {
                    if self.input_is(node, Type::number_or_oddball()) {
                        self.visit_unop_propagate(
                            node,
                            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.defer_replacement(
                                node,
                                self.insert_semantics_hint_for_verifier(node.op(), node.input_at(0)),
                            );
                        }
                    } else {
                        self.visit_unop_propagate(
                            node,
                            UseInfo::any_tagged(),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.change_op(node, self.simplified().plain_primitive_to_float64());
                        }
                    }
                } else {
                    self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Tagged, Type::any());
                }
            }
            IrOpcodeValue::SpeculativeToNumber => {
                let p = number_operation_parameters_of(node.op());
                match p.hint() {
                    NumberOperationHint::SignedSmall | NumberOperationHint::SignedSmallInputs => {
                        self.visit_unop_propagate(
                            node,
                            checked_use_info_as_word32_from_hint(
                                p.hint(),
                                IdentifyZeros::DistinguishZeros,
                                p.feedback(),
                            ),
                            MachineRepresentation::Word32,
                            Type::signed32(),
                        );
                    }
                    NumberOperationHint::AdditiveSafeInteger
                    | NumberOperationHint::Number
                    | NumberOperationHint::NumberOrBoolean
                    | NumberOperationHint::NumberOrOddball => {
                        self.visit_unop_propagate(
                            node,
                            checked_use_info_as_float64_from_hint(
                                p.hint(),
                                p.feedback(),
                                IdentifyZeros::DistinguishZeros,
                            ),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                    }
                }
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::SpeculativeToBigInt => {
                if truncation.is_unused() && self.input_is(node, Type::bigint()) {
                    self.visit_unused_propagate(node, UseInfo::none());
                    return;
                }
                if is64() && truncation.is_used_as_word64() {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                } else {
                    let p = bigint_operation_parameters_of(node.op());
                    match p.hint() {
                        BigIntOperationHint::BigInt64 => {
                            self.visit_unop_propagate(
                                node,
                                UseInfo::checked_bigint64_as_word64(*p.feedback()),
                                MachineRepresentation::Word64,
                                Type::any(),
                            );
                        }
                        BigIntOperationHint::BigInt => {
                            self.visit_unop_propagate(
                                node,
                                UseInfo::checked_bigint_as_tagged_pointer(*p.feedback()),
                                MachineRepresentation::TaggedPointer,
                                Type::any(),
                            );
                        }
                    }
                }
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::ObjectIsArrayBufferView => {
                // TODO(turbofan): Introduce a Type::ArrayBufferView?
                self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Bit, Type::any());
            }
            IrOpcodeValue::ObjectIsBigInt => {
                self.visit_object_is::<{ Phase::PROPAGATE as u32 }>(node, Type::bigint(), lowering);
            }
            IrOpcodeValue::ObjectIsCallable => {
                self.visit_object_is::<{ Phase::PROPAGATE as u32 }>(node, Type::callable(), lowering);
            }
            IrOpcodeValue::ObjectIsConstructor => {
                // TODO(turbofan): Introduce a Type::Constructor?
                self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Bit, Type::any());
            }
            IrOpcodeValue::ObjectIsDetectableCallable => {
                self.visit_object_is::<{ Phase::PROPAGATE as u32 }>(node, Type::detectable_callable(), lowering);
            }
            IrOpcodeValue::ObjectIsFiniteNumber => {
                let input_type = self.get_upper_bound(node.input_at(0));
                if input_type.is(self.type_cache.safe_integer) {
                    self.visit_unop_propagate(node, UseInfo::none(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.true_type()),
                                lowering.jsgraph().int32_constant(1),
                            ),
                        );
                    }
                } else if !input_type.maybe(Type::number()) {
                    self.visit_unop_propagate(node, UseInfo::any(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.false_type()),
                                lowering.jsgraph().int32_constant(0),
                            ),
                        );
                    }
                } else if input_type.is(Type::number()) {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_op(node, lowering.simplified().number_is_finite());
                    }
                } else {
                    self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Bit, Type::any());
                }
            }
            IrOpcodeValue::NumberIsFinite => {
                self.visit_unop_propagate(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsSafeInteger => {
                let input_type = self.get_upper_bound(node.input_at(0));
                if input_type.is(self.type_cache.safe_integer) {
                    self.visit_unop_propagate(node, UseInfo::none(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.true_type()),
                                lowering.jsgraph().int32_constant(1),
                            ),
                        );
                    }
                } else if !input_type.maybe(Type::number()) {
                    self.visit_unop_propagate(node, UseInfo::any(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.false_type()),
                                lowering.jsgraph().int32_constant(0),
                            ),
                        );
                    }
                } else if input_type.is(Type::number()) {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_op(node, lowering.simplified().number_is_safe_integer());
                    }
                } else {
                    self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Bit, Type::any());
                }
            }
            IrOpcodeValue::NumberIsSafeInteger => {
                unreachable!();
            }
            IrOpcodeValue::ObjectIsInteger => {
                let input_type = self.get_upper_bound(node.input_at(0));
                if input_type.is(self.type_cache.safe_integer) {
                    self.visit_unop_propagate(node, UseInfo::none(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.true_type()),
                                lowering.jsgraph().int32_constant(1),
                            ),
                        );
                    }
                } else if !input_type.maybe(Type::number()) {
                    self.visit_unop_propagate(node, UseInfo::any(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.false_type()),
                                lowering.jsgraph().int32_constant(0),
                            ),
                        );
                    }
                } else if input_type.is(Type::number()) {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_op(node, lowering.simplified().number_is_integer());
                    }
                } else {
                    self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Bit, Type::any());
                }
            }
            IrOpcodeValue::NumberIsInteger => {
                self.visit_unop_propagate(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsMinusZero => {
                let input_type = self.get_upper_bound(node.input_at(0));
                if input_type.is(Type::minus_zero()) {
                    self.visit_unop_propagate(node, UseInfo::none(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.true_type()),
                                lowering.jsgraph().int32_constant(1),
                            ),
                        );
                    }
                } else if !input_type.maybe(Type::minus_zero()) {
                    self.visit_unop_propagate(node, UseInfo::any(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.false_type()),
                                lowering.jsgraph().int32_constant(0),
                            ),
                        );
                    }
                } else if input_type.is(Type::number()) {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_op(node, self.simplified().number_is_minus_zero());
                    }
                } else {
                    self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Bit, Type::any());
                }
            }
            IrOpcodeValue::ObjectIsNaN => {
                let input_type = self.get_upper_bound(node.input_at(0));
                if input_type.is(Type::nan()) {
                    self.visit_unop_propagate(node, UseInfo::none(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.true_type()),
                                lowering.jsgraph().int32_constant(1),
                            ),
                        );
                    }
                } else if !input_type.maybe(Type::nan()) {
                    self.visit_unop_propagate(node, UseInfo::any(), MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.false_type()),
                                lowering.jsgraph().int32_constant(0),
                            ),
                        );
                    }
                } else if input_type.is(Type::number()) {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_op(node, self.simplified().number_is_nan());
                    }
                } else {
                    self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Bit, Type::any());
                }
            }
            IrOpcodeValue::NumberIsNaN => {
                self.visit_unop_propagate(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsNonCallable => {
                self.visit_object_is::<{ Phase::PROPAGATE as u32 }>(node, Type::non_callable(), lowering);
            }
            IrOpcodeValue::ObjectIsNumber => {
                self.visit_object_is::<{ Phase::PROPAGATE as u32 }>(node, Type::number(), lowering);
            }
            IrOpcodeValue::ObjectIsReceiver => {
                self.visit_object_is::<{ Phase::PROPAGATE as u32 }>(node, Type::receiver(), lowering);
            }
            IrOpcodeValue::ObjectIsSmi => {
                // TODO(turbofan): Optimize based on input representation.
                self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Bit, Type::any());
            }
            IrOpcodeValue::ObjectIsString => {
                self.visit_object_is::<{ Phase::PROPAGATE as u32 }>(node, Type::string(), lowering);
            }
            IrOpcodeValue::ObjectIsSymbol => {
                self.visit_object_is::<{ Phase::PROPAGATE as u32 }>(node, Type::symbol(), lowering);
            }
            IrOpcodeValue::ObjectIsUndetectable => {
                self.visit_object_is::<{ Phase::PROPAGATE as u32 }>(node, Type::undetectable(), lowering);
            }
            IrOpcodeValue::ArgumentsLength | IrOpcodeValue::RestLength => {
                self.set_output(node, MachineRepresentation::TaggedSigned, Type::any());
            }
            IrOpcodeValue::NewDoubleElements | IrOpcodeValue::NewSmiOrObjectElements => {
                self.visit_unop_propagate(node, UseInfo::word(), MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::NewArgumentsElements => {
                self.visit_unop_propagate(
                    node,
                    UseInfo::tagged_signed(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckFloat64Hole => {
                let input_type = self.type_of(node.input_at(0));
                let mode = check_float64_hole_parameters_of(node.op()).mode();
                if matches!(mode, CheckFloat64HoleMode::AllowReturnHole) {
                    // If {mode} is allow-return-hole _and_ the {truncation}
                    // identifies NaN and undefined, we can just pass along
                    // the {truncation} and completely wipe the {node}.
                    if truncation.is_unused() {
                        self.visit_unused_propagate(node, UseInfo::none());
                        return;
                    }
                    if truncation.truncates_oddball_and_bigint_to_number() {
                        self.visit_unop_propagate(
                            node,
                            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                            self.defer_replacement(node, node.input_at(0));
                        }
                        return;
                    }
                }
                self.visit_unop_propagate(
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
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() && input_type.is(Type::number()) {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::ChangeFloat64HoleToTagged => {
                // If the {truncation} identifies NaN and undefined, we can just pass
                // along the {truncation} and completely wipe the {node}.
                if truncation.is_unused() {
                    self.visit_unused_propagate(node, UseInfo::none());
                    return;
                }
                if truncation.truncates_oddball_and_bigint_to_number() {
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                    return;
                }
                self.visit_unop_propagate(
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
                self.visit_unop_propagate(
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
                self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::CheckClosure => {
                self.visit_unop_propagate(
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::ConvertTaggedHoleToUndefined => {
                if self.input_is(node, Type::number_or_hole())
                    && truncation.is_used_as_word32()
                    && !truncation.check_safe_integer()
                {
                    // Propagate the Word32 truncation.
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else if self.input_is(node, Type::number_or_hole())
                    && truncation.truncates_oddball_and_bigint_to_number()
                {
                    // Propagate the Float64 truncation.
                    self.visit_unop_propagate(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else if self.input_is(node, Type::number_or_undefined_or_hole())
                    && truncation.truncates_boolean_and_null_and_bigint_to_number()
                {
                    self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Tagged, Type::any());
                } else if self.input_is(node, Type::non_internal()) {
                    self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Tagged, Type::any());
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    // TODO(turbofan): Add a (Tagged) truncation that identifies hole
                    // and undefined, i.e. for a[i] === obj cases.
                    self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Tagged, Type::any());
                }
            }
            IrOpcodeValue::CheckEqualsSymbol | IrOpcodeValue::CheckEqualsInternalizedString => {
                self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::MapGuard => {
                // Eliminate map_guard nodes here.
                self.visit_unused_propagate(node, UseInfo::none());
            }
            IrOpcodeValue::CheckMaps => {
                let p = check_maps_parameters_of(node.op());
                self.visit_unop_propagate(
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(*p.feedback()),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckHomomorphic => {
                let p = check_homomorphic_parameters_of(node.op());
                self.visit_unop_propagate(
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(*p.feedback()),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::TransitionElementsKind => {
                self.visit_unop_propagate(
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::TransitionElementsKindOrCheckMap => {
                self.visit_unop_propagate(
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::CompareMaps => {
                self.visit_unop_propagate(
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::EnsureWritableFastElements => {
                self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::MaybeGrowFastElements => {
                self.process_input(node, 0, UseInfo::any_tagged()); // object
                self.process_input(node, 1, UseInfo::any_tagged()); // elements
                self.process_input(node, 2, UseInfo::truncating_word32()); // index
                self.process_input(node, 3, UseInfo::truncating_word32()); // length
                self.process_remaining_inputs_propagate(node, 4);
                self.set_output(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::DateNow => {
                self.visit_inputs(node);
                self.set_output(node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::DoubleArrayMax => {
                self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::DoubleArrayMin => {
                self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::FrameState => {
                self.visit_frame_state_propagate(FrameState::new(node));
            }
            IrOpcodeValue::StateValues => {
                self.visit_state_values_propagate(node);
            }
            IrOpcodeValue::ObjectState => {
                self.visit_object_state_propagate(node);
            }
            IrOpcodeValue::ObjectId => {
                self.set_output(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::TypeGuard => {
                if truncation.is_unused() {
                    self.visit_unused_propagate(node, UseInfo::none());
                    return;
                }
                // We just get rid of the sigma here, choosing the best representation
                // for the sigma's type.
                let type_ = self.type_of(node);
                let representation = self.get_output_info_for_phi(type_, truncation);
                // Here we pretend that the input has the sigma's type for the
                // conversion.
                let use_ = UseInfo::new(representation, truncation, TypeCheckKind::None, FeedbackSource::new());
                if Self::propagate::<{ Phase::PROPAGATE as u32 }>() {
                    self.enqueue_input_with_use_info(node, 0, use_);
                } else if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.convert_input(node, 0, use_, type_);
                }
                self.process_remaining_inputs_propagate(node, 1);
                self.set_output(node, representation, Type::any());
            }
            IrOpcodeValue::FinishRegion => {
                self.visit_inputs(node);
                // Assume the output is tagged pointer.
                self.set_output(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::Return => {
                self.visit_return_propagate(node);
                // Assume the output is tagged.
                self.set_output(node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::FindOrderedHashMapEntry => {
                let key_type = self.type_of(node.input_at(1));
                if key_type.is(Type::signed32_or_minus_zero()) {
                    self.visit_binop_use_info_propagate(
                        node,
                        UseInfo::any_tagged(),
                        UseInfo::truncating_word32(),
                        MachineType::PointerRepresentation(),
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                        self.change_op(node, lowering.simplified().find_ordered_hash_map_entry_for_int32_key());
                    }
                } else {
                    self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedSigned,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::FindOrderedHashSetEntry => {
                self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedSigned,
                    Type::any(),
                );
            }
            IrOpcodeValue::WeakCollectionGet => {
                self.visit_binop::<{ Phase::PROPAGATE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::FastApiCall => {
                self.visit_fast_api_call_propagate(node, lowering);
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
                if matches!(node.opcode(), IrOpcodeValue::JSWasmCall) {
                    self.visit_js_wasm_call::<{ Phase::PROPAGATE as u32 }>(node, lowering);
                    return;
                }
                self.visit_inputs(node);
                // Assume the output is tagged.
                self.set_output(node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::DeadValue => {
                self.process_input(node, 0, UseInfo::any());
                self.set_output(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::MemoryBarrier => {
                self.set_output(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::MajorGCForCompilerTesting => {
                self.process_remaining_inputs_propagate(node, 0);
                self.set_output(node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::StaticAssert => {
                // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
                self.visit_unop_propagate(node, UseInfo::bool(), MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::AssertType => {
                self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::VerifyType => {
                let input_type_2 = self.type_of(node.input_at(0));
                self.visit_unop_propagate(node, UseInfo::any_tagged(), MachineRepresentation::Tagged, input_type_2);
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    if input_type_2.can_be_asserted() {
                        self.change_op(node, self.simplified().assert_type(input_type_2));
                    } else {
                        if !V8_FLAGS.fuzzing.to_value() {
                            fatal!(c"%%VerifyType: unsupported type");
                        }
                        self.disconnect_from_effect_and_control(node);
                    }
                }
            }
            IrOpcodeValue::CheckTurboshaftTypeOf => {
                let info = self.get_info(node.input_at(0));
                let input_rep = info.representation();
                self.process_input(
                    node,
                    0,
                    UseInfo::new(input_rep, Truncation::none(), TypeCheckKind::None, FeedbackSource::new()),
                );
                self.process_input(node, 1, UseInfo::any());
                self.set_output(node, input_rep, Type::any());
            }
            IrOpcodeValue::DebugBreak => {}
            // Nodes from machine graphs.
            IrOpcodeValue::EnterMachineGraph => {
                // DCHECK_EQ(1, node->op()->value_input_count());
                let use_info = *op_parameter::<UseInfo, OpEqualTo<UseInfo>, OpHash<UseInfo>>(node.op());
                self.process_input(node, 0, use_info);
                self.set_output(node, use_info.representation(), Type::any());
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.defer_replacement(
                        node,
                        self.insert_type_override_for_verifier(Ptr::to(&mut Type::machine()), node.input_at(0)),
                    );
                }
            }
            IrOpcodeValue::ExitMachineGraph => {
                // DCHECK_EQ(1, node->op()->value_input_count());
                self.process_input(node, 0, UseInfo::any());
                let p = exit_machine_graph_parameters_of(node.op());
                self.set_output(node, p.output_representation(), *p.output_type());
                if Self::lower::<{ Phase::PROPAGATE as u32 }>() {
                    self.defer_replacement(
                        node,
                        self.insert_type_override_for_verifier(p.output_type(), node.input_at(0)),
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
                while i < node.input_count() {
                    self.process_input(node, i, UseInfo::any());
                    i += 1;
                }
                self.set_output(node, MachineRepresentation::Word32, Type::any());
            }
            IrOpcodeValue::Int64Add
            | IrOpcodeValue::Int64Sub
            | IrOpcodeValue::Uint64Div
            | IrOpcodeValue::Word64And
            | IrOpcodeValue::Word64Shl
            | IrOpcodeValue::Word64Shr
            | IrOpcodeValue::ChangeUint32ToUint64 => {
                let mut i: i32 = 0;
                while i < node.input_count() {
                    self.process_input(node, i, UseInfo::any());
                    i += 1;
                }
                self.set_output(node, MachineRepresentation::Word64, Type::any());
            }
            IrOpcodeValue::Load => {
                let mut i: i32 = 0;
                while i < node.input_count() {
                    self.process_input(node, i, UseInfo::any());
                    i += 1;
                }
                self.set_output(node, load_representation_of(node.op()).representation(), Type::any());
            }
            IrOpcodeValue::GetContinuationPreservedEmbedderData => {
                self.set_output(node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::SetContinuationPreservedEmbedderData => {
                self.process_input(node, 0, UseInfo::any_tagged());
                self.set_output(node, MachineRepresentation::None, Type::any());
            }
            _ => {
                v8_fatal(
                    c"Representation inference: unsupported opcode %i (%s), node #%i\n.".p(),
                    rt::va!(node.opcode() as i32, node.op().mnemonic(), node.id()),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn visit_node_retype(&self, node: Ptr<Node>, truncation: Truncation, lowering: Ptr<SimplifiedLowering>) {
        self.tick_counter.tick_and_maybe_enter_safepoint();
        if Self::lower::<{ Phase::RETYPE as u32 }>() {
            // Kill non-effectful operations that have a None-type input and are thus
            // dead code. Otherwise we might end up lowering the operation in a way,
            // e.g. by replacing it with a constant, that cuts the dependency on a
            // deopting operation (the producer of the None type), possibly resulting
            // in a nonsense schedule.
            if node.op().effect_output_count() == 0
                && node.op().control_output_count() == 0
                && !matches!(node.opcode(), IrOpcodeValue::DeadValue)
                && !matches!(node.opcode(), IrOpcodeValue::StateValues)
                && !matches!(node.opcode(), IrOpcodeValue::FrameState)
                && !matches!(node.opcode(), IrOpcodeValue::Phi)
            {
                rt::object!(SmallVector<Ptr<Node>, 2>, dead_inputs = <SmallVector<Ptr<Node>, 2>>::construct());
                let mut i: i32 = 0;
                while i < node.op().value_input_count() {
                    let input = node.input_at(i);
                    if self.type_of(input).is_none() {
                        dead_inputs.push_back(input);
                    }
                    i += 1;
                }
                if dead_inputs.size() > 0 {
                    let input_count = dead_inputs.size() as i32;
                    for i in 0..input_count {
                        node.replace_input(i, *dead_inputs.index_mut(i as usize));
                    }
                    node.trim_input_count(input_count);
                    self.change_op(node, self.common().dead_value(self.get_info(node).representation(), input_count));
                    self.get_info(node).set_feedback_type(Type::none());
                    return;
                }
            } else {
                // If any of the node's inputs is Type::None(), we turn it into an
                // Unreachable, but keep all value inputs.
                rt::object!(SmallVector<Ptr<Node>, 2>, dead_inputs = <SmallVector<Ptr<Node>, 2>>::construct());
                if node.op().value_output_count() > 0
                    && node.op().control_output_count() == 0
                    && !matches!(node.opcode(), IrOpcodeValue::Phi)
                    && !matches!(node.opcode(), IrOpcodeValue::DeadValue)
                    && !matches!(node.opcode(), IrOpcodeValue::StateValues)
                    && !matches!(node.opcode(), IrOpcodeValue::FrameState)
                {
                    let mut i: i32 = 0;
                    while i < node.op().value_input_count() {
                        let input = node.input_at(i);
                        if self.type_of(input).is_none() {
                            dead_inputs.push_back(input);
                        }
                        i += 1;
                    }
                    let dead_input_count = dead_inputs.size() as i32;
                    if dead_input_count > 0 {
                        // This node is already unreachable, so handle it depending on
                        // control edge.
                        if node.op().control_input_count() > 0 {
                            let effect_input = NodeProperties::get_effect_input(node, 0);
                            let control_input = NodeProperties::get_control_input(node, 0);
                            let unreachable = self.graph().new_node_with_2_nodes(
                                self.common().unreachable(),
                                effect_input,
                                control_input,
                            );
                            replace_effect_control_uses(node, unreachable, control_input);
                            // Now turn this node into a DeadValue.
                            for i in 0..dead_input_count {
                                node.replace_input(i, *dead_inputs.index_mut(i as usize));
                            }
                            node.trim_input_count(dead_input_count);
                            self.change_op(
                                node,
                                self.common().dead_value(self.get_info(node).representation(), dead_input_count),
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
        if node.op().value_input_count() > 0 && node.op().has_property(OperatorProperty::Pure) && truncation.is_unused()
        {
            self.visit_unused::<{ Phase::RETYPE as u32 }>(node, UseInfo::none());
            return;
        }
        match node.opcode() {
            // ------------------------------------------------------------------
            // Common operators.
            // ------------------------------------------------------------------
            IrOpcodeValue::Start => {
                // We use Start as a terminator for the frame state chain, so even
                // tho Start doesn't really produce a value, we have to say Tagged
                // here, otherwise the input conversion will fail.
                self.visit_leaf::<{ Phase::RETYPE as u32 }>(node, MachineRepresentation::Tagged);
            }
            IrOpcodeValue::Parameter => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::none(),
                    self.linkage().get_parameter_type(parameter_index_of(node.op())).representation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::Int32Constant => {
                // DCHECK_EQ(0, node->InputCount());
                self.set_output_retype(node, MachineRepresentation::Word32, Type::any());
                // DCHECK(NodeProperties::GetType(node).Is(Type::machine()));
                if self.verification_enabled() {
                    // During lowering, SimplifiedLowering generates Int32Constants which
                    // need to be treated differently by the verifier than the
                    // Int32Constants introduced explicitly in machine graphs. To be able
                    // to distinguish them, we record those that are being visited here
                    // because they were generated before SimplifiedLowering.
                    if Self::propagate::<{ Phase::RETYPE as u32 }>() {
                        self.verifier.record_machine_uses_of_constant(node, node.uses());
                    }
                }
            }
            IrOpcodeValue::Int64Constant => {
                self.visit_leaf::<{ Phase::RETYPE as u32 }>(node, MachineRepresentation::Word64);
            }
            IrOpcodeValue::ExternalConstant => {
                self.visit_leaf::<{ Phase::RETYPE as u32 }>(node, MachineType::PointerRepresentation());
            }
            IrOpcodeValue::NumberConstant => {
                let value = *op_parameter::<f64, OpEqualToF64, OpHashF64>(node.op());
                let mut value_as_int: i32 = 0;
                if double_to_smi_integer(value, value_as_int.p()) {
                    self.visit_leaf::<{ Phase::RETYPE as u32 }>(node, MachineRepresentation::TaggedSigned);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        let smi = bit_cast::<isize, _>(Ptr::to(&mut Smi::from_int(value_as_int)));
                        let constant = self.insert_type_override_for_verifier(
                            Ptr::to(&mut NodeProperties::get_type(node)),
                            lowering.jsgraph().int_ptr_constant(smi),
                        );
                        self.defer_replacement(node, constant);
                    }
                    return;
                }
                self.visit_leaf::<{ Phase::RETYPE as u32 }>(node, MachineRepresentation::Tagged);
            }
            IrOpcodeValue::HeapConstant => {
                self.visit_leaf::<{ Phase::RETYPE as u32 }>(node, MachineRepresentation::TaggedPointer);
            }
            IrOpcodeValue::TrustedHeapConstant => {
                self.visit_leaf::<{ Phase::RETYPE as u32 }>(node, MachineRepresentation::TaggedPointer);
            }
            IrOpcodeValue::PointerConstant => {
                self.visit_leaf::<{ Phase::RETYPE as u32 }>(node, MachineType::PointerRepresentation());
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    let value = *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(node.op());
                    self.defer_replacement(node, lowering.jsgraph().int_ptr_constant(value));
                }
            }
            IrOpcodeValue::Branch => {
                let p = branch_parameters_of(node.op());
                if matches!(p.semantics(), BranchSemantics::Machine) {
                    // If this is a machine branch, the condition is a machine operator,
                    // so we enter machine branch here.
                    self.process_input_retype(node, 0, UseInfo::any());
                } else {
                    // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
                    self.process_input_retype(node, 0, UseInfo::bool());
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_op(node, self.common().branch(p.hint(), BranchSemantics::Machine));
                    }
                }
                self.enqueue_input(node, NodeProperties::first_control_index(node));
            }
            IrOpcodeValue::Switch => {
                self.process_input_retype(node, 0, UseInfo::truncating_word32());
                self.enqueue_input(node, NodeProperties::first_control_index(node));
            }
            IrOpcodeValue::Select => {
                let p = select_parameters_of(node.op());
                if matches!(p.semantics(), BranchSemantics::Machine) {
                    // If this is a machine select, all inputs are machine operators.
                    self.process_input_retype(node, 0, UseInfo::any());
                    self.process_input_retype(node, 1, UseInfo::any());
                    self.process_input_retype(node, 2, UseInfo::any());
                    self.set_output_retype(node, p.representation(), Type::any());
                } else {
                    self.visit_select::<{ Phase::RETYPE as u32 }>(node, truncation, lowering);
                }
            }
            IrOpcodeValue::Phi => {
                self.visit_phi::<{ Phase::RETYPE as u32 }>(node, truncation, lowering);
            }
            IrOpcodeValue::Call => {
                self.visit_call::<{ Phase::RETYPE as u32 }>(node, lowering);
            }
            IrOpcodeValue::Assert => {
                let p = assert_parameters_of(node.op());
                if matches!(p.semantics(), BranchSemantics::Machine) {
                    // If this is a machine condition already, we don't need to do
                    // anything.
                    self.process_input_retype(node, 0, UseInfo::any());
                } else {
                    // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
                    self.process_input_retype(node, 0, UseInfo::bool());
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_op(
                            node,
                            self.common().assert(BranchSemantics::Machine, p.condition_string(), p.file(), p.line()),
                        );
                    }
                }
                self.enqueue_input(node, NodeProperties::first_control_index(node));
            }
            // ------------------------------------------------------------------
            // JavaScript operators.
            // ------------------------------------------------------------------
            IrOpcodeValue::JSToNumber | IrOpcodeValue::JSToNumberConvertBigInt | IrOpcodeValue::JSToNumeric => {
                // DCHECK(NodeProperties::GetType(node).Is(Type::Union(Type::BigInt(), Type::number_or_oddball(),
                //     graph()->zone())));
                // TODO(bmeurer): Optimize somewhat based on input type?
                if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                    self.set_output_retype(node, MachineRepresentation::Word32, Type::any());
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        lowering.do_js_to_number_or_numeric_truncates_to_word32(node, self.p());
                    }
                } else if truncation.truncates_oddball_and_bigint_to_number() {
                    self.set_output_retype(node, MachineRepresentation::Float64, Type::any());
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        lowering.do_js_to_number_or_numeric_truncates_to_float64(node, self.p());
                    }
                } else {
                    self.set_output_retype(node, MachineRepresentation::Tagged, Type::any());
                }
            }
            IrOpcodeValue::JSToBigInt | IrOpcodeValue::JSToBigIntConvertNumber => {
                self.set_output_retype(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            // ------------------------------------------------------------------
            // Simplified operators.
            // ------------------------------------------------------------------
            IrOpcodeValue::ToBoolean => {
                if truncation.is_used_as_bool() {
                    self.process_input_retype(node, 0, UseInfo::bool());
                    self.set_output_retype(node, MachineRepresentation::Bit, Type::any());
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    self.set_output_retype(node, MachineRepresentation::TaggedPointer, Type::any());
                }
            }
            IrOpcodeValue::BooleanNot => {
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    let input_info = self.get_info(node.input_at(0));
                    if matches!(input_info.representation(), MachineRepresentation::Bit) {
                        // boolean_not(x: kRepBit) => Word32Equal(x, #0)
                        node.append_input(self.jsgraph.zone(), self.jsgraph.int32_constant(0));
                        self.change_op(node, lowering.machine().word32_equal());
                    } else if can_be_tagged_pointer(input_info.representation()) {
                        // boolean_not(x: kRepTagged) => TaggedEqual(x, #false)
                        node.append_input(self.jsgraph.zone(), self.jsgraph.false_constant().to_node_ptr());
                        self.change_op(node, lowering.machine().tagged_equal());
                    } else {
                        // DCHECK(type_of(node->input_at(0)).is_none());
                        self.defer_replacement(node, lowering.jsgraph().int32_constant(0));
                    }
                } else {
                    // No input representation requirement; adapt during lowering.
                    self.process_input_retype(node, 0, UseInfo::any_truncating_to_bool());
                    self.set_output_retype(node, MachineRepresentation::Bit, Type::any());
                }
            }
            IrOpcodeValue::NumberEqual => {
                let lhs_type = self.type_of(node.input_at(0));
                let rhs_type = self.type_of(node.input_at(1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass IdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                // For equality we also handle the case that one side is non-zero, in
                // which case we allow to truncate NaN to 0 on the other side.
                if (lhs_type.is(Type::unsigned32_or_minus_zero()) && rhs_type.is(Type::unsigned32_or_minus_zero()))
                    || (lhs_type.is(Type::unsigned32_or_minus_zero_or_nan())
                        && rhs_type.is(Type::unsigned32_or_minus_zero_or_nan())
                        && self.one_input_cannot_be(node, self.type_cache.zeroish))
                {
                    // => unsigned Int32Cmp
                    self.visit_binop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_op(node, self.uint32_op(node));
                    }
                    return;
                }
                if (lhs_type.is(Type::signed32_or_minus_zero()) && rhs_type.is(Type::signed32_or_minus_zero()))
                    || (lhs_type.is(Type::signed32_or_minus_zero_or_nan())
                        && rhs_type.is(Type::signed32_or_minus_zero_or_nan())
                        && self.one_input_cannot_be(node, self.type_cache.zeroish))
                {
                    // => signed Int32Cmp
                    self.visit_binop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_op(node, self.int32_op(node));
                    }
                    return;
                }
                if lhs_type.is(Type::boolean()) && rhs_type.is(Type::boolean()) {
                    self.visit_binop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::bool(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_op(node, lowering.machine().word32_equal());
                    }
                    return;
                }
                // => Float64Cmp
                self.visit_binop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.change_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberLessThan | IrOpcodeValue::NumberLessThanOrEqual => {
                let lhs_type = self.type_of(node.input_at(0));
                let rhs_type = self.type_of(node.input_at(1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass IdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                if lhs_type.is(Type::unsigned32_or_minus_zero()) && rhs_type.is(Type::unsigned32_or_minus_zero()) {
                    // => unsigned Int32Cmp
                    self.visit_binop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_op(node, self.uint32_op(node));
                    }
                } else if lhs_type.is(Type::signed32_or_minus_zero()) && rhs_type.is(Type::signed32_or_minus_zero()) {
                    // => signed Int32Cmp
                    self.visit_binop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_op(node, self.int32_op(node));
                    }
                } else {
                    // => Float64Cmp
                    self.visit_binop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_op(node, self.float64_op(node));
                    }
                }
            }
            IrOpcodeValue::SpeculativeSmallIntegerAdd | IrOpcodeValue::SpeculativeSmallIntegerSubtract => {
                self.visit_speculative_small_integer_additive_op::<{ Phase::RETYPE as u32 }>(
                    node, truncation, lowering,
                );
            }
            IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd
            | IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract
            | IrOpcodeValue::SpeculativeNumberAdd
            | IrOpcodeValue::SpeculativeNumberSubtract => {
                self.visit_speculative_additive_op::<{ Phase::RETYPE as u32 }>(node, truncation, lowering);
            }
            IrOpcodeValue::SpeculativeNumberLessThan
            | IrOpcodeValue::SpeculativeNumberLessThanOrEqual
            | IrOpcodeValue::SpeculativeNumberEqual => {
                let lhs_type = self.type_of(node.input_at(0));
                let rhs_type = self.type_of(node.input_at(1));
                // Regular number comparisons in JavaScript generally identify zeros,
                // so we always pass IdentifyZeros for the inputs, and in addition
                // we can truncate -0 to 0 for otherwise Unsigned32 or Signed32 inputs.
                if lhs_type.is(Type::unsigned32_or_minus_zero()) && rhs_type.is(Type::unsigned32_or_minus_zero()) {
                    // => unsigned Int32Cmp
                    self.visit_binop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_to_pure_op(node, self.uint32_op(node));
                    }
                    return;
                } else if lhs_type.is(Type::signed32_or_minus_zero()) && rhs_type.is(Type::signed32_or_minus_zero()) {
                    // => signed Int32Cmp
                    self.visit_binop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_to_pure_op(node, self.int32_op(node));
                    }
                    return;
                } else if lhs_type.is(Type::boolean()) && rhs_type.is(Type::boolean()) {
                    self.visit_binop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::bool(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_to_pure_op(node, self.int32_op(node));
                    }
                    return;
                }
                // Try to use type feedback.
                let hint = number_operation_hint_of(node.op());
                match hint {
                    NumberOperationHint::SignedSmall => {
                        if Self::propagate::<{ Phase::RETYPE as u32 }>() {
                            self.visit_binop::<{ Phase::RETYPE as u32 }>(
                                node,
                                checked_use_info_as_word32_from_hint(
                                    hint,
                                    IdentifyZeros::IdentifyZeros,
                                    Ptr::to(&mut FeedbackSource::new()),
                                ),
                                MachineRepresentation::Bit,
                                Type::any(),
                            );
                        } else if Self::retype::<{ Phase::RETYPE as u32 }>() {
                            self.set_output_retype(node, MachineRepresentation::Bit, Type::any());
                        } else {
                            // DCHECK(lower<T>());
                            let lhs = node.input_at(0);
                            let rhs = node.input_at(1);
                            if self.is_node_representation_tagged(lhs) && self.is_node_representation_tagged(rhs) {
                                self.visit_binop::<{ Phase::RETYPE as u32 }>(
                                    node,
                                    UseInfo::checked_signed_small_as_tagged_signed(
                                        FeedbackSource::new(),
                                        IdentifyZeros::IdentifyZeros,
                                    ),
                                    MachineRepresentation::Bit,
                                    Type::any(),
                                );
                                self.change_to_pure_op(node, self.changer.tagged_signed_operator_for(node.opcode()));
                            } else {
                                self.visit_binop::<{ Phase::RETYPE as u32 }>(
                                    node,
                                    checked_use_info_as_word32_from_hint(
                                        hint,
                                        IdentifyZeros::IdentifyZeros,
                                        Ptr::to(&mut FeedbackSource::new()),
                                    ),
                                    MachineRepresentation::Bit,
                                    Type::any(),
                                );
                                self.change_to_pure_op(node, self.int32_op(node));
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
                        self.visit_binop::<{ Phase::RETYPE as u32 }>(
                            node,
                            checked_use_info_as_float64_from_hint(
                                hint,
                                Ptr::to(&mut FeedbackSource::new()),
                                IdentifyZeros::IdentifyZeros,
                            ),
                            MachineRepresentation::Bit,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.change_to_pure_op(node, self.float64_op(node));
                        }
                    }
                }
            }
            IrOpcodeValue::NumberAdd | IrOpcodeValue::NumberSubtract => {
                if self.type_of(node.input_at(0)).is(self.type_cache.additive_safe_integer_or_minus_zero)
                    && self.type_of(node.input_at(1)).is(self.type_cache.additive_safe_integer_or_minus_zero)
                    && (self.type_of(node).is(Type::signed32())
                        || self.type_of(node).is(Type::unsigned32())
                        || truncation.is_used_as_word32())
                {
                    // => Int32Add/Sub
                    self.visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_to_pure_op(node, self.int32_op(node));
                    }
                } else if self.jsgraph.machine().is64()
                    && self.both_inputs_are(node, self.type_cache.safe_integer)
                    && self.get_upper_bound(node).is(self.type_cache.safe_integer)
                {
                    // => Int64Add/Sub
                    self.visit_int64_binop::<{ Phase::RETYPE as u32 }>(node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_to_pure_op(node, self.int64_op(node));
                    }
                } else {
                    // => Float64Add/Sub
                    self.visit_float64_binop::<{ Phase::RETYPE as u32 }>(node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_to_pure_op(node, self.float64_op(node));
                    }
                }
            }
            IrOpcodeValue::SpeculativeNumberMultiply => {
                if self.both_inputs_are(node, Type::integral32())
                    && (NodeProperties::get_type(node).is(Type::signed32())
                        || NodeProperties::get_type(node).is(Type::unsigned32())
                        || (truncation.is_used_as_word32()
                            && NodeProperties::get_type(node).is(self.type_cache.safe_integer_or_minus_zero)))
                {
                    // Multiply reduces to Int32Mul if the inputs are integers, and
                    // (a) the output is either known to be Signed32, or
                    // (b) the output is known to be Unsigned32, or
                    // (c) the uses are truncating and the result is in the safe
                    //     integer range.
                    self.visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_to_pure_op(node, self.int32_op(node));
                    }
                    return;
                }
                // Try to use type feedback.
                let hint = number_operation_hint_of(node.op());
                let input0_type = self.type_of(node.input_at(0));
                let input1_type = self.type_of(node.input_at(1));
                // Handle the case when no int32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if self.both_inputs_are(node, Type::signed32()) {
                    // If both inputs and feedback are int32, use the overflow op.
                    if matches!(hint, NumberOperationHint::SignedSmall) {
                        self.visit_for_checked_int32_mul::<{ Phase::RETYPE as u32 }>(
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
                    self.visit_for_checked_int32_mul::<{ Phase::RETYPE as u32 }>(
                        node,
                        truncation,
                        input0_type,
                        input1_type,
                        checked_use_info_as_word32_from_hint(
                            hint,
                            IdentifyZeros::DistinguishZeros,
                            Ptr::to(&mut FeedbackSource::new()),
                        ),
                    );
                    return;
                }
                // Checked float64 x float64 => float64
                self.visit_binop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::checked_number_or_oddball_as_float64(
                        IdentifyZeros::DistinguishZeros,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.change_to_pure_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberMultiply => {
                if self.type_of(node.input_at(0)).is(Type::integral32())
                    && self.type_of(node.input_at(1)).is(Type::integral32())
                    && (self.type_of(node).is(Type::signed32())
                        || self.type_of(node).is(Type::unsigned32())
                        || (truncation.is_used_as_word32()
                            && self.type_of(node).is(self.type_cache.safe_integer_or_minus_zero)))
                {
                    // Multiply reduces to Int32Mul if the inputs are integers, and
                    // (a) the output is either known to be Signed32, or
                    // (b) the output is known to be Unsigned32, or
                    // (c) the uses are truncating and the result is in the safe
                    //     integer range.
                    self.visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_to_pure_op(node, self.int32_op(node));
                    }
                    return;
                }
                // Number x Number => Float64Mul
                self.visit_float64_binop::<{ Phase::RETYPE as u32 }>(node);
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.change_to_pure_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::SpeculativeNumberDivide => {
                // Int32Div/Uint32Div silently return 0 for div-by-zero (instead of
                // producing ±Infinity/NaN). That is fine for a plain word32
                // truncation, but NOT when the caller requested a safe-integer
                // check: such a caller expects to see the non-integer result so it
                // can deopt. Gate the integer shortcut on !check_safe_integer() when
                // the trigger is the truncation alone.
                if self.both_inputs_are_unsigned32(node)
                    && truncation.is_used_as_word32()
                    && !truncation.check_safe_integer()
                {
                    // => unsigned Uint32Div
                    self.visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(node, lowering.uint32_div(node));
                    }
                    return;
                }
                if self.both_inputs_are_signed32(node) {
                    if NodeProperties::get_type(node).is(Type::signed32()) {
                        // => signed Int32Div
                        self.visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(node);
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.defer_replacement(node, lowering.int32_div(node));
                        }
                        return;
                    }
                    if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                        // => signed Int32Div
                        self.visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(node);
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.defer_replacement(node, lowering.int32_div(node));
                        }
                        return;
                    }
                }
                // Try to use type feedback.
                let hint = number_operation_hint_of(node.op());
                // Handle the case when no uint32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if self.both_inputs_are_unsigned32(node) {
                    if matches!(hint, NumberOperationHint::SignedSmall) {
                        self.visit_binop::<{ Phase::RETYPE as u32 }>(
                            node,
                            UseInfo::truncating_word32(),
                            MachineRepresentation::Word32,
                            Type::unsigned32(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.change_to_uint32_overflow_op(node);
                        }
                        return;
                    }
                }
                // Handle the case when no int32 checks on inputs are necessary
                // (but an overflow check is needed on the output).
                if self.both_inputs_are_signed32(node) {
                    // If both the inputs the feedback are int32, use the overflow op.
                    if matches!(hint, NumberOperationHint::SignedSmall) {
                        self.visit_binop::<{ Phase::RETYPE as u32 }>(
                            node,
                            UseInfo::truncating_word32(),
                            MachineRepresentation::Word32,
                            Type::signed32(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.change_to_int32_overflow_op(node);
                        }
                        return;
                    }
                }
                if matches!(hint, NumberOperationHint::SignedSmall | NumberOperationHint::SignedSmallInputs) {
                    // If the result is truncated, we only need to check the inputs.
                    if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                        self.visit_binop::<{ Phase::RETYPE as u32 }>(
                            node,
                            checked_use_info_as_word32_from_hint(
                                hint,
                                IdentifyZeros::DistinguishZeros,
                                Ptr::to(&mut FeedbackSource::new()),
                            ),
                            MachineRepresentation::Word32,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.replace_with_value_node(node, lowering.int32_div(node));
                        }
                        return;
                    } else if !matches!(hint, NumberOperationHint::SignedSmallInputs) {
                        self.visit_binop::<{ Phase::RETYPE as u32 }>(
                            node,
                            checked_use_info_as_word32_from_hint(
                                hint,
                                IdentifyZeros::DistinguishZeros,
                                Ptr::to(&mut FeedbackSource::new()),
                            ),
                            MachineRepresentation::Word32,
                            Type::signed32(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.change_to_int32_overflow_op(node);
                        }
                        return;
                    }
                }
                // default case => Float64Div
                self.visit_binop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::checked_number_or_oddball_as_float64(
                        IdentifyZeros::DistinguishZeros,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.change_to_pure_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberDivide => {
                // See speculative_number_divide: Int32Div/Uint32Div map div-by-zero to
                // 0, losing ±Infinity/NaN, which is only acceptable for a plain
                // word32 truncation — not when a safe-integer check is required.
                if self.type_of(node.input_at(0)).is(Type::unsigned32())
                    && self.type_of(node.input_at(1)).is(Type::unsigned32())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || self.type_of(node).is(Type::unsigned32()))
                {
                    // => unsigned Uint32Div
                    self.visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(node, lowering.uint32_div(node));
                    }
                    return;
                }
                if self.type_of(node.input_at(0)).is(Type::signed32())
                    && self.type_of(node.input_at(1)).is(Type::signed32())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || self.type_of(node).is(Type::signed32()))
                {
                    // => signed Int32Div
                    self.visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(node, lowering.int32_div(node));
                    }
                    return;
                }
                // Number x Number => Float64Div
                self.visit_float64_binop::<{ Phase::RETYPE as u32 }>(node);
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.change_to_pure_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::Unsigned32Divide => {
                check!(
                    self.type_of(node.input_at(0)).is(Type::unsigned32()),
                    c"TypeOf(node->InputAt(0)).Is(Type::Unsigned32())"
                );
                check!(
                    self.type_of(node.input_at(1)).is(Type::unsigned32()),
                    c"TypeOf(node->InputAt(1)).Is(Type::Unsigned32())"
                );
                // => unsigned Uint32Div
                self.visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(node);
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.defer_replacement(node, lowering.uint32_div(node));
                }
            }
            IrOpcodeValue::SpeculativeNumberModulus => {
                self.visit_speculative_number_modulus::<{ Phase::RETYPE as u32 }>(node, truncation, lowering);
            }
            IrOpcodeValue::NumberModulus => {
                let lhs_type = self.type_of(node.input_at(0));
                let rhs_type = self.type_of(node.input_at(1));
                // Int32Mod/Uint32Mod silently return 0 for mod-by-zero. That is fine
                // for a plain word32 truncation (NaN | 0 == 0), but NOT when the
                // caller requested a safe-integer check: such a caller expects to see
                // NaN so it can deopt. Gate the integer shortcut on
                // !check_safe_integer() when the trigger is the truncation alone.
                if lhs_type.is(Type::unsigned32_or_minus_zero_or_nan())
                    && rhs_type.is(Type::unsigned32_or_minus_zero_or_nan())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || self.type_of(node).is(Type::unsigned32()))
                {
                    // => unsigned Uint32Mod
                    self.visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(node, lowering.uint32_mod(node));
                    }
                    return;
                }
                if lhs_type.is(Type::signed32_or_minus_zero_or_nan())
                    && rhs_type.is(Type::signed32_or_minus_zero_or_nan())
                    && ((truncation.is_used_as_word32() && !truncation.check_safe_integer())
                        || self.type_of(node).is(Type::signed32())
                        || (truncation.identifies_zero_and_minus_zero()
                            && self.type_of(node).is(Type::signed32_or_minus_zero())))
                {
                    // => signed Int32Mod
                    self.visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(node, lowering.int32_mod(node));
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
                self.visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    node,
                    lhs_use,
                    rhs_use,
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.change_to_pure_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberBitwiseOr | IrOpcodeValue::NumberBitwiseXor | IrOpcodeValue::NumberBitwiseAnd => {
                self.visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(node);
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.change_op(node, self.int32_op(node));
                }
            }
            IrOpcodeValue::SpeculativeNumberBitwiseOr
            | IrOpcodeValue::SpeculativeNumberBitwiseXor
            | IrOpcodeValue::SpeculativeNumberBitwiseAnd => {
                self.visit_speculative_int32_binop::<{ Phase::RETYPE as u32 }>(node);
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.change_to_pure_op(node, self.int32_op(node));
                }
            }
            IrOpcodeValue::NumberShiftLeft => {
                let rhs_type = self.get_upper_bound(node.input_at(1));
                self.visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.mask_shift_operand(node, rhs_type);
                    self.change_to_pure_op(node, lowering.machine().word32_shl());
                }
            }
            IrOpcodeValue::SpeculativeNumberShiftLeft => {
                if self.both_inputs_are(node, Type::number_or_oddball()) {
                    let rhs_type = self.get_upper_bound(node.input_at(1));
                    self.visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.mask_shift_operand(node, rhs_type);
                        self.change_to_pure_op(node, lowering.machine().word32_shl());
                    }
                    return;
                }
                let hint = number_operation_hint_of(node.op());
                let rhs_type = self.get_upper_bound(node.input_at(1));
                self.visit_binop::<{ Phase::RETYPE as u32 }>(
                    node,
                    checked_use_info_as_word32_from_hint(
                        hint,
                        IdentifyZeros::IdentifyZeros,
                        Ptr::to(&mut FeedbackSource::new()),
                    ),
                    MachineRepresentation::Word32,
                    Type::signed32(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.mask_shift_operand(node, rhs_type);
                    self.change_to_pure_op(node, lowering.machine().word32_shl());
                }
            }
            IrOpcodeValue::NumberShiftRight => {
                let rhs_type = self.get_upper_bound(node.input_at(1));
                self.visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.mask_shift_operand(node, rhs_type);
                    self.change_to_pure_op(node, lowering.machine().word32_sar());
                }
            }
            IrOpcodeValue::SpeculativeNumberShiftRight => {
                if self.both_inputs_are(node, Type::number_or_oddball()) {
                    let rhs_type = self.get_upper_bound(node.input_at(1));
                    self.visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.mask_shift_operand(node, rhs_type);
                        self.change_to_pure_op(node, lowering.machine().word32_sar());
                    }
                    return;
                }
                let hint = number_operation_hint_of(node.op());
                let rhs_type = self.get_upper_bound(node.input_at(1));
                self.visit_binop::<{ Phase::RETYPE as u32 }>(
                    node,
                    checked_use_info_as_word32_from_hint(
                        hint,
                        IdentifyZeros::IdentifyZeros,
                        Ptr::to(&mut FeedbackSource::new()),
                    ),
                    MachineRepresentation::Word32,
                    Type::signed32(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.mask_shift_operand(node, rhs_type);
                    self.change_to_pure_op(node, lowering.machine().word32_sar());
                }
            }
            IrOpcodeValue::NumberShiftRightLogical => {
                let rhs_type = self.get_upper_bound(node.input_at(1));
                self.visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.mask_shift_operand(node, rhs_type);
                    self.change_to_pure_op(node, lowering.machine().word32_shr());
                }
            }
            IrOpcodeValue::SpeculativeNumberShiftRightLogical => {
                let hint = number_operation_hint_of(node.op());
                let rhs_type = self.get_upper_bound(node.input_at(1));
                if rhs_type.is(self.type_cache.zeroish)
                    && matches!(hint, NumberOperationHint::SignedSmall)
                    && !truncation.is_used_as_word32()
                {
                    // The signed_small or Signed32 feedback means that the results that we
                    // have seen so far were of type Unsigned31.  We speculate that this
                    // will continue to hold.  Moreover, since the RHS is 0, the result
                    // will just be the (converted) LHS.
                    self.visit_binop::<{ Phase::RETYPE as u32 }>(
                        node,
                        checked_use_info_as_word32_from_hint(
                            hint,
                            IdentifyZeros::IdentifyZeros,
                            Ptr::to(&mut FeedbackSource::new()),
                        ),
                        MachineRepresentation::Word32,
                        Type::unsigned31(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        node.remove_input(1);
                        self.change_op(
                            node,
                            self.simplified().checked_uint32_to_int32(Ptr::to(&mut FeedbackSource::new())),
                        );
                    }
                    return;
                }
                if self.both_inputs_are(node, Type::number_or_oddball()) {
                    self.visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.mask_shift_operand(node, rhs_type);
                        self.change_to_pure_op(node, lowering.machine().word32_shr());
                    }
                    return;
                }
                self.visit_binop::<{ Phase::RETYPE as u32 }>(
                    node,
                    checked_use_info_as_word32_from_hint(
                        hint,
                        IdentifyZeros::IdentifyZeros,
                        Ptr::to(&mut FeedbackSource::new()),
                    ),
                    MachineRepresentation::Word32,
                    Type::unsigned32(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.mask_shift_operand(node, rhs_type);
                    self.change_to_pure_op(node, lowering.machine().word32_shr());
                }
            }
            IrOpcodeValue::NumberAbs => {
                // number_abs maps both 0 and -0 to 0, so we can generally
                // pass the IdentifyZeros truncation to its input, and
                // choose to ignore minus zero in all cases.
                let input_type = self.type_of(node.input_at(0));
                if input_type.is(Type::unsigned32_or_minus_zero()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut Type::intersect(input_type, Type::unsigned32(), self.zone())),
                                node.input_at(0),
                            ),
                        );
                    }
                } else if input_type.is(Type::signed32_or_minus_zero()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut Type::intersect(input_type, Type::unsigned32(), self.zone())),
                                lowering.int32_abs(node),
                            ),
                        );
                    }
                } else if input_type.is(self.type_cache.positive_integer_or_nan) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_op(node, self.float64_op(node));
                    }
                }
            }
            IrOpcodeValue::NumberClz32 => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.change_op(node, self.uint32_op(node));
                }
            }
            IrOpcodeValue::NumberImul => {
                self.visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::truncating_word32(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.change_op(node, self.uint32_op(node));
                }
            }
            IrOpcodeValue::NumberFround => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.change_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberMax => {
                // It is safe to use the feedback types for left and right hand side
                // here, since we can only narrow those types and thus we can only
                // promise a more specific truncation.
                // For NumberMax we generally propagate whether the truncation
                // identifies zeros to the inputs, and we choose to ignore minus
                // zero in those cases.
                let lhs_type = self.type_of(node.input_at(0));
                let rhs_type = self.type_of(node.input_at(1));
                if (lhs_type.is(Type::unsigned32()) && rhs_type.is(Type::unsigned32()))
                    || (lhs_type.is(Type::unsigned32_or_minus_zero())
                        && rhs_type.is(Type::unsigned32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    self.visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        lowering.do_max(node, lowering.machine().uint32_less_than(), MachineRepresentation::Word32);
                    }
                } else if (lhs_type.is(Type::signed32()) && rhs_type.is(Type::signed32()))
                    || (lhs_type.is(Type::signed32_or_minus_zero())
                        && rhs_type.is(Type::signed32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    self.visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        lowering.do_max(node, lowering.machine().int32_less_than(), MachineRepresentation::Word32);
                    }
                } else if self.jsgraph.machine().is64()
                    && lhs_type.is(self.type_cache.safe_integer)
                    && rhs_type.is(self.type_cache.safe_integer)
                {
                    self.visit_int64_binop::<{ Phase::RETYPE as u32 }>(node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        lowering.do_max(node, lowering.machine().int64_less_than(), MachineRepresentation::Word64);
                    }
                } else {
                    self.visit_binop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_float64(truncation.identify_zeros()),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        // If the right hand side is not NaN, and the left hand side
                        // is not NaN (or -0 if the difference between the zeros is
                        // observed), we can do a simple floating point comparison here.
                        if lhs_type.is(if truncation.identifies_zero_and_minus_zero() {
                            Type::ordered_number()
                        } else {
                            Type::plain_number()
                        }) && rhs_type.is(Type::ordered_number())
                        {
                            lowering.do_max(
                                node,
                                lowering.machine().float64_less_than(),
                                MachineRepresentation::Float64,
                            );
                        } else {
                            self.change_op(node, self.float64_op(node));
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
                let lhs_type = self.type_of(node.input_at(0));
                let rhs_type = self.type_of(node.input_at(1));
                if (lhs_type.is(Type::unsigned32()) && rhs_type.is(Type::unsigned32()))
                    || (lhs_type.is(Type::unsigned32_or_minus_zero())
                        && rhs_type.is(Type::unsigned32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    self.visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        lowering.do_min(node, lowering.machine().uint32_less_than(), MachineRepresentation::Word32);
                    }
                } else if (lhs_type.is(Type::signed32()) && rhs_type.is(Type::signed32()))
                    || (lhs_type.is(Type::signed32_or_minus_zero())
                        && rhs_type.is(Type::signed32_or_minus_zero())
                        && truncation.identifies_zero_and_minus_zero())
                {
                    self.visit_word32_truncating_binop::<{ Phase::RETYPE as u32 }>(node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        lowering.do_min(node, lowering.machine().int32_less_than(), MachineRepresentation::Word32);
                    }
                } else if self.jsgraph.machine().is64()
                    && lhs_type.is(self.type_cache.safe_integer)
                    && rhs_type.is(self.type_cache.safe_integer)
                {
                    self.visit_int64_binop::<{ Phase::RETYPE as u32 }>(node);
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        lowering.do_min(node, lowering.machine().int64_less_than(), MachineRepresentation::Word64);
                    }
                } else {
                    self.visit_binop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_float64(truncation.identify_zeros()),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        // If the left hand side is not NaN, and the right hand side
                        // is not NaN (or -0 if the difference between the zeros is
                        // observed), we can do a simple floating point comparison here.
                        if lhs_type.is(Type::ordered_number())
                            && rhs_type.is(if truncation.identifies_zero_and_minus_zero() {
                                Type::ordered_number()
                            } else {
                                Type::plain_number()
                            })
                        {
                            lowering.do_min(
                                node,
                                lowering.machine().float64_less_than_or_equal(),
                                MachineRepresentation::Float64,
                            );
                        } else {
                            self.change_op(node, self.float64_op(node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeNumberPow => {
                // Checked float64 ** float64 => float64
                self.visit_binop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::checked_number_or_oddball_as_float64(
                        IdentifyZeros::DistinguishZeros,
                        FeedbackSource::new(),
                    ),
                    MachineRepresentation::Float64,
                    Type::number(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.change_to_pure_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberAtan2 | IrOpcodeValue::NumberPow => {
                self.visit_binop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.change_op(node, self.float64_op(node));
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
                let input_type = self.type_of(node.input_at(0));
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::truncating_float64(truncation.identify_zeros()),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    if input_type.is(self.type_cache.integer_or_minus_zero_or_nan) {
                        self.defer_replacement(node, node.input_at(0));
                    } else if matches!(node.opcode(), IrOpcodeValue::NumberRound) {
                        self.defer_replacement(node, lowering.float64_round(node));
                    } else {
                        self.change_op(node, self.float64_op(node));
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntAsIntN | IrOpcodeValue::SpeculativeBigIntAsUintN => {
                let is_asuintn = matches!(node.opcode(), IrOpcodeValue::SpeculativeBigIntAsUintN);
                let p = *speculative_bigint_as_n_parameters_of(node.op());
                // DCHECK_LE(0, p.bits());
                // DCHECK_LE(p.bits(), 64);
                self.process_input_retype(node, 0, UseInfo::checked_bigint_truncating_word64(*p.feedback()));
                self.set_output_retype(
                    node,
                    MachineRepresentation::Word64,
                    if is_asuintn { Type::unsigned_bigint64() } else { Type::signed_bigint64() },
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    if p.bits() == 0 {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut Type::unsigned_bigint63()),
                                self.jsgraph.int64_constant(0),
                            ),
                        );
                    } else if p.bits() == 64 {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut if is_asuintn {
                                    Type::unsigned_bigint64()
                                } else {
                                    Type::signed_bigint64()
                                }),
                                node.input_at(0),
                            ),
                        );
                    } else if is_asuintn {
                        let mask = 1u64.wrapping_shl(p.bits() as u32).wrapping_sub(1) as usize;
                        self.change_unary_to_pure_binary_op(
                            node,
                            lowering.machine().word64_and(),
                            1,
                            self.jsgraph.int64_constant(mask as isize),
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
                        let shift = 64i32.wrapping_sub(p.bits()) as usize;
                        let value = node.input_at(0);
                        let shifted = self.graph().new_node_with_2_nodes(
                            lowering.machine().word64_shl(),
                            value,
                            self.jsgraph.uint64_constant(shift),
                        );
                        let unshifted = self.graph().new_node_with_2_nodes(
                            lowering.machine().word64_sar(),
                            shifted,
                            self.jsgraph.uint64_constant(shift),
                        );
                        self.replace_with_pure_node(node, unshifted);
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
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.change_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberSign => {
                if self.input_is(node, Type::signed32()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(node, lowering.int32_sign(node));
                    }
                } else {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(node, lowering.float64_sign(node));
                    }
                }
            }
            IrOpcodeValue::NumberSilenceNaN => {
                let input_type = self.type_of(node.input_at(0));
                if input_type.is(Type::ordered_number()) {
                    // No need to silence anything if the input cannot be NaN.
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    let mode = silence_nan_mode_of(node.op());
                    if matches!(mode, SilenceNanMode::PreserveUndefined) && input_type.maybe(Type::undefined()) {
                        self.visit_unop::<{ Phase::RETYPE as u32 }>(
                            node,
                            UseInfo::truncating_float64_or_undefined(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        // We preserve number_silence_nan here and lower in graph builder.
                    } else {
                        self.visit_unop::<{ Phase::RETYPE as u32 }>(
                            node,
                            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.change_op(node, self.float64_op(node));
                        }
                    }
                }
            }
            IrOpcodeValue::NumberSqrt => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Float64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.change_op(node, self.float64_op(node));
                }
            }
            IrOpcodeValue::NumberToBoolean => {
                // For number_to_boolean we don't care whether the input is 0 or
                // -0, since both of them are mapped to false anyways, so we
                // can generally pass IdentifyZeros truncation.
                let input_type = self.type_of(node.input_at(0));
                if input_type.is(Type::integral32_or_minus_zero_or_nan()) {
                    // 0, -0 and NaN all map to false, so we can safely truncate
                    // all of them to zero here.
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        lowering.do_integral32_to_bit(node);
                    }
                } else if input_type.is(Type::ordered_number()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        lowering.do_ordered_number_to_bit(node);
                    }
                } else {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::IdentifyZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        lowering.do_number_to_bit(node);
                    }
                }
            }
            IrOpcodeValue::NumberToInt32 => {
                // Just change representation if necessary.
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::NumberToString => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::NumberToUint32 => {
                // Just change representation if necessary.
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::NumberToUint8Clamped => {
                let input_type = self.type_of(node.input_at(0));
                if input_type.is(self.type_cache.uint8_or_minus_zero_or_nan) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else if input_type.is(Type::unsigned32_or_minus_zero_or_nan()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        lowering.do_unsigned32_to_uint8_clamped(node);
                    }
                } else if input_type.is(Type::signed32_or_minus_zero_or_nan()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        lowering.do_signed32_to_uint8_clamped(node);
                    }
                } else if input_type.is(self.type_cache.integer_or_minus_zero_or_nan) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        lowering.do_integer_to_uint8_clamped(node);
                    }
                } else {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        lowering.do_number_to_uint8_clamped(node);
                    }
                }
            }
            IrOpcodeValue::Integral32OrMinusZeroToBigInt => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::word64(IdentifyZeros::IdentifyZeros),
                    MachineRepresentation::Word64,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.defer_replacement(
                        node,
                        self.insert_type_override_for_verifier(
                            Ptr::to(&mut NodeProperties::get_type(node)),
                            node.input_at(0),
                        ),
                    );
                }
            }
            IrOpcodeValue::ReferenceEqual => {
                self.visit_binop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.change_op(node, lowering.machine().word32_equal());
                }
            }
            IrOpcodeValue::SameValueNumbersOnly => {
                self.visit_binop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::SameValue => {
                if truncation.is_unused() {
                    self.visit_unused::<{ Phase::RETYPE as u32 }>(node, UseInfo::none());
                    return;
                }
                if self.both_inputs_are(node, Type::number()) {
                    self.visit_binop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_op(node, lowering.simplified().number_same_value());
                    }
                } else {
                    self.visit_binop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::TypeOf => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::NewConsString => {
                self.process_input_retype(node, 0, UseInfo::truncating_word32()); // length
                self.process_input_retype(node, 1, UseInfo::any_tagged()); // first
                self.process_input_retype(node, 2, UseInfo::any_tagged()); // second
                self.set_output_retype(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::SpeculativeBigIntAdd
            | IrOpcodeValue::SpeculativeBigIntSubtract
            | IrOpcodeValue::SpeculativeBigIntMultiply => {
                if truncation.is_unused() && self.both_inputs_are(node, Type::bigint()) {
                    self.visit_unused::<{ Phase::RETYPE as u32 }>(node, UseInfo::none());
                    return;
                }
                if is64() && truncation.is_used_as_word64() {
                    self.visit_binop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_to_pure_op(node, self.int64_op(node));
                    }
                    return;
                }
                let hint = bigint_operation_hint_of(node.op());
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        self.visit_binop::<{ Phase::RETYPE as u32 }>(
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Word64,
                            Type::signed_bigint64(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.change_op(node, self.int64_overflow_op(node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        self.visit_binop::<{ Phase::RETYPE as u32 }>(
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.change_op(node, self.bigint_op(node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntDivide | IrOpcodeValue::SpeculativeBigIntModulus => {
                if truncation.is_unused() && self.both_inputs_are(node, Type::bigint()) {
                    self.visit_unused::<{ Phase::RETYPE as u32 }>(node, UseInfo::none());
                    return;
                }
                let hint = bigint_operation_hint_of(node.op());
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        self.visit_binop::<{ Phase::RETYPE as u32 }>(
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Word64,
                            Type::signed_bigint64(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.change_op(node, self.int64_overflow_op(node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        self.visit_binop::<{ Phase::RETYPE as u32 }>(
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.change_op(node, self.bigint_op(node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntBitwiseAnd
            | IrOpcodeValue::SpeculativeBigIntBitwiseOr
            | IrOpcodeValue::SpeculativeBigIntBitwiseXor => {
                if truncation.is_unused() && self.both_inputs_are(node, Type::bigint()) {
                    self.visit_unused::<{ Phase::RETYPE as u32 }>(node, UseInfo::none());
                    return;
                }
                if is64() && truncation.is_used_as_word64() {
                    self.visit_binop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_to_pure_op(node, self.int64_op(node));
                    }
                    return;
                }
                let hint = bigint_operation_hint_of(node.op());
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        self.visit_binop::<{ Phase::RETYPE as u32 }>(
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Word64,
                            Type::signed_bigint64(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.change_to_pure_op(node, self.int64_op(node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        self.visit_binop::<{ Phase::RETYPE as u32 }>(
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.change_op(node, self.bigint_op(node));
                        }
                    }
                }
            }
            IrOpcodeValue::SpeculativeBigIntShiftLeft | IrOpcodeValue::SpeculativeBigIntShiftRight => {
                if truncation.is_unused() && self.both_inputs_are(node, Type::bigint()) {
                    self.visit_unused::<{ Phase::RETYPE as u32 }>(node, UseInfo::none());
                    return;
                }
                if is64() && self.try_optimize_bigint64_shift::<{ Phase::RETYPE as u32 }>(node, truncation, lowering) {
                    return;
                }
                // DCHECK_EQ(bigint_operation_hint_of(node->op()), BigIntOperationHint::kBigInt);
                self.visit_binop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.change_op(node, self.bigint_op(node));
                }
            }
            IrOpcodeValue::SpeculativeBigIntEqual
            | IrOpcodeValue::SpeculativeBigIntLessThan
            | IrOpcodeValue::SpeculativeBigIntLessThanOrEqual => {
                // Loose equality can throw a type_error when failing to cast an object
                // operand to primitive.
                if truncation.is_unused() && self.both_inputs_are(node, Type::bigint()) {
                    self.visit_unused::<{ Phase::RETYPE as u32 }>(node, UseInfo::none());
                    return;
                }
                let hint = bigint_operation_hint_of(node.op());
                match hint {
                    BigIntOperationHint::BigInt64 => {
                        self.visit_binop::<{ Phase::RETYPE as u32 }>(
                            node,
                            UseInfo::checked_bigint64_as_word64(FeedbackSource::new()),
                            MachineRepresentation::Bit,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.change_to_pure_op(node, self.int64_op(node));
                        }
                    }
                    BigIntOperationHint::BigInt => {
                        self.visit_binop::<{ Phase::RETYPE as u32 }>(
                            node,
                            UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                            MachineRepresentation::TaggedPointer,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.change_to_pure_op(node, self.bigint_op(node));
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
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_unary_to_pure_binary_op(
                            node,
                            lowering.machine().int64_sub(),
                            0,
                            self.jsgraph.int64_constant(0),
                        );
                    }
                } else {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::checked_bigint_as_tagged_pointer(FeedbackSource::new()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_to_pure_op(node, lowering.simplified().bigint_negate());
                    }
                }
            }
            IrOpcodeValue::StringConcat => {
                // TODO(turbofan): We currently depend on having this first length input
                // to make sure that the overflow check is properly scheduled before the
                // actual string concatenation. We should also use the length to pass it
                // to the builtin or decide in optimized code how to construct the
                // resulting string (i.e. cons string or sequential string).
                self.process_input_retype(node, 0, UseInfo::tagged_signed()); // length
                self.process_input_retype(node, 1, UseInfo::any_tagged()); // first
                self.process_input_retype(node, 2, UseInfo::any_tagged()); // second
                self.set_output_retype(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::StringEqual
            | IrOpcodeValue::StringLessThan
            | IrOpcodeValue::StringLessThanOrEqual
            | IrOpcodeValue::StringOrOddballStrictEqual => {
                self.visit_binop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringCharCodeAt => {
                self.visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::word(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringCodePointAt => {
                self.visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::word(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringFromSingleCharCode => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringFromSingleCodePoint => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::truncating_word32(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringFromCodePointAt => {
                self.visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::word(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::StringIndexOf => {
                self.process_input_retype(node, 0, UseInfo::any_tagged());
                self.process_input_retype(node, 1, UseInfo::any_tagged());
                self.process_input_retype(node, 2, UseInfo::tagged_signed());
                self.set_output_retype(node, MachineRepresentation::TaggedSigned, Type::any());
            }
            IrOpcodeValue::StringLength | IrOpcodeValue::StringWrapperLength => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::tagged_pointer(),
                    MachineRepresentation::Word32,
                    Type::any(),
                );
            }
            IrOpcodeValue::TypedArrayLength => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineType::PointerRepresentation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::StringSubstring => {
                self.process_input_retype(node, 0, UseInfo::any_tagged());
                self.process_input_retype(node, 1, UseInfo::truncating_word32());
                self.process_input_retype(node, 2, UseInfo::truncating_word32());
                self.set_output_retype(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::StringToLowerCaseIntl | IrOpcodeValue::StringToUpperCaseIntl => {
                self.process_input_retype(node, 0, UseInfo::any_tagged());
                self.process_input_retype(node, 1, UseInfo::tagged_pointer());
                self.process_input_retype(node, 2, UseInfo::tagged_pointer());
                self.set_output_retype(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::StringLocaleCompareIntl => {
                self.process_input_retype(node, 0, UseInfo::any_tagged()); // localeCompareFn
                self.process_input_retype(node, 1, UseInfo::any_tagged()); // left
                self.process_input_retype(node, 2, UseInfo::any_tagged()); // right
                self.process_input_retype(node, 3, UseInfo::any_tagged()); // locales
                self.process_input_retype(node, 4, UseInfo::tagged_pointer()); // context
                self.process_input_retype(node, 5, UseInfo::tagged_pointer()); // frame_state
                self.set_output_retype(node, MachineRepresentation::TaggedSigned, Type::any());
            }
            IrOpcodeValue::CheckBounds => {
                self.visit_check_bounds::<{ Phase::RETYPE as u32 }>(node, lowering);
            }
            IrOpcodeValue::CheckHeapObject => {
                if self.input_cannot_be(node, Type::signed_small()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                } else {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::CheckIf => {
                self.process_input_retype(node, 0, UseInfo::bool());
                self.set_output_retype(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::CheckInternalizedString => {
                self.visit_check::<{ Phase::RETYPE as u32 }>(node, Type::internalized_string(), lowering);
            }
            IrOpcodeValue::CheckNumber => {
                let input_type = self.type_of(node.input_at(0));
                if input_type.is(Type::number()) {
                    self.visit_noop::<{ Phase::RETYPE as u32 }>(node, truncation, Type::any());
                } else {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckNumberOrUndefined => {
                let input_type = self.type_of(node.input_at(0));
                let output_type = Type::intersect(input_type, Type::number_or_undefined(), self.zone());
                if input_type.is(Type::number_or_undefined()) {
                    if truncation.is_unused() {
                        self.visit_unused::<{ Phase::RETYPE as u32 }>(node, UseInfo::none());
                    } else if truncation.truncates_boolean_and_null_and_bigint_to_number() {
                        self.visit_unop::<{ Phase::RETYPE as u32 }>(
                            node,
                            UseInfo::truncating_float64_or_undefined(truncation.identify_zeros()),
                            MachineRepresentation::Float64,
                            output_type,
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.defer_replacement(node, node.input_at(0));
                        }
                    } else {
                        self.visit_noop::<{ Phase::RETYPE as u32 }>(node, truncation, output_type);
                    }
                } else {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        output_type,
                    );
                }
            }
            IrOpcodeValue::CheckNumberFitsInt32 => {
                let input_type = self.type_of(node.input_at(0));
                if input_type.is(Type::signed32()) {
                    self.visit_noop::<{ Phase::RETYPE as u32 }>(node, truncation, Type::any());
                } else {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckReceiver => {
                self.visit_check::<{ Phase::RETYPE as u32 }>(node, Type::receiver(), lowering);
            }
            IrOpcodeValue::CheckReceiverOrNullOrUndefined => {
                self.visit_check::<{ Phase::RETYPE as u32 }>(node, Type::receiver_or_null_or_undefined(), lowering);
            }
            IrOpcodeValue::CheckSmi => {
                let params = check_parameters_of(node.op());
                if smi_values_are32_bits() && truncation.is_used_as_word32() {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::checked_signed_small_as_word32(IdentifyZeros::DistinguishZeros, *params.feedback()),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                } else {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::checked_signed_small_as_tagged_signed(
                            *params.feedback(),
                            IdentifyZeros::DistinguishZeros,
                        ),
                        MachineRepresentation::TaggedSigned,
                        Type::any(),
                    );
                }
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::CheckString => {
                let params = check_parameters_of(node.op());
                if self.input_is(node, Type::string()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(*params.feedback()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckStringOrStringWrapper => {
                let params = check_parameters_of(node.op());
                if self.input_is(node, Type::string_or_string_wrapper()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(*params.feedback()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckStringOrOddball => {
                let params = check_parameters_of(node.op());
                if self.input_is(node, Type::string_or_oddball()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::checked_heap_object_as_tagged_pointer(*params.feedback()),
                        MachineRepresentation::TaggedPointer,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckSymbol => {
                self.visit_check::<{ Phase::RETYPE as u32 }>(node, Type::symbol(), lowering);
            }
            IrOpcodeValue::Allocate => {
                self.process_input_retype(node, 0, UseInfo::word());
                self.set_output_retype(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::LoadFramePointer => {
                self.set_output_retype(node, MachineType::PointerRepresentation(), Type::any());
            }
            IrOpcodeValue::LoadStackPointer => {
                self.set_output_retype(node, MachineType::PointerRepresentation(), Type::any());
            }
            IrOpcodeValue::SetStackPointer => {
                self.set_output_retype(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::LoadMessage => {
                if truncation.is_unused() {
                    self.visit_unused::<{ Phase::RETYPE as u32 }>(node, UseInfo::none());
                    return;
                }
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::word(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::StoreMessage => {
                self.process_input_retype(node, 0, UseInfo::word());
                self.process_input_retype(node, 1, UseInfo::any_tagged());
                self.set_output_retype(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::LoadFieldByIndex => {
                if truncation.is_unused() {
                    self.visit_unused::<{ Phase::RETYPE as u32 }>(node, UseInfo::none());
                    return;
                }
                self.visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    UseInfo::truncating_word32(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::LoadDictionaryField => {
                self.process_input_retype(node, 0, UseInfo::any_tagged()); // lookup start object
                self.process_input_retype(node, 1, UseInfo::any_tagged()); // receiver
                self.process_input_retype(node, 2, UseInfo::any_tagged()); // context
                self.process_input_retype(node, 3, UseInfo::any_tagged()); // frame state
                self.set_output_retype(node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::LoadField => {
                if truncation.is_unused() {
                    self.visit_unused::<{ Phase::RETYPE as u32 }>(node, UseInfo::none());
                    return;
                }
                let mut access = *field_access_of(node.op());
                let representation = access.machine_type.representation();
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    use_info_for_base_pointer(access.p()),
                    representation,
                    Type::any(),
                );
            }
            IrOpcodeValue::StoreField => {
                let mut access = *field_access_of(node.op());
                let value_node = node.input_at(1);
                let input_info = self.get_info(value_node);
                let mut field_representation = access.machine_type.representation();
                // Convert to Smi if possible, such that we can avoid a write barrier.
                if matches!(field_representation, MachineRepresentation::Tagged)
                    && self.type_of(value_node).is(Type::signed_small())
                {
                    field_representation = MachineRepresentation::TaggedSigned;
                }
                let write_barrier_kind = self.write_barrier_kind_for_i32(
                    access.base_is_tagged,
                    field_representation,
                    access.offset,
                    access.type_,
                    input_info.representation(),
                    value_node,
                );
                self.process_input_retype(node, 0, use_info_for_base_pointer(access.p()));
                self.process_input_retype(
                    node,
                    1,
                    truncating_use_info_from_representation(field_representation, Ptr::to(&mut Type::any())),
                );
                self.set_output_retype(node, MachineRepresentation::None, Type::any());
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    if (write_barrier_kind as i32) < access.write_barrier_kind as i32 {
                        access.write_barrier_kind = write_barrier_kind;
                        self.change_op(node, self.jsgraph.simplified().store_field(access.p(), true));
                    }
                }
            }
            IrOpcodeValue::LoadElement => {
                if truncation.is_unused() {
                    self.visit_unused::<{ Phase::RETYPE as u32 }>(node, UseInfo::none());
                    return;
                }
                let mut access = *element_access_of(node.op());
                self.visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                    node,
                    use_info_for_base_pointer_element_access(access.p()),
                    UseInfo::word(),
                    access.machine_type.representation(),
                    Type::any(),
                );
            }
            IrOpcodeValue::LoadStackArgument => {
                if truncation.is_unused() {
                    self.visit_unused::<{ Phase::RETYPE as u32 }>(node, UseInfo::none());
                    return;
                }
                self.visit_binop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::word(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::StoreElement => {
                let mut access = *element_access_of(node.op());
                let value_node = node.input_at(2);
                let input_info = self.get_info(value_node);
                let mut element_representation = access.machine_type.representation();
                // Convert to Smi if possible, such that we can avoid a write barrier.
                if matches!(element_representation, MachineRepresentation::Tagged)
                    && self.type_of(value_node).is(Type::signed_small())
                {
                    element_representation = MachineRepresentation::TaggedSigned;
                }
                let write_barrier_kind = self.write_barrier_kind_for(
                    access.base_is_tagged,
                    element_representation,
                    access.type_,
                    input_info.representation(),
                    value_node,
                );
                self.process_input_retype(node, 0, use_info_for_base_pointer_element_access(access.p())); // base
                self.process_input_retype(node, 1, UseInfo::word()); // index
                self.process_input_retype(
                    node,
                    2,
                    truncating_use_info_from_representation(element_representation, access.type_.p()),
                ); // value
                self.set_output_retype(node, MachineRepresentation::None, Type::any());
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    if (write_barrier_kind as i32) < access.write_barrier_kind as i32 {
                        access.write_barrier_kind = write_barrier_kind;
                        self.change_op(node, self.jsgraph.simplified().store_element(access.p()));
                    }
                }
            }
            IrOpcodeValue::NumberIsFloat64Hole => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::TransitionAndStoreElement => {
                let value_type = self.type_of(node.input_at(2));
                self.process_input_retype(node, 0, UseInfo::any_tagged()); // array
                self.process_input_retype(node, 1, UseInfo::word()); // index
                if value_type.is(Type::signed_small()) {
                    self.process_input_retype(node, 2, UseInfo::truncating_word32()); // value
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_op(node, self.simplified().store_signed_small_element());
                    }
                } else if value_type.is(Type::number()) {
                    self.process_input_retype(node, 2, UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros)); // value
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        let double_map = double_map_parameter_of(node.op());
                        self.change_op(node, self.simplified().transition_and_store_number_element(double_map));
                    }
                } else if value_type.is(Type::non_number()) {
                    self.process_input_retype(node, 2, UseInfo::any_tagged()); // value
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        let fast_map = fast_map_parameter_of(node.op());
                        self.change_op(
                            node,
                            self.simplified().transition_and_store_non_number_element(fast_map, value_type),
                        );
                    }
                } else {
                    self.process_input_retype(node, 2, UseInfo::any_tagged()); // value
                }
                self.set_output_retype(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::LoadTypedElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(node.op()));
                self.process_input_retype(node, 0, UseInfo::any_tagged()); // buffer
                self.process_input_retype(node, 1, UseInfo::any_tagged()); // base pointer
                self.process_input_retype(node, 2, UseInfo::word()); // external pointer
                self.process_input_retype(node, 3, UseInfo::word()); // index
                self.set_output_retype(node, rep, Type::any());
            }
            IrOpcodeValue::LoadDataViewElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(node.op()));
                self.process_input_retype(node, 0, UseInfo::any_tagged()); // object
                self.process_input_retype(node, 1, UseInfo::word()); // base
                self.process_input_retype(node, 2, UseInfo::word()); // index
                self.process_input_retype(node, 3, UseInfo::bool()); // little-endian
                self.set_output_retype(node, rep, Type::any());
            }
            IrOpcodeValue::StoreTypedElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(node.op()));
                self.process_input_retype(node, 0, UseInfo::any_tagged()); // buffer
                self.process_input_retype(node, 1, UseInfo::any_tagged()); // base pointer
                self.process_input_retype(node, 2, UseInfo::word()); // external pointer
                self.process_input_retype(node, 3, UseInfo::word()); // index
                self.process_input_retype(
                    node,
                    4,
                    truncating_use_info_from_representation(rep, Ptr::to(&mut Type::any())),
                ); // value
                self.set_output_retype(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::StoreDataViewElement => {
                let rep = machine_representation_from_array_type(external_array_type_of(node.op()));
                self.process_input_retype(node, 0, UseInfo::any_tagged()); // object
                self.process_input_retype(node, 1, UseInfo::word()); // base
                self.process_input_retype(node, 2, UseInfo::word()); // index
                self.process_input_retype(
                    node,
                    3,
                    truncating_use_info_from_representation(rep, Ptr::to(&mut Type::any())),
                ); // value
                self.process_input_retype(node, 4, UseInfo::bool()); // little-endian
                self.set_output_retype(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::ConvertReceiver => {
                let input_type = self.type_of(node.input_at(0));
                self.process_input_retype(node, 0, UseInfo::any_tagged()); // object
                self.process_input_retype(node, 1, UseInfo::any_tagged()); // native_context
                self.process_input_retype(node, 2, UseInfo::any_tagged()); // global_proxy
                self.set_output_retype(node, MachineRepresentation::TaggedPointer, Type::any());
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    // Try to optimize the {node} based on the input type.
                    if input_type.is(Type::receiver()) {
                        self.defer_replacement(node, node.input_at(0));
                    } else if input_type.is(Type::null_or_undefined()) {
                        self.defer_replacement(node, node.input_at(2));
                    } else if !input_type.maybe(Type::null_or_undefined()) {
                        self.change_op(
                            node,
                            lowering.simplified().convert_receiver(ConvertReceiverMode::NotNullOrUndefined),
                        );
                    }
                }
            }
            IrOpcodeValue::PlainPrimitiveToNumber => {
                if self.input_is(node, Type::boolean()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::bool(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_semantics_hint_for_verifier(node.op(), node.input_at(0)),
                        );
                    }
                } else if self.input_is(node, Type::string()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_op(node, self.simplified().string_to_number());
                    }
                } else if truncation.is_used_as_word32() && !truncation.check_safe_integer() {
                    if self.input_is(node, Type::number_or_oddball()) {
                        self.visit_unop::<{ Phase::RETYPE as u32 }>(
                            node,
                            UseInfo::truncating_word32(),
                            MachineRepresentation::Word32,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.defer_replacement(
                                node,
                                self.insert_semantics_hint_for_verifier(node.op(), node.input_at(0)),
                            );
                        }
                    } else {
                        self.visit_unop::<{ Phase::RETYPE as u32 }>(
                            node,
                            UseInfo::any_tagged(),
                            MachineRepresentation::Word32,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.change_op(node, self.simplified().plain_primitive_to_word32());
                        }
                    }
                } else if truncation.truncates_oddball_and_bigint_to_number() {
                    if self.input_is(node, Type::number_or_oddball()) {
                        self.visit_unop::<{ Phase::RETYPE as u32 }>(
                            node,
                            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.defer_replacement(
                                node,
                                self.insert_semantics_hint_for_verifier(node.op(), node.input_at(0)),
                            );
                        }
                    } else {
                        self.visit_unop::<{ Phase::RETYPE as u32 }>(
                            node,
                            UseInfo::any_tagged(),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.change_op(node, self.simplified().plain_primitive_to_float64());
                        }
                    }
                } else {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::SpeculativeToNumber => {
                let p = number_operation_parameters_of(node.op());
                match p.hint() {
                    NumberOperationHint::SignedSmall | NumberOperationHint::SignedSmallInputs => {
                        self.visit_unop::<{ Phase::RETYPE as u32 }>(
                            node,
                            checked_use_info_as_word32_from_hint(
                                p.hint(),
                                IdentifyZeros::DistinguishZeros,
                                p.feedback(),
                            ),
                            MachineRepresentation::Word32,
                            Type::signed32(),
                        );
                    }
                    NumberOperationHint::AdditiveSafeInteger
                    | NumberOperationHint::Number
                    | NumberOperationHint::NumberOrBoolean
                    | NumberOperationHint::NumberOrOddball => {
                        self.visit_unop::<{ Phase::RETYPE as u32 }>(
                            node,
                            checked_use_info_as_float64_from_hint(
                                p.hint(),
                                p.feedback(),
                                IdentifyZeros::DistinguishZeros,
                            ),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                    }
                }
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::SpeculativeToBigInt => {
                if truncation.is_unused() && self.input_is(node, Type::bigint()) {
                    self.visit_unused::<{ Phase::RETYPE as u32 }>(node, UseInfo::none());
                    return;
                }
                if is64() && truncation.is_used_as_word64() {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::checked_bigint_truncating_word64(FeedbackSource::new()),
                        MachineRepresentation::Word64,
                        Type::any(),
                    );
                } else {
                    let p = bigint_operation_parameters_of(node.op());
                    match p.hint() {
                        BigIntOperationHint::BigInt64 => {
                            self.visit_unop::<{ Phase::RETYPE as u32 }>(
                                node,
                                UseInfo::checked_bigint64_as_word64(*p.feedback()),
                                MachineRepresentation::Word64,
                                Type::any(),
                            );
                        }
                        BigIntOperationHint::BigInt => {
                            self.visit_unop::<{ Phase::RETYPE as u32 }>(
                                node,
                                UseInfo::checked_bigint_as_tagged_pointer(*p.feedback()),
                                MachineRepresentation::TaggedPointer,
                                Type::any(),
                            );
                        }
                    }
                }
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::ObjectIsArrayBufferView => {
                // TODO(turbofan): Introduce a Type::ArrayBufferView?
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsBigInt => {
                self.visit_object_is::<{ Phase::RETYPE as u32 }>(node, Type::bigint(), lowering);
            }
            IrOpcodeValue::ObjectIsCallable => {
                self.visit_object_is::<{ Phase::RETYPE as u32 }>(node, Type::callable(), lowering);
            }
            IrOpcodeValue::ObjectIsConstructor => {
                // TODO(turbofan): Introduce a Type::Constructor?
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsDetectableCallable => {
                self.visit_object_is::<{ Phase::RETYPE as u32 }>(node, Type::detectable_callable(), lowering);
            }
            IrOpcodeValue::ObjectIsFiniteNumber => {
                let input_type = self.get_upper_bound(node.input_at(0));
                if input_type.is(self.type_cache.safe_integer) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.true_type()),
                                lowering.jsgraph().int32_constant(1),
                            ),
                        );
                    }
                } else if !input_type.maybe(Type::number()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.false_type()),
                                lowering.jsgraph().int32_constant(0),
                            ),
                        );
                    }
                } else if input_type.is(Type::number()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_op(node, lowering.simplified().number_is_finite());
                    }
                } else {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::NumberIsFinite => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsSafeInteger => {
                let input_type = self.get_upper_bound(node.input_at(0));
                if input_type.is(self.type_cache.safe_integer) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.true_type()),
                                lowering.jsgraph().int32_constant(1),
                            ),
                        );
                    }
                } else if !input_type.maybe(Type::number()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.false_type()),
                                lowering.jsgraph().int32_constant(0),
                            ),
                        );
                    }
                } else if input_type.is(Type::number()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_op(node, lowering.simplified().number_is_safe_integer());
                    }
                } else {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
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
                let input_type = self.get_upper_bound(node.input_at(0));
                if input_type.is(self.type_cache.safe_integer) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.true_type()),
                                lowering.jsgraph().int32_constant(1),
                            ),
                        );
                    }
                } else if !input_type.maybe(Type::number()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.false_type()),
                                lowering.jsgraph().int32_constant(0),
                            ),
                        );
                    }
                } else if input_type.is(Type::number()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_op(node, lowering.simplified().number_is_integer());
                    }
                } else {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::NumberIsInteger => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsMinusZero => {
                let input_type = self.get_upper_bound(node.input_at(0));
                if input_type.is(Type::minus_zero()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.true_type()),
                                lowering.jsgraph().int32_constant(1),
                            ),
                        );
                    }
                } else if !input_type.maybe(Type::minus_zero()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.false_type()),
                                lowering.jsgraph().int32_constant(0),
                            ),
                        );
                    }
                } else if input_type.is(Type::number()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_op(node, self.simplified().number_is_minus_zero());
                    }
                } else {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::ObjectIsNaN => {
                let input_type = self.get_upper_bound(node.input_at(0));
                if input_type.is(Type::nan()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::none(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.true_type()),
                                lowering.jsgraph().int32_constant(1),
                            ),
                        );
                    }
                } else if !input_type.maybe(Type::nan()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(
                            node,
                            self.insert_type_override_for_verifier(
                                Ptr::to(&mut self.false_type()),
                                lowering.jsgraph().int32_constant(0),
                            ),
                        );
                    }
                } else if input_type.is(Type::number()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_op(node, self.simplified().number_is_nan());
                    }
                } else {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Bit,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::NumberIsNaN => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsNonCallable => {
                self.visit_object_is::<{ Phase::RETYPE as u32 }>(node, Type::non_callable(), lowering);
            }
            IrOpcodeValue::ObjectIsNumber => {
                self.visit_object_is::<{ Phase::RETYPE as u32 }>(node, Type::number(), lowering);
            }
            IrOpcodeValue::ObjectIsReceiver => {
                self.visit_object_is::<{ Phase::RETYPE as u32 }>(node, Type::receiver(), lowering);
            }
            IrOpcodeValue::ObjectIsSmi => {
                // TODO(turbofan): Optimize based on input representation.
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::ObjectIsString => {
                self.visit_object_is::<{ Phase::RETYPE as u32 }>(node, Type::string(), lowering);
            }
            IrOpcodeValue::ObjectIsSymbol => {
                self.visit_object_is::<{ Phase::RETYPE as u32 }>(node, Type::symbol(), lowering);
            }
            IrOpcodeValue::ObjectIsUndetectable => {
                self.visit_object_is::<{ Phase::RETYPE as u32 }>(node, Type::undetectable(), lowering);
            }
            IrOpcodeValue::ArgumentsLength | IrOpcodeValue::RestLength => {
                self.set_output_retype(node, MachineRepresentation::TaggedSigned, Type::any());
            }
            IrOpcodeValue::NewDoubleElements | IrOpcodeValue::NewSmiOrObjectElements => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::word(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::NewArgumentsElements => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::tagged_signed(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckFloat64Hole => {
                let input_type = self.type_of(node.input_at(0));
                let mode = check_float64_hole_parameters_of(node.op()).mode();
                if matches!(mode, CheckFloat64HoleMode::AllowReturnHole) {
                    // If {mode} is allow-return-hole _and_ the {truncation}
                    // identifies NaN and undefined, we can just pass along
                    // the {truncation} and completely wipe the {node}.
                    if truncation.is_unused() {
                        self.visit_unused::<{ Phase::RETYPE as u32 }>(node, UseInfo::none());
                        return;
                    }
                    if truncation.truncates_oddball_and_bigint_to_number() {
                        self.visit_unop::<{ Phase::RETYPE as u32 }>(
                            node,
                            UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                            MachineRepresentation::Float64,
                            Type::any(),
                        );
                        if Self::lower::<{ Phase::RETYPE as u32 }>() {
                            self.defer_replacement(node, node.input_at(0));
                        }
                        return;
                    }
                }
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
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
                if Self::lower::<{ Phase::RETYPE as u32 }>() && input_type.is(Type::number()) {
                    self.defer_replacement(node, node.input_at(0));
                }
            }
            IrOpcodeValue::ChangeFloat64HoleToTagged => {
                // If the {truncation} identifies NaN and undefined, we can just pass
                // along the {truncation} and completely wipe the {node}.
                if truncation.is_unused() {
                    self.visit_unused::<{ Phase::RETYPE as u32 }>(node, UseInfo::none());
                    return;
                }
                if truncation.truncates_oddball_and_bigint_to_number() {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                    return;
                }
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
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
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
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
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckClosure => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::ConvertTaggedHoleToUndefined => {
                if self.input_is(node, Type::number_or_hole())
                    && truncation.is_used_as_word32()
                    && !truncation.check_safe_integer()
                {
                    // Propagate the Word32 truncation.
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_word32(),
                        MachineRepresentation::Word32,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else if self.input_is(node, Type::number_or_hole())
                    && truncation.truncates_oddball_and_bigint_to_number()
                {
                    // Propagate the Float64 truncation.
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::truncating_float64(IdentifyZeros::DistinguishZeros),
                        MachineRepresentation::Float64,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else if self.input_is(node, Type::number_or_undefined_or_hole())
                    && truncation.truncates_boolean_and_null_and_bigint_to_number()
                {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                } else if self.input_is(node, Type::non_internal()) {
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.defer_replacement(node, node.input_at(0));
                    }
                } else {
                    // TODO(turbofan): Add a (Tagged) truncation that identifies hole
                    // and undefined, i.e. for a[i] === obj cases.
                    self.visit_unop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::Tagged,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::CheckEqualsSymbol | IrOpcodeValue::CheckEqualsInternalizedString => {
                self.visit_binop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::MapGuard => {
                // Eliminate map_guard nodes here.
                self.visit_unused::<{ Phase::RETYPE as u32 }>(node, UseInfo::none());
            }
            IrOpcodeValue::CheckMaps => {
                let p = check_maps_parameters_of(node.op());
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(*p.feedback()),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::CheckHomomorphic => {
                let p = check_homomorphic_parameters_of(node.op());
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(*p.feedback()),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::TransitionElementsKind => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::TransitionElementsKindOrCheckMap => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::None,
                    Type::any(),
                );
            }
            IrOpcodeValue::CompareMaps => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::checked_heap_object_as_tagged_pointer(FeedbackSource::new()),
                    MachineRepresentation::Bit,
                    Type::any(),
                );
            }
            IrOpcodeValue::EnsureWritableFastElements => {
                self.visit_binop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedPointer,
                    Type::any(),
                );
            }
            IrOpcodeValue::MaybeGrowFastElements => {
                self.process_input_retype(node, 0, UseInfo::any_tagged()); // object
                self.process_input_retype(node, 1, UseInfo::any_tagged()); // elements
                self.process_input_retype(node, 2, UseInfo::truncating_word32()); // index
                self.process_input_retype(node, 3, UseInfo::truncating_word32()); // length
                self.set_output_retype(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::DateNow => {
                self.set_output_retype(node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::DoubleArrayMax => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::DoubleArrayMin => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::FrameState => {
                self.visit_frame_state::<{ Phase::RETYPE as u32 }>(FrameState::new(node));
            }
            IrOpcodeValue::StateValues => {
                self.visit_state_values::<{ Phase::RETYPE as u32 }>(node);
            }
            IrOpcodeValue::ObjectState => {
                self.visit_object_state::<{ Phase::RETYPE as u32 }>(node);
            }
            IrOpcodeValue::ObjectId => {
                self.set_output_retype(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::TypeGuard => {
                if truncation.is_unused() {
                    self.visit_unused::<{ Phase::RETYPE as u32 }>(node, UseInfo::none());
                    return;
                }
                // We just get rid of the sigma here, choosing the best representation
                // for the sigma's type.
                let type_ = self.type_of(node);
                let representation = self.get_output_info_for_phi(type_, truncation);
                // Here we pretend that the input has the sigma's type for the
                // conversion.
                let use_ = UseInfo::new(representation, truncation, TypeCheckKind::None, FeedbackSource::new());
                if !Self::propagate::<{ Phase::RETYPE as u32 }>() {
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.convert_input(node, 0, use_, type_);
                    }
                }
                self.set_output_retype(node, representation, Type::any());
            }
            IrOpcodeValue::FinishRegion => {
                // Assume the output is tagged pointer.
                self.set_output_retype(node, MachineRepresentation::TaggedPointer, Type::any());
            }
            IrOpcodeValue::Return => {
                self.visit_return::<{ Phase::RETYPE as u32 }>(node);
                // Assume the output is tagged.
                self.set_output_retype(node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::FindOrderedHashMapEntry => {
                let key_type = self.type_of(node.input_at(1));
                if key_type.is(Type::signed32_or_minus_zero()) {
                    self.visit_binop_use_info::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        UseInfo::truncating_word32(),
                        MachineType::PointerRepresentation(),
                        Type::any(),
                    );
                    if Self::lower::<{ Phase::RETYPE as u32 }>() {
                        self.change_op(node, lowering.simplified().find_ordered_hash_map_entry_for_int32_key());
                    }
                } else {
                    self.visit_binop::<{ Phase::RETYPE as u32 }>(
                        node,
                        UseInfo::any_tagged(),
                        MachineRepresentation::TaggedSigned,
                        Type::any(),
                    );
                }
            }
            IrOpcodeValue::FindOrderedHashSetEntry => {
                self.visit_binop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::TaggedSigned,
                    Type::any(),
                );
            }
            IrOpcodeValue::WeakCollectionGet => {
                self.visit_binop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::FastApiCall => {
                self.visit_fast_api_call::<{ Phase::RETYPE as u32 }>(node, lowering);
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
                if matches!(node.opcode(), IrOpcodeValue::JSWasmCall) {
                    self.visit_js_wasm_call::<{ Phase::RETYPE as u32 }>(node, lowering);
                    return;
                }
                // Assume the output is tagged.
                self.set_output_retype(node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::DeadValue => {
                self.process_input_retype(node, 0, UseInfo::any());
                self.set_output_retype(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::MemoryBarrier => {
                self.set_output_retype(node, MachineRepresentation::None, Type::any());
            }
            IrOpcodeValue::MajorGCForCompilerTesting => {
                self.set_output_retype(node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::StaticAssert => {
                // DCHECK(type_of(node->input_at(0)).Is(Type::Boolean()));
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::bool(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::AssertType => {
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    Type::any(),
                );
            }
            IrOpcodeValue::VerifyType => {
                let input_type_2 = self.type_of(node.input_at(0));
                self.visit_unop::<{ Phase::RETYPE as u32 }>(
                    node,
                    UseInfo::any_tagged(),
                    MachineRepresentation::Tagged,
                    input_type_2,
                );
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    if input_type_2.can_be_asserted() {
                        self.change_op(node, self.simplified().assert_type(input_type_2));
                    } else {
                        if !V8_FLAGS.fuzzing.to_value() {
                            fatal!(c"%%VerifyType: unsupported type");
                        }
                        self.disconnect_from_effect_and_control(node);
                    }
                }
            }
            IrOpcodeValue::CheckTurboshaftTypeOf => {
                let info = self.get_info(node.input_at(0));
                let input_rep = info.representation();
                self.process_input_retype(
                    node,
                    0,
                    UseInfo::new(input_rep, Truncation::none(), TypeCheckKind::None, FeedbackSource::new()),
                );
                self.process_input_retype(node, 1, UseInfo::any());
                self.set_output_retype(node, input_rep, Type::any());
            }
            IrOpcodeValue::DebugBreak => {}
            // Nodes from machine graphs.
            IrOpcodeValue::EnterMachineGraph => {
                // DCHECK_EQ(1, node->op()->value_input_count());
                let use_info = *op_parameter::<UseInfo, OpEqualTo<UseInfo>, OpHash<UseInfo>>(node.op());
                self.process_input_retype(node, 0, use_info);
                self.set_output_retype(node, use_info.representation(), Type::any());
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.defer_replacement(
                        node,
                        self.insert_type_override_for_verifier(Ptr::to(&mut Type::machine()), node.input_at(0)),
                    );
                }
            }
            IrOpcodeValue::ExitMachineGraph => {
                // DCHECK_EQ(1, node->op()->value_input_count());
                self.process_input_retype(node, 0, UseInfo::any());
                let p = exit_machine_graph_parameters_of(node.op());
                self.set_output_retype(node, p.output_representation(), *p.output_type());
                if Self::lower::<{ Phase::RETYPE as u32 }>() {
                    self.defer_replacement(
                        node,
                        self.insert_type_override_for_verifier(p.output_type(), node.input_at(0)),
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
                while i < node.input_count() {
                    self.process_input_retype(node, i, UseInfo::any());
                    i += 1;
                }
                self.set_output_retype(node, MachineRepresentation::Word32, Type::any());
            }
            IrOpcodeValue::Int64Add
            | IrOpcodeValue::Int64Sub
            | IrOpcodeValue::Uint64Div
            | IrOpcodeValue::Word64And
            | IrOpcodeValue::Word64Shl
            | IrOpcodeValue::Word64Shr
            | IrOpcodeValue::ChangeUint32ToUint64 => {
                let mut i: i32 = 0;
                while i < node.input_count() {
                    self.process_input_retype(node, i, UseInfo::any());
                    i += 1;
                }
                self.set_output_retype(node, MachineRepresentation::Word64, Type::any());
            }
            IrOpcodeValue::Load => {
                let mut i: i32 = 0;
                while i < node.input_count() {
                    self.process_input_retype(node, i, UseInfo::any());
                    i += 1;
                }
                self.set_output_retype(node, load_representation_of(node.op()).representation(), Type::any());
            }
            IrOpcodeValue::GetContinuationPreservedEmbedderData => {
                self.set_output_retype(node, MachineRepresentation::Tagged, Type::any());
            }
            IrOpcodeValue::SetContinuationPreservedEmbedderData => {
                self.process_input_retype(node, 0, UseInfo::any_tagged());
                self.set_output_retype(node, MachineRepresentation::None, Type::any());
            }
            _ => {
                v8_fatal(
                    c"Representation inference: unsupported opcode %i (%s), node #%i\n.".p(),
                    rt::va!(node.opcode() as i32, node.op().mnemonic(), node.id()),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn disconnect_from_effect_and_control(&self, node: Ptr<Node>) {
        if node.op().effect_input_count() == 1 {
            let control: Ptr<Node> = if node.op().control_input_count() == 1 {
                NodeProperties::get_control_input(node, 0)
            } else {
                Ptr::null()
            };
            let effect = NodeProperties::get_effect_input(node, 0);
            replace_effect_control_uses(node, effect, control);
            // DCHECK_EQ(0, node->op()->effect_input_count());
            // DCHECK_EQ(0, node->op()->control_output_count());
            // DCHECK_EQ(0, node->op()->effect_output_count());
        }
    }

    #[inline]
    pub unsafe fn defer_replacement(&self, node: Ptr<Node>, replacement: Ptr<Node>) {
        if FlagValues::TRACE_REPRESENTATION.to_value() {
            printf(
                c"defer replacement #%d:%s with #%d:%s\n".p(),
                rt::va!(node.id(), node.op().mnemonic(), replacement.id(), replacement.op().mnemonic()),
            );
        }
        self.disconnect_from_effect_and_control(node);
        node.null_all_inputs(); // Node is now dead.
        self.replacements.push_back_copy(node.p());
        self.replacements.push_back_copy(replacement.p());
        self.notify_node_replaced(node, replacement);
    }

    #[inline]
    pub unsafe fn insert_type_override_for_verifier(&self, type_: Ptr<Type>, mut node: Ptr<Node>) -> Ptr<Node> {
        if self.verification_enabled() {
            rt::dcheck!(!type_.is_invalid());
            node = self.graph().new_node_with_node(
                self.common().sl_verifier_hint(Ptr::null(), Ptr::to(&mut optional_3::from_value_2(*type_))),
                node,
            );
            self.verifier.record_hint(node);
        }
        node
    }

    #[inline]
    pub unsafe fn insert_unconditional_deopt(
        &self,
        node: Ptr<Node>,
        reason: DeoptimizeReason,
        feedback: Ptr<FeedbackSource>,
    ) -> Ptr<Node> {
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        effect = self.jsgraph.graph().new_node_with_3_nodes(
            self.simplified().check_if(reason, feedback),
            self.jsgraph.int32_constant(0),
            effect,
            control,
        );
        effect = self.jsgraph.graph().new_node_with_2_nodes(self.jsgraph.common().unreachable(), effect, control);
        let unreachable = effect;
        NodeProperties::replace_effect_input(node, effect, 0);
        unreachable
    }

    #[inline]
    pub unsafe fn insert_semantics_hint_for_verifier(
        &self,
        semantics: Ptr<Operator>,
        mut node: Ptr<Node>,
    ) -> Ptr<Node> {
        if self.verification_enabled() {
            node = self.graph().new_node_with_node(
                self.common().sl_verifier_hint(semantics, Ptr::to(&mut optional_3::<Type>::new())),
                node,
            );
            self.verifier.record_hint(node);
        }
        node
    }

    #[inline]
    pub unsafe fn change_op(&self, node: Ptr<Node>, new_op: Ptr<Operator>) {
        NodeProperties::change_op(node, new_op);
        if !self.observe_node_manager.is_null() {
            self.observe_node_manager.on_node_changed(*SIMPLIFIED_LOWERING_REDUCER_NAME.p(), node, node);
        }
    }

    #[inline]
    pub unsafe fn notify_node_replaced(&self, node: Ptr<Node>, replacement: Ptr<Node>) {
        if !self.observe_node_manager.is_null() {
            self.observe_node_manager.on_node_changed(*SIMPLIFIED_LOWERING_REDUCER_NAME.p(), node, replacement);
        }
    }

    #[inline]
    pub unsafe fn true_type(&self) -> Type { self.singleton_true }

    #[inline]
    pub unsafe fn false_type(&self) -> Type { self.singleton_false }

    #[inline]
    // DCHECK(node->id() < count);
    pub unsafe fn get_info(&self, node: Ptr<Node>) -> Ptr<RepresentationSelectorNodeInfo> {
        self.info.index_mut(node.id() as usize)
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn graph_zone(&self) -> Ptr<Zone> { self.jsgraph.zone() }

    #[inline]
    pub unsafe fn linkage(&self) -> Ptr<Linkage> { self.linkage }
}

impl rt::Destroy for RepresentationSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut RepresentationSelector) { RepresentationSelector::destroy(&*this) }
}

rt::forward!(RepresentationSelectorNodeInfo as New: new() -> Self = Self::new);
rt::forward!(RepresentationSelector as ProcessRemainingInputs<{ Phase::LOWER as u32 }>: process_remaining_inputs(&self, node: Ptr<Node>, index: i32) = Self::process_remaining_inputs);
rt::forward!(RepresentationSelector as ProcessRemainingInputs<{ Phase::RETYPE as u32 }>: process_remaining_inputs(&self, node: Ptr<Node>, index: i32) = Self::process_remaining_inputs);

pub trait ProcessInput<const T: u32>: Sized {
    unsafe fn process_input(&self, node: Ptr<Node>, index: i32, use_: UseInfo);
}

rt::forward!(RepresentationSelector as VisitUnused<{ Phase::LOWER as u32 }>: visit_unused(&self, node: Ptr<Node>, use_: UseInfo) = Self::visit_unused::<{ Phase::LOWER as u32 }>);
rt::forward!(RepresentationSelector as VisitUnused<{ Phase::RETYPE as u32 }>: visit_unused(&self, node: Ptr<Node>, use_: UseInfo) = Self::visit_unused::<{ Phase::RETYPE as u32 }>);
rt::forward!(RepresentationSelector as VisitUnused<{ Phase::PROPAGATE as u32 }>: visit_unused(&self, node: Ptr<Node>, use_: UseInfo) = Self::visit_unused_propagate);

pub trait VisitUnused<const T: u32>: Sized {
    unsafe fn visit_unused(&self, node: Ptr<Node>, use_: UseInfo);
}

pub trait VisitUnop<const T: u32>: Sized {
    unsafe fn visit_unop(
        &self,
        node: Ptr<Node>,
        input_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    );
}

pub trait SetOutput<const T: u32>: Sized {
    unsafe fn set_output(&self, node: Ptr<Node>, representation: MachineRepresentation, restriction_type: Type);
}

rt::forward!(RepresentationSelector as VisitBinop<{ Phase::LOWER as u32 }>: visit_binop(&self, node: Ptr<Node>, left_use: UseInfo, right_use: UseInfo, output: MachineRepresentation, restriction_type: Type) = Self::visit_binop_use_info::<{ Phase::LOWER as u32 }>);
rt::forward!(RepresentationSelector as VisitBinop<{ Phase::RETYPE as u32 }>: visit_binop(&self, node: Ptr<Node>, left_use: UseInfo, right_use: UseInfo, output: MachineRepresentation, restriction_type: Type) = Self::visit_binop_use_info::<{ Phase::RETYPE as u32 }>);
rt::forward!(RepresentationSelector as VisitBinop<{ Phase::PROPAGATE as u32 }>: visit_binop(&self, node: Ptr<Node>, left_use: UseInfo, right_use: UseInfo, output: MachineRepresentation, restriction_type: Type) = Self::visit_binop_use_info_propagate);

pub trait VisitBinop<const T: u32>: Sized {
    unsafe fn visit_binop(
        &self,
        node: Ptr<Node>,
        left_use: UseInfo,
        right_use: UseInfo,
        output: MachineRepresentation,
        restriction_type: Type,
    );
}

rt::forward!(RepresentationSelector as VisitUnop<{ Phase::LOWER as u32 }>: visit_unop(&self, node: Ptr<Node>, input_use: UseInfo, output: MachineRepresentation, restriction_type: Type) = Self::visit_unop::<{ Phase::LOWER as u32 }>);
rt::forward!(RepresentationSelector as VisitUnop<{ Phase::RETYPE as u32 }>: visit_unop(&self, node: Ptr<Node>, input_use: UseInfo, output: MachineRepresentation, restriction_type: Type) = Self::visit_unop::<{ Phase::RETYPE as u32 }>);
rt::forward!(RepresentationSelector as VisitUnop<{ Phase::PROPAGATE as u32 }>: visit_unop(&self, node: Ptr<Node>, input_use: UseInfo, output: MachineRepresentation, restriction_type: Type) = Self::visit_unop_propagate);

pub trait ProcessRemainingInputs<const T: u32>: Sized {
    unsafe fn process_remaining_inputs(&self, node: Ptr<Node>, index: i32);
}

impl RepresentationSelector {
    // Template specializations

    /// Enqueue {use_node}'s {index} input if the {use_info} contains new information
    /// for that input node.
    pub unsafe fn enqueue_input_with_use_info(&self, use_node: Ptr<Node>, index: i32, use_info: UseInfo) {
        let node = use_node.input_at(index);
        let info = self.get_info(node);
        if info.unvisited() {
            info.add_use(use_info);
            trace!(c"  initial #%i: %s\n".p(), node.id(), info.truncation().description());
            return;
        }
        trace!(c"   queue #%i?: %s\n".p(), node.id(), info.truncation().description());
        if info.add_use(use_info) {
            // New usage information for the node is available.
            if !info.queued() {
                rt::dcheck!(info.visited());
                self.revisit_queue.push_copy(node.p());
                info.set_queued();
                if FlagValues::TRACE_REPRESENTATION.to_value() {
                    printf(c"   added: %s\n".p(), rt::va!(info.truncation().description()));
                }
            } else if FlagValues::TRACE_REPRESENTATION.to_value() {
                printf(c" inqueue: %s\n".p(), rt::va!(info.truncation().description()));
            }
        }
    }

    pub unsafe fn set_output(&self, node: Ptr<Node>, representation: MachineRepresentation, restriction_type: Type) {
        let info = self.get_info(node);
        info.set_restriction_type(restriction_type);
    }
}

rt::forward!(RepresentationSelector as SetOutput<{ Phase::PROPAGATE as u32 }>: set_output(&self, node: Ptr<Node>, representation: MachineRepresentation, restriction_type: Type) = Self::set_output);

impl RepresentationSelector {
    pub unsafe fn set_output_retype(
        &self,
        node: Ptr<Node>,
        representation: MachineRepresentation,
        restriction_type: Type,
    ) {
        let info = self.get_info(node);
        NodeProperties::get_type_or_any(node);
        // DCHECK(Type::intersect(restriction_type, node_static_type, zone) .Is(info->restriction_type()));
        info.set_output(representation);
    }
}

rt::forward!(RepresentationSelector as SetOutput<{ Phase::RETYPE as u32 }>: set_output(&self, node: Ptr<Node>, representation: MachineRepresentation, restriction_type: Type) = Self::set_output_retype);

impl RepresentationSelector {
    pub unsafe fn set_output_lower(
        &self,
        node: Ptr<Node>,
        representation: MachineRepresentation,
        restriction_type: Type,
    ) {
        NodeProperties::get_type_or_any(node);
        // DCHECK_EQ(info->representation(), representation);
        // DCHECK(Type::intersect(restriction_type, node_static_type, zone) .Is(info->restriction_type()));
    }
}

rt::forward!(RepresentationSelector as SetOutput<{ Phase::LOWER as u32 }>: set_output(&self, node: Ptr<Node>, representation: MachineRepresentation, restriction_type: Type) = Self::set_output_lower);

impl RepresentationSelector {
    pub unsafe fn process_input(&self, node: Ptr<Node>, index: i32, use_: UseInfo) {
        rt::dcheck!(
            !!matches!(use_.type_check(), TypeCheckKind::None)
                || (!node.op().has_property(OperatorProperty::NoDeopt) && node.op().effect_input_count() > 0)
        );
        self.enqueue_input_with_use_info(node, index, use_);
    }
}

rt::forward!(RepresentationSelector as ProcessInput<{ Phase::PROPAGATE as u32 }>: process_input(&self, node: Ptr<Node>, index: i32, use_: UseInfo) = Self::process_input);

impl RepresentationSelector {
    // DCHECK_IMPLIES(use.type_check() != TypeCheckKind::kNone, !node->op()->has_property(Operator::NoDeopt) &&
    //     node->op()->effect_input_count() > 0);
    pub unsafe fn process_input_retype(&self, node: Ptr<Node>, index: i32, use_: UseInfo) {}
}

rt::forward!(RepresentationSelector as ProcessInput<{ Phase::RETYPE as u32 }>: process_input(&self, node: Ptr<Node>, index: i32, use_: UseInfo) = Self::process_input_retype);

impl RepresentationSelector {
    pub unsafe fn process_input_lower(&self, node: Ptr<Node>, index: i32, use_: UseInfo) {
        rt::dcheck!(
            !!matches!(use_.type_check(), TypeCheckKind::None)
                || (!node.op().has_property(OperatorProperty::NoDeopt) && node.op().effect_input_count() > 0)
        );
        self.convert_input(node, index, use_, Type::invalid());
    }
}

rt::forward!(RepresentationSelector as ProcessInput<{ Phase::LOWER as u32 }>: process_input(&self, node: Ptr<Node>, index: i32, use_: UseInfo) = Self::process_input_lower);

impl RepresentationSelector {
    pub unsafe fn process_remaining_inputs_propagate(&self, node: Ptr<Node>, index: i32) {
        rt::dcheck!(index >= NodeProperties::past_context_index(node));
        // Enqueue other inputs (effects, control).
        let mut i = index.max(NodeProperties::first_effect_index(node));
        while i < node.input_count() {
            self.enqueue_input_with_use_info(node, i, UseInfo::none());
            i += 1;
        }
    }
}

rt::forward!(RepresentationSelector as ProcessRemainingInputs<{ Phase::PROPAGATE as u32 }>: process_remaining_inputs(&self, node: Ptr<Node>, index: i32) = Self::process_remaining_inputs_propagate);

impl RepresentationSelector {
    /// The default, most general visitation case. For {node}, process all value,
    /// context, frame state, effect, and control inputs, assuming that value
    /// inputs should have {kRepTagged} representation and can observe all output
    /// values {kTypeAny}.
    pub unsafe fn visit_inputs(&self, node: Ptr<Node>) {
        let first_effect_index = NodeProperties::first_effect_index(node);
        // Visit value, context and frame state inputs as tagged.
        for i in 0..first_effect_index {
            self.process_input(node, i, UseInfo::any_tagged());
        }
        // Only enqueue other inputs (effects, control).
        let mut i = first_effect_index;
        while i < node.input_count() {
            self.enqueue_input_with_use_info(node, i, UseInfo::none());
            i += 1;
        }
    }

    pub unsafe fn visit_inputs_lower(&self, node: Ptr<Node>) {
        let first_effect_index = NodeProperties::first_effect_index(node);
        // Visit value, context and frame state inputs as tagged.
        for i in 0..first_effect_index {
            self.process_input_lower(node, i, UseInfo::any_tagged());
        }
    }

    pub unsafe fn insert_unreachable_if_necessary(&self, node: Ptr<Node>) {
        let control: Ptr<Node> = if node.op().control_output_count() > 0 {
            NodeProperties::find_successful_control_projection(node)
        } else if node.op().control_input_count() > 0 {
            NodeProperties::get_control_input(node, 0)
        } else {
            // Without a control edge, we cannot insert an unreachable node.
            return;
        };
        // If the node is effectful and it produces an impossible value, then we
        // insert Unreachable node after it.
        if node.op().value_output_count() > 0
            && node.op().effect_output_count() > 0
            && !matches!(node.opcode(), IrOpcodeValue::Unreachable)
            && self.type_of(node).is_none()
        {
            let unreachable = self.graph().new_node_with_2_nodes(self.common().unreachable(), node, control);
            // Insert unreachable node and replace all the effect uses of the {node}
            // with the new unreachable node.
            let range = node.use_edges();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                'next: {
                    let edge = begin.deref();
                    if !NodeProperties::is_effect_edge(edge) {
                        break 'next;
                    }
                    // Make sure to not overwrite the unreachable node's input. That would
                    // create a cycle.
                    if edge.from() == unreachable {
                        break 'next;
                    }
                    // Avoid messing up the exceptional path.
                    if matches!(edge.from().opcode(), IrOpcodeValue::IfException) {
                        rt::dcheck!(!node.op().has_property(OperatorProperty::NoThrow));
                        rt::dcheck!(NodeProperties::get_control_input(edge.from(), 0) == node);
                        break 'next;
                    }
                    edge.update_to(unreachable);
                }
                begin.inc();
            }
        }
    }
}

impl SimplifiedLowering {
    pub unsafe fn construct(
        &self,
        jsgraph: Ptr<JSGraph>,
        broker: Ptr<JSHeapBroker>,
        zone: Ptr<Zone>,
        source_positions: Ptr<SourcePositionTable>,
        node_origins: Ptr<NodeOriginTable>,
        tick_counter: Ptr<TickCounter>,
        linkage: Ptr<Linkage>,
        info: Ptr<OptimizedCompilationInfo>,
        observe_node_manager: Ptr<ObserveNodeManager>,
    ) {
        self.m().jsgraph = jsgraph;
        self.m().broker = broker;
        self.m().zone = zone;
        self.m().type_cache = TypeCache::get();
        self.m().to_number_code = SetOncePointer::<Node>::new();
        self.m().to_number_convert_big_int_code = SetOncePointer::<Node>::new();
        self.m().to_numeric_code = SetOncePointer::<Node>::new();
        self.m().to_number_operator = SetOncePointer::<Operator>::new();
        self.m().to_number_convert_big_int_operator = SetOncePointer::<Operator>::new();
        self.m().to_numeric_operator = SetOncePointer::<Operator>::new();
        self.m().source_positions = source_positions;
        self.m().node_origins = node_origins;
        self.m().tick_counter = tick_counter;
        self.m().linkage = linkage;
        self.m().info = info;
        self.m().observe_node_manager = observe_node_manager;
    }

    pub unsafe fn lower_all_nodes(&self) {
        let mut verifier: Ptr<SimplifiedLoweringVerifier> = Ptr::null();
        if V8_FLAGS.verify_simplified_lowering.to_value() {
            verifier = self.zone.make_simplified_lowering_verifier(self.zone, self.graph());
        }
        rt::local!(changer = RepresentationChanger::construct(self.jsgraph(), self.broker, verifier));
        rt::object!(
            selector = RepresentationSelector::construct(
                self.jsgraph(),
                self.broker,
                self.zone,
                changer,
                self.source_positions,
                self.node_origins,
                self.tick_counter,
                self.linkage,
                self.observe_node_manager,
                verifier
            )
        );
        selector.run(self.p());
    }

    pub unsafe fn do_js_to_number_or_numeric_truncates_to_float64(
        &self,
        node: Ptr<Node>,
        selector: Ptr<RepresentationSelector>,
    ) {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::JSToNumber)
                || matches!(node.opcode(), IrOpcodeValue::JSToNumberConvertBigInt)
                || matches!(node.opcode(), IrOpcodeValue::JSToNumeric)
        );
        let mut value = node.input_at(0);
        let context = node.input_at(1);
        let frame_state = node.input_at(2);
        let mut effect = node.input_at(3);
        let mut control = node.input_at(4);
        let check0 = self.graph().new_node_with_node(self.simplified().object_is_smi(), value);
        let branch0 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::True, BranchSemantics::Machine),
            check0,
            control,
        );
        let if_true0 = self.graph().new_node_with_node(self.common().if_true(), branch0);
        let etrue0 = effect;
        let mut vtrue0 = self.graph().new_node_with_node(self.simplified().change_tagged_signed_to_int32(), value);
        vtrue0 = self.graph().new_node_with_node(self.machine().change_int32_to_float64(), vtrue0);
        let mut if_false0 = self.graph().new_node_with_node(self.common().if_false(), branch0);
        let mut efalse0 = effect;
        let op: Ptr<Operator> = if matches!(node.opcode(), IrOpcodeValue::JSToNumber) {
            if matches!(node.opcode(), IrOpcodeValue::JSToNumberConvertBigInt) {
                self.to_number_convert_bigint_operator()
            } else {
                self.to_number_operator()
            }
        } else {
            self.to_numeric_operator()
        };
        let code: Ptr<Node> = if matches!(node.opcode(), IrOpcodeValue::JSToNumber) {
            self.to_number_code()
        } else if matches!(node.opcode(), IrOpcodeValue::JSToNumberConvertBigInt) {
            self.to_number_convert_bigint_code()
        } else {
            self.to_numeric_code()
        };
        if_false0 = self.graph().new_node_with_6_nodes(op, code, value, context, frame_state, efalse0, if_false0);
        efalse0 = if_false0;
        let mut vfalse0 = efalse0;
        // Update potential {if_exception} uses of {node} to point to the above
        // stub call node instead.
        let mut on_exception: Ptr<Node> = Ptr::null();
        if NodeProperties::is_exceptional_call(node, on_exception.p()) {
            NodeProperties::replace_control_input(on_exception, vfalse0, 0);
            NodeProperties::replace_effect_input(on_exception, efalse0, 0);
            if_false0 = self.graph().new_node_with_node(self.common().if_success(), vfalse0);
        }
        let check1 = self.graph().new_node_with_node(self.simplified().object_is_smi(), vfalse0);
        let branch1 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Machine),
            check1,
            if_false0,
        );
        let if_true1 = self.graph().new_node_with_node(self.common().if_true(), branch1);
        let etrue1 = efalse0;
        let mut vtrue1 = self.graph().new_node_with_node(self.simplified().change_tagged_signed_to_int32(), vfalse0);
        vtrue1 = self.graph().new_node_with_node(self.machine().change_int32_to_float64(), vtrue1);
        let if_false1 = self.graph().new_node_with_node(self.common().if_false(), branch1);
        let mut efalse1 = efalse0;
        efalse1 = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_heap_number_value())),
            efalse0,
            efalse1,
            if_false1,
        );
        let vfalse1 = efalse1;
        if_false0 = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true1, if_false1);
        efalse0 = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue1, efalse1, if_false0);
        vfalse0 = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Float64, 2),
            vtrue1,
            vfalse1,
            if_false0,
        );
        control = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true0, if_false0);
        effect = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue0, efalse0, control);
        value = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Float64, 2),
            vtrue0,
            vfalse0,
            control,
        );
        // Replace effect and control uses appropriately.
        let range = node.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let edge = begin.deref();
            if NodeProperties::is_control_edge(edge) {
                if matches!(edge.from().opcode(), IrOpcodeValue::IfSuccess) {
                    edge.from().replace_uses(control);
                    edge.from().kill();
                } else {
                    rt::dcheck!(!matches!(edge.from().opcode(), IrOpcodeValue::IfException));
                    edge.update_to(control);
                }
            } else if NodeProperties::is_effect_edge(edge) {
                edge.update_to(effect);
            }
            begin.inc();
        }
        selector.defer_replacement(node, value);
    }

    pub unsafe fn do_js_to_number_or_numeric_truncates_to_word32(
        &self,
        node: Ptr<Node>,
        selector: Ptr<RepresentationSelector>,
    ) {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::JSToNumber)
                || matches!(node.opcode(), IrOpcodeValue::JSToNumberConvertBigInt)
                || matches!(node.opcode(), IrOpcodeValue::JSToNumeric)
        );
        let mut value = node.input_at(0);
        let context = node.input_at(1);
        let frame_state = node.input_at(2);
        let mut effect = node.input_at(3);
        let mut control = node.input_at(4);
        let check0 = self.graph().new_node_with_node(self.simplified().object_is_smi(), value);
        let branch0 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::True, BranchSemantics::Machine),
            check0,
            control,
        );
        let if_true0 = self.graph().new_node_with_node(self.common().if_true(), branch0);
        let etrue0 = effect;
        let vtrue0 = self.graph().new_node_with_node(self.simplified().change_tagged_signed_to_int32(), value);
        let mut if_false0 = self.graph().new_node_with_node(self.common().if_false(), branch0);
        let mut efalse0 = effect;
        let op: Ptr<Operator> = if matches!(node.opcode(), IrOpcodeValue::JSToNumber) {
            if matches!(node.opcode(), IrOpcodeValue::JSToNumberConvertBigInt) {
                self.to_number_convert_bigint_operator()
            } else {
                self.to_number_operator()
            }
        } else {
            self.to_numeric_operator()
        };
        let code: Ptr<Node> = if matches!(node.opcode(), IrOpcodeValue::JSToNumber) {
            self.to_number_code()
        } else if matches!(node.opcode(), IrOpcodeValue::JSToNumberConvertBigInt) {
            self.to_number_convert_bigint_code()
        } else {
            self.to_numeric_code()
        };
        if_false0 = self.graph().new_node_with_6_nodes(op, code, value, context, frame_state, efalse0, if_false0);
        efalse0 = if_false0;
        let mut vfalse0 = efalse0;
        // Update potential {if_exception} uses of {node} to point to the above
        // stub call node instead.
        let mut on_exception: Ptr<Node> = Ptr::null();
        if NodeProperties::is_exceptional_call(node, on_exception.p()) {
            NodeProperties::replace_control_input(on_exception, vfalse0, 0);
            NodeProperties::replace_effect_input(on_exception, efalse0, 0);
            if_false0 = self.graph().new_node_with_node(self.common().if_success(), vfalse0);
        }
        let check1 = self.graph().new_node_with_node(self.simplified().object_is_smi(), vfalse0);
        let branch1 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Machine),
            check1,
            if_false0,
        );
        let if_true1 = self.graph().new_node_with_node(self.common().if_true(), branch1);
        let etrue1 = efalse0;
        let vtrue1 = self.graph().new_node_with_node(self.simplified().change_tagged_signed_to_int32(), vfalse0);
        let if_false1 = self.graph().new_node_with_node(self.common().if_false(), branch1);
        let mut efalse1 = efalse0;
        efalse1 = self.graph().new_node_with_3_nodes(
            self.simplified().load_field(Ptr::to(&mut AccessBuilder::for_heap_number_value())),
            efalse0,
            efalse1,
            if_false1,
        );
        let mut vfalse1 = efalse1;
        vfalse1 = self.graph().new_node_with_node(self.machine().truncate_float64_to_word32(), vfalse1);
        if_false0 = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true1, if_false1);
        efalse0 = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue1, efalse1, if_false0);
        vfalse0 = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Word32, 2),
            vtrue1,
            vfalse1,
            if_false0,
        );
        control = self.graph().new_node_with_2_nodes(self.common().merge(2), if_true0, if_false0);
        effect = self.graph().new_node_with_3_nodes(self.common().effect_phi(2), etrue0, efalse0, control);
        value = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Word32, 2),
            vtrue0,
            vfalse0,
            control,
        );
        // Replace effect and control uses appropriately.
        let range = node.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let edge = begin.deref();
            if NodeProperties::is_control_edge(edge) {
                if matches!(edge.from().opcode(), IrOpcodeValue::IfSuccess) {
                    edge.from().replace_uses(control);
                    edge.from().kill();
                } else {
                    rt::dcheck!(!matches!(edge.from().opcode(), IrOpcodeValue::IfException));
                    edge.update_to(control);
                }
            } else if NodeProperties::is_effect_edge(edge) {
                edge.update_to(effect);
            }
            begin.inc();
        }
        selector.defer_replacement(node, value);
    }

    pub unsafe fn float64_round(&self, node: Ptr<Node>) -> Ptr<Node> {
        let one = self.jsgraph().float64_constant(1.0);
        let one_half = self.jsgraph().float64_constant(0.5);
        let input = node.input_at(0);
        // Round up towards Infinity, and adjust if the difference exceeds 0.5.
        let result = self.graph().new_node_with_node(self.machine().float64_round_up().placeholder(), node.input_at(0));
        self.graph().new_node_with_3_nodes(
            self.common().select(MachineRepresentation::Float64, BranchHint::None, BranchSemantics::Unspecified),
            self.graph().new_node_with_2_nodes(
                self.machine().float64_less_than_or_equal(),
                self.graph().new_node_with_2_nodes(self.machine().float64_sub(), result, one_half),
                input,
            ),
            result,
            self.graph().new_node_with_2_nodes(self.machine().float64_sub(), result, one),
        )
    }

    pub unsafe fn float64_sign(&self, node: Ptr<Node>) -> Ptr<Node> {
        let minus_one = self.jsgraph().float64_constant(-1.0);
        let zero = self.jsgraph().float64_constant(0.0);
        let one = self.jsgraph().float64_constant(1.0);
        let input = node.input_at(0);
        self.graph().new_node_with_3_nodes(
            self.common().select(MachineRepresentation::Float64, BranchHint::None, BranchSemantics::Unspecified),
            self.graph().new_node_with_2_nodes(self.machine().float64_less_than(), input, zero),
            minus_one,
            self.graph().new_node_with_3_nodes(
                self.common().select(MachineRepresentation::Float64, BranchHint::None, BranchSemantics::Unspecified),
                self.graph().new_node_with_2_nodes(self.machine().float64_less_than(), zero, input),
                one,
                input,
            ),
        )
    }

    pub unsafe fn int32_abs(&self, node: Ptr<Node>) -> Ptr<Node> {
        let input = node.input_at(0);
        // Generate case for absolute integer value.
        //
        //    let sign = input >> 31 in
        //    (input ^ sign) - sign

        let sign =
            self.graph().new_node_with_2_nodes(self.machine().word32_sar(), input, self.jsgraph().int32_constant(31));
        self.graph().new_node_with_2_nodes(
            self.machine().int32_sub(),
            self.graph().new_node_with_2_nodes(self.machine().word32_xor(), input, sign),
            sign,
        )
    }

    pub unsafe fn int32_div(&self, node: Ptr<Node>) -> Ptr<Node> {
        rt::local!(m = Int32BinopMatcher::construct(node));
        let zero = self.jsgraph().int32_constant(0);
        let minus_one = self.jsgraph().int32_constant(-1);
        let lhs = m.left().base.base.node();
        let rhs = m.right().base.base.node();
        if m.right().is(Ptr::to(&mut -1)) {
            return self.graph().new_node_with_2_nodes(self.machine().int32_sub(), zero, lhs);
        } else if m.right().is(Ptr::to(&mut 0)) {
            return zero;
        } else if self.machine().int32_div_is_safe() || m.right().base.has_resolved_value_2() {
            return self.graph().new_node_with_3_nodes(self.machine().int32_div(), lhs, rhs, self.graph().start());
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
        let merge_op = self.common().merge(2);
        let phi_op = self.common().phi(MachineRepresentation::Word32, 2);
        let check0 = self.graph().new_node_with_2_nodes(self.machine().int32_less_than(), zero, rhs);
        let branch0 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::True, BranchSemantics::Machine),
            check0,
            self.graph().start(),
        );
        let if_true0 = self.graph().new_node_with_node(self.common().if_true(), branch0);
        let true0 = self.graph().new_node_with_3_nodes(self.machine().int32_div(), lhs, rhs, if_true0);
        let mut if_false0 = self.graph().new_node_with_node(self.common().if_false(), branch0);
        let check1 = self.graph().new_node_with_2_nodes(self.machine().int32_less_than(), rhs, minus_one);
        let branch1 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Machine),
            check1,
            if_false0,
        );
        let if_true1 = self.graph().new_node_with_node(self.common().if_true(), branch1);
        let true1 = self.graph().new_node_with_3_nodes(self.machine().int32_div(), lhs, rhs, if_true1);
        let mut if_false1 = self.graph().new_node_with_node(self.common().if_false(), branch1);
        let check2 = self.graph().new_node_with_2_nodes(self.machine().word32_equal(), rhs, zero);
        let branch2 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Machine),
            check2,
            if_false1,
        );
        let if_true2 = self.graph().new_node_with_node(self.common().if_true(), branch2);
        let true2 = zero;
        let if_false2 = self.graph().new_node_with_node(self.common().if_false(), branch2);
        let false2 = self.graph().new_node_with_2_nodes(self.machine().int32_sub(), zero, lhs);
        if_false1 = self.graph().new_node_with_2_nodes(merge_op, if_true2, if_false2);
        let false1 = self.graph().new_node_with_3_nodes(phi_op, true2, false2, if_false1);
        if_false0 = self.graph().new_node_with_2_nodes(merge_op, if_true1, if_false1);
        let false0 = self.graph().new_node_with_3_nodes(phi_op, true1, false1, if_false0);
        let merge0 = self.graph().new_node_with_2_nodes(merge_op, if_true0, if_false0);
        self.graph().new_node_with_3_nodes(phi_op, true0, false0, merge0)
    }

    pub unsafe fn int32_mod(&self, node: Ptr<Node>) -> Ptr<Node> {
        rt::local!(m = Int32BinopMatcher::construct(node));
        let zero = self.jsgraph().int32_constant(0);
        let minus_one = self.jsgraph().int32_constant(-1);
        let lhs = m.left().base.base.node();
        let rhs = m.right().base.base.node();
        if m.right().is(Ptr::to(&mut -1)) || m.right().is(Ptr::to(&mut 0)) {
            return zero;
        } else if m.right().base.has_resolved_value_2() {
            return self.graph().new_node_with_3_nodes(self.machine().int32_mod(), lhs, rhs, self.graph().start());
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
        let merge_op = self.common().merge(2);
        let phi_op = self.common().phi(MachineRepresentation::Word32, 2);
        let check0 = self.graph().new_node_with_2_nodes(self.machine().int32_less_than(), zero, rhs);
        let branch0 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::True, BranchSemantics::Machine),
            check0,
            self.graph().start(),
        );
        let mut if_true0 = self.graph().new_node_with_node(self.common().if_true(), branch0);
        let msk = self.graph().new_node_with_2_nodes(self.machine().int32_add(), rhs, minus_one);
        let check1 = self.graph().new_node_with_2_nodes(self.machine().word32_and(), rhs, msk);
        let branch1 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Machine),
            check1,
            if_true0,
        );
        let if_true1 = self.graph().new_node_with_node(self.common().if_true(), branch1);
        let true1 = self.graph().new_node_with_3_nodes(self.machine().int32_mod(), lhs, rhs, if_true1);
        let mut if_false1 = self.graph().new_node_with_node(self.common().if_false(), branch1);
        let check2 = self.graph().new_node_with_2_nodes(self.machine().int32_less_than(), lhs, zero);
        let branch2 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::False, BranchSemantics::Machine),
            check2,
            if_false1,
        );
        let if_true2 = self.graph().new_node_with_node(self.common().if_true(), branch2);
        let true2 = self.graph().new_node_with_2_nodes(
            self.machine().int32_sub(),
            zero,
            self.graph().new_node_with_2_nodes(
                self.machine().word32_and(),
                self.graph().new_node_with_2_nodes(self.machine().int32_sub(), zero, lhs),
                msk,
            ),
        );
        let if_false2 = self.graph().new_node_with_node(self.common().if_false(), branch2);
        let false2 = self.graph().new_node_with_2_nodes(self.machine().word32_and(), lhs, msk);
        if_false1 = self.graph().new_node_with_2_nodes(merge_op, if_true2, if_false2);
        let false1 = self.graph().new_node_with_3_nodes(phi_op, true2, false2, if_false1);
        if_true0 = self.graph().new_node_with_2_nodes(merge_op, if_true1, if_false1);
        let true0 = self.graph().new_node_with_3_nodes(phi_op, true1, false1, if_true0);
        let mut if_false0 = self.graph().new_node_with_node(self.common().if_false(), branch0);
        let check1 = self.graph().new_node_with_2_nodes(self.machine().int32_less_than(), rhs, minus_one);
        let branch1 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::True, BranchSemantics::Machine),
            check1,
            if_false0,
        );
        let if_true1 = self.graph().new_node_with_node(self.common().if_true(), branch1);
        let true1 = self.graph().new_node_with_3_nodes(self.machine().int32_mod(), lhs, rhs, if_true1);
        let mut if_false1 = self.graph().new_node_with_node(self.common().if_false(), branch1);
        let false1 = zero;
        if_false0 = self.graph().new_node_with_2_nodes(merge_op, if_true1, if_false1);
        let false0 = self.graph().new_node_with_3_nodes(phi_op, true1, false1, if_false0);
        let merge0 = self.graph().new_node_with_2_nodes(merge_op, if_true0, if_false0);
        self.graph().new_node_with_3_nodes(phi_op, true0, false0, merge0)
    }

    pub unsafe fn int32_sign(&self, node: Ptr<Node>) -> Ptr<Node> {
        let minus_one = self.jsgraph().int32_constant(-1);
        let zero = self.jsgraph().int32_constant(0);
        let one = self.jsgraph().int32_constant(1);
        let input = node.input_at(0);
        self.graph().new_node_with_3_nodes(
            self.common().select(MachineRepresentation::Word32, BranchHint::None, BranchSemantics::Unspecified),
            self.graph().new_node_with_2_nodes(self.machine().int32_less_than(), input, zero),
            minus_one,
            self.graph().new_node_with_3_nodes(
                self.common().select(MachineRepresentation::Word32, BranchHint::None, BranchSemantics::Unspecified),
                self.graph().new_node_with_2_nodes(self.machine().int32_less_than(), zero, input),
                one,
                zero,
            ),
        )
    }

    pub unsafe fn uint32_div(&self, node: Ptr<Node>) -> Ptr<Node> {
        rt::local!(m = Uint32BinopMatcher::construct(node));
        let zero = self.jsgraph().uint32_constant(0);
        let lhs = m.left().base.base.node();
        let rhs = m.right().base.base.node();
        if m.right().is(Ptr::to(&mut 0)) {
            return zero;
        } else if self.machine().uint32_div_is_safe() || m.right().base.has_resolved_value_2() {
            return self.graph().new_node_with_3_nodes(self.machine().uint32_div(), lhs, rhs, self.graph().start());
        }
        let check = self.graph().new_node_with_2_nodes(self.machine().word32_equal(), rhs, zero);
        let d = Diamond::new(self.graph(), self.common(), check, BranchHint::False, BranchSemantics::Machine);
        let div = self.graph().new_node_with_3_nodes(self.machine().uint32_div(), lhs, rhs, d.if_false);
        d.phi(MachineRepresentation::Word32, zero, div)
    }

    pub unsafe fn uint32_mod(&self, node: Ptr<Node>) -> Ptr<Node> {
        rt::local!(m = Uint32BinopMatcher::construct(node));
        let minus_one = self.jsgraph().int32_constant(-1);
        let zero = self.jsgraph().uint32_constant(0);
        let lhs = m.left().base.base.node();
        let rhs = m.right().base.base.node();
        if m.right().is(Ptr::to(&mut 0)) {
            return zero;
        } else if m.right().base.has_resolved_value_2() {
            return self.graph().new_node_with_3_nodes(self.machine().uint32_mod(), lhs, rhs, self.graph().start());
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
        let merge_op = self.common().merge(2);
        let phi_op = self.common().phi(MachineRepresentation::Word32, 2);
        let check0 = self.graph().new_node_with_2_nodes(self.machine().word32_equal(), rhs, zero);
        let branch0 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::False, BranchSemantics::Machine),
            check0,
            self.graph().start(),
        );
        let if_true0 = self.graph().new_node_with_node(self.common().if_true(), branch0);
        let true0 = zero;
        let mut if_false0 = self.graph().new_node_with_node(self.common().if_false(), branch0);
        let msk = self.graph().new_node_with_2_nodes(self.machine().int32_add(), rhs, minus_one);
        let check1 = self.graph().new_node_with_2_nodes(self.machine().word32_and(), rhs, msk);
        let branch1 = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Machine),
            check1,
            if_false0,
        );
        let if_true1 = self.graph().new_node_with_node(self.common().if_true(), branch1);
        let true1 = self.graph().new_node_with_3_nodes(self.machine().uint32_mod(), lhs, rhs, if_true1);
        let if_false1 = self.graph().new_node_with_node(self.common().if_false(), branch1);
        let false1 = self.graph().new_node_with_2_nodes(self.machine().word32_and(), lhs, msk);
        if_false0 = self.graph().new_node_with_2_nodes(merge_op, if_true1, if_false1);
        let false0 = self.graph().new_node_with_3_nodes(phi_op, true1, false1, if_false0);
        let merge0 = self.graph().new_node_with_2_nodes(merge_op, if_true0, if_false0);
        self.graph().new_node_with_3_nodes(phi_op, true0, false0, merge0)
    }

    pub unsafe fn do_max(&self, node: Ptr<Node>, op: Ptr<Operator>, rep: MachineRepresentation) {
        let lhs = node.input_at(0);
        let rhs = node.input_at(1);
        node.replace_input(0, self.graph().new_node_with_2_nodes(op, lhs, rhs));
        rt::dcheck!(rhs == node.input_at(1));
        node.append_input(self.graph().zone(), lhs);
        self.change_op(node, self.common().select(rep, BranchHint::None, BranchSemantics::Unspecified));
    }

    pub unsafe fn do_min(&self, node: Ptr<Node>, op: Ptr<Operator>, rep: MachineRepresentation) {
        let lhs = node.input_at(0);
        let rhs = node.input_at(1);
        node.insert_input(self.graph().zone(), 0, self.graph().new_node_with_2_nodes(op, lhs, rhs));
        rt::dcheck!(lhs == node.input_at(1));
        rt::dcheck!(rhs == node.input_at(2));
        self.change_op(node, self.common().select(rep, BranchHint::None, BranchSemantics::Unspecified));
    }

    pub unsafe fn do_integral32_to_bit(&self, node: Ptr<Node>) {
        let input = node.input_at(0);
        let zero = self.jsgraph().int32_constant(0);
        let op = self.machine().word32_equal();
        node.replace_input(0, self.graph().new_node_with_2_nodes(op, input, zero));
        node.append_input(self.graph().zone(), zero);
        self.change_op(node, op);
    }

    pub unsafe fn do_ordered_number_to_bit(&self, node: Ptr<Node>) {
        let input = node.input_at(0);
        node.replace_input(
            0,
            self.graph().new_node_with_2_nodes(
                self.machine().float64_equal(),
                input,
                self.jsgraph().float64_constant(0.0),
            ),
        );
        node.append_input(self.graph().zone(), self.jsgraph().int32_constant(0));
        self.change_op(node, self.machine().word32_equal());
    }

    pub unsafe fn do_number_to_bit(&self, node: Ptr<Node>) {
        let input = node.input_at(0);
        node.replace_input(0, self.jsgraph().float64_constant(0.0));
        node.append_input(self.graph().zone(), self.graph().new_node_with_node(self.machine().float64_abs(), input));
        self.change_op(node, self.machine().float64_less_than());
    }

    pub unsafe fn do_integer_to_uint8_clamped(&self, node: Ptr<Node>) {
        let input = node.input_at(0);
        let min = self.jsgraph().float64_constant(0.0);
        let max = self.jsgraph().float64_constant(255.0);
        node.replace_input(0, self.graph().new_node_with_2_nodes(self.machine().float64_less_than(), min, input));
        node.append_input(
            self.graph().zone(),
            self.graph().new_node_with_3_nodes(
                self.common().select(MachineRepresentation::Float64, BranchHint::None, BranchSemantics::Unspecified),
                self.graph().new_node_with_2_nodes(self.machine().float64_less_than(), input, max),
                input,
                max,
            ),
        );
        node.append_input(self.graph().zone(), min);
        self.change_op(
            node,
            self.common().select(MachineRepresentation::Float64, BranchHint::None, BranchSemantics::Unspecified),
        );
    }

    pub unsafe fn do_number_to_uint8_clamped(&self, node: Ptr<Node>) {
        let input = node.input_at(0);
        let min = self.jsgraph().float64_constant(0.0);
        let max = self.jsgraph().float64_constant(255.0);
        node.replace_input(
            0,
            self.graph().new_node_with_3_nodes(
                self.common().select(MachineRepresentation::Float64, BranchHint::None, BranchSemantics::Unspecified),
                self.graph().new_node_with_2_nodes(self.machine().float64_less_than(), min, input),
                self.graph().new_node_with_3_nodes(
                    self.common().select(
                        MachineRepresentation::Float64,
                        BranchHint::None,
                        BranchSemantics::Unspecified,
                    ),
                    self.graph().new_node_with_2_nodes(self.machine().float64_less_than(), input, max),
                    input,
                    max,
                ),
                min,
            ),
        );
        self.change_op(node, self.machine().float64_round_ties_even().placeholder());
    }

    pub unsafe fn do_signed32_to_uint8_clamped(&self, node: Ptr<Node>) {
        let input = node.input_at(0);
        let min = self.jsgraph().int32_constant(0);
        let max = self.jsgraph().int32_constant(255);
        node.replace_input(
            0,
            self.graph().new_node_with_2_nodes(self.machine().int32_less_than_or_equal(), input, max),
        );
        node.append_input(
            self.graph().zone(),
            self.graph().new_node_with_3_nodes(
                self.common().select(MachineRepresentation::Word32, BranchHint::None, BranchSemantics::Unspecified),
                self.graph().new_node_with_2_nodes(self.machine().int32_less_than(), input, min),
                min,
                input,
            ),
        );
        node.append_input(self.graph().zone(), max);
        self.change_op(
            node,
            self.common().select(MachineRepresentation::Word32, BranchHint::None, BranchSemantics::Unspecified),
        );
    }

    pub unsafe fn do_unsigned32_to_uint8_clamped(&self, node: Ptr<Node>) {
        let input = node.input_at(0);
        let max = self.jsgraph().uint32_constant(255);
        node.replace_input(
            0,
            self.graph().new_node_with_2_nodes(self.machine().uint32_less_than_or_equal(), input, max),
        );
        node.append_input(self.graph().zone(), input);
        node.append_input(self.graph().zone(), max);
        self.change_op(
            node,
            self.common().select(MachineRepresentation::Word32, BranchHint::None, BranchSemantics::Unspecified),
        );
    }

    pub unsafe fn to_number_code(&self) -> Ptr<Node> {
        if !self.to_number_code.is_set() {
            let callable = Builtins::CallableFor(self.isolate(), builtin::ToNumber);
            self.to_number_code.set(self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code())));
        }
        self.to_number_code.get()
    }

    pub unsafe fn to_number_convert_bigint_code(&self) -> Ptr<Node> {
        if !self.to_number_convert_big_int_code.is_set() {
            let callable = Builtins::CallableFor(self.isolate(), builtin::ToNumberConvertBigInt);
            self.to_number_convert_big_int_code
                .set(self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code())));
        }
        self.to_number_convert_big_int_code.get()
    }

    pub unsafe fn to_numeric_code(&self) -> Ptr<Node> {
        if !self.to_numeric_code.is_set() {
            let callable = Builtins::CallableFor(self.isolate(), builtin::ToNumeric);
            self.to_numeric_code.set(self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(callable.code())));
        }
        self.to_numeric_code.get()
    }

    pub unsafe fn to_number_operator(&self) -> Ptr<Operator> {
        if !self.to_number_operator.is_set() {
            let callable = Builtins::CallableFor(self.isolate(), builtin::ToNumber);
            let flags =
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState);
            let call_descriptor = Linkage::get_stub_call_descriptor(
                self.graph().zone(),
                Ptr::to(&mut callable.descriptor()),
                callable.descriptor().get_stack_parameter_count(),
                flags,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                StubCallMode::CallCodeObject,
            );
            self.to_number_operator.set(self.common().call(call_descriptor));
        }
        self.to_number_operator.get()
    }

    pub unsafe fn to_number_convert_bigint_operator(&self) -> Ptr<Operator> {
        if !self.to_number_convert_big_int_operator.is_set() {
            let callable = Builtins::CallableFor(self.isolate(), builtin::ToNumberConvertBigInt);
            let flags =
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState);
            let call_descriptor = Linkage::get_stub_call_descriptor(
                self.graph().zone(),
                Ptr::to(&mut callable.descriptor()),
                callable.descriptor().get_stack_parameter_count(),
                flags,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                StubCallMode::CallCodeObject,
            );
            self.to_number_convert_big_int_operator.set(self.common().call(call_descriptor));
        }
        self.to_number_convert_big_int_operator.get()
    }

    pub unsafe fn to_numeric_operator(&self) -> Ptr<Operator> {
        if !self.to_numeric_operator.is_set() {
            let callable = Builtins::CallableFor(self.isolate(), builtin::ToNumeric);
            let flags =
                <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NeedsFrameState);
            let call_descriptor = Linkage::get_stub_call_descriptor(
                self.graph().zone(),
                Ptr::to(&mut callable.descriptor()),
                callable.descriptor().get_stack_parameter_count(),
                flags,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                StubCallMode::CallCodeObject,
            );
            self.to_numeric_operator.set(self.common().call(call_descriptor));
        }
        self.to_numeric_operator.get()
    }

    pub unsafe fn change_op(&self, node: Ptr<Node>, new_op: Ptr<Operator>) {
        NodeProperties::change_op(node, new_op);
        if !self.observe_node_manager.is_null() {
            self.observe_node_manager.on_node_changed(*SIMPLIFIED_LOWERING_REDUCER_NAME.p(), node, node);
        }
    }
}
