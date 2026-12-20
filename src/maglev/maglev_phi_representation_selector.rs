// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-phi-representation-selector.cc, src/maglev/maglev-phi-representation-selector.h

use crate::include::v8_internal::{smi_values_are31_bits, smi_values_are32_bits};
use crate::lib::atomic::{AtomicBaseTrue, AtomicI32};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, OptionalMoveBaseOpProperties, optional, optional_2};
use crate::lib::ostream::{basic_ostream, print_str, shl, shl_3, shl_4, shl_stdout_stream};
use crate::lib::string::basic_string;
use crate::lib::utility::PairU32ConstSnapshotTableSnapshot;
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{check, check_lt_2, check_not_null, unimplemented, unreachable, v8_fatal};
use crate::src::base::numbers::double::double_to_uint64;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::base::vector::{ConstVector, vector_of};
use crate::src::compiler::heap_refs::{HeapNumberRef, ObjectRef};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::Call_2;
use crate::src::compiler::turboshaft::snapshot_table::{
    NoChangeCallback, NoKeyData, SnapshotTable, SnapshotTableKey, SnapshotTableSnapshot,
};
use crate::src::copies::base::logging::cmp_eq_impl_value_representation;
use crate::src::copies::lib::ostream::{endl, shl_string_2};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_builder::GetDeoptFrameForEagerDeopt;
use crate::src::maglev::maglev_graph_labeller::PrintNodeLabel;
use crate::src::maglev::maglev_graph_processor::{BlockProcessResult, ProcessResult, ProcessingState};
use crate::src::maglev::maglev_interpreter_frame_state::{
    LoopMergePointInterpreterFrameState, MergePointInterpreterFrameState,
};
use crate::src::maglev::maglev_ir::{
    Allocate, AssumeType, BranchIfFloat64ToBooleanTrue, BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32ToBooleanTrue,
    BranchIfToBooleanTrue, ChangeFloat64ToHoleyFloat64, ChangeInt32ToFloat64, ChangeInt32ToHoleyFloat64,
    ChangeUint32ToFloat64, ChangeUint32ToHoleyFloat64, CheckHoleyFloat64NotHoleOrUndefined, CheckNumber, CheckSmi,
    CheckType, CheckedFloat64ToInt32, CheckedNumberOrOddballToFloat64, CheckedNumberOrOddballToHoleyFloat64,
    CheckedNumberOrOddballToUint8Clamped, CheckedNumberToFloat64, CheckedNumberToInt32, CheckedSmiUntag,
    CheckpointedJump, Dead, DeoptFrame, DeoptInfo, FixedInputNodeTMixin, Float64ToBoolean, Float64ToTagged,
    HeapConstant, HoleyFloat64ToTagged, INPUT_COUNT_1, Int32ToBoolean, Int32ToNumber, JumpLoop, KInputRepresentations,
    NodeBase, NumberConversionMode, NumberToString, OpProperties, Opcode, Phi, RootConstant, SetCheckType_2,
    SmiConstant, ToBoolean, ToBooleanLogicalNot, TruncateCheckedNumberOrOddballToInt32, TruncateFloat64ToInt32,
    TruncateHoleyFloat64ToInt32, TruncateUint32ToInt32, TruncateUnsafeNumberOrOddballToInt32, UnconditionalControlNode,
    UnsafeHoleyFloat64ToFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64,
    UnsafeSmiTagInt32, UnsafeSmiUntag, UseRepresentation, ValueNode, ValueRepresentation, is_truncating_to_int32,
    opcode_to_string,
};
use crate::src::maglev::maglev_kna_processor::{
    PostProcessBasicBlock, PreProcessBasicBlock, PreProcessGraph, Process, Process_3,
};
use crate::src::maglev::maglev_node_type::{
    NodeType, NodeTypeIsVariant, node_type, node_type_can_be, node_type_is, node_type_is_smi,
};
use crate::src::maglev::maglev_reducer::{
    AddNewNodeNoInputConversion_3, BasicBlockPosition, MaglevReducerMaglevPhiRepresentationSelector,
};
use crate::src::numbers::conversions::double_to_int32;
use crate::src::roots::roots::RootIndex;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMapValueNodePtrSnapshotTableKey, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicyBase, FlatHashMapPolicySnapshotTableSnapshotU32, FlatHashMapSnapshotTableSnapshotU32,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    MapSlotTypeSnapshotTableSnapshotU32, MapSlotTypeValueNode,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    RawHashMapFlatHashMapPolicy, RawHashMapPhiValueNode,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetPhiPtrPairZoneAllocatorValueNode, raw_hash_set,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPhiRepresentationSelector {
    pub graph: *mut Graph,
    pub reducer: MaglevReducerMaglevPhiRepresentationSelector,
    /// {phi_taggings} is a SnapshotTable containing mappings from untagged Phis
    /// to Tagged alternatives for those phis.
    pub phi_taggings: SnapshotTable<*mut ValueNode>,
    /// {predecessors} is used during merging, but we use an instance variable for
    /// it, in order to save memory and not reallocate it for each merge.
    pub predecessors: ZoneVector<SnapshotTableSnapshot<*mut ValueNode>>,
    pub snapshots: FlatHashMapSnapshotTableSnapshotU32,
    pub enable_truncated_int32_phis: bool,
    pub phi_keys: ZoneAbslFlatHashMapValueNodePtrSnapshotTableKey,
    pub eager_deopt_frame: *mut DeoptFrame,
}

impl MaglevPhiRepresentationSelector {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ZoneAbslFlatHashMapValueNodePtrSnapshotTableKey::destroy(&raw mut (*this).phi_keys);
        FlatHashMapSnapshotTableSnapshotU32::destroy::<16>(&raw mut (*this).snapshots);
        <SnapshotTable<*mut ValueNode>>::destroy::<32, 32>(&raw mut (*this).phi_taggings);
        MaglevReducerMaglevPhiRepresentationSelector::destroy(&raw mut (*this).reducer);
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ProcessPhiResult {
    None,
    RetryOnChange,
    Changed,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UntaggingKind {
    None,
    /// SmiConstants can trivially be turned into Int32Constant or
    /// Float64Constant.
    SmiConstant,
    /// HeapNumberConstants can be turned into Float64Constant and sometimes
    /// Int32Constants as well.
    HeapNumberConstant,
    /// The 'undefined' constant can be turned into the undefined NaN pattern
    /// when untagging to holey_float64.
    UndefinedConstant,
    /// Untagged inputs can be retrieved by taking the input of a conversion
    /// nodes.
    Conversion,
    /// Already untagged phis are by definition untagged.
    UntaggedPhi,
    /// Nodes with static untaggable type (like kSmi or kNumber) can be untagged
    /// by inserting unchecked conversion nodes in the corresponding
    /// predecessors.
    KnownSmi,
    KnownNumber,
    /// A backedge that is equal to the Phi itself. Something like
    /// `n10 = Phi(n3, n10)`.
    SelfBackedge,
    /// Note that the following cases can currently lead to deopt loops (but we
    /// accept that since in general they do improve performance).
    ///
    /// We allow speculative untagging of backedge phis in loops with a peeled
    /// iteration (if the forward edge (which is actually the peeled backedge) is
    /// itself untaggable: we take this as a strong signal that the backedge can
    /// be untagged without deopting).
    SpeculativePhiBackedge,
    /// Speculatively untagging loop phi input (in predecessor) without any
    /// specific knowledge that this makes sense (except for the fact that the
    /// other inputs should look untaggable and the use hints should also look
    /// compatible with untagging).
    SpeculativeAny,
    /// InitialValues in OSR graphs can be speculatively untagged, in which case
    /// the untagging goes into the prologue.
    SpeculativeOSRValue,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RetaggingKind {
    /// Input guaranteed to be in Smi range, so we'll use an Unsafe
    /// conversion.
    Smi,
    HeapNumber,
    AnyNumber,
}

impl MaglevPhiRepresentationSelector {
    #[inline]
    pub unsafe fn pre_process_graph(this: *mut Self, graph: *mut Graph) {
        if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl::<StdoutStream, 34>(t.live(), rt::literal(b"\nMaglevPhiRepresentationSelector\n\0"));
            }
        }
        (*this).graph = graph;
    }

    #[inline]
    pub unsafe fn post_process_graph(this: *mut Self, graph: *mut Graph) {
        if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl::<StdoutStream, 2>(t.live(), rt::literal(b"\n\0"));
            }
        }
    }

    /// The visitor method is a no-op since phis are processed in
    /// PreProcessBasicBlock.
    #[inline]
    pub unsafe fn process(this: *mut Self, node: *mut Phi, p2: *const ProcessingState) -> ProcessResult {
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_jump_loop(this: *mut Self, node: *mut JumpLoop, p2: *const ProcessingState) -> ProcessResult {
        (*this).eager_deopt_frame = DeoptInfo::top_frame(NodeBase::eager_deopt_info(
            &raw mut (*node).base.base.base.base.base.base,
        ) as *mut DeoptInfo);
        Self::fix_loop_phis_backedge(this, UnconditionalControlNode::target(&raw const (*node).base.base.base.base));
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_dead(this: *mut Self, node: *mut Dead, p2: *const ProcessingState) -> ProcessResult {
        ProcessResult::Remove
    }

    #[inline]
    pub unsafe fn process_node<NodeT: Copy, const N: usize, T: Copy, const M: usize>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::update_node_inputs_2::<NodeT, N, T, M>(this, node, state)
    }

    #[inline]
    pub unsafe fn process_node_2<NodeT: Copy, T: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        Self: UpdateNodePhiInput<NodeT>,
    {
        Self::update_node_inputs_3::<NodeT, T>(this, node, state)
    }

    #[inline]
    pub unsafe fn process_node_3<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::update_node_inputs_4::<NodeT>(this, node, state)
    }

    #[inline]
    pub unsafe fn process_node_4<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::update_node_inputs::<NodeT>(this, node, state)
    }

    /// Since this pass changes the representation of Phis, it makes some untagging
    /// operations outdated: if we've decided that a Phi should have Int32
    /// representation, then we don't need to do a CheckedSmiUntag before using
    /// it. UpdateNodeInputs(n) removes such untagging from {n}'s input (and insert
    /// new conversions if needed, from Int32 to Float64 for instance).
    #[inline]
    pub unsafe fn update_node_inputs<UntaggingNodeT: Copy>(
        this: *mut Self,
        node: *mut UntaggingNodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if NodeBase::is::<{ NodeBase::OPCODE_OF_PHI as u16 }>(
            &raw const (*NodeBase::input(node as *mut NodeBase, 0).node()).base.base,
        ) && !matches!(
            ValueNode::value_representation(NodeBase::input(node as *mut NodeBase, 0).node()),
            ValueRepresentation::Tagged
        ) {
            // This untagging conversion is outdated, since its input has been
            // untagged. Depending on the conversion, it might need to be replaced
            // by another untagged->untagged conversion, or it might need to be
            // removed altogether (or rather, replaced by an identity node).
            return Self::update_untagging_of_phi(
                this,
                NodeBase::cast::<Phi>(&raw mut (*NodeBase::input(node as *mut NodeBase, 0).node()).base.base),
                NodeBase::cast::<ValueNode>(node as *mut NodeBase),
                state,
            );
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn update_node_inputs_2<NodeT: Copy, const N: usize, T: Copy, const M: usize>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::update_non_untagging_node_inputs::<NodeT, N, T, M>(this, node, state)
    }

    #[inline]
    pub unsafe fn update_node_inputs_3<NodeT: Copy, T: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        Self: UpdateNodePhiInput<NodeT>,
    {
        Self::update_non_untagging_node_inputs_2::<NodeT, T>(this, node, state)
    }

    #[inline]
    pub unsafe fn update_node_inputs_4<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::update_non_untagging_node_inputs_3::<NodeT>(this, node, state)
    }

    #[inline]
    pub unsafe fn update_non_untagging_node_inputs<NodeT: Copy, const N: usize, T: Copy, const M: usize>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // It would be bad to re-tag the input of an untagging node, so this
        // function should never be called on untagging nodes.
        let mut i: i32 = 0;
        while i < FixedInputNodeTMixin::<N, T, NodeT>::input_count::<M>(
            node as *const FixedInputNodeTMixin<N, T, NodeT>,
        ) as i32
        {
            let input = NodeBase::input(node as *mut NodeBase, i).node();
            if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(&raw const (*input).base.base) {
                // Bypassing the identity
                NodeBase::change_input(
                    node as *mut NodeBase,
                    i,
                    NodeBase::input(&raw mut (*input).base.base, 0).node(),
                );
            } else {
                let phi = NodeBase::try_cast::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>(&raw mut (*input).base.base);
                if !phi.is_null() {
                    // If the input is a Phi and it was used without any untagging, then
                    // we need to retag it (with some additional checks/changes for some
                    // nodes, cf the overload of UpdateNodePhiInput).
                    let result = Self::update_node_phi_input_node_base(this, node as *mut NodeBase, phi, i, state);
                    if !matches!(result, ProcessResult::Continue) {
                        return result;
                    }
                }
            }
            i += 1;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn update_non_untagging_node_inputs_2<NodeT: Copy, T: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult
    where
        Self: UpdateNodePhiInput<NodeT>,
    {
        // It would be bad to re-tag the input of an untagging node, so this
        // function should never be called on untagging nodes.
        let mut i: i32 = 0;
        while i < FixedInputNodeTMixin::<1, T, NodeT>::input_count::<{ INPUT_COUNT_1 }>(
            node as *const FixedInputNodeTMixin<1, T, NodeT>,
        ) as i32
        {
            let input = NodeBase::input(node as *mut NodeBase, i).node();
            if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(&raw const (*input).base.base) {
                // Bypassing the identity
                NodeBase::change_input(
                    node as *mut NodeBase,
                    i,
                    NodeBase::input(&raw mut (*input).base.base, 0).node(),
                );
            } else {
                let phi = NodeBase::try_cast::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>(&raw mut (*input).base.base);
                if !phi.is_null() {
                    // If the input is a Phi and it was used without any untagging, then
                    // we need to retag it (with some additional checks/changes for some
                    // nodes, cf the overload of UpdateNodePhiInput).
                    let result = <Self as UpdateNodePhiInput<NodeT>>::update_node_phi_input(this, node, phi, i, state);
                    if !matches!(result, ProcessResult::Continue) {
                        return result;
                    }
                }
            }
            i += 1;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn update_non_untagging_node_inputs_3<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // It would be bad to re-tag the input of an untagging node, so this
        // function should never be called on untagging nodes.
        let mut i: i32 = 0;
        while i < NodeBase::input_count(node as *const NodeBase) {
            let input = NodeBase::input(node as *mut NodeBase, i).node();
            if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(&raw const (*input).base.base) {
                // Bypassing the identity
                NodeBase::change_input(
                    node as *mut NodeBase,
                    i,
                    NodeBase::input(&raw mut (*input).base.base, 0).node(),
                );
            } else {
                let phi = NodeBase::try_cast::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>(&raw mut (*input).base.base);
                if !phi.is_null() {
                    // If the input is a Phi and it was used without any untagging, then
                    // we need to retag it (with some additional checks/changes for some
                    // nodes, cf the overload of UpdateNodePhiInput).
                    let result = Self::update_node_phi_input_node_base(this, node as *mut NodeBase, phi, i, state);
                    if !matches!(result, ProcessResult::Continue) {
                        return result;
                    }
                }
            }
            i += 1;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn add_new_node_no_input_conversion_at_block_end<NodeT: Copy>(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut NodeT
    where
        NodeBase: Allocate<NodeT>,
        NodeT: KInputRepresentations,
    {
        Self::add_new_node_no_input_conversion::<NodeT>(this, block, BasicBlockPosition::end(), inputs)
    }

    #[inline]
    pub unsafe fn add_new_node_no_input_conversion_at_block_end_node_type<NodeT: Copy>(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut NodeType,
    ) -> *mut NodeT
    where
        MaglevReducerMaglevPhiRepresentationSelector: AddNewNodeNoInputConversion_3<NodeType, NodeT, NodeType>,
    {
        Self::add_new_node_no_input_conversion_2::<NodeType, NodeT>(
            this,
            block,
            BasicBlockPosition::end(),
            inputs,
            args,
        )
    }

    #[inline]
    pub unsafe fn add_new_node_no_input_conversion_at_block_end_basic_block<NodeT: Copy>(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut NodeT
    where
        NodeBase: Allocate<NodeT>,
        NodeT: KInputRepresentations,
    {
        Self::add_new_node_no_input_conversion_basic_block::<NodeT>(this, block, BasicBlockPosition::end(), inputs)
    }

    #[inline]
    pub unsafe fn add_new_node_no_input_conversion_at_block_end_basic_block_2<NodeT: Copy>(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut NodeT
    where
        NodeBase: Allocate<NodeT>,
        NodeT: KInputRepresentations,
    {
        Self::add_new_node_no_input_conversion_basic_block_2::<NodeT>(this, block, BasicBlockPosition::end(), inputs)
    }

    pub unsafe fn get_replacement_for_phi_input_conversion<const N: u16, NodeT: Copy>(
        this: *mut Self,
        input: *mut ValueNode,
        phi: *mut Phi,
        input_index: u32,
    ) -> *mut ValueNode
    where
        NodeBase: Allocate<NodeT>,
        NodeT: KInputRepresentations,
    {
        trace_untagging!(
            this,
            rt::literal(b"    @ Input \0"),
            input_index,
            rt::literal(b" (\0"),
            &PrintNodeLabel::new(&raw const (*input).base.base),
            rt::literal(b")\0"),
            rt::literal(b": Replacing old conversion with a \0"),
            opcode_to_string(Opcode::opcode(N))
        );
        Self::add_new_node_no_input_conversion_at_block_end::<NodeT>(
            this,
            Phi::predecessor_at(phi, input_index as i32),
            initializer_list::<*mut ValueNode> {
                __begin: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size: 1,
            },
        ) as *mut ValueNode
    }

    pub unsafe fn get_replacement_for_phi_input_conversion_2<const N: u16, NodeT: Copy>(
        this: *mut Self,
        input: *mut ValueNode,
        phi: *mut Phi,
        input_index: u32,
    ) -> *mut ValueNode
    where
        NodeBase: Allocate<NodeT>,
        NodeT: KInputRepresentations,
    {
        trace_untagging!(
            this,
            rt::literal(b"    @ Input \0"),
            input_index,
            rt::literal(b" (\0"),
            &PrintNodeLabel::new(&raw const (*input).base.base),
            rt::literal(b")\0"),
            rt::literal(b": Replacing old conversion with a \0"),
            opcode_to_string(Opcode::opcode(N))
        );
        Self::add_new_node_no_input_conversion_at_block_end_basic_block_2::<NodeT>(
            this,
            Phi::predecessor_at(phi, input_index as i32),
            initializer_list::<*mut ValueNode> {
                __begin: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size: 1,
            },
        ) as *mut ValueNode
    }

    /// When a BranchIfToBooleanTrue has an untagged Int32/Float64 Phi as input, we
    /// convert it to a BranchIfInt32ToBooleanTrue/BranchIfFloat6ToBooleanTrue to
    /// avoid retagging the Phi.
    pub unsafe fn update_node_phi_input_for_to_boolean<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        phi: *mut Phi,
        input_index: i32,
        flip: bool,
    ) -> ProcessResult
    where
        NodeT: SetCheckType_2,
    {
        match ValueNode::value_representation(phi as *const ValueNode) {
            ValueRepresentation::Int32 => {
                Int32ToBoolean::set_flip(
                    NodeBase::overwrite_with::<Int32ToBoolean, { NodeBase::OPCODE_OF_INT32_TO_BOOLEAN as u16 }>(
                        node as *mut NodeBase,
                    ),
                    flip,
                );
                ProcessResult::Continue
            }
            ValueRepresentation::Float64 => {
                Float64ToBoolean::set_flip(
                    NodeBase::overwrite_with::<Float64ToBoolean, { NodeBase::OPCODE_OF_FLOAT64_TO_BOOLEAN as u16 }>(
                        node as *mut NodeBase,
                    ),
                    flip,
                );
                ProcessResult::Continue
            }
            ValueRepresentation::HoleyFloat64 => {
                // Note that the ToBoolean of the_hole is False, and
                // UnsafeHoleyFloat64ToFloat64(the_hole) produces NaN, whose ToBoolean is
                // also False.
                let input = Self::add_new_node_no_input_conversion::<UnsafeHoleyFloat64ToFloat64>(
                    this,
                    MaglevReducerMaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer),
                    BasicBlockPosition::start(),
                    initializer_list::<*mut ValueNode> {
                        __begin: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size: 1,
                    },
                ) as *mut ValueNode;
                Float64ToBoolean::set_flip(
                    NodeBase::overwrite_with::<Float64ToBoolean, { NodeBase::OPCODE_OF_FLOAT64_TO_BOOLEAN as u16 }>(
                        node as *mut NodeBase,
                    ),
                    flip,
                );
                NodeBase::change_input(node as *mut NodeBase, 0, input);
                ProcessResult::Continue
            }
            ValueRepresentation::Tagged => {
                // The current phi isn't tagged, but it's possible for one of its input to
                // have been untagged and retagged to Smi instead of HeapObject. We thus
                // conservatively always set the CheckType of
                // ToBoolean/ToBooleanLogicalNot to CheckHeapObject here.
                <NodeT as SetCheckType_2>::set_check_type(node, CheckType::CheckHeapObject);
                ProcessResult::Continue
            }
            ValueRepresentation::Uint32
            | ValueRepresentation::IntPtr
            | ValueRepresentation::RawPtr
            | ValueRepresentation::None => unreachable!(),
        }
    }

    pub unsafe fn add_new_node_no_input_conversion<NodeT: Copy>(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut NodeT
    where
        NodeBase: Allocate<NodeT>,
        NodeT: KInputRepresentations,
    {
        MaglevReducerMaglevPhiRepresentationSelector::set_new_node_position(&raw mut (*this).reducer, pos);
        let new_node: *mut NodeT =
            if block == MaglevReducerMaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer) {
                MaglevReducerMaglevPhiRepresentationSelector::add_new_node_no_input_conversion_4::<NodeT>(
                    &raw mut (*this).reducer,
                    inputs,
                )
            } else {
                MaglevReducerMaglevPhiRepresentationSelector::add_unbuffered_new_node_no_input_conversion::<NodeT>(
                    &raw mut (*this).reducer,
                    block,
                    inputs,
                )
            };
        new_node
    }

    pub unsafe fn add_new_node_no_input_conversion_basic_block<NodeT: Copy>(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut NodeT
    where
        NodeBase: Allocate<NodeT>,
        NodeT: KInputRepresentations,
    {
        MaglevReducerMaglevPhiRepresentationSelector::set_new_node_position(&raw mut (*this).reducer, pos);
        let new_node: *mut NodeT =
            if block == MaglevReducerMaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer) {
                MaglevReducerMaglevPhiRepresentationSelector::add_new_node_no_input_conversion_8::<NodeT>(
                    &raw mut (*this).reducer,
                    inputs,
                )
            } else {
                MaglevReducerMaglevPhiRepresentationSelector::add_unbuffered_new_node_no_input_conversion_basic_block::<
                    NodeT,
                >(&raw mut (*this).reducer, block, inputs)
            };
        new_node
    }

    pub unsafe fn add_new_node_no_input_conversion_2<Args0: Copy, NodeT: Copy>(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut Args0,
    ) -> *mut NodeT
    where
        MaglevReducerMaglevPhiRepresentationSelector: AddNewNodeNoInputConversion_3<Args0, NodeT, Args0>,
    {
        MaglevReducerMaglevPhiRepresentationSelector::set_new_node_position(&raw mut (*this).reducer, pos);
        let new_node: *mut NodeT = if block
            == MaglevReducerMaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer)
        {
            <MaglevReducerMaglevPhiRepresentationSelector as AddNewNodeNoInputConversion_3<Args0, NodeT, Args0>>::add_new_node_no_input_conversion(&raw mut (*this).reducer, inputs, args)
        } else {
            MaglevReducerMaglevPhiRepresentationSelector::add_unbuffered_new_node_no_input_conversion_2::<Args0, NodeT>(
                &raw mut (*this).reducer,
                block,
                inputs,
                args,
            )
        };
        new_node
    }

    pub unsafe fn add_new_node_no_input_conversion_basic_block_2<NodeT: Copy>(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut NodeT
    where
        NodeBase: Allocate<NodeT>,
        NodeT: KInputRepresentations,
    {
        MaglevReducerMaglevPhiRepresentationSelector::set_new_node_position(&raw mut (*this).reducer, pos);
        let new_node: *mut NodeT = if block
            == MaglevReducerMaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer)
        {
            MaglevReducerMaglevPhiRepresentationSelector::add_new_node_no_input_conversion_5::<NodeT>(
                &raw mut (*this).reducer,
                inputs,
            )
        } else {
            MaglevReducerMaglevPhiRepresentationSelector::add_unbuffered_new_node_no_input_conversion_basic_block_2::<
                NodeT,
            >(&raw mut (*this).reducer, block, inputs)
        };
        new_node
    }

    #[inline]
    pub unsafe fn process_node_assume_type(
        this: *mut Self,
        node: *mut AssumeType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::update_node_inputs_assume_type(this, node, state)
    }

    #[inline]
    pub unsafe fn get_deopt_frame_for_eager_deopt(this: *mut Self) -> *mut DeoptFrame { (*this).eager_deopt_frame }

    #[inline]
    pub unsafe fn update_node_inputs_assume_type(
        this: *mut Self,
        node: *mut AssumeType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::update_non_untagging_node_inputs_assume_type(this, node, state)
    }

    #[inline]
    pub unsafe fn update_non_untagging_node_inputs_assume_type(
        this: *mut Self,
        node: *mut AssumeType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // It would be bad to re-tag the input of an untagging node, so this
        // function should never be called on untagging nodes.
        let mut i: i32 = 0;
        while i < NodeBase::input_count(node as *const NodeBase) {
            let input = NodeBase::input(node as *mut NodeBase, i).node();
            if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(&raw const (*input).base.base) {
                // Bypassing the identity
                NodeBase::change_input(
                    node as *mut NodeBase,
                    i,
                    NodeBase::input(&raw mut (*input).base.base, 0).node(),
                );
            } else {
                let phi = NodeBase::try_cast::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>(&raw mut (*input).base.base);
                if !phi.is_null() {
                    // If the input is a Phi and it was used without any untagging, then
                    // we need to retag it (with some additional checks/changes for some
                    // nodes, cf the overload of UpdateNodePhiInput).
                    let result = Self::update_node_phi_input_assume_type(this, node, phi, i, state);
                    if !matches!(result, ProcessResult::Continue) {
                        return result;
                    }
                }
            }
            i += 1;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn add_new_node_no_input_conversion_at_block_end_change_int32_to_float64(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut ChangeInt32ToFloat64 {
        Self::add_new_node_no_input_conversion_change_int32_to_float64(this, block, BasicBlockPosition::end(), inputs)
    }

    #[inline]
    pub unsafe fn add_new_node_no_input_conversion_at_block_end_checked_float64_to_int32(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut CheckedFloat64ToInt32 {
        Self::add_new_node_no_input_conversion_checked_float64_to_int32(this, block, BasicBlockPosition::end(), inputs)
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { Graph::zone((*this).graph) }

    #[inline]
    pub unsafe fn has_key(this: *const Self, phi: *mut Phi) -> bool {
        RawHashSetPhiPtrPairZoneAllocatorValueNode::contains::<*mut Phi, MapSlotTypeValueNode, FlatHashMapPolicyBase>(
            &raw const (*this).phi_keys.base.base.base,
            &raw const phi,
        )
    }

    #[inline]
    pub unsafe fn get_key(this: *const Self, phi: *mut Phi) -> SnapshotTableKey<*mut ValueNode, NoKeyData> {
        *RawHashMapPhiValueNode::at_phi(&raw const (*this).phi_keys.base.base, &raw const phi)
    }

    #[inline]
    pub unsafe fn set_key(this: *mut Self, mut phi: *mut Phi, key: SnapshotTableKey<*mut ValueNode, NoKeyData>) {
        *RawHashMapPhiValueNode::index_ptr_ref(&raw mut (*this).phi_keys.base.base, &raw mut phi) = key;
    }
}

impl rt::Destroy for MaglevPhiRepresentationSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevPhiRepresentationSelector) { MaglevPhiRepresentationSelector::destroy(this) }
}

impl PreProcessGraph for MaglevPhiRepresentationSelector {
    #[inline(always)]
    unsafe fn pre_process_graph(this: *mut Self, graph: *mut Graph) {
        MaglevPhiRepresentationSelector::pre_process_graph(this, graph)
    }
}

impl Process<Phi> for MaglevPhiRepresentationSelector {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Phi, p2: *const ProcessingState) -> ProcessResult {
        MaglevPhiRepresentationSelector::process(this, node, p2)
    }
}

impl Process<JumpLoop> for MaglevPhiRepresentationSelector {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut JumpLoop, p2: *const ProcessingState) -> ProcessResult {
        MaglevPhiRepresentationSelector::process_jump_loop(this, node, p2)
    }
}

impl Process<Dead> for MaglevPhiRepresentationSelector {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut Dead, p2: *const ProcessingState) -> ProcessResult {
        MaglevPhiRepresentationSelector::process_dead(this, node, p2)
    }
}

impl<NodeT: Copy, const N: usize, T: Copy, const M: usize> Process_3<NodeT, N, T, M>
    for MaglevPhiRepresentationSelector
{
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeT, state: *const ProcessingState) -> ProcessResult {
        MaglevPhiRepresentationSelector::process_node::<NodeT, N, T, M>(this, node, state)
    }
}

impl GetDeoptFrameForEagerDeopt for MaglevPhiRepresentationSelector {
    #[inline(always)]
    unsafe fn get_deopt_frame_for_eager_deopt(this: *mut Self) -> *mut DeoptFrame {
        MaglevPhiRepresentationSelector::get_deopt_frame_for_eager_deopt(this)
    }
}

macro_rules! trace_untagging {
    ($this:expr, $a:expr, $a_2:expr, $a_3:expr, $a_4:expr, $a_5:expr, $a_6:expr, $a_7:expr) => {
        if (*crate::src::flags::flags::V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool()
            && crate::src::maglev::maglev_graph::Graph::is_tracing_enabled((*$this).graph)
        {
            {
                rt::temp!(t, crate::src::utils::ostreams::StdoutStream);
                crate::src::utils::ostreams::StdoutStream::construct(t.p());
                crate::lib::ostream::basic_ostream::shl(
                    crate::lib::ostream::shl_2::<
                        crate::src::utils::ostreams::StdoutStream,
                        *const i8,
                        crate::lib::string::CharTraitsI8,
                    >(
                        crate::lib::ostream::shl::<crate::src::utils::ostreams::StdoutStream, 35>(
                            crate::lib::ostream::shl::<crate::src::utils::ostreams::StdoutStream, 2>(
                                crate::lib::ostream::shl_4::<
                                    crate::src::utils::ostreams::StdoutStream,
                                    *const crate::src::maglev::maglev_graph_labeller::PrintNodeLabel,
                                >(
                                    crate::lib::ostream::shl::<crate::src::utils::ostreams::StdoutStream, 3>(
                                        crate::lib::ostream::shl_3::<crate::src::utils::ostreams::StdoutStream, u32>(
                                            crate::lib::ostream::shl::<crate::src::utils::ostreams::StdoutStream, 13>(
                                                t.live(),
                                                $a,
                                            ),
                                            $a_2,
                                        ),
                                        $a_3,
                                    ),
                                    $a_4,
                                ),
                                $a_5,
                            ),
                            $a_6,
                        ),
                        $a_7,
                    ) as *mut crate::lib::ostream::basic_ostream,
                    Some(crate::src::copies::lib::ostream::endl),
                );
            }
        }
    };
}
pub(crate) use trace_untagging;

pub unsafe fn print_untagging_kind(os: *mut basic_ostream, kind: UntaggingKind) -> *mut basic_ostream {
    match kind {
        UntaggingKind::None => print_str(os, c"None".as_ptr()),
        UntaggingKind::SmiConstant => print_str(os, c"SmiConstant".as_ptr()),
        UntaggingKind::HeapNumberConstant => print_str(os, c"HeapNumberConstant".as_ptr()),
        UntaggingKind::UndefinedConstant => print_str(os, c"UndefinedConstant".as_ptr()),
        UntaggingKind::Conversion => print_str(os, c"Conversion".as_ptr()),
        UntaggingKind::UntaggedPhi => print_str(os, c"UntaggedPhi".as_ptr()),
        UntaggingKind::KnownSmi => print_str(os, c"KnownSmi".as_ptr()),
        UntaggingKind::KnownNumber => print_str(os, c"KnownNumber".as_ptr()),
        UntaggingKind::SelfBackedge => print_str(os, c"SelfBackedge".as_ptr()),
        UntaggingKind::SpeculativePhiBackedge => print_str(os, c"SpeculativePhiBackedge".as_ptr()),
        UntaggingKind::SpeculativeAny => print_str(os, c"SpeculativeAny".as_ptr()),
        UntaggingKind::SpeculativeOSRValue => print_str(os, c"SpeculativeOSRValue".as_ptr()),
    }
}

impl PrintOpcode<UntaggingKind> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, kind: UntaggingKind) -> Self { print_untagging_kind(os, kind) }
}

impl MaglevPhiRepresentationSelector {
    pub unsafe fn construct(this: *mut Self, graph: *mut Graph) {
        (*this).graph = graph;
        MaglevReducerMaglevPhiRepresentationSelector::construct(
            &raw mut (*this).reducer,
            this,
            graph,
            std::ptr::null_mut::<MaglevCompilationUnit>(),
        );
        <SnapshotTable<*mut ValueNode>>::construct(&raw mut (*this).phi_taggings, Self::zone(this));
        (*this).predecessors = ZoneVector::<SnapshotTableSnapshot<*mut ValueNode>>::new(Self::zone(this));
        (*this).snapshots = FlatHashMapSnapshotTableSnapshotU32::new();
        (*this).enable_truncated_int32_phis =
            (*MaglevCompilationInfo::flags(Graph::compilation_info(graph))).enable_truncated_int32_phis;
        ZoneAbslFlatHashMapValueNodePtrSnapshotTableKey::construct(&raw mut (*this).phi_keys, Self::zone(this), 0);
        (*this).eager_deopt_frame = std::ptr::null_mut::<DeoptFrame>();
    }

    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        let old_block = MaglevReducerMaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer);
        MaglevReducerMaglevPhiRepresentationSelector::set_current_block(&raw mut (*this).reducer, block);
        Self::prepare_phi_taggings(this, old_block, block);
        if BasicBlock::has_phi(block) {
            let phis = BasicBlock::phis(block);
            let mut first_retry = <ThreadedListBase<Phi>>::begin(phis);
            let mut end_retry = first_retry;
            let mut any_change = false;
            let mut it = <ThreadedListBase<Phi>>::begin(phis);
            while !{
                let a = <ThreadedListBase<Phi>>::end(phis);
                it.eq(a)
            } {
                let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut it);
                match Self::process_phi(this, phi) {
                    ProcessPhiResult::None => {}
                    ProcessPhiResult::Changed => {
                        any_change = true;
                    }
                    ProcessPhiResult::RetryOnChange => {
                        if end_retry.eq(first_retry) {
                            first_retry = it;
                        }
                        end_retry = it;
                        <ThreadedListBaseIterator<Phi>>::inc(&raw mut end_retry);
                    }
                }
                <ThreadedListBaseIterator<Phi>>::inc(&raw mut it);
            }
            // Give it one more shot in case an earlier phi has a later one as input.
            if any_change {
                let mut it = first_retry;
                while !it.eq(end_retry) {
                    Self::process_phi(this, *<ThreadedListBaseIterator<Phi>>::deref(&raw mut it));
                    <ThreadedListBaseIterator<Phi>>::inc(&raw mut it);
                }
            }
        }
        // This forces the newly added nodes to be revisited.
        MaglevReducerMaglevPhiRepresentationSelector::flush_nodes_to_block(&raw mut (*this).reducer);
        BlockProcessResult::Continue
    }
}

impl PreProcessBasicBlock for MaglevPhiRepresentationSelector {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaglevPhiRepresentationSelector::pre_process_basic_block(this, block)
    }
}

impl MaglevPhiRepresentationSelector {
    pub unsafe fn can_hoist_untagging_to(this: *mut Self, block: *mut BasicBlock) -> bool {
        if {
            rt::temp!(t, SmallVector<*mut BasicBlock, 2>);
            BasicBlock::successors(t.p(), block);
            <SmallVector<*mut BasicBlock, 2>>::size(t.live()) != 1
        } {
            return false;
        }
        let next: *mut BasicBlock = {
            rt::temp!(t, SmallVector<*mut BasicBlock, 2>);
            BasicBlock::successors(t.p(), block);
            *<SmallVector<*mut BasicBlock, 2>>::index(t.live(), 0)
        };
        // A stateless successor is a peeled loop-header clone, never an edge-split.
        // To be able to hoist above resumable loops we would have to be able to
        // convert during resumption.
        !BasicBlock::has_state(next) || !MergePointInterpreterFrameState::is_resumable_loop(BasicBlock::state(next))
    }

    pub unsafe fn process_phi(this: *mut Self, node: *mut Phi) -> ProcessPhiResult {
        if !ValueNode::is_tagged(node as *const ValueNode) {
            return ProcessPhiResult::None;
        }
        if Phi::is_exception_phi(node) {
            // Exception phis have no inputs (or, at least, none accessible through
            // `node->input(...)`), so we don't know if the inputs could be untagged or
            // not, so we just keep those Phis tagged.
            return ProcessPhiResult::None;
        }
        if NodeBase::input_count(&raw const (*node).base.base) == 1 {
            // Later passes unwrap single-input Phis to their input, so uses/deopt
            // frames may already bypass this Phi while earlier uses still point to it.
            // Keep it tagged so its representation cannot diverge from its input's.
            Self::ensure_phi_inputs_tagged(this, node);
            return ProcessPhiResult::None;
        }
        if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl_4::<StdoutStream, *const PrintNodeLabel>(
                        shl::<StdoutStream, 28>(t.live(), rt::literal(b"Considering for untagging: \0")),
                        &PrintNodeLabel::new(&raw const (*node).base.base),
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
        // {input_mask} represents the ValueRepresentation that {node} could have,
        // based on the ValueRepresentation of its inputs.
        let mut input_reprs = EnumSet::<ValueRepresentation, i8>::new_2();
        rt::object!(SmallVector<UntaggingKind, 8>, untagging_kinds = <SmallVector<UntaggingKind, 8>>::construct_3());
        <SmallVector<UntaggingKind, 8>>::resize_with_initial_value_8(
            untagging_kinds,
            NodeBase::input_count(&raw const (*node).base.base) as usize,
            &UntaggingKind::None,
        );
        let mut has_tagged_phi_input = false;
        let mut has_float64_constant_input = false;
        let mut i: i32 = 0;
        'outer: while i < NodeBase::input_count(&raw const (*node).base.base) {
            'next: {
                let input = NodeBase::input(&raw mut (*node).base.base, i).node();
                if NodeBase::is::<{ NodeBase::OPCODE_OF_SMI_CONSTANT as u16 }>(&raw const (*input).base.base) {
                    // Could be any representation. We treat such inputs as Int32, since we
                    // later allow ourselves to promote Int32 to Float64 if needed (but we
                    // never downgrade Float64 to Int32, as it could cause deopt loops).
                    EnumSet::<ValueRepresentation, i8>::add_value_representation(
                        &raw mut input_reprs,
                        ValueRepresentation::Int32,
                    );
                    *<SmallVector<UntaggingKind, 8>>::index(untagging_kinds, i as usize) = UntaggingKind::SmiConstant;
                } else if NodeBase::is::<{ NodeBase::OPCODE_OF_FLOAT64_CONSTANT as u16 }>(&raw const (*input).base.base)
                {
                    // TODO(victorgomes): maybe we should check if the float64 constant is
                    // actually an integer and treat it as such.
                    has_float64_constant_input = true;
                    EnumSet::<ValueRepresentation, i8>::add_value_representation(
                        &raw mut input_reprs,
                        ValueRepresentation::Float64,
                    );
                    *<SmallVector<UntaggingKind, 8>>::index(untagging_kinds, i as usize) = UntaggingKind::KnownNumber;
                } else {
                    let constant = NodeBase::try_cast::<HeapConstant, { NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>(
                        &raw mut (*input).base.base,
                    );
                    if !constant.is_null() {
                        if ObjectRef::is_heap_number(&HeapConstant::object(constant).base) {
                            has_float64_constant_input = true;
                            EnumSet::<ValueRepresentation, i8>::add_value_representation(
                                &raw mut input_reprs,
                                ValueRepresentation::Float64,
                            );
                            *<SmallVector<UntaggingKind, 8>>::index(untagging_kinds, i as usize) =
                                UntaggingKind::HeapNumberConstant;
                        } else if ObjectRef::is_undefined(&HeapConstant::object(constant).base) {
                            // 'undefined' can flow into a holey_float64 phi as the undefined NaN
                            // pattern, which retagging and deopt materialization convert back to
                            // 'undefined'.
                            EnumSet::<ValueRepresentation, i8>::add_value_representation(
                                &raw mut input_reprs,
                                ValueRepresentation::HoleyFloat64,
                            );
                            *<SmallVector<UntaggingKind, 8>>::index(untagging_kinds, i as usize) =
                                UntaggingKind::UndefinedConstant;
                        } else {
                            // Not a HeapConstant that we can untag.
                            EnumSet::<ValueRepresentation, i8>::remove_all(&raw mut input_reprs);
                            break 'outer;
                        }
                    } else if NodeBase::is::<{ NodeBase::OPCODE_OF_ROOT_CONSTANT as u16 }>(
                        &raw const (*input).base.base,
                    ) && matches!(
                        RootConstant::index(NodeBase::cast::<RootConstant>(&raw mut (*input).base.base)),
                        RootIndex::UndefinedValue
                    ) {
                        // Same as HeapConstant 'undefined' above.
                        EnumSet::<ValueRepresentation, i8>::add_value_representation(
                            &raw mut input_reprs,
                            ValueRepresentation::HoleyFloat64,
                        );
                        *<SmallVector<UntaggingKind, 8>>::index(untagging_kinds, i as usize) =
                            UntaggingKind::UndefinedConstant;
                    } else if NodeBase::is_conversion(&raw const (*input).base.base)
                        || NodeBase::is::<{ NodeBase::OPCODE_OF_RETURNED_VALUE as u16 }>(&raw const (*input).base.base)
                    {
                        // The graph builder tags all Phi inputs, so this conversion should
                        // produce a tagged value.
                        // If we want to untag {node}, then we'll drop the conversion and use its
                        // input instead.
                        let unwrapped_conv_input =
                            ValueNode::unwrap_identities(NodeBase::input(&raw mut (*input).base.base, 0).node());
                        EnumSet::<ValueRepresentation, i8>::add_value_representation(
                            &raw mut input_reprs,
                            NodeBase::properties(&raw const (*unwrapped_conv_input).base.base).value_representation(),
                        );
                        *<SmallVector<UntaggingKind, 8>>::index(untagging_kinds, i as usize) =
                            UntaggingKind::Conversion;
                    } else {
                        let input_phi =
                            NodeBase::try_cast::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>(&raw mut (*input).base.base);
                        if !input_phi.is_null() {
                            if !ValueNode::is_tagged(input_phi as *const ValueNode) {
                                // An untagged phi is an input of the current phi.
                                EnumSet::<ValueRepresentation, i8>::add_value_representation(
                                    &raw mut input_reprs,
                                    ValueNode::value_representation(input_phi as *const ValueNode),
                                );
                                *<SmallVector<UntaggingKind, 8>>::index(untagging_kinds, i as usize) =
                                    UntaggingKind::UntaggedPhi;
                                break 'next;
                            } else if Phi::is_backedge_offset(node, i) && input_phi == node {
                                // This is a backedge that is the Phi itself. We can skip it when
                                // deciding to untag or not: if we untag the Phi, the backedge will be
                                // automatically untagged as well.
                                // TODO(dmercadier): if there are only 2 inputs and the backedge
                                // points to the Phi itself, then we should just remove this Phi and
                                // replace it with an Identity to its first input.
                                *<SmallVector<UntaggingKind, 8>>::index(untagging_kinds, i as usize) =
                                    UntaggingKind::SelfBackedge;
                                break 'outer;
                            } else if Phi::is_backedge_offset(node, i)
                                && MergePointInterpreterFrameState::is_loop_with_peeled_iteration(Phi::merge_state_mut(
                                    node,
                                ))
                            {
                                // This is the backedge of a loop that has a peeled iteration. We
                                // ignore it and speculatively assume that it will be the same as
                                // the 1st input.
                                *<SmallVector<UntaggingKind, 8>>::index(untagging_kinds, i as usize) =
                                    UntaggingKind::SpeculativePhiBackedge;
                                break 'outer;
                            }
                        }
                        // If the node has a known static type, we can easily untag it (at the
                        // code of inserting an untagging node in a predecessor).
                        // TODO(dmercadier): this can lead to untagging multiple times the same
                        // node. We should figure out a way to avoid this. Either by recording
                        // untagged alternatives during graph building somewhere. Or caching the
                        // new untagged nodes when we emit the untagging during phi untagging.
                        let static_type = ValueNode::get_static_type(input, Graph::broker((*this).graph));
                        if node_type_is(static_type, node_type::SMI, NodeTypeIsVariant::AllowNone) {
                            EnumSet::<ValueRepresentation, i8>::add_value_representation(
                                &raw mut input_reprs,
                                ValueRepresentation::Int32,
                            );
                            *<SmallVector<UntaggingKind, 8>>::index(untagging_kinds, i as usize) =
                                UntaggingKind::KnownSmi;
                            break 'next;
                        }
                        if node_type_is(static_type, node_type::NUMBER, NodeTypeIsVariant::AllowNone) {
                            EnumSet::<ValueRepresentation, i8>::add_value_representation(
                                &raw mut input_reprs,
                                ValueRepresentation::Float64,
                            );
                            *<SmallVector<UntaggingKind, 8>>::index(untagging_kinds, i as usize) =
                                UntaggingKind::KnownNumber;
                            break 'next;
                        }
                        // This is the case where we don't have an existing conversion to attach
                        // the untagging to. In the general case we give up, however in the
                        // special case of the value originating from the loop entry branch, we
                        // can try to hoist untagging out of the loop.
                        // Since this hoisting can skip over several blocks we must guarantee
                        // that we are not hoisting over a resumable loop.
                        if Graph::is_osr((*this).graph)
                            && (*V8_FLAGS.p()).maglev_hoist_osr_value_phi_untagging.to_bool()
                            && NodeBase::is::<{ NodeBase::OPCODE_OF_INITIAL_VALUE as u16 }>(
                                &raw const (*input).base.base,
                            )
                            && Self::can_hoist_untagging_to(this, *Graph::begin((*this).graph))
                            && !Graph::has_resumable_generator((*this).graph)
                        {
                            *<SmallVector<UntaggingKind, 8>>::index(untagging_kinds, i as usize) =
                                UntaggingKind::SpeculativeOSRValue;
                            break 'next;
                        }
                        // TODO(olivf): Unless we untag OSR values, speculatively untagging
                        // could end us in deopt loops. To enable this by default we need to
                        // add some feedback to be able to back off. Or, ideally find the
                        // respective checked conversion from within the loop to wire up the
                        // feedback collection.
                        if (*V8_FLAGS.p()).maglev_speculative_hoist_phi_untagging.to_bool() {
                            if Phi::is_loop_phi(node) && !Phi::is_backedge_offset(node, i) {
                                let pred =
                                    MergePointInterpreterFrameState::predecessor_at(Phi::merge_state_mut(node), i);
                                if Self::can_hoist_untagging_to(this, pred) {
                                    // TODO(olivf): Currently there is no hard guarantee that the phi
                                    // merge state has a checkpointed jump.
                                    if NodeBase::is::<{ NodeBase::OPCODE_OF_CHECKPOINTED_JUMP as u16 }>(
                                        BasicBlock::control_node(pred) as *const NodeBase,
                                    ) {
                                        *<SmallVector<UntaggingKind, 8>>::index(untagging_kinds, i as usize) =
                                            UntaggingKind::SpeculativeAny;
                                        break 'next;
                                    }
                                }
                            }
                        }
                        // This input is tagged, didn't require a tagging operation to be
                        // tagged and we decided not to hosit; we won't untag {node}.
                        // TODO(dmercadier): this is a bit suboptimal, because some nodes start
                        // tagged, and later become untagged (parameters for instance). Such nodes
                        // will have their untagged alternative passed to {node} without any
                        // explicit conversion, and we thus won't untag {node} even though we
                        // could have.
                        EnumSet::<ValueRepresentation, i8>::remove_all(&raw mut input_reprs);
                        if NodeBase::is::<{ NodeBase::OPCODE_OF_PHI as u16 }>(&raw const (*input).base.base) {
                            has_tagged_phi_input = true;
                        }
                        break 'outer;
                    }
                }
            }
            i += 1;
        }
        let default_result: ProcessPhiResult =
            if has_tagged_phi_input { ProcessPhiResult::RetryOnChange } else { ProcessPhiResult::None };
        // Since TruncatedInt32 is not reversible, we should always consider all uses.
        let mut use_reprs: EnumSet<UseRepresentation, i8>;
        if Phi::is_loop_phi(node)
            && !Phi::same_loop_use_repr_hints(node).empty()
            && !Phi::same_loop_use_repr_hints(node).contains_only(UseRepresentation::TruncatedInt32)
        {
            // {node} is a loop phi that has uses inside the loop; we will tag/untag
            // based on those uses, ignoring uses after the loop.
            use_reprs = Phi::same_loop_use_repr_hints(node);
            if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 18>(
                            shl_stdout_stream::<EnumSet<UseRepresentation, i8>, UseRepresentation, i8>(
                                shl::<StdoutStream, 17>(t.live(), rt::literal(b"  + use_reprs : \0")),
                                use_reprs,
                            ),
                            rt::literal(b" (same loop only)\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
        } else {
            use_reprs = Phi::use_repr_hints(node);
            if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 12>(
                            shl_stdout_stream::<EnumSet<UseRepresentation, i8>, UseRepresentation, i8>(
                                shl::<StdoutStream, 18>(t.live(), rt::literal(b"  + use_reprs  : \0")),
                                use_reprs,
                            ),
                            rt::literal(b" (all uses)\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
        }
        let mut has_ignored_tagged_use = false;
        if !input_reprs.contains_any_2(EnumSet::<ValueRepresentation, i8> { bits: 24, _of: std::marker::PhantomData }) {
            // If we don't have any Float64/HoleyFloat64 inputs, we ignore Tagged uses
            // because retagging should be cheap. This isn't fully accurate: it's
            // possible for Int32 phis to not fit in Smi range, but we're trying to be
            // optimistic here!
            EnumSet::<UseRepresentation, i8>::remove_2(&raw mut use_reprs, UseRepresentation::Tagged);
            // We need to remember that we removed a Tagged use when we later consider
            // untagging to TruncatedInt32: tagged uses prevent this untagging.
            has_ignored_tagged_use = true;
        }
        if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl_stdout_stream::<EnumSet<ValueRepresentation, i8>, ValueRepresentation, i8>(
                        shl::<StdoutStream, 18>(t.live(), rt::literal(b"  + input_reprs: \0")),
                        input_reprs,
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
        if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl::<StdoutStream, 19>(t.live(), rt::literal(b"Untagging kinds: {\0"));
            }
            let mut is_first = true;
            let mut i: i32 = 0;
            while i < NodeBase::input_count(&raw const (*node).base.base) {
                if !is_first {
                    {
                        rt::temp!(t, StdoutStream);
                        StdoutStream::construct(t.p());
                        shl::<StdoutStream, 3>(t.live(), rt::literal(b", \0"));
                    }
                }
                is_first = false;
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    shl_4::<StdoutStream, UntaggingKind>(
                        t.live(),
                        *<SmallVector<UntaggingKind, 8>>::index(untagging_kinds, i as usize),
                    );
                }
                i += 1;
            }
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl::<StdoutStream, 2>(t.live(), rt::literal(b"}\0")) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
        if use_reprs.contains_3(UseRepresentation::Tagged)
            || use_reprs.contains_3(UseRepresentation::Uint32)
            || use_reprs.empty()
        {
            // We don't untag phis that are used as tagged (because we'd have to retag
            // them later). We also ignore phis that are used as Uint32, because this is
            // a fairly rare case and supporting it doesn't improve performance all that
            // much but will increase code complexity.
            if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 40>(t.live(), rt::literal(b"  => Leaving tagged [incompatible uses]\0"))
                            as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            Self::ensure_phi_inputs_tagged(this, node);
            return default_result;
        }
        if input_reprs.contains_3(ValueRepresentation::Tagged)
            || input_reprs.contains_3(ValueRepresentation::IntPtr)
            || input_reprs.empty()
        {
            if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 46>(
                            t.live(),
                            rt::literal(b"  => Leaving tagged [tagged or intptr inputs]\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            Self::ensure_phi_inputs_tagged(this, node);
            return default_result;
        }
        // Only allowed to have Uint32, Int32, Float64 and holey_float64
        // inputs from here.
        // The rules for untagging are that we can only widen input representations,
        // i.e. promote Int32 -> Float64 -> holey_float64. We cannot convert from Int32
        // to Uint32 and vise versa, but both can be converted to Float64.
        //
        // Inputs can always be used as more generic uses, and tighter uses always
        // block more generic inputs. So, we can find the minimum generic use and
        // maximum generic input, extend inputs upwards, uses downwards, and convert
        // to the least generic use in the intersection.
        //
        // Of interest is the fact that we don't want to insert conversions which
        // reduce genericity, e.g. Float64->Int32 conversions, since they could deopt
        // and lead to deopt loops. The above logic ensures that if a Phi has Float64
        // inputs and Int32 uses, we simply don't untag it.
        //
        // TODO(leszeks): The above logic could be implemented with bit magic if the
        // representations were contiguous.

        let possible_inputs: EnumSet<ValueRepresentation, i8> =
            if input_reprs.contains_3(ValueRepresentation::HoleyFloat64) {
                EnumSet::<ValueRepresentation, i8> { bits: 16, _of: std::marker::PhantomData }
            } else if input_reprs.contains_3(ValueRepresentation::Float64)
                || input_reprs.contains_3(ValueRepresentation::Uint32)
            {
                EnumSet::<ValueRepresentation, i8> { bits: 24, _of: std::marker::PhantomData }
            } else {
                EnumSet::<ValueRepresentation, i8> { bits: 26, _of: std::marker::PhantomData }
            };
        let allowed_inputs_for_uses: EnumSet<ValueRepresentation, i8> =
            if use_reprs.contains_3(UseRepresentation::TaggedForNumberToString) {
                EnumSet::<ValueRepresentation, i8> { bits: 10, _of: std::marker::PhantomData }
            } else if use_reprs.contains_3(UseRepresentation::Int32) {
                EnumSet::<ValueRepresentation, i8> { bits: 2, _of: std::marker::PhantomData }
            } else if use_reprs.contains_3(UseRepresentation::Float64) {
                // A Float64 use can also consume a holey_float64 input, so a Phi with
                // holey_float64 inputs need not be kept tagged.
                EnumSet::<ValueRepresentation, i8> { bits: 26, _of: std::marker::PhantomData }
            } else {
                EnumSet::<ValueRepresentation, i8> { bits: 26, _of: std::marker::PhantomData }
            };
        let intersection = possible_inputs.bitand(allowed_inputs_for_uses);
        if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl_stdout_stream::<EnumSet<ValueRepresentation, i8>, ValueRepresentation, i8>(
                        shl::<StdoutStream, 25>(t.live(), rt::literal(b"  + intersection reprs: \0")),
                        intersection,
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
        if Self::should_skip_untagging(this, node) {
            Self::ensure_phi_inputs_tagged(this, node);
            return default_result;
        }
        if intersection.contains_3(ValueRepresentation::Int32)
            && use_reprs.contains_any_2(EnumSet::<UseRepresentation, i8> { bits: 14, _of: std::marker::PhantomData })
        {
            if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 24>(t.live(), rt::literal(b"  => Untagging to Int32\0"))
                            as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            Self::convert_tagged_phi_to(this, node, ValueRepresentation::Int32, untagging_kinds, false);
            return ProcessPhiResult::Changed;
        } else if (*this).enable_truncated_int32_phis
            && !has_ignored_tagged_use
            && !has_float64_constant_input
            && use_reprs.contains_only(UseRepresentation::TruncatedInt32)
        {
            // If the input is Float64/HoleyFloat64 we emit a check truncating
            // conversion, but if we know it is a float64 constant, we know we cannot
            // truncate it.
            if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 33>(t.live(), rt::literal(b"  => Untagging to TruncatedInt32\0"))
                            as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            Self::convert_tagged_phi_to(
                this,
                node,
                ValueRepresentation::Int32,
                untagging_kinds,
                /* truncating= */ true,
            );
            return ProcessPhiResult::Changed;
        } else if intersection.contains_3(ValueRepresentation::Float64) {
            if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 27>(t.live(), rt::literal(b"  => Untagging to kFloat64\0"))
                            as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            Self::convert_tagged_phi_to(this, node, ValueRepresentation::Float64, untagging_kinds, false);
            return ProcessPhiResult::Changed;
        } else if intersection.contains_3(ValueRepresentation::HoleyFloat64) {
            if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 31>(t.live(), rt::literal(b"  => Untagging to HoleyFloat64\0"))
                            as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            Self::convert_tagged_phi_to(this, node, ValueRepresentation::HoleyFloat64, untagging_kinds, false);
            return ProcessPhiResult::Changed;
        }
        // We don't untag the Phi.
        if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl::<StdoutStream, 47>(t.live(), rt::literal(b"  => Leaving tagged [incompatible inputs/uses]\0"))
                        as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
        Self::ensure_phi_inputs_tagged(this, node);
        default_result
    }

    pub unsafe fn ensure_phi_inputs_tagged(this: *mut Self, phi: *mut Phi) {
        // Since we are untagging some Phis, it's possible that one of the inputs of
        // {phi} is an untagged Phi. However, if this function is called, then we've
        // decided that {phi} is going to stay tagged, and thus, all of its inputs
        // should be tagged. We'll thus insert tagging operation on the untagged phi
        // inputs of {phi}.

        let skip_backedge: i32 = if Phi::is_loop_phi(phi) { 1 } else { 0 };
        let mut i: i32 = 0;
        while i < NodeBase::input_count(&raw const (*phi).base.base).wrapping_sub(skip_backedge) {
            let input = NodeBase::input(&raw mut (*phi).base.base, i).node();
            let phi_input = NodeBase::try_cast::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>(&raw mut (*input).base.base);
            if !phi_input.is_null() {
                NodeBase::change_input(
                    &raw mut (*phi).base.base,
                    i,
                    Self::ensure_phi_tagged(
                        this,
                        phi_input,
                        Phi::predecessor_at(phi, i),
                        BasicBlockPosition::end(),
                        std::ptr::null::<ProcessingState>(),
                        optional::<i32>::from_v_ref(i),
                    ),
                );
            } else {
                // Inputs of Phis that aren't Phi should always be tagged (except for the
                // phis untagged by this class, but {phi} isn't one of them).
            }
            i = i.wrapping_add(1);
        }
    }
}

pub unsafe fn get_opcode_for_conversion(
    from: ValueRepresentation,
    to: ValueRepresentation,
    truncating: bool,
) -> Opcode {
    match from {
        ValueRepresentation::Int32 => match to {
            ValueRepresentation::Uint32 => Opcode::CheckedInt32ToUint32,
            ValueRepresentation::Float64 => Opcode::ChangeInt32ToFloat64,
            ValueRepresentation::HoleyFloat64 => Opcode::ChangeInt32ToHoleyFloat64,
            ValueRepresentation::Int32
            | ValueRepresentation::Tagged
            | ValueRepresentation::IntPtr
            | ValueRepresentation::RawPtr
            | ValueRepresentation::None => unreachable!(),
        },
        ValueRepresentation::Uint32 => match to {
            ValueRepresentation::Int32 => {
                if truncating {
                    return Opcode::TruncateUint32ToInt32;
                }
                Opcode::CheckedUint32ToInt32
            }
            ValueRepresentation::Float64 => Opcode::ChangeUint32ToFloat64,
            ValueRepresentation::HoleyFloat64 => Opcode::ChangeUint32ToHoleyFloat64,
            ValueRepresentation::Uint32
            | ValueRepresentation::Tagged
            | ValueRepresentation::IntPtr
            | ValueRepresentation::RawPtr
            | ValueRepresentation::None => unreachable!(),
        },
        ValueRepresentation::Float64 => match to {
            ValueRepresentation::Int32 => {
                if truncating {
                    return Opcode::TruncateFloat64ToInt32;
                }
                Opcode::CheckedFloat64ToInt32
            }
            ValueRepresentation::Uint32 => {
                // The graph builder never inserts Tagged->Uint32 conversions, so we
                // don't have to handle this case.
                unreachable!()
            }
            ValueRepresentation::HoleyFloat64 => {
                // When converting to HoleyFloat64 representation, we need to turn
                // those NaN patterns that have a special interpretation in
                // holey_float64 (e.g. undefined and hole) into the canonical NaN so
                // that they keep representing NaNs in the new representation.
                Opcode::ChangeFloat64ToHoleyFloat64
            }
            ValueRepresentation::Float64
            | ValueRepresentation::Tagged
            | ValueRepresentation::IntPtr
            | ValueRepresentation::RawPtr
            | ValueRepresentation::None => unreachable!(),
        },
        ValueRepresentation::HoleyFloat64 => match to {
            ValueRepresentation::Int32 => {
                // Holes are NaNs, so we can truncate them to int32 same as real NaNs.
                if truncating {
                    return Opcode::TruncateHoleyFloat64ToInt32;
                }
                Opcode::CheckedHoleyFloat64ToInt32
            }
            ValueRepresentation::Uint32 => {
                // The graph builder never inserts Tagged->Uint32 conversions, so we
                // don't have to handle this case.
                unreachable!()
            }
            ValueRepresentation::Float64 => Opcode::UnsafeHoleyFloat64ToFloat64,
            ValueRepresentation::HoleyFloat64
            | ValueRepresentation::Tagged
            | ValueRepresentation::IntPtr
            | ValueRepresentation::RawPtr
            | ValueRepresentation::None => unreachable!(),
        },
        ValueRepresentation::Tagged
        | ValueRepresentation::IntPtr
        | ValueRepresentation::RawPtr
        | ValueRepresentation::None => unreachable!(),
    }
}

impl MaglevPhiRepresentationSelector {
    pub unsafe fn untag_input_with_hoisted_untagging(
        this: *mut Self,
        phi: *mut Phi,
        repr: ValueRepresentation,
        truncating: bool,
        input_index: i32,
        input: *mut ValueNode,
        hoist_type: UntaggingKind,
    ) {
        let _cmp =
            cmp_eq_impl_value_representation(ValueNode::value_representation(input), ValueRepresentation::Tagged);
        rt::check!(_cmp, v8_fatal, c"input->value_representation() == ValueRepresentation::kTagged");
        let get_deopt_frame = UntagInputWithHoistedUntaggingClosure { _empty: 0 };
        let block: *mut BasicBlock;
        match hoist_type {
            UntaggingKind::KnownSmi | UntaggingKind::KnownNumber => {
                block = MergePointInterpreterFrameState::predecessor_at(Phi::merge_state_mut(phi), input_index);
                (*this).eager_deopt_frame = std::ptr::null_mut::<DeoptFrame>();
            }
            UntaggingKind::SpeculativeAny => {
                block = MergePointInterpreterFrameState::predecessor_at(Phi::merge_state_mut(phi), input_index);
                (*this).eager_deopt_frame =
                    UntagInputWithHoistedUntaggingClosure::call(&raw const get_deopt_frame, block);
            }
            UntaggingKind::SpeculativeOSRValue => {
                // We untag OSR values in the prologue (= the first block of the graph).
                block = *Graph::begin((*this).graph);
                (*this).eager_deopt_frame =
                    UntagInputWithHoistedUntaggingClosure::call(&raw const get_deopt_frame, block);
            }
            UntaggingKind::SmiConstant
            | UntaggingKind::HeapNumberConstant
            | UntaggingKind::UndefinedConstant
            | UntaggingKind::Conversion
            | UntaggingKind::UntaggedPhi
            | UntaggingKind::SelfBackedge
            | UntaggingKind::SpeculativePhiBackedge
            | UntaggingKind::None => {
                unreachable!();
            }
        }
        let mut untagged: *mut ValueNode;
        match repr {
            ValueRepresentation::Int32 => {
                if (*this).eager_deopt_frame.is_null() {
                    if truncating {
                        untagged = Self::add_new_node_no_input_conversion_at_block_end_node_type::<
                            TruncateUnsafeNumberOrOddballToInt32,
                        >(
                            this,
                            block,
                            initializer_list::<*mut ValueNode> {
                                __begin: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                                __size: 1,
                            },
                            &mut node_type::NUMBER,
                        ) as *mut ValueNode;
                    } else {
                        untagged = Self::add_new_node_no_input_conversion_at_block_end::<UnsafeSmiUntag>(
                            this,
                            block,
                            initializer_list::<*mut ValueNode> {
                                __begin: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                                __size: 1,
                            },
                        ) as *mut ValueNode;
                    }
                } else if truncating {
                    untagged = Self::add_new_node_no_input_conversion_at_block_end_node_type::<
                        TruncateCheckedNumberOrOddballToInt32,
                    >(
                        this,
                        block,
                        initializer_list::<*mut ValueNode> {
                            __begin: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size: 1,
                        },
                        &mut node_type::NUMBER,
                    ) as *mut ValueNode;
                } else {
                    // TODO(victorgomes): Why not CheckedNumberToInt32?
                    untagged = Self::add_new_node_no_input_conversion_at_block_end_basic_block::<CheckedNumberToFloat64>(
                        this,
                        block,
                        initializer_list::<*mut ValueNode> {
                            __begin: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size: 1,
                        },
                    ) as *mut ValueNode;
                    untagged = Self::add_new_node_no_input_conversion_at_block_end_checked_float64_to_int32(
                        this,
                        block,
                        initializer_list::<*mut ValueNode> {
                            __begin: &[untagged] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size: 1,
                        },
                    ) as *mut ValueNode;
                }
            }
            ValueRepresentation::Float64 | ValueRepresentation::HoleyFloat64 => {
                if (*this).eager_deopt_frame.is_null() {
                    untagged = Self::add_new_node_no_input_conversion_at_block_end::<UnsafeNumberToFloat64>(
                        this,
                        block,
                        initializer_list::<*mut ValueNode> {
                            __begin: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size: 1,
                        },
                    ) as *mut ValueNode;
                } else {
                    untagged = Self::add_new_node_no_input_conversion_at_block_end_basic_block::<CheckedNumberToFloat64>(
                        this,
                        block,
                        initializer_list::<*mut ValueNode> {
                            __begin: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size: 1,
                        },
                    ) as *mut ValueNode;
                }
                if matches!(repr, ValueRepresentation::HoleyFloat64) {
                    untagged = Self::add_new_node_no_input_conversion_at_block_end::<ChangeFloat64ToHoleyFloat64>(
                        this,
                        block,
                        initializer_list::<*mut ValueNode> {
                            __begin: &[untagged] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size: 1,
                        },
                    ) as *mut ValueNode;
                }
            }
            ValueRepresentation::Tagged
            | ValueRepresentation::Uint32
            | ValueRepresentation::IntPtr
            | ValueRepresentation::RawPtr
            | ValueRepresentation::None => {
                unreachable!();
            }
        }
        NodeBase::change_input(&raw mut (*phi).base.base, input_index, untagged);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UntagInputWithHoistedUntaggingClosure {
    pub _empty: u8,
}

impl UntagInputWithHoistedUntaggingClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, block: *mut BasicBlock) -> *mut DeoptFrame {
        DeoptInfo::top_frame(NodeBase::eager_deopt_info(NodeBase::cast::<CheckpointedJump>(BasicBlock::control_node(
            block,
        ) as *mut NodeBase) as *mut NodeBase) as *mut DeoptInfo)
    }
}

impl MaglevPhiRepresentationSelector {
    pub unsafe fn untag_smi_constant_input(
        this: *mut Self,
        phi: *mut Phi,
        repr: ValueRepresentation,
        input_index: i32,
        smi_constant: *const SmiConstant,
    ) {
        let input = NodeBase::cast_const::<ValueNode>(&raw const (*smi_constant).base.base.base.base.base.base); // For easy tracing
        match repr {
            ValueRepresentation::Int32 => {
                if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                    {
                        rt::temp!(t, StdoutStream);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl::<StdoutStream, 30>(
                                shl::<StdoutStream, 2>(
                                    shl_4::<StdoutStream, *const PrintNodeLabel>(
                                        shl::<StdoutStream, 3>(
                                            shl_3::<StdoutStream, i32>(
                                                shl::<StdoutStream, 13>(t.live(), rt::literal(b"    @ Input \0")),
                                                input_index,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        &PrintNodeLabel::new(&raw const (*input).base.base),
                                    ),
                                    rt::literal(b")\0"),
                                ),
                                rt::literal(b": Making Int32 instead of Smi\0"),
                            ) as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
                NodeBase::change_input(
                    &raw mut (*phi).base.base,
                    input_index,
                    Graph::get_int32_constant((*this).graph, SmiConstant::value(smi_constant).value())
                        as *mut ValueNode,
                );
            }
            ValueRepresentation::Float64 => {
                if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                    {
                        rt::temp!(t, StdoutStream);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl::<StdoutStream, 32>(
                                shl::<StdoutStream, 2>(
                                    shl_4::<StdoutStream, *const PrintNodeLabel>(
                                        shl::<StdoutStream, 3>(
                                            shl_3::<StdoutStream, i32>(
                                                shl::<StdoutStream, 13>(t.live(), rt::literal(b"    @ Input \0")),
                                                input_index,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        &PrintNodeLabel::new(&raw const (*input).base.base),
                                    ),
                                    rt::literal(b")\0"),
                                ),
                                rt::literal(b": Making Float64 instead of Smi\0"),
                            ) as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
                NodeBase::change_input(
                    &raw mut (*phi).base.base,
                    input_index,
                    &raw mut (*Graph::get_float64_constant(
                        (*this).graph,
                        SmiConstant::value(smi_constant).value() as f64,
                    ))
                    .base
                    .base
                    .base
                    .base,
                );
            }
            ValueRepresentation::HoleyFloat64 => {
                if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                    {
                        rt::temp!(t, StdoutStream);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl::<StdoutStream, 37>(
                                shl::<StdoutStream, 2>(
                                    shl_4::<StdoutStream, *const PrintNodeLabel>(
                                        shl::<StdoutStream, 3>(
                                            shl_3::<StdoutStream, i32>(
                                                shl::<StdoutStream, 13>(t.live(), rt::literal(b"    @ Input \0")),
                                                input_index,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        &PrintNodeLabel::new(&raw const (*input).base.base),
                                    ),
                                    rt::literal(b")\0"),
                                ),
                                rt::literal(b": Making HoleyFloat64 instead of Smi\0"),
                            ) as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
                NodeBase::change_input(
                    &raw mut (*phi).base.base,
                    input_index,
                    &raw mut (*Graph::get_holey_float64_constant(
                        (*this).graph,
                        Float64::with_value(SmiConstant::value(smi_constant).value() as f64),
                    ))
                    .base
                    .base
                    .base
                    .base,
                );
            }
            ValueRepresentation::Uint32 => {
                unimplemented!();
            }
            _ => {
                unreachable!();
            }
        }
    }

    pub unsafe fn untag_constant_input(
        this: *mut Self,
        phi: *mut Phi,
        repr: ValueRepresentation,
        truncating: bool,
        input_index: i32,
        constant: *const HeapConstant,
    ) {
        let input = NodeBase::cast_const::<ValueNode>(&raw const (*constant).base.base.base.base.base.base); // For easy tracing
        if matches!(repr, ValueRepresentation::Float64) {
            if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 41>(
                            shl::<StdoutStream, 2>(
                                shl_4::<StdoutStream, *const PrintNodeLabel>(
                                    shl::<StdoutStream, 3>(
                                        shl_3::<StdoutStream, i32>(
                                            shl::<StdoutStream, 13>(t.live(), rt::literal(b"    @ Input \0")),
                                            input_index,
                                        ),
                                        rt::literal(b" (\0"),
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                rt::literal(b")\0"),
                            ),
                            rt::literal(b": Making Float64 instead of HeapConstant\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            NodeBase::change_input(
                &raw mut (*phi).base.base,
                input_index,
                &raw mut (*Graph::get_float64_constant(
                    (*this).graph,
                    HeapNumberRef::value(&ObjectRef::as_heap_number(&HeapConstant::object(constant).base)),
                ))
                .base
                .base
                .base
                .base,
            );
        } else if matches!(repr, ValueRepresentation::HoleyFloat64) {
            if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 46>(
                            shl::<StdoutStream, 2>(
                                shl_4::<StdoutStream, *const PrintNodeLabel>(
                                    shl::<StdoutStream, 3>(
                                        shl_3::<StdoutStream, i32>(
                                            shl::<StdoutStream, 13>(t.live(), rt::literal(b"    @ Input \0")),
                                            input_index,
                                        ),
                                        rt::literal(b" (\0"),
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                rt::literal(b")\0"),
                            ),
                            rt::literal(b": Making HoleyFloat64 instead of HeapConstant\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            let mut f64_ = Float64::from_bits(double_to_uint64(HeapNumberRef::value(&ObjectRef::as_heap_number(
                &HeapConstant::object(constant).base,
            ))));
            // We need to silence hole and undefined patterns as their
            // interpretation will now change. Any other signalling NaN has to go too,
            // so that a holey_float64 only ever carries those two.
            if Float64::is_signalling_nan(&raw const f64_) {
                f64_ = f64_.to_quiet_nan();
            }
            NodeBase::change_input(
                &raw mut (*phi).base.base,
                input_index,
                &raw mut (*Graph::get_holey_float64_constant((*this).graph, f64_)).base.base.base.base,
            );
        } else if truncating {
            if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 48>(
                            shl::<StdoutStream, 2>(
                                shl_4::<StdoutStream, *const PrintNodeLabel>(
                                    shl::<StdoutStream, 3>(
                                        shl_3::<StdoutStream, i32>(
                                            shl::<StdoutStream, 13>(t.live(), rt::literal(b"    @ Input \0")),
                                            input_index,
                                        ),
                                        rt::literal(b" (\0"),
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                rt::literal(b")\0"),
                            ),
                            rt::literal(b": Making TruncatedInt32 instead of HeapConstant\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            let value = HeapNumberRef::value(&ObjectRef::as_heap_number(&HeapConstant::object(constant).base));
            let truncated_value = double_to_int32(value);
            NodeBase::change_input(
                &raw mut (*phi).base.base,
                input_index,
                Graph::get_int32_constant((*this).graph, truncated_value) as *mut ValueNode,
            );
        } else {
            if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 39>(
                            shl::<StdoutStream, 2>(
                                shl_4::<StdoutStream, *const PrintNodeLabel>(
                                    shl::<StdoutStream, 3>(
                                        shl_3::<StdoutStream, i32>(
                                            shl::<StdoutStream, 13>(t.live(), rt::literal(b"    @ Input \0")),
                                            input_index,
                                        ),
                                        rt::literal(b" (\0"),
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                rt::literal(b")\0"),
                            ),
                            rt::literal(b": Making Int32 instead of HeapConstant\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            let value = HeapNumberRef::value(&ObjectRef::as_heap_number(&HeapConstant::object(constant).base));
            NodeBase::change_input(
                &raw mut (*phi).base.base,
                input_index,
                Graph::get_int32_constant((*this).graph, rt::f64_to_i32(value)) as *mut ValueNode,
            );
        }
    }

    pub unsafe fn untag_conversion_input(
        this: *mut Self,
        phi: *mut Phi,
        repr: ValueRepresentation,
        truncating: bool,
        input_index: i32,
        input: *mut ValueNode,
    ) {
        // Unwrapping the conversion.
        // Needs to insert a new conversion.
        let bypassed_input = ValueNode::unwrap_identities(NodeBase::input(&raw mut (*input).base.base, 0).node());
        let from_repr = ValueNode::value_representation(bypassed_input);
        let new_input: *mut ValueNode = if from_repr == repr {
            // A HoleyFloat64ToTagged we bypass here converts holes to undefined, but
            // the two are the same value: only stores tell them apart, and those
            // canonicalize the bits themselves.
            if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 23>(
                            shl::<StdoutStream, 2>(
                                shl_4::<StdoutStream, *const PrintNodeLabel>(
                                    shl::<StdoutStream, 3>(
                                        shl_3::<StdoutStream, i32>(
                                            shl::<StdoutStream, 13>(t.live(), rt::literal(b"    @ Input \0")),
                                            input_index,
                                        ),
                                        rt::literal(b" (\0"),
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                rt::literal(b")\0"),
                            ),
                            rt::literal(b": Bypassing conversion\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            bypassed_input
        } else {
            let conv_opcode = get_opcode_for_conversion(from_repr, repr, truncating);
            match conv_opcode {
                Opcode::ChangeInt32ToFloat64 => Self::get_replacement_for_phi_input_conversion_change_int32_to_float64(
                    this,
                    bypassed_input,
                    phi,
                    input_index as u32,
                ),
                Opcode::ChangeInt32ToHoleyFloat64 => Self::get_replacement_for_phi_input_conversion::<
                    { NodeBase::OPCODE_OF_CHANGE_INT32_TO_HOLEY_FLOAT64 as u16 },
                    ChangeInt32ToHoleyFloat64,
                >(this, bypassed_input, phi, input_index as u32),
                Opcode::ChangeUint32ToFloat64 => Self::get_replacement_for_phi_input_conversion::<
                    { NodeBase::OPCODE_OF_CHANGE_UINT32_TO_FLOAT64 as u16 },
                    ChangeUint32ToFloat64,
                >(this, bypassed_input, phi, input_index as u32),
                Opcode::ChangeUint32ToHoleyFloat64 => Self::get_replacement_for_phi_input_conversion::<
                    { NodeBase::OPCODE_OF_CHANGE_UINT32_TO_HOLEY_FLOAT64 as u16 },
                    ChangeUint32ToHoleyFloat64,
                >(this, bypassed_input, phi, input_index as u32),
                Opcode::ChangeFloat64ToHoleyFloat64 => Self::get_replacement_for_phi_input_conversion::<
                    { NodeBase::OPCODE_OF_CHANGE_FLOAT64_TO_HOLEY_FLOAT64 as u16 },
                    ChangeFloat64ToHoleyFloat64,
                >(this, bypassed_input, phi, input_index as u32),
                Opcode::TruncateHoleyFloat64ToInt32 => Self::get_replacement_for_phi_input_conversion_2::<
                    { NodeBase::OPCODE_OF_TRUNCATE_HOLEY_FLOAT64_TO_INT32 as u16 },
                    TruncateHoleyFloat64ToInt32,
                >(this, bypassed_input, phi, input_index as u32),
                Opcode::TruncateFloat64ToInt32 => Self::get_replacement_for_phi_input_conversion_2::<
                    { NodeBase::OPCODE_OF_TRUNCATE_FLOAT64_TO_INT32 as u16 },
                    TruncateFloat64ToInt32,
                >(this, bypassed_input, phi, input_index as u32),
                Opcode::TruncateUint32ToInt32 => Self::get_replacement_for_phi_input_conversion::<
                    { NodeBase::OPCODE_OF_TRUNCATE_UINT32_TO_INT32 as u16 },
                    TruncateUint32ToInt32,
                >(this, bypassed_input, phi, input_index as u32),
                Opcode::Identity => {
                    if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph)
                    {
                        {
                            rt::temp!(t, StdoutStream);
                            StdoutStream::construct(t.p());
                            basic_ostream::shl(
                                shl::<StdoutStream, 23>(
                                    shl::<StdoutStream, 2>(
                                        shl_4::<StdoutStream, *const PrintNodeLabel>(
                                            shl::<StdoutStream, 3>(
                                                shl_3::<StdoutStream, i32>(
                                                    shl::<StdoutStream, 13>(t.live(), rt::literal(b"    @ Input \0")),
                                                    input_index,
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            &PrintNodeLabel::new(&raw const (*input).base.base),
                                        ),
                                        rt::literal(b")\0"),
                                    ),
                                    rt::literal(b": Bypassing conversion\0"),
                                ) as *mut basic_ostream,
                                Some(endl),
                            );
                        }
                    }
                    bypassed_input
                }
                _ => unreachable!(),
            }
        };
        NodeBase::change_input(&raw mut (*phi).base.base, input_index, new_input);
    }

    pub unsafe fn untag_backedge_phi_input(
        this: *mut Self,
        phi: *mut Phi,
        repr: ValueRepresentation,
        input_index: i32,
        input_phi: *mut Phi,
    ) {
        let input = NodeBase::cast::<ValueNode>(&raw mut (*input_phi).base.base) as *const ValueNode; // For easy tracing
        // We allow speculative untagging of the backedge for loop phis from
        // loops that have been peeled.
        // This can lead to deopt loops (eg, if after the last iteration of a
        // loop, a loop Phi has a specific representation that it never has in
        // the loop), but this case should (hopefully) be rare.

        // We know that we are on the backedge input of a peeled loop, because
        // if it wasn't the case, then Process(Phi*) would not have decided to
        // untag this Phi, and this function would not have been called (because
        // except for backedges of peeled loops, tagged inputs prevent phi
        // untagging).
        if input_phi == phi {
            // The backedge is the phi itself, which means that it's already been
            // untagged. Nothing to do.
            return;
        }
        (*this).eager_deopt_frame = LoopMergePointInterpreterFrameState::backedge_deopt_frame(
            MergePointInterpreterFrameState::as_loop_header(Phi::merge_state_mut(phi)),
        );
        match repr {
            ValueRepresentation::Int32 => {
                if node_type_is(Phi::type_(phi), node_type::SMI, NodeTypeIsVariant::AllowNone) {
                    // To preserve the Smi type we conservatively add a Smi check on the
                    // backedge.
                    // TODO(dmercadier): Consider removing this CheckedSmiUntag since there
                    // should be an earlier check guaranteeing that we have a Smi, meaning
                    // that an UnsafeSmiUntag should be enough.
                    NodeBase::change_input(
                        &raw mut (*phi).base.base,
                        input_index,
                        Self::add_new_node_no_input_conversion_at_block_end_basic_block::<CheckedSmiUntag>(
                            this,
                            Phi::predecessor_at(phi, input_index),
                            initializer_list::<*mut ValueNode> {
                                __begin: &[input_phi as *mut ValueNode] as *const [*mut ValueNode; 1]
                                    as *const *mut ValueNode,
                                __size: 1,
                            },
                        ) as *mut ValueNode,
                    );
                } else {
                    NodeBase::change_input(
                        &raw mut (*phi).base.base,
                        input_index,
                        Self::add_new_node_no_input_conversion_at_block_end_basic_block::<CheckedNumberToInt32>(
                            this,
                            Phi::predecessor_at(phi, input_index),
                            initializer_list::<*mut ValueNode> {
                                __begin: &[input_phi as *mut ValueNode] as *const [*mut ValueNode; 1]
                                    as *const *mut ValueNode,
                                __size: 1,
                            },
                        ) as *mut ValueNode,
                    );
                }
            }
            ValueRepresentation::Float64 => {
                NodeBase::change_input(
                    &raw mut (*phi).base.base,
                    input_index,
                    Self::add_new_node_no_input_conversion_at_block_end_basic_block::<CheckedNumberToFloat64>(
                        this,
                        Phi::predecessor_at(phi, input_index),
                        initializer_list::<*mut ValueNode> {
                            __begin: &[input_phi as *mut ValueNode] as *const [*mut ValueNode; 1]
                                as *const *mut ValueNode,
                            __size: 1,
                        },
                    ) as *mut ValueNode,
                );
            }
            ValueRepresentation::HoleyFloat64 => {
                NodeBase::change_input(
                    &raw mut (*phi).base.base,
                    input_index,
                    Self::add_new_node_no_input_conversion_at_block_end_node_type::<CheckedNumberOrOddballToHoleyFloat64>(
                        this,
                        Phi::predecessor_at(phi, input_index),
                        initializer_list::<*mut ValueNode> {
                            __begin: &[input_phi as *mut ValueNode] as *const [*mut ValueNode; 1]
                                as *const *mut ValueNode,
                            __size: 1,
                        },
                        &mut node_type::NUMBER_OR_UNDEFINED,
                    ) as *mut ValueNode,
                );
            }
            ValueRepresentation::Tagged
            | ValueRepresentation::IntPtr
            | ValueRepresentation::Uint32
            | ValueRepresentation::RawPtr
            | ValueRepresentation::None => {
                unreachable!();
            }
        }
        if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl::<StdoutStream, 36>(
                        shl::<StdoutStream, 2>(
                            shl_4::<StdoutStream, *const PrintNodeLabel>(
                                shl::<StdoutStream, 3>(
                                    shl_3::<StdoutStream, i32>(
                                        shl::<StdoutStream, 13>(t.live(), rt::literal(b"    @ Input \0")),
                                        input_index,
                                    ),
                                    rt::literal(b" (\0"),
                                ),
                                &PrintNodeLabel::new(&raw const (*input).base.base),
                            ),
                            rt::literal(b")\0"),
                        ),
                        rt::literal(b": Eagerly untagging Phi on backedge\0"),
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
    }

    pub unsafe fn untag_untagged_phi_input(
        this: *mut Self,
        phi: *mut Phi,
        repr: ValueRepresentation,
        truncating: bool,
        input_index: i32,
        input_phi: *mut Phi,
    ) {
        let input = NodeBase::cast::<ValueNode>(&raw mut (*input_phi).base.base) as *const ValueNode; // For easy tracing
        let from_repr = ValueNode::value_representation(input_phi as *const ValueNode);
        if from_repr == repr {
            if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 35>(
                            shl::<StdoutStream, 2>(
                                shl_4::<StdoutStream, *const PrintNodeLabel>(
                                    shl::<StdoutStream, 3>(
                                        shl_3::<StdoutStream, i32>(
                                            shl::<StdoutStream, 13>(t.live(), rt::literal(b"    @ Input \0")),
                                            input_index,
                                        ),
                                        rt::literal(b" (\0"),
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                rt::literal(b")\0"),
                            ),
                            rt::literal(b": Keeping untagged Phi input as-is\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return;
        }
        if matches!(from_repr, ValueRepresentation::Int32) {
            // We allow widening of Int32 inputs to Float64, which can lead to the
            // current Phi having a Float64 representation but having some Int32
            // inputs, which will require an Int32ToFloat64 conversion.
            if matches!(repr, ValueRepresentation::Float64) {
                NodeBase::change_input(
                    &raw mut (*phi).base.base,
                    input_index,
                    Self::add_new_node_no_input_conversion_at_block_end_change_int32_to_float64(
                        this,
                        Phi::predecessor_at(phi, input_index),
                        initializer_list::<*mut ValueNode> {
                            __begin: &[input_phi as *mut ValueNode] as *const [*mut ValueNode; 1]
                                as *const *mut ValueNode,
                            __size: 1,
                        },
                    ) as *mut ValueNode,
                );
                if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                    {
                        rt::temp!(t, StdoutStream);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl::<StdoutStream, 51>(
                                shl::<StdoutStream, 2>(
                                    shl_4::<StdoutStream, *const PrintNodeLabel>(
                                        shl::<StdoutStream, 3>(
                                            shl_3::<StdoutStream, i32>(
                                                shl::<StdoutStream, 13>(t.live(), rt::literal(b"    @ Input \0")),
                                                input_index,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        &PrintNodeLabel::new(&raw const (*input).base.base),
                                    ),
                                    rt::literal(b")\0"),
                                ),
                                rt::literal(b": Converting phi input with a ChangeInt32ToFloat64\0"),
                            ) as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
            } else {
                NodeBase::change_input(
                    &raw mut (*phi).base.base,
                    input_index,
                    Self::add_new_node_no_input_conversion_at_block_end::<ChangeInt32ToHoleyFloat64>(
                        this,
                        Phi::predecessor_at(phi, input_index),
                        initializer_list::<*mut ValueNode> {
                            __begin: &[input_phi as *mut ValueNode] as *const [*mut ValueNode; 1]
                                as *const *mut ValueNode,
                            __size: 1,
                        },
                    ) as *mut ValueNode,
                );
                if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                    {
                        rt::temp!(t, StdoutStream);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl::<StdoutStream, 56>(
                                shl::<StdoutStream, 2>(
                                    shl_4::<StdoutStream, *const PrintNodeLabel>(
                                        shl::<StdoutStream, 3>(
                                            shl_3::<StdoutStream, i32>(
                                                shl::<StdoutStream, 13>(t.live(), rt::literal(b"    @ Input \0")),
                                                input_index,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        &PrintNodeLabel::new(&raw const (*input).base.base),
                                    ),
                                    rt::literal(b")\0"),
                                ),
                                rt::literal(b": Converting phi input with a ChangeInt32ToHoleyFloat64\0"),
                            ) as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
            }
            return;
        }
        if truncating {
            if matches!(from_repr, ValueRepresentation::Float64) {
                NodeBase::change_input(
                    &raw mut (*phi).base.base,
                    input_index,
                    Self::add_new_node_no_input_conversion_at_block_end_basic_block_2::<TruncateFloat64ToInt32>(
                        this,
                        Phi::predecessor_at(phi, input_index),
                        initializer_list::<*mut ValueNode> {
                            __begin: &[input_phi as *mut ValueNode] as *const [*mut ValueNode; 1]
                                as *const *mut ValueNode,
                            __size: 1,
                        },
                    ) as *mut ValueNode,
                );
                if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                    {
                        rt::temp!(t, StdoutStream);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl::<StdoutStream, 53>(
                                shl::<StdoutStream, 2>(
                                    shl_4::<StdoutStream, *const PrintNodeLabel>(
                                        shl::<StdoutStream, 3>(
                                            shl_3::<StdoutStream, i32>(
                                                shl::<StdoutStream, 13>(t.live(), rt::literal(b"    @ Input \0")),
                                                input_index,
                                            ),
                                            rt::literal(b" (\0"),
                                        ),
                                        &PrintNodeLabel::new(&raw const (*input).base.base),
                                    ),
                                    rt::literal(b")\0"),
                                ),
                                rt::literal(b": Converting phi input with a TruncateFloat64ToInt32\0"),
                            ) as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
                return;
            }
            NodeBase::change_input(
                &raw mut (*phi).base.base,
                input_index,
                Self::add_new_node_no_input_conversion_at_block_end_basic_block_2::<TruncateHoleyFloat64ToInt32>(
                    this,
                    Phi::predecessor_at(phi, input_index),
                    initializer_list::<*mut ValueNode> {
                        __begin: &[input_phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size: 1,
                    },
                ) as *mut ValueNode,
            );
            if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                {
                    rt::temp!(t, StdoutStream);
                    StdoutStream::construct(t.p());
                    basic_ostream::shl(
                        shl::<StdoutStream, 58>(
                            shl::<StdoutStream, 2>(
                                shl_4::<StdoutStream, *const PrintNodeLabel>(
                                    shl::<StdoutStream, 3>(
                                        shl_3::<StdoutStream, i32>(
                                            shl::<StdoutStream, 13>(t.live(), rt::literal(b"    @ Input \0")),
                                            input_index,
                                        ),
                                        rt::literal(b" (\0"),
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                rt::literal(b")\0"),
                            ),
                            rt::literal(b": Converting phi input with a TruncateHoleyFloat64ToInt32\0"),
                        ) as *mut basic_ostream,
                        Some(endl),
                    );
                }
            }
            return;
        }
        NodeBase::change_input(
            &raw mut (*phi).base.base,
            input_index,
            Self::add_new_node_no_input_conversion_at_block_end::<ChangeFloat64ToHoleyFloat64>(
                this,
                Phi::predecessor_at(phi, input_index),
                initializer_list::<*mut ValueNode> {
                    __begin: &[input_phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                    __size: 1,
                },
            ) as *mut ValueNode,
        );
        if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                basic_ostream::shl(
                    shl::<StdoutStream, 58>(
                        shl::<StdoutStream, 2>(
                            shl_4::<StdoutStream, *const PrintNodeLabel>(
                                shl::<StdoutStream, 3>(
                                    shl_3::<StdoutStream, i32>(
                                        shl::<StdoutStream, 13>(t.live(), rt::literal(b"    @ Input \0")),
                                        input_index,
                                    ),
                                    rt::literal(b" (\0"),
                                ),
                                &PrintNodeLabel::new(&raw const (*input).base.base),
                            ),
                            rt::literal(b")\0"),
                        ),
                        rt::literal(b": Converting phi input with a ChangeFloat64ToHoleyFloat64\0"),
                    ) as *mut basic_ostream,
                    Some(endl),
                );
            }
        }
    }

    /// Update the inputs of {phi} so that they all have {repr} representation, and
    /// updates {phi}'s representation to {repr}.
    pub unsafe fn convert_tagged_phi_to(
        this: *mut Self,
        phi: *mut Phi,
        repr: ValueRepresentation,
        untagging_kinds: *const SmallVector<UntaggingKind, 8>,
        truncating: bool,
    ) {
        // We currently only support Int32, Float64, and holey_float64 untagged phis.
        NodeBase::change_representation(&raw mut (*phi).base.base, repr);
        let mut input_index: i32 = 0;
        while input_index < NodeBase::input_count(&raw const (*phi).base.base) {
            let input = NodeBase::input(&raw mut (*phi).base.base, input_index).node();
            match *<SmallVector<UntaggingKind, 8>>::index_const(untagging_kinds, input_index as usize) {
                UntaggingKind::SmiConstant => {
                    Self::untag_smi_constant_input(
                        this,
                        phi,
                        repr,
                        input_index,
                        NodeBase::cast::<SmiConstant>(&raw mut (*input).base.base),
                    );
                }
                UntaggingKind::HeapNumberConstant => {
                    Self::untag_constant_input(
                        this,
                        phi,
                        repr,
                        truncating,
                        input_index,
                        NodeBase::cast::<HeapConstant>(&raw mut (*input).base.base),
                    );
                }
                UntaggingKind::UndefinedConstant => 'switch: {
                    if truncating {
                        // Truncated phis have no tagged and no deopt-frame uses (those
                        // record kTagged/kNonTruncated hints, which prevent truncated
                        // untagging), so the undefined value cannot be observed and can be
                        // replaced by its truncation:
                        // to_int32(ToNumber(undefined)) = to_int32(NaN) = 0.
                        if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool()
                            && Graph::is_tracing_enabled((*this).graph)
                        {
                            {
                                rt::temp!(t, StdoutStream);
                                StdoutStream::construct(t.p());
                                basic_ostream::shl(
                                    shl::<StdoutStream, 38>(
                                        shl::<StdoutStream, 2>(
                                            shl_4::<StdoutStream, *const PrintNodeLabel>(
                                                shl::<StdoutStream, 3>(
                                                    shl_3::<StdoutStream, i32>(
                                                        shl::<StdoutStream, 13>(
                                                            t.live(),
                                                            rt::literal(b"    @ Input \0"),
                                                        ),
                                                        input_index,
                                                    ),
                                                    rt::literal(b" (\0"),
                                                ),
                                                &PrintNodeLabel::new(&raw const (*input).base.base),
                                            ),
                                            rt::literal(b")\0"),
                                        ),
                                        rt::literal(b": Making Int32 0 instead of undefined\0"),
                                    ) as *mut basic_ostream,
                                    Some(endl),
                                );
                            }
                        }
                        NodeBase::change_input(
                            &raw mut (*phi).base.base,
                            input_index,
                            Graph::get_int32_constant((*this).graph, 0) as *mut ValueNode,
                        );
                        break 'switch;
                    }
                    if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph)
                    {
                        {
                            rt::temp!(t, StdoutStream);
                            StdoutStream::construct(t.p());
                            basic_ostream::shl(
                                shl::<StdoutStream, 61>(
                                    shl::<StdoutStream, 2>(
                                        shl_4::<StdoutStream, *const PrintNodeLabel>(
                                            shl::<StdoutStream, 3>(
                                                shl_3::<StdoutStream, i32>(
                                                    shl::<StdoutStream, 13>(t.live(), rt::literal(b"    @ Input \0")),
                                                    input_index,
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            &PrintNodeLabel::new(&raw const (*input).base.base),
                                        ),
                                        rt::literal(b")\0"),
                                    ),
                                    rt::literal(b": Making undefined-pattern HoleyFloat64 instead of undefined\0"),
                                ) as *mut basic_ostream,
                                Some(endl),
                            );
                        }
                    }
                    NodeBase::change_input(
                        &raw mut (*phi).base.base,
                        input_index,
                        &raw mut (*Graph::get_holey_float64_constant((*this).graph, Float64::undefined_nan()))
                            .base
                            .base
                            .base
                            .base,
                    );
                }
                UntaggingKind::Conversion => {
                    Self::untag_conversion_input(this, phi, repr, truncating, input_index, input);
                }
                UntaggingKind::UntaggedPhi => {
                    Self::untag_untagged_phi_input(
                        this,
                        phi,
                        repr,
                        truncating,
                        input_index,
                        NodeBase::cast::<Phi>(&raw mut (*input).base.base),
                    );
                }
                UntaggingKind::SelfBackedge => {
                    // Nothing to do.
                }
                UntaggingKind::SpeculativePhiBackedge => {
                    Self::untag_backedge_phi_input(
                        this,
                        phi,
                        repr,
                        input_index,
                        NodeBase::cast::<Phi>(&raw mut (*input).base.base),
                    );
                }
                UntaggingKind::KnownSmi
                | UntaggingKind::KnownNumber
                | UntaggingKind::SpeculativeAny
                | UntaggingKind::SpeculativeOSRValue => {
                    Self::untag_input_with_hoisted_untagging(
                        this,
                        phi,
                        repr,
                        truncating,
                        input_index,
                        input,
                        *<SmallVector<UntaggingKind, 8>>::index_const(untagging_kinds, input_index as usize),
                    );
                }
                UntaggingKind::None => {
                    if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph)
                    {
                        {
                            rt::temp!(t, StdoutStream);
                            StdoutStream::construct(t.p());
                            basic_ostream::shl(
                                shl::<StdoutStream, 33>(
                                    shl::<StdoutStream, 2>(
                                        shl_4::<StdoutStream, *const PrintNodeLabel>(
                                            shl::<StdoutStream, 3>(
                                                shl_3::<StdoutStream, i32>(
                                                    shl::<StdoutStream, 13>(t.live(), rt::literal(b"    @ Input \0")),
                                                    input_index,
                                                ),
                                                rt::literal(b" (\0"),
                                            ),
                                            &PrintNodeLabel::new(&raw const (*input).base.base),
                                        ),
                                        rt::literal(b")\0"),
                                    ),
                                    rt::literal(b": Invalid input for untagged phi\0"),
                                ) as *mut basic_ostream,
                                Some(endl),
                            );
                        }
                    }
                    unreachable!();
                }
            }
            input_index = input_index.wrapping_add(1);
        }
    }

    pub unsafe fn get_replacement_for_phi_input_conversion_change_int32_to_float64(
        this: *mut Self,
        input: *mut ValueNode,
        phi: *mut Phi,
        input_index: u32,
    ) -> *mut ValueNode {
        trace_untagging!(
            this,
            rt::literal(b"    @ Input \0"),
            input_index,
            rt::literal(b" (\0"),
            &PrintNodeLabel::new(&raw const (*input).base.base),
            rt::literal(b")\0"),
            rt::literal(b": Replacing old conversion with a \0"),
            opcode_to_string(NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64)
        );
        Self::add_new_node_no_input_conversion_at_block_end_change_int32_to_float64(
            this,
            Phi::predecessor_at(phi, input_index as i32),
            initializer_list::<*mut ValueNode> {
                __begin: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size: 1,
            },
        ) as *mut ValueNode
    }

    /// Updates {old_untagging} to reflect that its Phi input has been untagged and
    /// that a different conversion is now needed.
    pub unsafe fn update_untagging_of_phi(
        this: *mut Self,
        phi: *mut Phi,
        old_untagging: *mut ValueNode,
        state: *const ProcessingState,
    ) -> ProcessResult {
        let from_repr = ValueNode::value_representation(NodeBase::input(&raw mut (*old_untagging).base.base, 0).node());
        let to_repr = ValueNode::value_representation(old_untagging);
        // Since initially Phis are tagged, it would make not sense for
        // {old_conversion} to convert a Phi to a Tagged value.
        // The graph builder never inserts Tagged->Uint32 conversions (and thus, we
        // don't handle them in GetOpcodeForCheckedConversion).
        if matches!(from_repr, ValueRepresentation::Tagged) {
            // The Phi hasn't been untagged, so we leave the conversion as it is.
            return ProcessResult::Continue;
        }
        if NodeBase::is::<{ NodeBase::OPCODE_OF_CHECKED_SMI_UNTAG as u16 }>(&raw const (*old_untagging).base.base)
            && smi_values_are31_bits()
        {
            if matches!(Self::get_retagging_kind_for_phi(this, phi), RetaggingKind::HeapNumber) {
                // Similar to CheckSmi, the CheckedSmiUntag **must** fail if the Phi has a
                // non-Smi type (cf comment in UpdateNodePhiInput(CheckSmi)).
                return Self::emit_unconditional_deopt(
                    this,
                    &raw mut (*old_untagging).base.base,
                    DeoptimizeReason::NotASmi,
                );
            }
            // CheckedSmiUntag serves a dual-purpose: it untags a Smi but it also
            // ensures that this value is a Smi (and is therefore in Smi range). We need
            // to make sure to preserve both of these aspects.
            match from_repr {
                ValueRepresentation::Int32 => {
                    NodeBase::overwrite_with_checked_smi_sized_int32(&raw mut (*old_untagging).base.base);
                }
                ValueRepresentation::Float64 => {
                    NodeBase::overwrite_with_checked_float64_to_smi_sized_int32(&raw mut (*old_untagging).base.base);
                }
                ValueRepresentation::HoleyFloat64 => {
                    NodeBase::overwrite_with_checked_holey_float64_to_smi_sized_int32(
                        &raw mut (*old_untagging).base.base,
                    );
                }
                ValueRepresentation::Uint32
                | ValueRepresentation::IntPtr
                | ValueRepresentation::RawPtr
                | ValueRepresentation::Tagged
                | ValueRepresentation::None => {
                    unreachable!();
                }
            }
            return ProcessResult::Continue;
        }
        if from_repr == to_repr {
            // CheckedSmiUntag needs special handling when Smis are 31 bits, cf above.
            NodeBase::overwrite_with_identity(&raw mut (*old_untagging).base.base);
            // All uses (except deopt frame ones) of this identity node will by bypassed
            // in update_non_untagging_node_inputs. The node does not need to be in the
            // graph.
            return ProcessResult::Remove;
        }
        if NodeBase::is::<{ NodeBase::OPCODE_OF_UNSAFE_SMI_UNTAG as u16 }>(&raw const (*old_untagging).base.base) {
            // UnsafeSmiTag are only inserted when the node is a known Smi. If the
            // current phi has a Float64/Uint32 representation, then we can safely
            // truncate it to Int32, because we know that the Float64/Uint32 fits in a
            // Smi, and therefore in an Int32.
            if matches!(from_repr, ValueRepresentation::Float64) {
                NodeBase::overwrite_with_unsafe_float64_to_int32(&raw mut (*old_untagging).base.base);
            } else if matches!(from_repr, ValueRepresentation::HoleyFloat64) {
                NodeBase::overwrite_with_unsafe_holey_float64_to_int32(&raw mut (*old_untagging).base.base);
            } else {
                NodeBase::overwrite_with_identity(&raw mut (*old_untagging).base.base);
                // All uses (except deopt frame ones) of this identity node will by
                // bypassed in update_non_untagging_node_inputs. The node does not need to be
                // in the graph.
                return ProcessResult::Remove;
            }
            return ProcessResult::Continue;
        }
        if NodeBase::is::<{ NodeBase::OPCODE_OF_TRUNCATE_UNSAFE_NUMBER_AS_SAFE_INT_TO_INT32 as u16 }>(
            &raw const (*old_untagging).base.base,
        ) || NodeBase::is::<{ NodeBase::OPCODE_OF_TRUNCATE_CHECKED_NUMBER_AS_SAFE_INT_TO_INT32 as u16 }>(
            &raw const (*old_untagging).base.base,
        ) {
            // These conversions truncate to Int32 but must keep the
            // AdditiveSafeInteger range check: the truncation pass turned
            // Float64SpeculateSafeAdd chains into Int32 operations, which is only
            // value-equivalent as long as inputs stay in the safe integer range.
            // Using a fully checked Float64->Int32 conversion here instead would
            // deopt for any value outside Int32 range and cause deopt loops.
            if matches!(from_repr, ValueRepresentation::Float64) {
                NodeBase::overwrite_with_truncate_float64_as_safe_int_to_int32(&raw mut (*old_untagging).base.base);
                return ProcessResult::Continue;
            }
            // A phi with holey-float64 inputs untags to holey_float64. The
            // holey_float64 variant keeps the safe_int range check (deopting on the hole,
            // which is not a safe_int) rather than falling through to the generic
            // CheckedHoleyFloat64ToInt32, which deopt-loops on safe integers outside
            // Int32 range.
            // holey_float64 is the only remaining possibility here: Tagged/Float64
            // returned above, and Int32 was folded to Identity by the from == to check.
            NodeBase::overwrite_with_truncate_holey_float64_as_safe_int_to_int32(&raw mut (*old_untagging).base.base);
            return ProcessResult::Continue;
        }
        // To be safe, get_opcode_for_conversion (called below) always return a
        // conversion that deopts when converting a non-int32 float64 to int32 (eg,
        // when attempting to convert 3.35 to int32). However, some Float64->Int32 and
        // holey_float64->Int32 conversions are truncating, and thus don't care about
        // loss of precision. For such cases, we set
        // {conversion_is_truncating_float64} to true, which will cause
        // get_opcode_for_conversion to return a truncating conversion that doesn't deopt
        // when losing precision.
        let mut conversion_is_truncating_float64 = false;
        if NodeBase::is::<{ NodeBase::OPCODE_OF_TRUNCATE_UNSAFE_NUMBER_OR_ODDBALL_TO_INT32 as u16 }>(
            &raw const (*old_untagging).base.base,
        ) {
            conversion_is_truncating_float64 = true;
        } else if NodeBase::is::<{ NodeBase::OPCODE_OF_TRUNCATE_CHECKED_NUMBER_OR_ODDBALL_TO_INT32 as u16 }>(
            &raw const (*old_untagging).base.base,
        ) {
            if matches!(from_repr, ValueRepresentation::HoleyFloat64) {
                let truncate =
                    NodeBase::cast::<TruncateCheckedNumberOrOddballToInt32>(&raw mut (*old_untagging).base.base)
                        as *const TruncateCheckedNumberOrOddballToInt32;
                // A holey_float64 hole really means Undefined rather than the_hole:
                // whenever it gets rematerialized, it will always be rematerialized as
                // Undefined. Assumptions without Undefined need to deopt on
                // Hole/Undefined before truncating the Float64 value to Int32.
                if !node_type_can_be(
                    TruncateCheckedNumberOrOddballToInt32::assumed_input_type(truncate),
                    node_type::UNDEFINED,
                ) {
                    (*this).eager_deopt_frame = DeoptInfo::top_frame(NodeBase::eager_deopt_info(
                        &raw mut (*old_untagging).base.base,
                    ) as *mut DeoptInfo);
                    Self::add_new_node_no_input_conversion_basic_block::<CheckHoleyFloat64NotHoleOrUndefined>(
                        this,
                        MaglevReducerMaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer),
                        BasicBlockPosition::at(ProcessingState::node_index(state)),
                        initializer_list::<*mut ValueNode> {
                            __begin: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size: 1,
                        },
                    );
                }
            }
            conversion_is_truncating_float64 = true;
        }
        let mut needed_conversion = get_opcode_for_conversion(from_repr, to_repr, conversion_is_truncating_float64);
        if matches!(from_repr, ValueRepresentation::HoleyFloat64) {
            let number_untagging = NodeBase::try_cast::<
                CheckedNumberOrOddballToFloat64,
                { NodeBase::OPCODE_OF_CHECKED_NUMBER_OR_ODDBALL_TO_FLOAT64 as u16 },
            >(&raw mut (*old_untagging).base.base);
            if !number_untagging.is_null() {
                if node_type_is(
                    CheckedNumberOrOddballToFloat64::assumed_input_type(number_untagging),
                    node_type::NUMBER_OR_BOOLEAN,
                    NodeTypeIsVariant::AllowNone,
                ) {
                    // {phi} is a holey_float64 (and thus, it could be a hole), but the
                    // original untagging did not allow holes.
                    needed_conversion = Opcode::CheckedHoleyFloat64ToFloat64;
                }
            } else if NodeBase::is::<{ NodeBase::OPCODE_OF_CHECKED_NUMBER_TO_FLOAT64 as u16 }>(
                &raw const (*old_untagging).base.base,
            ) {
                // {phi} is a holey_float64 (and thus, it could be a hole), but the
                // original untagging did not allow holes.
                needed_conversion = Opcode::CheckedHoleyFloat64ToFloat64;
            }
        }
        if needed_conversion != NodeBase::opcode(&raw const (*old_untagging).base.base) {
            NodeBase::overwrite_with_with_new_opcode(
                &raw mut (*old_untagging).base.base,
                needed_conversion,
                optional_2::<OpProperties, OptionalMoveBaseOpProperties>::from_nullopt_t(NULLOPT),
            );
        }
        ProcessResult::Continue
    }
}

pub trait UpdateNodePhiInput<T>: Sized {
    unsafe fn update_node_phi_input(
        this: *mut MaglevPhiRepresentationSelector,
        node: *mut T,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult;
}

impl MaglevPhiRepresentationSelector {
    pub unsafe fn update_node_phi_input(
        this: *mut Self,
        node: *mut NumberToString,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        match ValueNode::value_representation(phi as *const ValueNode) {
            ValueRepresentation::Tagged => ProcessResult::Continue,
            ValueRepresentation::Int32 => {
                NodeBase::overwrite_with_int32_to_string(&raw mut (*node).base.base.base.base.base.base);
                ProcessResult::Continue
            }
            ValueRepresentation::Float64 => {
                NodeBase::overwrite_with_float64_to_string(&raw mut (*node).base.base.base.base.base.base);
                ProcessResult::Continue
            }
            ValueRepresentation::HoleyFloat64 => {
                // NumberToString is only emitted for inputs that are known to be numbers.
                let input = Self::add_new_node_no_input_conversion::<UnsafeHoleyFloat64ToFloat64>(
                    this,
                    MaglevReducerMaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer),
                    BasicBlockPosition::start(),
                    initializer_list::<*mut ValueNode> {
                        __begin: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size: 1,
                    },
                ) as *mut ValueNode;
                NodeBase::overwrite_with_float64_to_string(&raw mut (*node).base.base.base.base.base.base);
                NodeBase::change_input(&raw mut (*node).base.base.base.base.base.base, input_index, input);
                ProcessResult::Continue
            }
            ValueRepresentation::Uint32
            | ValueRepresentation::IntPtr
            | ValueRepresentation::RawPtr
            | ValueRepresentation::None => unreachable!(),
        }
    }
}

impl UpdateNodePhiInput<NumberToString> for MaglevPhiRepresentationSelector {
    #[inline(always)]
    unsafe fn update_node_phi_input(
        this: *mut Self,
        node: *mut NumberToString,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevPhiRepresentationSelector::update_node_phi_input(this, node, phi, input_index, state)
    }
}

impl MaglevPhiRepresentationSelector {
    pub unsafe fn update_node_phi_input_check_smi(
        this: *mut Self,
        node: *mut CheckSmi,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if matches!(ValueNode::value_representation(phi as *const ValueNode), ValueRepresentation::Tagged) {
            // Note that it's important to get this case out of the way before the
            // `CHECK(node_type_can_be(...))` below, since with loop phis, we could end up
            // with a Phi with non-Smi static type flowing into this CheckSmi. With
            // Turbolev, the GraphOptimizer should replace such smi checks by
            // unconditional deopts, but with Maglev, the GraphOptimizer doesn't run so
            // we can end up in this situation.
            return ProcessResult::Continue;
        }
        if matches!(Self::get_retagging_kind_for_phi(this, phi), RetaggingKind::HeapNumber) {
            // The retagging rule is that Phis whose type cannot be Smi are always
            // retagged to HeapNumber, and every other Phi is retagged to Number with
            // canonicalize_smi=true. So, if we somehow end up with a Phi with non-smi
            // type flowing into a CheckSmi, the CheckSmi **must** fail, even if the
            // value of the Phi is representable on a Smi. This should only happen if
            // non-eager optimizations earlier lead to a type-any value initially
            // flowing into the CheckSmi but then subsequent optimizations revealed that
            // the input had non-Smi type but didn't replace the CheckSmi by an
            // unconditional deopt.
            return Self::emit_unconditional_deopt(
                this,
                &raw mut (*node).base.base.base.base.base,
                DeoptimizeReason::NotASmi,
            );
        }
        match ValueNode::value_representation(phi as *const ValueNode) {
            ValueRepresentation::Int32 => {
                if !smi_values_are32_bits() {
                    NodeBase::overwrite_with_check_int32_is_smi(&raw mut (*node).base.base.base.base.base);
                    ProcessResult::Continue
                } else {
                    ProcessResult::Remove
                }
            }
            ValueRepresentation::Float64 => {
                NodeBase::overwrite_with_check_float64_is_smi(&raw mut (*node).base.base.base.base.base);
                ProcessResult::Continue
            }
            ValueRepresentation::HoleyFloat64 => {
                NodeBase::overwrite_with_check_holey_float64_is_smi(&raw mut (*node).base.base.base.base.base);
                ProcessResult::Continue
            }
            // kTagged is handled at the beginning of this function.
            ValueRepresentation::Tagged
            | ValueRepresentation::Uint32
            | ValueRepresentation::IntPtr
            | ValueRepresentation::RawPtr
            | ValueRepresentation::None => unreachable!(),
        }
    }
}

impl UpdateNodePhiInput<CheckSmi> for MaglevPhiRepresentationSelector {
    #[inline(always)]
    unsafe fn update_node_phi_input(
        this: *mut Self,
        node: *mut CheckSmi,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevPhiRepresentationSelector::update_node_phi_input_check_smi(this, node, phi, input_index, state)
    }
}

impl MaglevPhiRepresentationSelector {
    pub unsafe fn update_node_phi_input_check_number(
        this: *mut Self,
        node: *mut CheckNumber,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        match ValueNode::value_representation(phi as *const ValueNode) {
            ValueRepresentation::Int32 | ValueRepresentation::Float64 => {
                // The phi was untagged to a Int32 or Float64, so we know that it's a
                // number. We thus remove this CheckNumber from the graph.
                ProcessResult::Remove
            }
            ValueRepresentation::HoleyFloat64 => {
                // We need to check that the phi is not the hole nan.
                NodeBase::overwrite_with_check_holey_float64_not_hole_or_undefined(
                    &raw mut (*node).base.base.base.base.base,
                );
                ProcessResult::Continue
            }
            ValueRepresentation::Tagged => {
                // {phi} wasn't untagged, so we don't need to do anything.
                ProcessResult::Continue
            }
            ValueRepresentation::Uint32
            | ValueRepresentation::IntPtr
            | ValueRepresentation::RawPtr
            | ValueRepresentation::None => unreachable!(),
        }
    }
}

impl UpdateNodePhiInput<CheckNumber> for MaglevPhiRepresentationSelector {
    #[inline(always)]
    unsafe fn update_node_phi_input(
        this: *mut Self,
        node: *mut CheckNumber,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevPhiRepresentationSelector::update_node_phi_input_check_number(this, node, phi, input_index, state)
    }
}

impl MaglevPhiRepresentationSelector {
    pub unsafe fn update_node_phi_input_assume_type(
        this: *mut Self,
        node: *mut AssumeType,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    /// When a CheckedNumberOrOddballToUint8Clamped has an untagged Phi as input, we
    /// clamp the untagged value directly instead of retagging the Phi: an untagged
    /// phi is guaranteed to hold a number, except that holey_float64 phis may hold
    /// the hole or undefined NaN patterns, which clamp to 0 — exactly the result of
    /// clamping ToNumber(undefined) = NaN.
    pub unsafe fn update_node_phi_input_checked_number_or_oddball_to_uint8_clamped(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        match ValueNode::value_representation(phi as *const ValueNode) {
            ValueRepresentation::Int32 => {
                NodeBase::overwrite_with_int32_to_uint8_clamped(&raw mut (*node).base.base.base.base.base.base);
                ProcessResult::Continue
            }
            ValueRepresentation::Float64 => {
                NodeBase::overwrite_with_float64_to_uint8_clamped(&raw mut (*node).base.base.base.base.base.base);
                ProcessResult::Continue
            }
            ValueRepresentation::HoleyFloat64 => {
                let input = Self::add_new_node_no_input_conversion::<UnsafeHoleyFloat64ToFloat64>(
                    this,
                    MaglevReducerMaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer),
                    BasicBlockPosition::start(),
                    initializer_list::<*mut ValueNode> {
                        __begin: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size: 1,
                    },
                ) as *mut ValueNode;
                NodeBase::overwrite_with_float64_to_uint8_clamped(&raw mut (*node).base.base.base.base.base.base);
                NodeBase::change_input(&raw mut (*node).base.base.base.base.base.base, 0, input);
                ProcessResult::Continue
            }
            ValueRepresentation::Tagged => {
                // {phi} wasn't untagged, so we don't need to do anything.
                ProcessResult::Continue
            }
            ValueRepresentation::Uint32
            | ValueRepresentation::IntPtr
            | ValueRepresentation::RawPtr
            | ValueRepresentation::None => unreachable!(),
        }
    }
}

impl UpdateNodePhiInput<CheckedNumberOrOddballToUint8Clamped> for MaglevPhiRepresentationSelector {
    #[inline(always)]
    unsafe fn update_node_phi_input(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevPhiRepresentationSelector::update_node_phi_input_checked_number_or_oddball_to_uint8_clamped(
            this,
            node,
            phi,
            input_index,
            state,
        )
    }
}

impl MaglevPhiRepresentationSelector {
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaglevReducerMaglevPhiRepresentationSelector::flush_nodes_to_block(&raw mut (*this).reducer);
        BlockProcessResult::Continue
    }
}

impl PostProcessBasicBlock for MaglevPhiRepresentationSelector {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaglevPhiRepresentationSelector::post_process_basic_block(this, block)
    }
}

impl MaglevPhiRepresentationSelector {
    /// When a BranchIfToBooleanTrue has an untagged Int32/Float64 Phi as input, we
    /// convert it to a BranchIfInt32ToBooleanTrue/BranchIfFloat6ToBooleanTrue to
    /// avoid retagging the Phi.
    pub unsafe fn update_node_phi_input_branch_if_to_boolean_true(
        this: *mut Self,
        node: *mut BranchIfToBooleanTrue,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        match ValueNode::value_representation(phi as *const ValueNode) {
            ValueRepresentation::Int32 => {
                NodeBase::overwrite_with::<
                    BranchIfInt32ToBooleanTrue,
                    { NodeBase::OPCODE_OF_BRANCH_IF_INT32_TO_BOOLEAN_TRUE as u16 },
                >(&raw mut (*node).base.base.base.base.base.base.base);
                ProcessResult::Continue
            }
            ValueRepresentation::Float64 => {
                NodeBase::overwrite_with::<
                    BranchIfFloat64ToBooleanTrue,
                    { NodeBase::OPCODE_OF_BRANCH_IF_FLOAT64_TO_BOOLEAN_TRUE as u16 },
                >(&raw mut (*node).base.base.base.base.base.base.base);
                ProcessResult::Continue
            }
            ValueRepresentation::HoleyFloat64 => {
                NodeBase::overwrite_with::<
                    BranchIfHoleyFloat64ToBooleanTrue,
                    { NodeBase::OPCODE_OF_BRANCH_IF_HOLEY_FLOAT64_TO_BOOLEAN_TRUE as u16 },
                >(&raw mut (*node).base.base.base.base.base.base.base);
                ProcessResult::Continue
            }
            ValueRepresentation::Tagged => ProcessResult::Continue,
            ValueRepresentation::Uint32
            | ValueRepresentation::IntPtr
            | ValueRepresentation::RawPtr
            | ValueRepresentation::None => unreachable!(),
        }
    }
}

impl UpdateNodePhiInput<BranchIfToBooleanTrue> for MaglevPhiRepresentationSelector {
    #[inline(always)]
    unsafe fn update_node_phi_input(
        this: *mut Self,
        node: *mut BranchIfToBooleanTrue,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevPhiRepresentationSelector::update_node_phi_input_branch_if_to_boolean_true(
            this,
            node,
            phi,
            input_index,
            state,
        )
    }
}

impl MaglevPhiRepresentationSelector {
    /// When a ToBoolean/ToBooleanLogicalNot has an untagged Int32/Float64 Phi as
    /// input, we convert it to a Int32ToBoolean/Float6ToBoolean to avoid retagging
    /// the Phi. Note that it's not only for performance but also has a correctness
    /// aspect: the CheckType of the ToBoolean could become wrong because of phi
    /// untagging because retagging Float64s can produce Smis due to
    /// canonicalization.
    pub unsafe fn update_node_phi_input_to_boolean(
        this: *mut Self,
        node: *mut ToBoolean,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::update_node_phi_input_for_to_boolean::<ToBoolean>(this, node, phi, input_index, /* flip= */ false)
    }
}

impl UpdateNodePhiInput<ToBoolean> for MaglevPhiRepresentationSelector {
    #[inline(always)]
    unsafe fn update_node_phi_input(
        this: *mut Self,
        node: *mut ToBoolean,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevPhiRepresentationSelector::update_node_phi_input_to_boolean(this, node, phi, input_index, state)
    }
}

impl MaglevPhiRepresentationSelector {
    pub unsafe fn update_node_phi_input_to_boolean_logical_not(
        this: *mut Self,
        node: *mut ToBooleanLogicalNot,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::update_node_phi_input_for_to_boolean::<ToBooleanLogicalNot>(
            this,
            node,
            phi,
            input_index,
            /* flip= */ true,
        )
    }
}

impl UpdateNodePhiInput<ToBooleanLogicalNot> for MaglevPhiRepresentationSelector {
    #[inline(always)]
    unsafe fn update_node_phi_input(
        this: *mut Self,
        node: *mut ToBooleanLogicalNot,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        MaglevPhiRepresentationSelector::update_node_phi_input_to_boolean_logical_not(
            this,
            node,
            phi,
            input_index,
            state,
        )
    }
}

impl MaglevPhiRepresentationSelector {
    /// {node} was using {phi} without any untagging, which means that it was using
    /// {phi} as a tagged value, so, if we've untagged {phi}, we need to re-tag it
    /// for {node}.
    pub unsafe fn update_node_phi_input_node_base(
        this: *mut Self,
        node: *mut NodeBase,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if NodeBase::is_conversion(node)
            || is_truncating_to_int32(NodeBase::opcode(node))
            || NodeBase::is::<{ NodeBase::OPCODE_OF_RETURNED_VALUE as u16 }>(node)
        {
            // {node} can't be an Untagging if we reached this point (because
            // UpdateNodePhiInput is not called on untagging nodes).
            // So, {node} has to be a conversion that takes an input an untagged node,
            // and this input happens to be {phi}, which means that {node} is aware that
            // {phi} isn't tagged. This means that {node} was inserted during the
            // current phase. In this case, we don't do anything.
            // Since IsUntagging returns true for all Tagged->Int32 truncations, those
            // nodes will not reach this function. Furthermore, since the Phi is known
            // to be untagged (due to the prior DCHECK), and there are no Uint32 Phis,
            // any is_truncating_to_int32 node that reaches here must be a Float64->Int32
            // or a holey_float64->Int32 truncation.
        } else {
            NodeBase::change_input(
                node,
                input_index,
                Self::ensure_phi_tagged(
                    this,
                    phi,
                    MaglevReducerMaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer),
                    BasicBlockPosition::start(),
                    state,
                    optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT),
                ),
            );
        }
        ProcessResult::Continue
    }
}

pub unsafe fn mode_for_retagging_kind(kind: RetaggingKind) -> NumberConversionMode {
    match kind {
        RetaggingKind::Smi => {
            // If the RetaggingKind is kSmi, we should use a conversion that always
            // forces Smis rather than relying on one that could potentially
            // introduce a HeapNumber (like all of the conversions that have a
            // NumberConversionMode do).
            unreachable!()
        }
        RetaggingKind::HeapNumber => NumberConversionMode::ForceHeapNumber,
        RetaggingKind::AnyNumber => NumberConversionMode::CanonicalizeSmi,
    }
}

impl MaglevPhiRepresentationSelector {
    pub unsafe fn get_retagging_kind_for_phi(this: *mut Self, phi: *mut Phi) -> RetaggingKind {
        let static_type = Phi::type_(phi);
        if node_type_is_smi(static_type, NodeTypeIsVariant::AllowNone) {
            RetaggingKind::Smi
        } else if !node_type_can_be(static_type, node_type::SMI) {
            RetaggingKind::HeapNumber
        } else {
            RetaggingKind::AnyNumber
        }
    }

    /// Returns a tagged node that represents a tagged version of {phi}.
    /// If we are calling ensure_phi_tagged to ensure a Phi input of a Phi is tagged,
    /// then {predecessor_index} should be set to the id of this input (ie, 0 for
    /// the 1st input, 1 for the 2nd, etc.), so that we can use the SnapshotTable
    /// to find existing tagging for {phi} in the {predecessor_index}th predecessor
    /// of the current block. If {force_smi} is true, then the inserted tagging
    /// will produce a Smi or deopt (eg, instead of a Int32ToNumber we'll insert a
    /// CheckedSmiTagInt32).
    pub unsafe fn ensure_phi_tagged(
        this: *mut Self,
        phi: *mut Phi,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        state: *const ProcessingState,
        mut predecessor_index: optional<i32>,
    ) -> *mut ValueNode {
        if matches!(ValueNode::value_representation(phi as *const ValueNode), ValueRepresentation::Tagged) {
            return phi as *mut ValueNode;
        }
        // Try to find an existing Tagged conversion for {phi} in {phi_taggings}.
        if Self::has_key(this, phi) {
            let key = Self::get_key(this, phi);
            if predecessor_index.base.base.base.base.base.has_value() {
                let tagging = *<SnapshotTable<*mut ValueNode>>::get_predecessor_value(
                    &raw mut (*this).phi_taggings,
                    key,
                    *optional::<i32>::value_mut(&raw mut predecessor_index),
                );
                if !tagging.is_null() {
                    return tagging;
                }
            } else {
                let tagging = *<SnapshotTable<*mut ValueNode>>::get(&raw const (*this).phi_taggings, key);
                if !tagging.is_null() {
                    return tagging;
                }
            }
        }
        // To preserve type safety and prevent storing HeapNumbers in Smi-typed slots,
        // we carefully select the canonicalization mode when retagging, so that we
        // produce exactly what the graph builder was expecting initially:
        //
        // 1. If the graph builder had Smi type recorded for this Phi at this point:
        //
        //   a. Either the Phi had Smi inputs. Since we preserve Sminess, this will
        //      still be true, and a Phi will Smi inputs is guaranteed to be in Smi
        //      range. Then, this function will emit an UnsafeSmiTagInt32, which will
        //      produce a Smi.
        //
        //   b. Or, we've seen either a CheckSmi or a CheckedSmiUntag earlier, which
        //      we'll have converted to CheckInt32IsSmi or CheckedSmiSizedInt32,
        //      which means that once again we're guaranteed that our Phi is in Smi
        //      range, and we'll call Int32ToNumber with CanonicalizeSmi, which is
        //      guaranteed to produce a Smi (note that an optimization would be to
        //      use UnsafeSmiTagInt32 in that case as well, but that's future work).
        //      Note that for this case we're guaranteed that {force_heap_number}
        //      will be false: if a node's type didn't contain Smi, then the graph
        //      builder would have emitted an unconditional deopt rather than a Smi
        //      check.
        //
        // 2. If the graph builder had HeapNumber/HeapObject type for this Phi at this
        //    point:
        //
        //   a. Either the Phi had HeapNum/HeapObj inputs (if it got untagged it means
        //      HeapNumber rather than HeapObject). {force_heap_number} below will be
        //      true, and we'll pass ForceHeapNumber to all conversions.
        //
        //   b. Or, we've seen a CheckHeapObject earlier, except that we don't have
        //      any special rule for "UpdateNodePhiInput(CheckHeapObject" which means
        //      that we'll call ensure_phi_tagged on the input of the CheckHeapObject
        //      already, and that if this produed a Smi back then then the
        //      CheckHeapObject will have failed, but if it succeeded it means that it
        //      produced a HeapObject back then, and we're guaranteed to thus also
        //      produce a HeapNumber now.
        //      Note that this is also something that we could optimize: we could
        //      lower CheckHeapObject(Phi) to something that deopts (or not) without
        //      having to retag the Phi. However, the only reason to check for
        //      HeapObjectness should be to store an object into a HeapObject field,
        //      or at least because we require a Tagged version of the object, and
        //      given that Phi untagging doesn't insert redundant tagging thanks to
        //      the {phi_taggings} SnapshotTable, optimizing CheckHeapObject would
        //      just mean that we emit the tagged conversion later, which doesn't
        //      really make anything better.
        //
        // 3. Or, the graph builder didn't care about Sminess/HeapObjectness of this
        //    Phi, and so we can retag the phi however we want here. If possible,
        //    we'll use CanonicalizeSmi in that case.

        let kind = Self::get_retagging_kind_for_phi(this, phi);
        // We didn't already Tag {phi} on the current path; creating this tagging now.
        let tagged: *mut ValueNode = match ValueNode::value_representation(phi as *const ValueNode) {
            ValueRepresentation::Float64 => {
                if matches!(kind, RetaggingKind::Smi) {
                    Self::add_new_node_no_input_conversion::<UnsafeSmiTagFloat64>(
                        this,
                        block,
                        pos,
                        initializer_list::<*mut ValueNode> {
                            __begin: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size: 1,
                        },
                    ) as *mut ValueNode
                } else {
                    Self::add_new_node_no_input_conversion_2::<NumberConversionMode, Float64ToTagged>(
                        this,
                        block,
                        pos,
                        initializer_list::<*mut ValueNode> {
                            __begin: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size: 1,
                        },
                        &mut mode_for_retagging_kind(kind),
                    ) as *mut ValueNode
                }
            }
            ValueRepresentation::HoleyFloat64 => {
                if matches!(kind, RetaggingKind::Smi) {
                    Self::add_new_node_no_input_conversion::<UnsafeSmiTagHoleyFloat64>(
                        this,
                        block,
                        pos,
                        initializer_list::<*mut ValueNode> {
                            __begin: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size: 1,
                        },
                    ) as *mut ValueNode
                } else {
                    Self::add_new_node_no_input_conversion_2::<NumberConversionMode, HoleyFloat64ToTagged>(
                        this,
                        block,
                        pos,
                        initializer_list::<*mut ValueNode> {
                            __begin: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size: 1,
                        },
                        &mut mode_for_retagging_kind(kind),
                    ) as *mut ValueNode
                }
            }
            ValueRepresentation::Int32 => {
                if matches!(kind, RetaggingKind::Smi) {
                    Self::add_new_node_no_input_conversion::<UnsafeSmiTagInt32>(
                        this,
                        block,
                        pos,
                        initializer_list::<*mut ValueNode> {
                            __begin: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size: 1,
                        },
                    ) as *mut ValueNode
                } else {
                    Self::add_new_node_no_input_conversion_2::<NumberConversionMode, Int32ToNumber>(
                        this,
                        block,
                        pos,
                        initializer_list::<*mut ValueNode> {
                            __begin: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size: 1,
                        },
                        &mut mode_for_retagging_kind(kind),
                    ) as *mut ValueNode
                }
            }
            ValueRepresentation::Tagged
            | ValueRepresentation::Uint32
            | ValueRepresentation::IntPtr
            | ValueRepresentation::RawPtr
            | ValueRepresentation::None => unreachable!(),
        };
        if predecessor_index.base.base.base.base.base.has_value() {
            // We inserted the new tagging node in a predecessor of the current block,
            // so we shouldn't update the snapshot table for the current block (and we
            // can't update it for the predecessor either since its snapshot is sealed).
            return tagged;
        }
        if Self::has_key(this, phi) {
            // The Key already existed, but wasn't set on the current path.
            <SnapshotTable<*mut ValueNode>>::set_value_node(
                &raw mut (*this).phi_taggings,
                Self::get_key(this, phi),
                tagged,
            );
        } else {
            // The Key didn't already exist, so we create it now.
            let key = <SnapshotTable<*mut ValueNode>>::new_key::<32>(
                &raw mut (*this).phi_taggings,
                std::ptr::null_mut::<ValueNode>(),
            );
            Self::set_key(this, phi, key);
            <SnapshotTable<*mut ValueNode>>::set_value_node(&raw mut (*this).phi_taggings, key, tagged);
        }
        tagged
    }

    /// If {block} is the start of a loop header, fix_loop_phis_backedge inserts the
    /// necessary tagging on the backedge of the loop Phis of the loop header.
    /// Additionally, if {block} contains untagged loop phis whose backedges have
    /// been updated to Identity, fix_loop_phis_backedge unwraps those Identity.
    pub unsafe fn fix_loop_phis_backedge(this: *mut Self, block: *mut BasicBlock) {
        // TODO(dmercadier): it would be interesting to compute a fix point for loop
        // phis, or at least to go over the loop header twice.
        if !BasicBlock::has_phi(block) {
            return;
        }
        let range = BasicBlock::phis(block);
        let mut begin = <ThreadedListBase<Phi>>::begin(range);
        let end = <ThreadedListBase<Phi>>::end(range);
        while !begin.eq(end) {
            let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin);
            let backedge_index = Phi::backedge_index(phi);
            let backedge = Phi::backedge(phi);
            if matches!(ValueNode::value_representation(phi as *const ValueNode), ValueRepresentation::Tagged) {
                // If the backedge is a Phi that was untagged, but {phi} is tagged, then
                // we need to retag the backedge.

                // Identity nodes are used to replace outdated untagging nodes after a phi
                // has been untagged. Here, since the backedge was initially tagged, it
                // couldn't have been such an untagging node, so it shouldn't be an
                // Identity node now.
                if !matches!(ValueNode::value_representation(backedge), ValueRepresentation::Tagged) {
                    // Since all Phi inputs are initially tagged, the fact that the backedge
                    // is not tagged means that it's a Phi that we recently untagged.
                    NodeBase::change_input(
                        &raw mut (*phi).base.base,
                        backedge_index,
                        Self::ensure_phi_tagged(
                            this,
                            NodeBase::cast::<Phi>(&raw mut (*backedge).base.base),
                            MaglevReducerMaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer),
                            BasicBlockPosition::end(),
                            /* state */ std::ptr::null::<ProcessingState>(),
                            optional::<i32>::from_nullopt_t_nullopt_t(/* predecessor_index */ NULLOPT),
                        ),
                    );
                }
            } else {
                // If {phi} was untagged and its backedge became Identity, then we need to
                // unwrap it.
                if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(&raw const (*backedge).base.base) {
                    // {backedge} should have the same representation as {phi}, although if
                    // {phi} has holey_float64 representation, the backedge is allowed to
                    // have Float64 representation rather than holey_float64.
                    NodeBase::change_input(
                        &raw mut (*phi).base.base,
                        backedge_index,
                        NodeBase::input(&raw mut (*backedge).base.base, 0).node(),
                    );
                }
            }
            <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin);
        }
    }

    pub unsafe fn add_new_node_no_input_conversion_change_int32_to_float64(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut ChangeInt32ToFloat64 {
        MaglevReducerMaglevPhiRepresentationSelector::set_new_node_position(&raw mut (*this).reducer, pos);
        let new_node: *mut ChangeInt32ToFloat64 = if block
            == MaglevReducerMaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer)
        {
            MaglevReducerMaglevPhiRepresentationSelector::add_new_node_no_input_conversion_change_int32_to_float64_value_node(&raw mut (*this).reducer, inputs)
        } else {
            MaglevReducerMaglevPhiRepresentationSelector::add_unbuffered_new_node_no_input_conversion_change_int32_to_float64(&raw mut (*this).reducer, block, inputs)
        };
        new_node
    }

    pub unsafe fn add_new_node_no_input_conversion_checked_float64_to_int32(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut CheckedFloat64ToInt32 {
        MaglevReducerMaglevPhiRepresentationSelector::set_new_node_position(&raw mut (*this).reducer, pos);
        let new_node: *mut CheckedFloat64ToInt32 = if block
            == MaglevReducerMaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer)
        {
            MaglevReducerMaglevPhiRepresentationSelector::add_new_node_no_input_conversion_checked_float64_to_int32(
                &raw mut (*this).reducer,
                inputs,
            )
        } else {
            MaglevReducerMaglevPhiRepresentationSelector::add_unbuffered_new_node_no_input_conversion_checked_float64_to_int32(&raw mut (*this).reducer, block, inputs)
        };
        new_node
    }

    pub unsafe fn prepare_phi_taggings(this: *mut Self, old_block: *mut BasicBlock, mut new_block: *const BasicBlock) {
        // Sealing and saving current snapshot
        if <SnapshotTable<*mut ValueNode>>::is_sealed(&raw mut (*this).phi_taggings) {
            <SnapshotTable<*mut ValueNode>>::start_new_snapshot_initializer_list::<NoChangeCallback>(
                &raw mut (*this).phi_taggings,
                initializer_list::<SnapshotTableSnapshot<*mut ValueNode>>::new(),
                &NoChangeCallback { _empty: 0 },
            );
            return;
        }
        raw_hash_set::<FlatHashMapPolicySnapshotTableSnapshotU32>::emplace::<
            *mut u32,
            SnapshotTableSnapshot<*mut ValueNode>,
            u32,
            SnapshotTableSnapshot<*mut ValueNode>,
        >(
            &raw mut (*this).snapshots.base.base,
            &mut BasicBlock::id(old_block),
            &mut <SnapshotTable<*mut ValueNode>>::seal(&raw mut (*this).phi_taggings),
        );
        // Setting up new snapshot
        ZoneVector::<SnapshotTableSnapshot<*mut ValueNode>>::clear(&raw mut (*this).predecessors);
        let mut is_eager_maglev = !MaglevCompilationInfo::is_turbolev(Graph::compilation_info((*this).graph))
            && !(*V8_FLAGS.p()).maglev_non_eager_inlining.to_bool();
        let get_predecessor_snapshot = MaglevPhiRepresentationSelectorPreparePhiTaggingsClosure_2 {
            is_eager_maglev: &raw mut is_eager_maglev,
            new_block: &raw mut new_block,
            this_: this,
        };
        if !BasicBlock::is_merge_block(new_block) {
            // A single predecessor, no merge required, we just reuse its snapshot.
            ZoneVector::<SnapshotTableSnapshot<*mut ValueNode>>::push_back_move(
                &raw mut (*this).predecessors,
                &mut MaglevPhiRepresentationSelectorPreparePhiTaggingsClosure_2::call(
                    &raw const get_predecessor_snapshot,
                    BasicBlock::predecessor(new_block),
                ),
            );
        } else if BasicBlock::is_loop(new_block) {
            if !MergePointInterpreterFrameState::is_resumable_loop(BasicBlock::state(new_block)) {
                // Non-resumable loops have a single forward edge that dominates the loop;
                // we can thus just use it as the initial snapshot for the loop.
                let forward_predecessor_index: i32 = 0;
                ZoneVector::<SnapshotTableSnapshot<*mut ValueNode>>::push_back_move(
                    &raw mut (*this).predecessors,
                    &mut MaglevPhiRepresentationSelectorPreparePhiTaggingsClosure_2::call(
                        &raw const get_predecessor_snapshot,
                        BasicBlock::predecessor_at(new_block, forward_predecessor_index),
                    ),
                );
            } else {
                // ... while resumable loops can be entered without going through the
                // header. In that case we don't even attempt to reuse taggings from the
                // predecessors and just start fresh. We're thus leaving {predecessors}
                // empty here.
            }
        } else {
            // A regular merge, we'll create Phis for Keys that have a value in all
            // predecessors.
            let mut i: i32 = 0;
            while i < BasicBlock::predecessor_count(new_block) {
                ZoneVector::<SnapshotTableSnapshot<*mut ValueNode>>::push_back_move(
                    &raw mut (*this).predecessors,
                    &mut MaglevPhiRepresentationSelectorPreparePhiTaggingsClosure_2::call(
                        &raw const get_predecessor_snapshot,
                        BasicBlock::predecessor_at(new_block, i),
                    ),
                );
                i += 1;
            }
        }
        let merge_taggings =
            MaglevPhiRepresentationSelectorPreparePhiTaggingsClosure { new_block: &raw mut new_block, this_: this };
        <SnapshotTable<*mut ValueNode>>::start_new_snapshot_with_change_callback::<
            MaglevPhiRepresentationSelectorPreparePhiTaggingsClosure,
            NoChangeCallback,
            (),
        >(
            &raw mut (*this).phi_taggings,
            vector_of::<ZoneVector<SnapshotTableSnapshot<*mut ValueNode>>, SnapshotTableSnapshot<*mut ValueNode>>(
                &raw mut (*this).predecessors,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_taggings,
            &NoChangeCallback { _empty: 0 },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPhiRepresentationSelectorPreparePhiTaggingsClosure_2 {
    pub is_eager_maglev: *mut bool,
    pub new_block: *mut *const BasicBlock,
    pub this_: *mut MaglevPhiRepresentationSelector,
}

impl MaglevPhiRepresentationSelectorPreparePhiTaggingsClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, pred: *mut BasicBlock) -> SnapshotTableSnapshot<*mut ValueNode> {
        check_not_null!(pred, c"(pred) != nullptr");
        check!(!BasicBlock::is_dead(pred), c"!pred->is_dead()");
        if *(*this).is_eager_maglev {
            check_lt_2!(BasicBlock::id(pred), BasicBlock::id(*(*this).new_block), c"pred->id() < new_block->id()");
        }
        check!(
            raw_hash_set::<FlatHashMapPolicySnapshotTableSnapshotU32>::contains::<
                u32,
                MapSlotTypeSnapshotTableSnapshotU32,
                PairU32ConstSnapshotTableSnapshot,
                FlatHashMapPolicyBase,
                Hash<u32>,
            >(&raw const (*(*this).this_).snapshots.base.base, &BasicBlock::id(pred)),
            c"snapshots_.contains(pred->id())"
        );
        *RawHashMapFlatHashMapPolicy::<FlatHashMapPolicySnapshotTableSnapshotU32>::at(
            &raw mut (*(*this).this_).snapshots.base,
            &BasicBlock::id(pred),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPhiRepresentationSelectorPreparePhiTaggingsClosure {
    pub new_block: *mut *const BasicBlock,
    pub this_: *mut MaglevPhiRepresentationSelector,
}

impl MaglevPhiRepresentationSelectorPreparePhiTaggingsClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey<*mut ValueNode, NoKeyData>,
        predecessors: ConstVector<*mut ValueNode>,
    ) -> *mut ValueNode {
        for node in rt::values(predecessors.begin(), predecessors.end()) {
            if node.is_null() {
                // There is a predecessor that doesn't have this Tagging, so we'll
                // return nullptr, and if we need it in the future, we'll have to
                // recreate it. An alternative would be to eagerly insert this Tagging
                // in all of the other predecesors, but it's possible that it's not used
                // anymore or not on all future path, so this could also introduce
                // unnecessary tagging.
                return std::ptr::null_mut::<ValueNode>();
            }
        }
        // Only non-loop merge blocks should require Phis.
        // We create a Phi to merge all of the existing taggings.
        let predecessor_count = BasicBlock::predecessor_count(*(*this).new_block);
        let phi = NodeBase::make_usize_usize_3::<
            *mut MergePointInterpreterFrameState,
            Register,
            Phi,
            { NodeBase::OPCODE_OF_PHI as u16 },
        >(
            MaglevPhiRepresentationSelector::zone((*this).this_),
            predecessor_count as usize,
            &mut BasicBlock::state(*(*this).new_block),
            &mut Register::new(Register::INVALID_INDEX),
        );
        for i in 0..predecessor_count {
            NodeBase::set_input(&raw mut (*phi).base.base, i, *predecessors.index(i as usize));
        }
        if MaglevReducerMaglevPhiRepresentationSelector::has_graph_labeller(&raw const (*(*this).this_).reducer) {
            MaglevReducerMaglevPhiRepresentationSelector::register_node(
                &raw mut (*(*this).this_).reducer,
                &raw mut (*phi).base.base,
            );
        }
        BasicBlock::add_phi(*(*this).new_block, phi);
        phi as *mut ValueNode
    }
}

impl Call_2<*mut ValueNode, ()> for MaglevPhiRepresentationSelectorPreparePhiTaggingsClosure {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey<*mut ValueNode, NoKeyData>,
        predecessors: ConstVector<*mut ValueNode>,
    ) -> *mut ValueNode {
        MaglevPhiRepresentationSelectorPreparePhiTaggingsClosure::call(this, key, predecessors)
    }
}

impl MaglevPhiRepresentationSelector {
    pub unsafe fn emit_unconditional_deopt(
        this: *mut Self,
        node: *mut NodeBase,
        reason: DeoptimizeReason,
    ) -> ProcessResult {
        (*this).eager_deopt_frame = DeoptInfo::top_frame(NodeBase::eager_deopt_info(node) as *mut DeoptInfo);
        let result =
            MaglevReducerMaglevPhiRepresentationSelector::emit_unconditional_deopt(&raw mut (*this).reducer, reason);
        check!(result.base.is_done_with_abort(), c"result.IsDoneWithAbort()");
        ProcessResult::TruncateBlock
    }

    pub unsafe fn should_skip_untagging(this: *mut Self, phi: *mut Phi) -> bool {
        if (*V8_FLAGS.p()).maglev_untagged_phis_bisect_limit.to_i32() >= 0 {
            let current =
                AtomicBaseTrue::<i32>::post_inc(SHOULD_SKIP_UNTAGGING_COUNTER.p() as *mut AtomicBaseTrue<i32>, 0);
            if current >= (*V8_FLAGS.p()).maglev_untagged_phis_bisect_limit.to_i32() {
                if (*V8_FLAGS.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph) {
                    {
                        rt::temp!(t, StdoutStream);
                        let mut t_3 = rt::room!(Register);
                        rt::temp!(t_2, basic_string<i8>);
                        StdoutStream::construct(t.p());
                        basic_ostream::shl(
                            shl_string_2(
                                shl::<StdoutStream, 15>(
                                    shl_string_2(
                                        shl::<StdoutStream, 10>(
                                            shl_3::<StdoutStream, i32>(
                                                shl::<StdoutStream, 51>(
                                                    t.live(),
                                                    rt::literal(
                                                        b"[maglev-phi-untag-bisect] SKIPPING Untagging Phi #\0",
                                                    ),
                                                ),
                                                current,
                                            ),
                                            rt::literal(b" (owner: \0"),
                                        ),
                                        {
                                            Register::to_string(t_2.p(), {
                                                t_3 = Phi::owner(phi);
                                                &raw const t_3
                                            });
                                            t_2.live()
                                        },
                                    ),
                                    rt::literal(b") in function \0"),
                                ),
                                MaglevCompilationInfo::function_name(Graph::compilation_info((*this).graph)),
                            ) as *mut basic_ostream,
                            Some(endl),
                        );
                    }
                }
                return true;
            }
        }
        false
    }
}

pub static SHOULD_SKIP_UNTAGGING_COUNTER: rt::Global<AtomicI32> = rt::Global::zeroed();
