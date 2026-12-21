// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-phi-representation-selector.cc, src/maglev/maglev-phi-representation-selector.h

use std::marker::PhantomData;
use crate::include::v8_internal::{smi_values_are31_bits, smi_values_are32_bits};
use crate::lib::algorithm::find_2;
use crate::lib::atomic::{__atomic_base, atomic};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, OptionalOpProperties, optional_2};
use crate::lib::ostream::{ostream, print_str, shl, shl_2, shl_3, shl_4, shl_stdout_stream};
use crate::lib::string::string;
use crate::src::base::enum_set::{UseRepresentationSet, ValueRepresentationSet};
use crate::src::base::logging::{check, check_lt, check_not_null, unimplemented, unreachable, v8_fatal};
use crate::src::base::numbers::double::double_to_uint64;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{Vector, vector_of};
use crate::src::common::globals::SpeculationMode;
use crate::src::compiler::operator::OpShl;
use crate::src::compiler::turboshaft::snapshot_table::{
    MaybeSnapshot, NoChangeCallback, NoKeyData, SnapshotTable, SnapshotTableKey, SnapshotTableSnapshot,
};
use crate::src::copies::lib::ostream::{endl_plain, shl_string_2};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::PrintNodeLabel;
use crate::src::maglev::maglev_graph_processor::{BlockProcessResult, ProcessDead, ProcessResult, ProcessingState};
use crate::src::maglev::maglev_interpreter_frame_state::MergePointInterpreterFrameState;
use crate::src::maglev::maglev_ir::{
    AssumeType, BranchIfFloat64ToBooleanTrue, BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32ToBooleanTrue,
    BranchIfToBooleanTrue, ChangeFloat64ToHoleyFloat64, ChangeInt32ToFloat64, ChangeInt32ToHoleyFloat64,
    ChangeUint32ToFloat64, ChangeUint32ToHoleyFloat64, CheckFloat64IsSmi, CheckHoleyFloat64IsSmi,
    CheckHoleyFloat64NotHoleOrUndefined, CheckInt32IsSmi, CheckNumber, CheckSmi, CheckType, CheckedFloat64ToInt32,
    CheckedFloat64ToSmiSizedInt32, CheckedHoleyFloat64ToInt32, CheckedHoleyFloat64ToSmiSizedInt32,
    CheckedNumberOrOddballToFloat64, CheckedNumberOrOddballToHoleyFloat64, CheckedNumberOrOddballToUint8Clamped,
    CheckedNumberToFloat64, CheckedNumberToInt32, CheckedSmiSizedInt32, CheckedSmiUntag, CheckpointedJump, Dead,
    DeoptFrame, FixedInputNodeTMixin, Float64Constant, Float64ToBoolean, Float64ToString, Float64ToTagged,
    Float64ToUint8Clamped, HasProperties, HeapConstant, HoleyFloat64ToTagged, Identity, InputRepresentations,
    Int32ToBoolean, Int32ToNumber, Int32ToString, Int32ToUint8Clamped, JumpLoop, New, NewWithElementsKind, NodeBase,
    NodeTMixin, NumberConversionMode, NumberToString, Opcode, Phi, RootConstant, SmiConstant, ToBoolean,
    ToBooleanLogicalNot, TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32,
    TruncateFloat64ToInt32, TruncateHoleyFloat64AsSafeIntToInt32, TruncateHoleyFloat64ToInt32, TruncateUint32ToInt32,
    TruncateUnsafeNumberOrOddballToInt32, UnsafeFloat64ToInt32, UnsafeHoleyFloat64ToFloat64, UnsafeHoleyFloat64ToInt32,
    UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64, UnsafeSmiTagInt32, UnsafeSmiUntag,
    UseRepresentation, ValueNode, ValueRepresentation, is_constant_node, is_truncating_to_int32, opcode_to_string,
};
use crate::src::maglev::maglev_node_type::{
    NodeType, NodeTypeIsVariant, node_type, node_type_can_be, node_type_is, node_type_is_smi,
};
use crate::src::maglev::maglev_reducer::{
    AttachExtraInfoAndAddToGraph, BasicBlockPosition, MaglevReducerMaglevPhiRepresentationSelector,
};
use crate::src::numbers::conversions::{double_to_int32, is_int32_double};
use crate::src::roots::roots::RootIndex;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMapValueNodeSnapshotTableKey, ZoneAbslFlatHashSetPhi, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorPhiFlatHashMapPolicyHashEqEqValueNode, RawHashSetPhiFlatHashSetPolicy,
    RawHashSetValueNodeSnapshotTableKey,
};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::compiler::heap_refs::ObjectRef};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPhiRepresentationSelector {
    pub graph: Ptr<Graph>,
    pub reducer: MaglevReducerMaglevPhiRepresentationSelector,
    /// {phi_taggings} is a SnapshotTable containing mappings from untagged Phis
    /// to Tagged alternatives for those phis.
    pub phi_taggings: SnapshotTable<Ptr<ValueNode>>,
    /// {predecessors} is used during merging, but we use an instance variable for
    /// it, in order to save memory and not reallocate it for each merge.
    pub predecessors: ZoneVector<SnapshotTableSnapshot<Ptr<ValueNode>>>,
    /// The snapshots at the ends of the blocks visited so far, by the block's id.
    pub snapshots: ZoneVector<MaybeSnapshot<Ptr<ValueNode>>>,
    pub enable_truncated_int32_phis: bool,
    pub phi_keys: ZoneAbslFlatHashMapValueNodeSnapshotTableKey,
    /// Those that weren't tagged before this phase.
    pub originally_untagged_phis: ZoneAbslFlatHashSetPhi,
    pub eager_deopt_frame: Ptr<DeoptFrame>,
}

impl MaglevPhiRepresentationSelector {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.originally_untagged_phis.destroy();
        self.phi_keys.destroy();
        self.phi_taggings.destroy::<32, 32>();
        self.reducer.destroy();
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
    pub unsafe fn pre_process_graph(&self, graph: Ptr<Graph>) {
        if V8_FLAGS.trace_maglev_phi_untagging.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 34>(t, Ptr::new(rt::literal(b"\nMaglevPhiRepresentationSelector\n\0")));
        }
        self.m().graph = graph;
        // Nearly all Phis are tagged before this phase. Escape analysis however
        // makes Float64 Phis for the double fields of the objects that it removes.
        let range = graph.blocks();
        for block in rt::values(range.begin_mut(), range.end_mut()) {
            if !block.has_phi() {
                continue;
            }
            let range_2 = block.phis();
            let begin = range_2.begin_mut();
            let end = range_2.end_mut();
            while !begin.eq(end) {
                let phi = *begin.deref();
                if !phi.cast::<ValueNode>().is_tagged() {
                    RawHashSetPhiFlatHashSetPolicy::insert_value(&self.originally_untagged_phis, phi.p());
                }
                begin.inc();
            }
        }
    }

    #[inline]
    pub unsafe fn post_process_graph(&self, graph: Ptr<Graph>) {
        if V8_FLAGS.trace_maglev_phi_untagging.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 2>(t, Ptr::new(rt::literal(b"\n\0")));
        }
    }

    /// The visitor method is a no-op since phis are processed in
    /// PreProcessBasicBlock.
    #[inline]
    pub unsafe fn process(&self, node: Ptr<Phi>, p2: Ptr<ProcessingState>) -> ProcessResult { ProcessResult::Continue }

    #[inline]
    pub unsafe fn process_jump_loop(&self, node: Ptr<JumpLoop>, p2: Ptr<ProcessingState>) -> ProcessResult {
        self.m().eager_deopt_frame = node.eager_deopt_info_mut().top_frame_mut();
        self.fix_loop_phis_backedge(node.target());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_dead(&self, node: Ptr<Dead>, p2: Ptr<ProcessingState>) -> ProcessResult {
        ProcessResult::Remove
    }

    #[inline]
    pub unsafe fn process_node<NodeT: Copy, const N: usize, T: Copy>(
        &self,
        node: Ptr<NodeT>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult
    where
        FixedInputNodeTMixin<N, T, NodeT>: InputCount,
    {
        self.update_node_inputs_2::<_, N, T>(node, state)
    }

    #[inline]
    pub unsafe fn process_node_2<NodeT: Copy, const N: usize>(
        &self,
        node: Ptr<NodeT>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult
    where
        FixedInputNodeTMixin<N, NodeTMixin<ValueNode, NodeT>, NodeT>: InputCount,
    {
        self.update_node_inputs_3::<_, N>(node, state)
    }

    #[inline]
    pub unsafe fn process_node_5<NodeT: Copy, T: Copy>(
        &self,
        node: Ptr<NodeT>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult
    where
        Self: UpdateNodePhiInput<NodeT>,
    {
        self.update_node_inputs_5::<_, T>(node, state)
    }

    #[inline]
    pub unsafe fn process_node_3<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.update_node_inputs_4(node, state)
    }

    #[inline]
    pub unsafe fn process_node_4<NodeT: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.update_node_inputs(node, state)
    }

    /// Since this pass changes the representation of Phis, it makes some untagging
    /// operations outdated: if we've decided that a Phi should have Int32
    /// representation, then we don't need to do a CheckedSmiUntag before using
    /// it. UpdateNodeInputs(n) removes such untagging from {n}'s input (and insert
    /// new conversions if needed, from Int32 to Float64 for instance).
    #[inline]
    pub unsafe fn update_node_inputs<UntaggingNodeT: Copy>(
        &self,
        node: Ptr<UntaggingNodeT>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        if node.cast::<NodeBase>().input_mut(0).node().is::<{ NodeBase::OPCODE_OF_PHI as u16 }>()
            && !matches!(
                node.cast::<NodeBase>().input_mut(0).node().value_representation(),
                ValueRepresentation::Tagged
            )
        {
            // DCHECK_EQ(node->input_count(), 1);
            // This untagging conversion is outdated, since its input has been
            // untagged. Depending on the conversion, it might need to be replaced
            // by another untagged->untagged conversion, or it might need to be
            // removed altogether (or rather, replaced by an identity node).
            return self.update_untagging_of_phi(
                (*node.cast::<NodeBase>().input_mut(0).node()).cast_mut::<Phi>(),
                (*node.cast::<NodeBase>()).cast_mut::<ValueNode>(),
                state,
            );
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn update_node_inputs_2<NodeT: Copy, const N: usize, T: Copy>(
        &self,
        node: Ptr<NodeT>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult
    where
        FixedInputNodeTMixin<N, T, NodeT>: InputCount,
    {
        self.update_non_untagging_node_inputs::<_, N, T>(node, state)
    }

    #[inline]
    pub unsafe fn update_node_inputs_3<NodeT: Copy, const N: usize>(
        &self,
        node: Ptr<NodeT>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult
    where
        FixedInputNodeTMixin<N, NodeTMixin<ValueNode, NodeT>, NodeT>: InputCount,
    {
        self.update_non_untagging_node_inputs_2::<_, N>(node, state)
    }

    #[inline]
    pub unsafe fn update_node_inputs_5<NodeT: Copy, T: Copy>(
        &self,
        node: Ptr<NodeT>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult
    where
        Self: UpdateNodePhiInput<NodeT>,
    {
        self.update_non_untagging_node_inputs_4::<_, T>(node, state)
    }

    #[inline]
    pub unsafe fn update_node_inputs_4<NodeT: Copy>(
        &self,
        node: Ptr<NodeT>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.update_non_untagging_node_inputs_3(node, state)
    }

    #[inline]
    pub unsafe fn update_non_untagging_node_inputs<NodeT: Copy, const N: usize, T: Copy>(
        &self,
        node: Ptr<NodeT>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult
    where
        FixedInputNodeTMixin<N, T, NodeT>: InputCount,
    {
        // It would be bad to re-tag the input of an untagging node, so this
        // function should never be called on untagging nodes.
        let mut i: i32 = 0;
        while i < <FixedInputNodeTMixin<N, T, NodeT> as InputCount>::input_count(
            &node.cast::<FixedInputNodeTMixin<N, T, NodeT>>(),
        ) as i32
        {
            'next: {
                let input = node.cast::<NodeBase>().input_mut(i).node();
                if input.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
                    // Bypassing the identity
                    node.cast::<NodeBase>().change_input(i, input.input_mut(0).node());
                } else {
                    let phi = input.try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
                    if !phi.is_null() {
                        // The nodes that use these Phis have always used them untagged.
                        if self.originally_untagged_phis.contains::<Ptr<Phi>, Ptr<Phi>>(phi.p()) {
                            break 'next;
                        }
                        // If the input is a Phi and it was used without any untagging, then
                        // we need to retag it (with some additional checks/changes for some
                        // nodes, cf the overload of UpdateNodePhiInput).
                        let result = self.update_node_phi_input_node_base(node.cast(), phi, i, state);
                        if !matches!(result, ProcessResult::Continue) {
                            return result;
                        }
                    }
                }
            }
            i += 1;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn update_non_untagging_node_inputs_2<NodeT: Copy, const N: usize>(
        &self,
        node: Ptr<NodeT>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult
    where
        FixedInputNodeTMixin<N, NodeTMixin<ValueNode, NodeT>, NodeT>: InputCount,
    {
        // It would be bad to re-tag the input of an untagging node, so this
        // function should never be called on untagging nodes.
        let mut i: i32 = 0;
        while i < <FixedInputNodeTMixin<N, NodeTMixin<ValueNode, NodeT>, NodeT> as InputCount>::input_count(
            &node.cast::<FixedInputNodeTMixin<N, NodeTMixin<ValueNode, NodeT>, NodeT>>(),
        ) as i32
        {
            'next: {
                let input = node.cast::<NodeBase>().input_mut(i).node();
                if input.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
                    // Bypassing the identity
                    node.cast::<NodeBase>().change_input(i, input.input_mut(0).node());
                } else {
                    let phi = input.try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
                    if !phi.is_null() {
                        // The nodes that use these Phis have always used them untagged.
                        if self.originally_untagged_phis.contains::<Ptr<Phi>, Ptr<Phi>>(phi.p()) {
                            break 'next;
                        }
                        // If the input is a Phi and it was used without any untagging, then
                        // we need to retag it (with some additional checks/changes for some
                        // nodes, cf the overload of UpdateNodePhiInput).
                        let result = self.update_node_phi_input_node_base(node.cast(), phi, i, state);
                        if !matches!(result, ProcessResult::Continue) {
                            return result;
                        }
                    }
                }
            }
            i += 1;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn update_non_untagging_node_inputs_4<NodeT: Copy, T: Copy>(
        &self,
        node: Ptr<NodeT>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult
    where
        Self: UpdateNodePhiInput<NodeT>,
    {
        // It would be bad to re-tag the input of an untagging node, so this
        // function should never be called on untagging nodes.
        let mut i: i32 = 0;
        while i < node.cast::<FixedInputNodeTMixin<1, T, NodeT>>().input_count() as i32 {
            'next: {
                let input = node.cast::<NodeBase>().input_mut(i).node();
                if input.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
                    // Bypassing the identity
                    node.cast::<NodeBase>().change_input(i, input.input_mut(0).node());
                } else {
                    let phi = input.try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
                    if !phi.is_null() {
                        // The nodes that use these Phis have always used them untagged.
                        if self.originally_untagged_phis.contains::<Ptr<Phi>, Ptr<Phi>>(phi.p()) {
                            break 'next;
                        }
                        // If the input is a Phi and it was used without any untagging, then
                        // we need to retag it (with some additional checks/changes for some
                        // nodes, cf the overload of UpdateNodePhiInput).
                        let result =
                            <Self as UpdateNodePhiInput<NodeT>>::update_node_phi_input(self, node, phi, i, state);
                        if !matches!(result, ProcessResult::Continue) {
                            return result;
                        }
                    }
                }
            }
            i += 1;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn update_non_untagging_node_inputs_3<NodeT: Copy>(
        &self,
        node: Ptr<NodeT>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // It would be bad to re-tag the input of an untagging node, so this
        // function should never be called on untagging nodes.
        let mut i: i32 = 0;
        while i < node.cast::<NodeBase>().input_count() {
            'next: {
                let input = node.cast::<NodeBase>().input_mut(i).node();
                if input.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
                    // Bypassing the identity
                    node.cast::<NodeBase>().change_input(i, input.input_mut(0).node());
                } else {
                    let phi = input.try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
                    if !phi.is_null() {
                        // The nodes that use these Phis have always used them untagged.
                        if self.originally_untagged_phis.contains::<Ptr<Phi>, Ptr<Phi>>(phi.p()) {
                            break 'next;
                        }
                        // If the input is a Phi and it was used without any untagging, then
                        // we need to retag it (with some additional checks/changes for some
                        // nodes, cf the overload of UpdateNodePhiInput).
                        let result = self.update_node_phi_input_node_base(node.cast(), phi, i, state);
                        if !matches!(result, ProcessResult::Continue) {
                            return result;
                        }
                    }
                }
            }
            i += 1;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn add_new_node_no_input_conversion_at_block_end<NodeT: Copy, const N: usize, const M: u16>(
        &self,
        block: Ptr<BasicBlock>,
        inputs: initializer_list<Ptr<ValueNode>>,
    ) -> Ptr<NodeT>
    where
        NodeT: HasProperties + New + InputRepresentations,
        MaglevReducerMaglevPhiRepresentationSelector: AttachExtraInfoAndAddToGraph<NodeT>,
    {
        self.add_new_node_no_input_conversion::<NodeT, N, M>(block, BasicBlockPosition::end(), inputs)
    }

    #[inline]
    pub unsafe fn add_new_node_no_input_conversion_at_block_end_node_type<NodeT: Copy, const N: usize, const M: u16>(
        &self,
        block: Ptr<BasicBlock>,
        inputs: initializer_list<Ptr<ValueNode>>,
        args: Ptr<NodeType>,
    ) -> Ptr<NodeT>
    where
        NodeT: HasProperties + NewWithElementsKind<NodeType> + InputRepresentations,
        MaglevReducerMaglevPhiRepresentationSelector: AttachExtraInfoAndAddToGraph<NodeT>,
    {
        self.add_new_node_no_input_conversion_2::<NodeT, NodeType, N, M>(block, BasicBlockPosition::end(), inputs, args)
    }

    pub unsafe fn get_replacement_for_phi_input_conversion<NodeT: Copy, const N: u16>(
        &self,
        input: Ptr<ValueNode>,
        phi: Ptr<Phi>,
        input_index: u32,
    ) -> Ptr<ValueNode>
    where
        NodeT: HasProperties + New + InputRepresentations,
        MaglevReducerMaglevPhiRepresentationSelector: AttachExtraInfoAndAddToGraph<NodeT>,
    {
        // DCHECK(!input->Is<Identity>());
        if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
            rt::object!(t = StdoutStream::construct());
            shl_4(
                shl::<_, 35>(
                    shl::<_, 2>(
                        shl_3::<_, Ptr<PrintNodeLabel>>(
                            shl::<_, 3>(
                                shl_2(shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))), input_index),
                                Ptr::new(rt::literal(b" (\0")),
                            ),
                            Ptr::to(&mut PrintNodeLabel::new(input.base.base.p())),
                        ),
                        Ptr::new(rt::literal(b")\0")),
                    ),
                    Ptr::new(rt::literal(b": Replacing old conversion with a \0")),
                ),
                opcode_to_string(Opcode::from_raw(N)),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        self.add_new_node_no_input_conversion_at_block_end::<NodeT, 0, N>(
            phi.predecessor_at(input_index as i32),
            initializer_list::of(&[input]),
        )
        .cast()
    }

    pub unsafe fn add_new_node_no_input_conversion<NodeT: Copy, const N: usize, const M: u16>(
        &self,
        block: Ptr<BasicBlock>,
        pos: BasicBlockPosition,
        inputs: initializer_list<Ptr<ValueNode>>,
    ) -> Ptr<NodeT>
    where
        NodeT: HasProperties + New + InputRepresentations,
        MaglevReducerMaglevPhiRepresentationSelector: AttachExtraInfoAndAddToGraph<NodeT>,
    {
        self.reducer.set_new_node_position(pos);
        let new_node: Ptr<NodeT> = if block == self.reducer.current_block() {
            self.reducer.add_new_node_no_input_conversion_value_node::<NodeT, N, M>(inputs)
        } else {
            self.reducer.add_unbuffered_new_node_no_input_conversion::<NodeT, N, M>(block, inputs)
        };
        new_node
    }

    pub unsafe fn add_new_node_no_input_conversion_2<NodeT: Copy, Args0: Copy, const N: usize, const M: u16>(
        &self,
        block: Ptr<BasicBlock>,
        pos: BasicBlockPosition,
        inputs: initializer_list<Ptr<ValueNode>>,
        args: Ptr<Args0>,
    ) -> Ptr<NodeT>
    where
        NodeT: HasProperties + NewWithElementsKind<Args0> + InputRepresentations,
        MaglevReducerMaglevPhiRepresentationSelector: AttachExtraInfoAndAddToGraph<NodeT>,
    {
        self.reducer.set_new_node_position(pos);
        let new_node: Ptr<NodeT> = if block == self.reducer.current_block() {
            self.reducer.add_new_node_no_input_conversion_3::<NodeT, Args0, N, M, NodeT>(inputs, args)
        } else {
            self.reducer.add_unbuffered_new_node_no_input_conversion_2::<NodeT, Args0, N, M>(block, inputs, args)
        };
        new_node
    }

    #[inline]
    pub unsafe fn process_node_assume_type(&self, node: Ptr<AssumeType>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.update_node_inputs_assume_type(node, state)
    }

    #[inline]
    // DCHECK(can_eager_deopt());
    pub unsafe fn get_deopt_frame_for_eager_deopt(&self) -> Ptr<DeoptFrame> { self.eager_deopt_frame }

    #[inline]
    pub unsafe fn update_node_inputs_assume_type(
        &self,
        node: Ptr<AssumeType>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.update_non_untagging_node_inputs_assume_type(node, state)
    }

    #[inline]
    pub unsafe fn update_non_untagging_node_inputs_assume_type(
        &self,
        node: Ptr<AssumeType>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        // It would be bad to re-tag the input of an untagging node, so this
        // function should never be called on untagging nodes.
        let mut i: i32 = 0;
        while i < node.input_count() {
            'next: {
                let input = node.input_mut(i).node();
                if input.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
                    // Bypassing the identity
                    node.change_input(i, input.input_mut(0).node());
                } else {
                    let phi = input.try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
                    if !phi.is_null() {
                        // The nodes that use these Phis have always used them untagged.
                        if RawHashSetPhiFlatHashSetPolicy::contains::<Ptr<Phi>, Ptr<Phi>>(
                            &self.originally_untagged_phis,
                            phi.p(),
                        ) {
                            break 'next;
                        }
                        // If the input is a Phi and it was used without any untagging, then
                        // we need to retag it (with some additional checks/changes for some
                        // nodes, cf the overload of UpdateNodePhiInput).
                        let result = self.update_node_phi_input_assume_type(node, phi, i, state);
                        if !matches!(result, ProcessResult::Continue) {
                            return result;
                        }
                    }
                }
            }
            i += 1;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.graph.zone() }

    #[inline]
    pub unsafe fn has_key(&self, phi: Ptr<Phi>) -> bool {
        RawHashSetValueNodeSnapshotTableKey::contains::<
            Ptr<Phi>,
            map_slot_type<Ptr<Phi>, SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>,
        >(&self.phi_keys, phi.p())
    }

    #[inline]
    pub unsafe fn get_key(&self, phi: Ptr<Phi>) -> SnapshotTableKey<Ptr<ValueNode>, NoKeyData> {
        *raw_hash_map::<RawHashSetValueNodeSnapshotTableKey>::at(&self.phi_keys, phi.p())
    }

    #[inline]
    pub unsafe fn set_key(&self, mut phi: Ptr<Phi>, key: SnapshotTableKey<Ptr<ValueNode>, NoKeyData>) {
        *raw_hash_map::<RawHashSetValueNodeSnapshotTableKey>::index::<
            Ptr<Phi>,
            SnapshotTableKey<Ptr<ValueNode>, NoKeyData>,
            Ptr<Phi>,
            RawHashSetIteratorPhiFlatHashMapPolicyHashEqEqValueNode,
            Ptr<Ptr<Phi>>,
        >(&self.phi_keys, phi.p())
        .m() = key;
    }
}

impl rt::Destroy for MaglevPhiRepresentationSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevPhiRepresentationSelector) { MaglevPhiRepresentationSelector::destroy(&*this) }
}

rt::forward!(MaglevPhiRepresentationSelector as ProcessDead<Phi>: process(&self, node: Ptr<Phi>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process);
rt::forward!(MaglevPhiRepresentationSelector as ProcessDead<JumpLoop>: process(&self, node: Ptr<JumpLoop>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_jump_loop);
rt::forward!(MaglevPhiRepresentationSelector as ProcessDead<Dead>: process(&self, node: Ptr<Dead>, p2: Ptr<ProcessingState>) -> ProcessResult = Self::process_dead);

pub trait InputCount: Sized {
    unsafe fn input_count(&self) -> u16;
}

pub trait UpdateNodePhiInput<T>: Sized {
    unsafe fn update_node_phi_input(
        &self,
        node: Ptr<T>,
        phi: Ptr<Phi>,
        input_index: i32,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult;
}

pub unsafe fn print_untagging_kind(os: Ptr<ostream>, kind: UntaggingKind) -> Ptr<ostream> {
    match kind {
        UntaggingKind::None => print_str(os, c"None".p()),
        UntaggingKind::SmiConstant => print_str(os, c"SmiConstant".p()),
        UntaggingKind::HeapNumberConstant => print_str(os, c"HeapNumberConstant".p()),
        UntaggingKind::UndefinedConstant => print_str(os, c"UndefinedConstant".p()),
        UntaggingKind::Conversion => print_str(os, c"Conversion".p()),
        UntaggingKind::UntaggedPhi => print_str(os, c"UntaggedPhi".p()),
        UntaggingKind::KnownSmi => print_str(os, c"KnownSmi".p()),
        UntaggingKind::KnownNumber => print_str(os, c"KnownNumber".p()),
        UntaggingKind::SelfBackedge => print_str(os, c"SelfBackedge".p()),
        UntaggingKind::SpeculativePhiBackedge => print_str(os, c"SpeculativePhiBackedge".p()),
        UntaggingKind::SpeculativeAny => print_str(os, c"SpeculativeAny".p()),
        UntaggingKind::SpeculativeOSRValue => print_str(os, c"SpeculativeOSRValue".p()),
    }
}

rt::forward!(Ptr<ostream> as OpShl<UntaggingKind>: op_shl(os: Self, kind: UntaggingKind) -> Self = print_untagging_kind);

impl MaglevPhiRepresentationSelector {
    pub unsafe fn construct(&self, graph: Ptr<Graph>) {
        self.m().graph = graph;
        self.reducer.construct(self.p(), graph, Ptr::null());
        self.phi_taggings.construct(self.zone());
        self.m().predecessors = ZoneVector::<SnapshotTableSnapshot<Ptr<ValueNode>>>::new(self.zone());
        self.m().snapshots = ZoneVector::<MaybeSnapshot<Ptr<ValueNode>>>::new(self.zone());
        self.m().enable_truncated_int32_phis = graph.compilation_info().flags().enable_truncated_int32_phis;
        self.phi_keys.construct(self.zone(), 0);
        self.originally_untagged_phis.construct(self.zone(), 0);
        self.m().eager_deopt_frame = Ptr::null();
    }

    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        rt::dcheck!(!block.is_unreachable());
        let old_block = self.reducer.current_block();
        self.reducer.set_current_block(block);
        self.prepare_phi_taggings(old_block, block);
        if block.has_phi() {
            self.speculatively_untag_int32_loop_phis(block);
            let phis = block.phis();
            let mut first_retry = phis.begin_mut();
            let mut end_retry = first_retry;
            let mut any_change = false;
            let it = phis.begin_mut();
            while !{
                let a = phis.end_mut();
                it.eq(a)
            } {
                let phi = *it.deref();
                match self.process_phi(phi) {
                    ProcessPhiResult::None => {}
                    ProcessPhiResult::Changed => {
                        any_change = true;
                    }
                    ProcessPhiResult::RetryOnChange => {
                        if end_retry.eq(first_retry) {
                            first_retry = it;
                        }
                        end_retry = it;
                        end_retry.inc();
                    }
                }
                it.inc();
            }
            // Give it one more shot in case an earlier phi has a later one as input.
            if any_change {
                let it = first_retry;
                while !it.eq(end_retry) {
                    self.process_phi(*it.deref());
                    it.inc();
                }
            }
        }
        // This forces the newly added nodes to be revisited.
        self.reducer.flush_nodes_to_block();
        BlockProcessResult::Continue
    }

    pub unsafe fn can_hoist_untagging_to(&self, block: Ptr<BasicBlock>) -> bool {
        if {
            rt::object!(SmallVector<Ptr<BasicBlock>, 2>, t = block.successors());
            t.size() != 1
        } {
            return false;
        }
        let next: Ptr<BasicBlock> = {
            rt::object!(SmallVector<Ptr<BasicBlock>, 2>, t = block.successors());
            *t.index_mut(0)
        };
        // A stateless successor is a peeled loop-header clone, never an edge-split.
        rt::dcheck!(!!next.has_state() || !next.is_edge_split_block());
        // To be able to hoist above resumable loops we would have to be able to
        // convert during resumption.
        !next.has_state() || !next.state().is_resumable_loop()
    }

    pub unsafe fn process_phi(&self, node: Ptr<Phi>) -> ProcessPhiResult {
        if !node.cast::<ValueNode>().is_tagged() {
            // Escape analysis made this Phi (see {originally_untagged_phis}). Its
            // inputs can be untagging nodes that this phase has replaced by Identities,
            // which aren't in the graph anymore. {fix_loop_phis_backedge} does the same
            // for backedges.
            let mut i: i32 = 0;
            while i < node.input_count() {
                let input = node.input_node_mut(i);
                if input.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
                    node.change_input(i, input.unwrap_identities_mut());
                }
                i += 1;
            }
            return ProcessPhiResult::None;
        }
        if node.is_exception_phi() {
            // Exception phis have no inputs (or, at least, none accessible through
            // `node->input(...)`), so we don't know if the inputs could be untagged or
            // not, so we just keep those Phis tagged.
            return ProcessPhiResult::None;
        }
        if node.input_count() == 1 {
            // Later passes unwrap single-input Phis to their input, so uses/deopt
            // frames may already bypass this Phi while earlier uses still point to it.
            // Keep it tagged so its representation cannot diverge from its input's.
            self.ensure_phi_inputs_tagged(node);
            return ProcessPhiResult::None;
        }
        if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
            rt::object!(t = StdoutStream::construct());
            shl_3::<_, Ptr<PrintNodeLabel>>(
                shl::<_, 28>(t, Ptr::new(rt::literal(b"Considering for untagging: \0"))),
                Ptr::to(&mut PrintNodeLabel::new(node.base.base.p())),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        // {input_mask} represents the ValueRepresentation that {node} could have,
        // based on the ValueRepresentation of its inputs.
        let input_reprs = ValueRepresentationSet::new();
        rt::object!(SmallVector<UntaggingKind, 8>, untagging_kinds = <SmallVector<UntaggingKind, 8>>::construct());
        untagging_kinds.resize_with_initial_value(node.input_count() as usize, Ptr::to(&mut UntaggingKind::None));
        let mut has_tagged_phi_input = false;
        let mut has_float64_constant_input = false;
        let mut i: i32 = 0;
        'outer: while i < node.input_count() {
            'next: {
                let input = node.input_mut(i).node();
                if input.is::<{ NodeBase::OPCODE_OF_SMI_CONSTANT as u16 }>() {
                    // Could be any representation. We treat such inputs as Int32, since we
                    // later allow ourselves to promote Int32 to Float64 if needed (but we
                    // never downgrade Float64 to Int32, as it could cause deopt loops).
                    input_reprs.add(ValueRepresentation::Int32);
                    *untagging_kinds.index_mut(i as usize).m() = UntaggingKind::SmiConstant;
                } else if input.is::<{ NodeBase::OPCODE_OF_FLOAT64_CONSTANT as u16 }>() {
                    // TODO(victorgomes): maybe we should check if the float64 constant is
                    // actually an integer and treat it as such.
                    has_float64_constant_input = true;
                    input_reprs.add(ValueRepresentation::Float64);
                    *untagging_kinds.index_mut(i as usize).m() = UntaggingKind::KnownNumber;
                } else {
                    let constant = input.try_cast_mut::<HeapConstant, { NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>();
                    if !constant.is_null() {
                        if constant.object().is_heap_number() {
                            has_float64_constant_input = true;
                            input_reprs.add(ValueRepresentation::Float64);
                            *untagging_kinds.index_mut(i as usize).m() = UntaggingKind::HeapNumberConstant;
                        } else if constant.object().is_undefined() {
                            // 'undefined' can flow into a holey_float64 phi as the undefined NaN
                            // pattern, which retagging and deopt materialization convert back to
                            // 'undefined'.
                            input_reprs.add(ValueRepresentation::HoleyFloat64);
                            *untagging_kinds.index_mut(i as usize).m() = UntaggingKind::UndefinedConstant;
                        } else {
                            // Not a HeapConstant that we can untag.
                            input_reprs.remove_all();
                            break 'outer;
                        }
                    } else if input.is::<{ NodeBase::OPCODE_OF_ROOT_CONSTANT as u16 }>()
                        && matches!((*input).cast_mut::<RootConstant>().index(), RootIndex::UndefinedValue)
                    {
                        // Same as HeapConstant 'undefined' above.
                        input_reprs.add(ValueRepresentation::HoleyFloat64);
                        *untagging_kinds.index_mut(i as usize).m() = UntaggingKind::UndefinedConstant;
                    } else if input.is_conversion() || input.is::<{ NodeBase::OPCODE_OF_RETURNED_VALUE as u16 }>() {
                        rt::dcheck!(NodeBase::input_count(&*input) == 1);
                        // The graph builder tags all Phi inputs, so this conversion should
                        // produce a tagged value.
                        rt::dcheck!(input.is_tagged());
                        // If we want to untag {node}, then we'll drop the conversion and use its
                        // input instead.
                        let unwrapped_conv_input = input.input_mut(0).node().unwrap_identities_mut();
                        input_reprs.add(unwrapped_conv_input.properties().value_representation());
                        *untagging_kinds.index_mut(i as usize).m() = UntaggingKind::Conversion;
                    } else {
                        let input_phi = input.try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
                        if !input_phi.is_null() {
                            if !input_phi.cast::<ValueNode>().is_tagged() {
                                // An untagged phi is an input of the current phi.
                                input_reprs.add(input_phi.cast::<ValueNode>().value_representation());
                                *untagging_kinds.index_mut(i as usize).m() = UntaggingKind::UntaggedPhi;
                                break 'next;
                            } else if node.is_backedge_offset(i) && input_phi == node {
                                // This is a backedge that is the Phi itself. We can skip it when
                                // deciding to untag or not: if we untag the Phi, the backedge will be
                                // automatically untagged as well.
                                // TODO(dmercadier): if there are only 2 inputs and the backedge
                                // points to the Phi itself, then we should just remove this Phi and
                                // replace it with an Identity to its first input.
                                *untagging_kinds.index_mut(i as usize).m() = UntaggingKind::SelfBackedge;
                                break 'outer;
                            } else if node.is_backedge_offset(i)
                                && node.merge_state_mut().is_loop_with_peeled_iteration()
                            {
                                // This is the backedge of a loop that has a peeled iteration. We
                                // ignore it and speculatively assume that it will be the same as
                                // the 1st input.
                                rt::dcheck!(NodeBase::input_count(&*node) == 2);
                                rt::dcheck!(i == 1);
                                *untagging_kinds.index_mut(i as usize).m() = UntaggingKind::SpeculativePhiBackedge;
                                break 'outer;
                            }
                        }
                        // If the node has a known static type, we can easily untag it (at the
                        // code of inserting an untagging node in a predecessor).
                        // TODO(dmercadier): this can lead to untagging multiple times the same
                        // node. We should figure out a way to avoid this. Either by recording
                        // untagged alternatives during graph building somewhere. Or caching the
                        // new untagged nodes when we emit the untagging during phi untagging.
                        let static_type = input.get_static_type(self.graph.broker());
                        if node_type_is(static_type, node_type::SMI, NodeTypeIsVariant::AllowNone) {
                            input_reprs.add(ValueRepresentation::Int32);
                            *untagging_kinds.index_mut(i as usize).m() = UntaggingKind::KnownSmi;
                            break 'next;
                        }
                        if node_type_is(static_type, node_type::NUMBER, NodeTypeIsVariant::AllowNone) {
                            input_reprs.add(ValueRepresentation::Float64);
                            *untagging_kinds.index_mut(i as usize).m() = UntaggingKind::KnownNumber;
                            break 'next;
                        }
                        // This is the case where we don't have an existing conversion to attach
                        // the untagging to. In the general case we give up, however in the
                        // special case of the value originating from the loop entry branch, we
                        // can try to hoist untagging out of the loop.
                        // Since this hoisting can skip over several blocks we must guarantee
                        // that we are not hoisting over a resumable loop.
                        if self.graph.is_osr()
                            && V8_FLAGS.maglev_hoist_osr_value_phi_untagging.to_value()
                            && input.is::<{ NodeBase::OPCODE_OF_INITIAL_VALUE as u16 }>()
                            && self.can_hoist_untagging_to(*self.graph.begin())
                            && !self.graph.has_resumable_generator()
                        {
                            *untagging_kinds.index_mut(i as usize).m() = UntaggingKind::SpeculativeOSRValue;
                            break 'next;
                        }
                        // TODO(olivf): Unless we untag OSR values, speculatively untagging
                        // could end us in deopt loops. To enable this by default we need to
                        // add some feedback to be able to back off. Or, ideally find the
                        // respective checked conversion from within the loop to wire up the
                        // feedback collection.
                        if V8_FLAGS.maglev_speculative_hoist_phi_untagging.to_value() {
                            if node.is_loop_phi() && !node.is_backedge_offset(i) {
                                let pred = node.merge_state_mut().predecessor_at(i);
                                if self.can_hoist_untagging_to(pred) {
                                    // TODO(olivf): Currently there is no hard guarantee that the phi
                                    // merge state has a checkpointed jump.
                                    if pred.control_node().is::<{ NodeBase::OPCODE_OF_CHECKPOINTED_JUMP as u16 }>() {
                                        rt::dcheck!(!node.merge_state_mut().is_resumable_loop());
                                        *untagging_kinds.index_mut(i as usize).m() = UntaggingKind::SpeculativeAny;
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
                        input_reprs.remove_all();
                        if input.is::<{ NodeBase::OPCODE_OF_PHI as u16 }>() {
                            rt::dcheck!(input.is_tagged());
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
        let use_reprs: UseRepresentationSet;
        if node.is_loop_phi()
            && !node.same_loop_use_repr_hints().empty()
            && !node.same_loop_use_repr_hints().contains_only(UseRepresentation::TruncatedInt32)
        {
            // {node} is a loop phi that has uses inside the loop; we will tag/untag
            // based on those uses, ignoring uses after the loop.
            use_reprs = node.same_loop_use_repr_hints();
            if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 18>(
                    shl_stdout_stream(shl::<_, 17>(t, Ptr::new(rt::literal(b"  + use_reprs : \0"))), use_reprs),
                    Ptr::new(rt::literal(b" (same loop only)\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
        } else {
            use_reprs = node.use_repr_hints();
            if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 12>(
                    shl_stdout_stream(shl::<_, 18>(t, Ptr::new(rt::literal(b"  + use_reprs  : \0"))), use_reprs),
                    Ptr::new(rt::literal(b" (all uses)\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
        }
        let mut has_ignored_tagged_use = false;
        if !input_reprs.contains_any(ValueRepresentationSet { bits: 24, _of: PhantomData }) {
            // If we don't have any Float64/HoleyFloat64 inputs, we ignore Tagged uses
            // because retagging should be cheap. This isn't fully accurate: it's
            // possible for Int32 phis to not fit in Smi range, but we're trying to be
            // optimistic here!
            use_reprs.remove(UseRepresentation::Tagged);
            // We need to remember that we removed a Tagged use when we later consider
            // untagging to TruncatedInt32: tagged uses prevent this untagging.
            has_ignored_tagged_use = true;
        }
        if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
            rt::object!(t = StdoutStream::construct());
            shl_stdout_stream(shl::<_, 18>(t, Ptr::new(rt::literal(b"  + input_reprs: \0"))), input_reprs)
                .cast::<ostream>()
                .shl(Some(endl_plain));
        }
        if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
            {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 19>(t, Ptr::new(rt::literal(b"Untagging kinds: {\0")));
            }
            let mut is_first = true;
            let mut i: i32 = 0;
            while i < node.input_count() {
                {
                    if !is_first {
                        rt::object!(t = StdoutStream::construct());
                        shl::<_, 3>(t, Ptr::new(rt::literal(b", \0")));
                    }
                    is_first = false;
                    rt::object!(t = StdoutStream::construct());
                    shl_3(t, *untagging_kinds.index_mut(i as usize));
                }
                i += 1;
            }
            rt::object!(t = StdoutStream::construct());
            shl::<_, 2>(t, Ptr::new(rt::literal(b"}\0"))).cast::<ostream>().shl(Some(endl_plain));
        }
        if use_reprs.contains(UseRepresentation::Tagged)
            || use_reprs.contains(UseRepresentation::Uint32)
            || use_reprs.empty()
        {
            // We don't untag phis that are used as tagged (because we'd have to retag
            // them later). We also ignore phis that are used as Uint32, because this is
            // a fairly rare case and supporting it doesn't improve performance all that
            // much but will increase code complexity.
            if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 40>(t, Ptr::new(rt::literal(b"  => Leaving tagged [incompatible uses]\0")))
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
            }
            self.ensure_phi_inputs_tagged(node);
            return default_result;
        }
        if input_reprs.contains(ValueRepresentation::Tagged)
            || input_reprs.contains(ValueRepresentation::IntPtr)
            || input_reprs.empty()
        {
            if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 46>(t, Ptr::new(rt::literal(b"  => Leaving tagged [tagged or intptr inputs]\0")))
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
            }
            self.ensure_phi_inputs_tagged(node);
            return default_result;
        }
        // Only allowed to have Uint32, Int32, Float64 and holey_float64
        // inputs from here.
        // DCHECK_EQ(input_reprs - ValueRepresentationSet({ValueRepresentation::kInt32, ValueRepresentation::kUint32,
        //     ValueRepresentation::kFloat64, ValueRepresentation::HoleyFloat64}), ValueRepresentationSet());
        // DCHECK_EQ(use_reprs - UseRepresentationSet({UseRepresentation::TaggedForNumberToString,
        //     UseRepresentation::kInt32, UseRepresentation::TruncatedInt32, UseRepresentation::kFloat64,
        //     UseRepresentation::HoleyFloat64, UseRepresentation::NonTruncated}), UseRepresentationSet());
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

        let possible_inputs: ValueRepresentationSet = if input_reprs.contains(ValueRepresentation::HoleyFloat64) {
            ValueRepresentationSet { bits: 16, _of: PhantomData }
        } else if input_reprs.contains(ValueRepresentation::Float64)
            || input_reprs.contains(ValueRepresentation::Uint32)
        {
            ValueRepresentationSet { bits: 24, _of: PhantomData }
        } else {
            ValueRepresentationSet { bits: 26, _of: PhantomData }
        };
        let allowed_inputs_for_uses: ValueRepresentationSet =
            if use_reprs.contains(UseRepresentation::TaggedForNumberToString) {
                ValueRepresentationSet { bits: 10, _of: PhantomData }
            } else if use_reprs.contains(UseRepresentation::Int32) {
                ValueRepresentationSet { bits: 2, _of: PhantomData }
            } else if use_reprs.contains(UseRepresentation::Float64) {
                // A Float64 use can also consume a holey_float64 input, so a Phi with
                // holey_float64 inputs need not be kept tagged.
                ValueRepresentationSet { bits: 26, _of: PhantomData }
            } else {
                ValueRepresentationSet { bits: 26, _of: PhantomData }
            };
        let intersection = possible_inputs.bitand(allowed_inputs_for_uses);
        if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
            rt::object!(t = StdoutStream::construct());
            shl_stdout_stream(shl::<_, 25>(t, Ptr::new(rt::literal(b"  + intersection reprs: \0"))), intersection)
                .cast::<ostream>()
                .shl(Some(endl_plain));
        }
        if self.should_skip_untagging(node) {
            self.ensure_phi_inputs_tagged(node);
            return default_result;
        }
        if intersection.contains(ValueRepresentation::Int32)
            && use_reprs.contains_any(UseRepresentationSet { bits: 14, _of: PhantomData })
        {
            if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 24>(t, Ptr::new(rt::literal(b"  => Untagging to Int32\0")))
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
            }
            self.convert_tagged_phi_to(node, ValueRepresentation::Int32, untagging_kinds, false);
            return ProcessPhiResult::Changed;
        } else if self.enable_truncated_int32_phis
            && !has_ignored_tagged_use
            && !has_float64_constant_input
            && use_reprs.contains_only(UseRepresentation::TruncatedInt32)
        {
            // If the input is Float64/HoleyFloat64 we emit a check truncating
            // conversion, but if we know it is a float64 constant, we know we cannot
            // truncate it.
            if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 33>(t, Ptr::new(rt::literal(b"  => Untagging to TruncatedInt32\0")))
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
            }
            self.convert_tagged_phi_to(node, ValueRepresentation::Int32, untagging_kinds, /* truncating= */ true);
            return ProcessPhiResult::Changed;
        } else if intersection.contains(ValueRepresentation::Float64) {
            if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 27>(t, Ptr::new(rt::literal(b"  => Untagging to kFloat64\0")))
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
            }
            self.convert_tagged_phi_to(node, ValueRepresentation::Float64, untagging_kinds, false);
            return ProcessPhiResult::Changed;
        } else if intersection.contains(ValueRepresentation::HoleyFloat64) {
            if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 31>(t, Ptr::new(rt::literal(b"  => Untagging to HoleyFloat64\0")))
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
            }
            self.convert_tagged_phi_to(node, ValueRepresentation::HoleyFloat64, untagging_kinds, false);
            return ProcessPhiResult::Changed;
        }
        // DCHECK(intersection.empty());
        // We don't untag the Phi.
        if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 47>(t, Ptr::new(rt::literal(b"  => Leaving tagged [incompatible inputs/uses]\0")))
                .cast::<ostream>()
                .shl(Some(endl_plain));
        }
        self.ensure_phi_inputs_tagged(node);
        default_result
    }

    /// Untags the phis of a loop to Int32 if the loop computes them as Int32, but
    /// their first value isn't known to be one. That is checked in front of the
    /// loop.
    /// The state of a hash function, a checksum or a random number generator often
    /// comes from an array, a field or a parameter, so that nothing is known about
    /// its first value. After one iteration it is an Int32, because the loop computes
    /// it with bitwise operations. If such a phi were a Float64 or tagged, then each
    /// iteration would convert it back and forth. So we check its first value in
    /// front of the loop. If it ever isn't an Int32, then the feedback of the loop
    /// makes sure that we don't try again.
    pub unsafe fn speculatively_untag_int32_loop_phis(&self, header: Ptr<BasicBlock>) {
        if !self.graph.compilation_info().is_turbolev() {
            return;
        }
        if !V8_FLAGS.turbolev_speculative_int32_loop_phis.to_value() {
            return;
        }
        if !header.is_loop() {
            return;
        }
        let loop_ = header.state().as_loop_header();
        if loop_.is_resumable_loop() || loop_.predecessor_count() != 2 {
            return;
        }
        let preheader = loop_.predecessor_at(0);
        if !preheader.control_node().is::<{ NodeBase::OPCODE_OF_CHECKPOINTED_JUMP as u16 }>() {
            return;
        }
        if !self.can_hoist_untagging_to(preheader) {
            return;
        }
        let feedback = loop_.speculation_feedback();
        if !feedback.is_valid() {
            return;
        }
        if !matches!(self.graph.broker().get_feedback_for_jump_loop(feedback), SpeculationMode::AllowSpeculation) {
            return;
        }
        // Phis can depend on each other, so start with all that may work, and take
        // away those that depend on something that isn't an Int32.
        let phis = ZoneVector::<Ptr<Phi>>::new(self.zone());
        let range = header.phis();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let phi = *begin.deref();
            if self.is_speculative_int32_candidate(phi) {
                phis.push_back_copy(phi.p());
            }
            begin.inc();
        }
        let mut changed = true;
        while changed && !phis.empty() {
            changed = false;
            let mut it = phis.begin_mut();
            while it != phis.end_mut() {
                rt::object!(visited = ZoneAbslFlatHashSetPhi::construct(self.zone(), 0));
                if self.is_int32_in_loop((*it).backedge_input().node(), phis.p(), visited) {
                    it = it.add(1);
                } else {
                    it = phis.erase(it);
                    changed = true;
                }
            }
        }
        let saved_feedback = self.reducer.current_speculation_feedback();
        self.reducer.set_current_speculation_feedback(*feedback);
        for phi in rt::values(phis.begin_mut(), phis.end_mut()) {
            if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl_3::<_, Ptr<PrintNodeLabel>>(
                    shl::<_, 35>(t, Ptr::new(rt::literal(b"Speculatively untagging to Int32: \0"))),
                    Ptr::to(&mut PrintNodeLabel::new(phi.base.base.p())),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            self.convert_tagged_loop_phi_to_int32(phi, phis.p());
        }
        self.reducer.set_current_speculation_feedback(saved_feedback);
    }
}

/// The frame state at the end of a loop. The loop header has it, too, but only
/// that of the JumpLoop is kept up to date by escape analysis and branch
/// threading.
pub unsafe fn backedge_deopt_frame(phi: Ptr<Phi>) -> Ptr<DeoptFrame> {
    (*phi.predecessor_at(phi.backedge_index()).control_node())
        .cast_mut::<JumpLoop>()
        .eager_deopt_info_mut()
        .top_frame_mut()
}

/// The node that computes {input}, which is an input of a tagged phi.
pub unsafe fn unwrap_tagging(mut input: Ptr<ValueNode>) -> Ptr<ValueNode> {
    input = input.unwrap_identities_mut();
    if input.is_conversion() || input.is::<{ NodeBase::OPCODE_OF_RETURNED_VALUE as u16 }>() {
        return input.input_node_mut(0).unwrap_identities_mut();
    }
    input
}

pub unsafe fn try_get_int32(node: Ptr<ValueNode>) -> optional_2<i32> {
    let smi = node.try_cast_mut::<SmiConstant, { NodeBase::OPCODE_OF_SMI_CONSTANT as u16 }>();
    if !smi.is_null() {
        return optional_2::from_value(smi.value().value());
    }
    let mut number = optional_2::<f64>::new();
    let constant = node.try_cast_mut::<Float64Constant, { NodeBase::OPCODE_OF_FLOAT64_CONSTANT as u16 }>();
    if !constant.is_null() {
        number = optional_2::from_value(constant.value().get_scalar());
    } else {
        let object = node.try_cast_mut::<HeapConstant, { NodeBase::OPCODE_OF_HEAP_CONSTANT as u16 }>();
        if !object.is_null() && object.object().is_heap_number() {
            number = optional_2::from_value(object.object().as_heap_number().value());
        }
    }
    if !number.has_value() || !is_int32_double(*number.deref_mut()) {
        return optional_2::new();
    }
    optional_2::from_value(rt::f64_to_i32(*number.deref_mut()))
}

pub unsafe fn contains(phis: Ptr<ZoneVector<Ptr<Phi>>>, node: Ptr<ValueNode>) -> bool {
    find_2(phis.begin(), phis.end(), node.p()) != phis.end()
}

impl MaglevPhiRepresentationSelector {
    /// Whether {phi} would gain from being an Int32, and its input from outside of
    /// the loop may turn out to be one.
    pub unsafe fn is_speculative_int32_candidate(&self, phi: Ptr<Phi>) -> bool {
        if !phi.cast::<ValueNode>().is_tagged() {
            return false;
        }
        let uses: UseRepresentationSet =
            if phi.same_loop_use_repr_hints().empty() { phi.use_repr_hints() } else { phi.same_loop_use_repr_hints() };
        if !uses.contains_any(UseRepresentationSet { bits: 12, _of: PhantomData }) {
            return false;
        }
        if uses.contains(UseRepresentation::Uint32) {
            return false;
        }
        if self.should_skip_untagging(phi) {
            return false;
        }
        let input = unwrap_tagging(phi.input_node_mut(0));
        if try_get_int32(input).has_value() {
            return true;
        }
        if input.is::<{ NodeBase::OPCODE_OF_FLOAT64_CONSTANT as u16 }>() {
            return false;
        }
        match input.value_representation() {
            ValueRepresentation::Int32 | ValueRepresentation::Float64 | ValueRepresentation::HoleyFloat64 => true,
            ValueRepresentation::Tagged => {
                !is_constant_node(input.opcode())
                    && node_type_can_be(input.get_static_type(self.graph.broker()), node_type::NUMBER)
            }
            _ => false,
        }
    }

    /// Whether {value} is an Int32 if all {candidates} are.
    pub unsafe fn is_int32_in_loop(
        &self,
        mut value: Ptr<ValueNode>,
        candidates: Ptr<ZoneVector<Ptr<Phi>>>,
        visited: Ptr<ZoneAbslFlatHashSetPhi>,
    ) -> bool {
        value = unwrap_tagging(value);
        if value.is_int32() || try_get_int32(value).has_value() {
            return true;
        }
        if !value.is_tagged() {
            return false;
        }
        let phi = value.try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
        if phi.is_null() {
            return node_type_is(
                value.get_static_type(self.graph.broker()),
                node_type::SMI,
                NodeTypeIsVariant::AllowNone,
            );
        }
        if contains(candidates, phi.cast()) {
            return true;
        }
        if phi.is_exception_phi() {
            return false;
        }
        // This is a phi of the same loop that isn't a candidate.
        if phi.merge_state_mut() == (*candidates.front()).merge_state_mut() {
            return false;
        }
        if !RawHashSetPhiFlatHashSetPolicy::insert_value(&*visited, phi.p()).second {
            return true;
        }
        let mut i: i32 = 0;
        while i < phi.input_count() {
            if !self.is_int32_in_loop(phi.input_node_mut(i), candidates, visited) {
                return false;
            }
            i += 1;
        }
        true
    }

    pub unsafe fn convert_tagged_loop_phi_to_int32(&self, phi: Ptr<Phi>, speculative_phis: Ptr<ZoneVector<Ptr<Phi>>>) {
        rt::dcheck!(NodeBase::input_count(&*phi) == 2);
        phi.change_representation(ValueRepresentation::Int32);
        let to_int32 = move |index: i32, deopt_frame: Ptr<DeoptFrame>| -> Ptr<ValueNode> {
            let input = unwrap_tagging(phi.input_node_mut(index));
            let value = try_get_int32(input);
            if value.to_bool() {
                return self.graph.get_int32_constant(*value.deref_mut()).cast();
            }
            let predecessor = phi.predecessor_at(index);
            self.m().eager_deopt_frame = deopt_frame;
            match input.value_representation() {
                ValueRepresentation::Int32 => input,
                ValueRepresentation::Float64 => self.add_new_node_no_input_conversion_at_block_end::<CheckedFloat64ToInt32, 56, { NodeBase::OPCODE_OF_CHECKED_FLOAT64_TO_INT32 as u16 }>(predecessor, initializer_list::of(&[input])).cast(),
                ValueRepresentation::HoleyFloat64 => self.add_new_node_no_input_conversion_at_block_end::<CheckedHoleyFloat64ToInt32, 56, { NodeBase::OPCODE_OF_CHECKED_HOLEY_FLOAT64_TO_INT32 as u16 }>(predecessor, initializer_list::of(&[input])).cast(),
                ValueRepresentation::Tagged => {
                    // The other phis of this loop are untagged right after this one.
                    if contains(speculative_phis, input) {
                        return input;
                    }
                    // Phis in the body of the loop come later in this pass. If they are
                    // untagged to Int32, too, as we expect, then this conversion goes away.
                    self.add_new_node_no_input_conversion_at_block_end::<CheckedNumberToInt32, 56, { NodeBase::OPCODE_OF_CHECKED_NUMBER_TO_INT32 as u16 }>(predecessor, initializer_list::of(&[input])).cast()
                }
                _ => unreachable!(),
            }
        };
        phi.change_input(
            0,
            to_int32(
                0,
                (*phi.predecessor_at(0).control_node())
                    .cast_mut::<CheckpointedJump>()
                    .eager_deopt_info_mut()
                    .top_frame_mut(),
            ),
        );
        phi.change_input(1, to_int32(1, backedge_deopt_frame(phi)));
    }

    pub unsafe fn ensure_phi_inputs_tagged(&self, phi: Ptr<Phi>) {
        // Since we are untagging some Phis, it's possible that one of the inputs of
        // {phi} is an untagged Phi. However, if this function is called, then we've
        // decided that {phi} is going to stay tagged, and thus, all of its inputs
        // should be tagged. We'll thus insert tagging operation on the untagged phi
        // inputs of {phi}.

        let skip_backedge: i32 = if phi.is_loop_phi() { 1 } else { 0 };
        let mut i: i32 = 0;
        while i < phi.input_count().wrapping_sub(skip_backedge) {
            let input = phi.input_mut(i).node();
            let phi_input = input.try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
            if !phi_input.is_null() {
                phi.change_input(
                    i,
                    self.ensure_phi_tagged(
                        phi_input,
                        phi.predecessor_at(i),
                        BasicBlockPosition::end(),
                        Ptr::null(),
                        optional_2::from_value_2(i),
                    ),
                );
            } else {
                // Inputs of Phis that aren't Phi should always be tagged (except for the
                // phis untagged by this class, but {phi} isn't one of them).
                rt::dcheck!(input.is_tagged());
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
    rt::dcheck!(!matches!(from, ValueRepresentation::Tagged));
    rt::dcheck!(!matches!(to, ValueRepresentation::Tagged));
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
        &self,
        phi: Ptr<Phi>,
        repr: ValueRepresentation,
        truncating: bool,
        input_index: i32,
        input: Ptr<ValueNode>,
        hoist_type: UntaggingKind,
    ) {
        let _cmp = matches!(input.value_representation(), ValueRepresentation::Tagged);
        rt::check!(_cmp, v8_fatal, c"input->value_representation() == ValueRepresentation::kTagged");
        let mut block = Ptr::<BasicBlock>::null();
        let get_deopt_frame = |block: Ptr<BasicBlock>| {
            (*block.control_node()).cast_mut::<CheckpointedJump>().eager_deopt_info_mut().top_frame_mut()
        };
        match hoist_type {
            UntaggingKind::KnownSmi | UntaggingKind::KnownNumber => {
                block = phi.merge_state_mut().predecessor_at(input_index);
                self.m().eager_deopt_frame = Ptr::null();
            }
            UntaggingKind::SpeculativeAny => {
                block = phi.merge_state_mut().predecessor_at(input_index);
                self.m().eager_deopt_frame = get_deopt_frame(block);
            }
            UntaggingKind::SpeculativeOSRValue => {
                // We untag OSR values in the prologue (= the first block of the graph).
                block = *self.graph.begin();
                self.m().eager_deopt_frame = get_deopt_frame(block);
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
        rt::dcheck!(!truncating || matches!(repr, ValueRepresentation::Int32));
        let mut untagged: Ptr<ValueNode>;
        match repr {
            ValueRepresentation::Int32 => {
                if self.eager_deopt_frame.is_null() {
                    if truncating {
                        rt::dcheck!(node_type_is(
                            input.get_static_type(self.graph.broker()),
                            node_type::NUMBER,
                            NodeTypeIsVariant::AllowNone
                        ));
                        untagged = self.add_new_node_no_input_conversion_at_block_end_node_type::<TruncateUnsafeNumberOrOddballToInt32, 0, { NodeBase::OPCODE_OF_TRUNCATE_UNSAFE_NUMBER_OR_ODDBALL_TO_INT32 as u16 }>(block, initializer_list::of(&[input]), Ptr::to(&mut node_type::NUMBER)).cast();
                    } else {
                        rt::dcheck!(node_type_is(
                            input.get_static_type(self.graph.broker()),
                            node_type::SMI,
                            NodeTypeIsVariant::AllowNone
                        ));
                        untagged = self.add_new_node_no_input_conversion_at_block_end::<UnsafeSmiUntag, 0, { NodeBase::OPCODE_OF_UNSAFE_SMI_UNTAG as u16 }>(block, initializer_list::of(&[input])).cast();
                    }
                } else if truncating {
                    untagged = self.add_new_node_no_input_conversion_at_block_end_node_type::<TruncateCheckedNumberOrOddballToInt32, 56, { NodeBase::OPCODE_OF_TRUNCATE_CHECKED_NUMBER_OR_ODDBALL_TO_INT32 as u16 }>(block, initializer_list::of(&[input]), Ptr::to(&mut node_type::NUMBER)).cast();
                } else {
                    // TODO(victorgomes): Why not CheckedNumberToInt32?
                    untagged = self.add_new_node_no_input_conversion_at_block_end::<CheckedNumberToFloat64, 56, { NodeBase::OPCODE_OF_CHECKED_NUMBER_TO_FLOAT64 as u16 }>(block, initializer_list::of(&[input])).cast();
                    untagged = self.add_new_node_no_input_conversion_at_block_end::<CheckedFloat64ToInt32, 56, { NodeBase::OPCODE_OF_CHECKED_FLOAT64_TO_INT32 as u16 }>(block, initializer_list::of(&[untagged])).cast();
                }
            }
            ValueRepresentation::Float64 | ValueRepresentation::HoleyFloat64 => {
                if self.eager_deopt_frame.is_null() {
                    rt::dcheck!(node_type_is(
                        input.get_static_type(self.graph.broker()),
                        node_type::NUMBER,
                        NodeTypeIsVariant::AllowNone
                    ));
                    untagged = self.add_new_node_no_input_conversion_at_block_end::<UnsafeNumberToFloat64, 0, { NodeBase::OPCODE_OF_UNSAFE_NUMBER_TO_FLOAT64 as u16 }>(block, initializer_list::of(&[input])).cast();
                } else {
                    untagged = self.add_new_node_no_input_conversion_at_block_end::<CheckedNumberToFloat64, 56, { NodeBase::OPCODE_OF_CHECKED_NUMBER_TO_FLOAT64 as u16 }>(block, initializer_list::of(&[input])).cast();
                }
                if matches!(repr, ValueRepresentation::HoleyFloat64) {
                    untagged = self.add_new_node_no_input_conversion_at_block_end::<ChangeFloat64ToHoleyFloat64, 0, { NodeBase::OPCODE_OF_CHANGE_FLOAT64_TO_HOLEY_FLOAT64 as u16 }>(block, initializer_list::of(&[untagged])).cast();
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
        phi.change_input(input_index, untagged);
    }

    pub unsafe fn untag_smi_constant_input(
        &self,
        phi: Ptr<Phi>,
        repr: ValueRepresentation,
        input_index: i32,
        smi_constant: Ptr<SmiConstant>,
    ) {
        let input = NodeBase::cast::<ValueNode>(&*smi_constant); // For easy tracing
        match repr {
            ValueRepresentation::Int32 => {
                if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    shl::<_, 30>(
                        shl::<_, 2>(
                            shl_3::<_, Ptr<PrintNodeLabel>>(
                                shl::<_, 3>(
                                    shl_2(shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))), input_index),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::to(&mut PrintNodeLabel::new(input.base.base.p())),
                            ),
                            Ptr::new(rt::literal(b")\0")),
                        ),
                        Ptr::new(rt::literal(b": Making Int32 instead of Smi\0")),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
                phi.change_input(input_index, self.graph.get_int32_constant(smi_constant.value().value()).cast());
            }
            ValueRepresentation::Float64 => {
                if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    shl::<_, 32>(
                        shl::<_, 2>(
                            shl_3::<_, Ptr<PrintNodeLabel>>(
                                shl::<_, 3>(
                                    shl_2(shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))), input_index),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::to(&mut PrintNodeLabel::new(input.base.base.p())),
                            ),
                            Ptr::new(rt::literal(b")\0")),
                        ),
                        Ptr::new(rt::literal(b": Making Float64 instead of Smi\0")),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
                phi.change_input(
                    input_index,
                    self.graph.get_float64_constant(smi_constant.value().value() as f64).base.base.base.base.p(),
                );
            }
            ValueRepresentation::HoleyFloat64 => {
                if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    shl::<_, 37>(
                        shl::<_, 2>(
                            shl_3::<_, Ptr<PrintNodeLabel>>(
                                shl::<_, 3>(
                                    shl_2(shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))), input_index),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::to(&mut PrintNodeLabel::new(input.base.base.p())),
                            ),
                            Ptr::new(rt::literal(b")\0")),
                        ),
                        Ptr::new(rt::literal(b": Making HoleyFloat64 instead of Smi\0")),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
                phi.change_input(
                    input_index,
                    self.graph
                        .get_holey_float64_constant(Float64::with_value(smi_constant.value().value() as f64))
                        .base
                        .base
                        .base
                        .base
                        .p(),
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
        &self,
        phi: Ptr<Phi>,
        repr: ValueRepresentation,
        truncating: bool,
        input_index: i32,
        constant: Ptr<HeapConstant>,
    ) {
        let input = NodeBase::cast::<ValueNode>(&*constant); // For easy tracing
        rt::dcheck!(ObjectRef::is_heap_number(&constant.object()));
        if matches!(repr, ValueRepresentation::Float64) {
            if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 41>(
                    shl::<_, 2>(
                        shl_3::<_, Ptr<PrintNodeLabel>>(
                            shl::<_, 3>(
                                shl_2(shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))), input_index),
                                Ptr::new(rt::literal(b" (\0")),
                            ),
                            Ptr::to(&mut PrintNodeLabel::new(input.base.base.p())),
                        ),
                        Ptr::new(rt::literal(b")\0")),
                    ),
                    Ptr::new(rt::literal(b": Making Float64 instead of HeapConstant\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            phi.change_input(
                input_index,
                self.graph.get_float64_constant(constant.object().as_heap_number().value()).base.base.base.base.p(),
            );
        } else if matches!(repr, ValueRepresentation::HoleyFloat64) {
            if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 46>(
                    shl::<_, 2>(
                        shl_3::<_, Ptr<PrintNodeLabel>>(
                            shl::<_, 3>(
                                shl_2(shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))), input_index),
                                Ptr::new(rt::literal(b" (\0")),
                            ),
                            Ptr::to(&mut PrintNodeLabel::new(input.base.base.p())),
                        ),
                        Ptr::new(rt::literal(b")\0")),
                    ),
                    Ptr::new(rt::literal(b": Making HoleyFloat64 instead of HeapConstant\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            let mut f64_ = Float64::from_bits(double_to_uint64(constant.object().as_heap_number().value()));
            // We need to silence hole and undefined patterns as their
            // interpretation will now change. Any other signalling NaN has to go too,
            // so that a holey_float64 only ever carries those two.
            if f64_.is_signalling_nan() {
                f64_ = f64_.to_quiet_nan();
            }
            phi.change_input(input_index, self.graph.get_holey_float64_constant(f64_).base.base.base.base.p());
        } else if truncating {
            if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 48>(
                    shl::<_, 2>(
                        shl_3::<_, Ptr<PrintNodeLabel>>(
                            shl::<_, 3>(
                                shl_2(shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))), input_index),
                                Ptr::new(rt::literal(b" (\0")),
                            ),
                            Ptr::to(&mut PrintNodeLabel::new(input.base.base.p())),
                        ),
                        Ptr::new(rt::literal(b")\0")),
                    ),
                    Ptr::new(rt::literal(b": Making TruncatedInt32 instead of HeapConstant\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            rt::dcheck!(matches!(repr, ValueRepresentation::Int32));
            let value = constant.object().as_heap_number().value();
            let truncated_value = double_to_int32(value);
            phi.change_input(input_index, self.graph.get_int32_constant(truncated_value).cast());
        } else {
            if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 39>(
                    shl::<_, 2>(
                        shl_3::<_, Ptr<PrintNodeLabel>>(
                            shl::<_, 3>(
                                shl_2(shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))), input_index),
                                Ptr::new(rt::literal(b" (\0")),
                            ),
                            Ptr::to(&mut PrintNodeLabel::new(input.base.base.p())),
                        ),
                        Ptr::new(rt::literal(b")\0")),
                    ),
                    Ptr::new(rt::literal(b": Making Int32 instead of HeapConstant\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            rt::dcheck!(matches!(repr, ValueRepresentation::Int32));
            let value = constant.object().as_heap_number().value();
            rt::dcheck!(is_int32_double(value));
            phi.change_input(input_index, self.graph.get_int32_constant(rt::f64_to_i32(value)).cast());
        }
    }

    pub unsafe fn untag_conversion_input(
        &self,
        phi: Ptr<Phi>,
        repr: ValueRepresentation,
        truncating: bool,
        input_index: i32,
        input: Ptr<ValueNode>,
    ) {
        // DCHECK(input->is_conversion() || input->Is<ReturnedValue>());
        // Unwrapping the conversion.
        rt::dcheck!(matches!(input.value_representation(), ValueRepresentation::Tagged));
        // Needs to insert a new conversion.
        let bypassed_input = input.input_mut(0).node().unwrap_identities_mut();
        let from_repr = bypassed_input.value_representation();
        let new_input: Ptr<ValueNode> = if from_repr == repr {
            // A HoleyFloat64ToTagged we bypass here converts holes to undefined, but
            // the two are the same value: only stores tell them apart, and those
            // canonicalize the bits themselves.
            if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 23>(
                    shl::<_, 2>(
                        shl_3::<_, Ptr<PrintNodeLabel>>(
                            shl::<_, 3>(
                                shl_2(shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))), input_index),
                                Ptr::new(rt::literal(b" (\0")),
                            ),
                            Ptr::to(&mut PrintNodeLabel::new(input.base.base.p())),
                        ),
                        Ptr::new(rt::literal(b")\0")),
                    ),
                    Ptr::new(rt::literal(b": Bypassing conversion\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            bypassed_input
        } else {
            let conv_opcode = get_opcode_for_conversion(from_repr, repr, truncating);
            match conv_opcode {
                Opcode::ChangeInt32ToFloat64 => self.get_replacement_for_phi_input_conversion::<ChangeInt32ToFloat64, { NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }>(bypassed_input, phi, input_index as u32),
                Opcode::ChangeInt32ToHoleyFloat64 => self.get_replacement_for_phi_input_conversion::<ChangeInt32ToHoleyFloat64, { NodeBase::OPCODE_OF_CHANGE_INT32_TO_HOLEY_FLOAT64 as u16 }>(bypassed_input, phi, input_index as u32),
                Opcode::ChangeUint32ToFloat64 => self.get_replacement_for_phi_input_conversion::<ChangeUint32ToFloat64, { NodeBase::OPCODE_OF_CHANGE_UINT32_TO_FLOAT64 as u16 }>(bypassed_input, phi, input_index as u32),
                Opcode::ChangeUint32ToHoleyFloat64 => self.get_replacement_for_phi_input_conversion::<ChangeUint32ToHoleyFloat64, { NodeBase::OPCODE_OF_CHANGE_UINT32_TO_HOLEY_FLOAT64 as u16 }>(bypassed_input, phi, input_index as u32),
                Opcode::ChangeFloat64ToHoleyFloat64 => self.get_replacement_for_phi_input_conversion::<ChangeFloat64ToHoleyFloat64, { NodeBase::OPCODE_OF_CHANGE_FLOAT64_TO_HOLEY_FLOAT64 as u16 }>(bypassed_input, phi, input_index as u32),
                Opcode::TruncateHoleyFloat64ToInt32 => self.get_replacement_for_phi_input_conversion::<TruncateHoleyFloat64ToInt32, { NodeBase::OPCODE_OF_TRUNCATE_HOLEY_FLOAT64_TO_INT32 as u16 }>(bypassed_input, phi, input_index as u32),
                Opcode::TruncateFloat64ToInt32 => self.get_replacement_for_phi_input_conversion::<TruncateFloat64ToInt32, { NodeBase::OPCODE_OF_TRUNCATE_FLOAT64_TO_INT32 as u16 }>(bypassed_input, phi, input_index as u32),
                Opcode::TruncateUint32ToInt32 => self.get_replacement_for_phi_input_conversion::<TruncateUint32ToInt32, { NodeBase::OPCODE_OF_TRUNCATE_UINT32_TO_INT32 as u16 }>(bypassed_input, phi, input_index as u32),
                Opcode::Identity => {
                    if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                        rt::object!(t = StdoutStream::construct());
                        shl::<_, 23>(shl::<_, 2>(shl_3::<_, Ptr<PrintNodeLabel>>(shl::<_, 3>(shl_2(shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))), input_index), Ptr::new(rt::literal(b" (\0"))), Ptr::to(&mut PrintNodeLabel::new(input.base.base.p()))), Ptr::new(rt::literal(b")\0"))), Ptr::new(rt::literal(b": Bypassing conversion\0"))).cast::<ostream>().shl(Some(endl_plain));
                    }
                    bypassed_input
                }
                _ => unreachable!(),
            }
        };
        phi.change_input(input_index, new_input);
    }

    pub unsafe fn untag_backedge_phi_input(
        &self,
        phi: Ptr<Phi>,
        repr: ValueRepresentation,
        input_index: i32,
        input_phi: Ptr<Phi>,
    ) {
        let input = (*input_phi).cast_mut::<ValueNode>(); // For easy tracing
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
        rt::dcheck!(phi.merge_state_mut().is_loop_with_peeled_iteration());
        rt::dcheck!(phi.is_backedge_offset(input_index));
        if input_phi == phi {
            // The backedge is the phi itself, which means that it's already been
            // untagged. Nothing to do.
            rt::dcheck!(!matches!(input_phi.cast::<ValueNode>().value_representation(), ValueRepresentation::Tagged));
            rt::dcheck!(input_phi.cast::<ValueNode>().value_representation() == repr);
            return;
        }
        rt::dcheck!(matches!(input_phi.cast::<ValueNode>().value_representation(), ValueRepresentation::Tagged));
        self.m().eager_deopt_frame = backedge_deopt_frame(phi);
        match repr {
            ValueRepresentation::Int32 => {
                if node_type_is(phi.type_(), node_type::SMI, NodeTypeIsVariant::AllowNone) {
                    // To preserve the Smi type we conservatively add a Smi check on the
                    // backedge.
                    // TODO(dmercadier): Consider removing this CheckedSmiUntag since there
                    // should be an earlier check guaranteeing that we have a Smi, meaning
                    // that an UnsafeSmiUntag should be enough.
                    phi.change_input(input_index, self.add_new_node_no_input_conversion_at_block_end::<CheckedSmiUntag, 56, { NodeBase::OPCODE_OF_CHECKED_SMI_UNTAG as u16 }>(phi.predecessor_at(input_index), initializer_list::of(&[input_phi.cast()])).cast());
                } else {
                    phi.change_input(input_index, self.add_new_node_no_input_conversion_at_block_end::<CheckedNumberToInt32, 56, { NodeBase::OPCODE_OF_CHECKED_NUMBER_TO_INT32 as u16 }>(phi.predecessor_at(input_index), initializer_list::of(&[input_phi.cast()])).cast());
                }
            }
            ValueRepresentation::Float64 => {
                phi.change_input(input_index, self.add_new_node_no_input_conversion_at_block_end::<CheckedNumberToFloat64, 56, { NodeBase::OPCODE_OF_CHECKED_NUMBER_TO_FLOAT64 as u16 }>(phi.predecessor_at(input_index), initializer_list::of(&[input_phi.cast()])).cast());
            }
            ValueRepresentation::HoleyFloat64 => {
                phi.change_input(input_index, self.add_new_node_no_input_conversion_at_block_end_node_type::<CheckedNumberOrOddballToHoleyFloat64, 56, { NodeBase::OPCODE_OF_CHECKED_NUMBER_OR_ODDBALL_TO_HOLEY_FLOAT64 as u16 }>(phi.predecessor_at(input_index), initializer_list::of(&[input_phi.cast()]), Ptr::to(&mut node_type::NUMBER_OR_UNDEFINED)).cast());
            }
            ValueRepresentation::Tagged
            | ValueRepresentation::IntPtr
            | ValueRepresentation::Uint32
            | ValueRepresentation::RawPtr
            | ValueRepresentation::None => {
                unreachable!();
            }
        }
        if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 36>(
                shl::<_, 2>(
                    shl_3::<_, Ptr<PrintNodeLabel>>(
                        shl::<_, 3>(
                            shl_2(shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))), input_index),
                            Ptr::new(rt::literal(b" (\0")),
                        ),
                        Ptr::to(&mut PrintNodeLabel::new(input.base.base.p())),
                    ),
                    Ptr::new(rt::literal(b")\0")),
                ),
                Ptr::new(rt::literal(b": Eagerly untagging Phi on backedge\0")),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
    }

    pub unsafe fn untag_untagged_phi_input(
        &self,
        phi: Ptr<Phi>,
        repr: ValueRepresentation,
        truncating: bool,
        input_index: i32,
        input_phi: Ptr<Phi>,
    ) {
        let input = (*input_phi).cast_mut::<ValueNode>(); // For easy tracing
        let from_repr = input_phi.cast::<ValueNode>().value_representation();
        rt::dcheck!(!matches!(from_repr, ValueRepresentation::Tagged));
        if from_repr == repr {
            if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 35>(
                    shl::<_, 2>(
                        shl_3::<_, Ptr<PrintNodeLabel>>(
                            shl::<_, 3>(
                                shl_2(shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))), input_index),
                                Ptr::new(rt::literal(b" (\0")),
                            ),
                            Ptr::to(&mut PrintNodeLabel::new(input.base.base.p())),
                        ),
                        Ptr::new(rt::literal(b")\0")),
                    ),
                    Ptr::new(rt::literal(b": Keeping untagged Phi input as-is\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return;
        }
        if matches!(from_repr, ValueRepresentation::Int32) {
            // We allow widening of Int32 inputs to Float64, which can lead to the
            // current Phi having a Float64 representation but having some Int32
            // inputs, which will require an Int32ToFloat64 conversion.
            if matches!(repr, ValueRepresentation::Float64) {
                phi.change_input(input_index, self.add_new_node_no_input_conversion_at_block_end::<ChangeInt32ToFloat64, 0, { NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }>(phi.predecessor_at(input_index), initializer_list::of(&[input_phi.cast()])).cast());
                if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    shl::<_, 51>(
                        shl::<_, 2>(
                            shl_3::<_, Ptr<PrintNodeLabel>>(
                                shl::<_, 3>(
                                    shl_2(shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))), input_index),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::to(&mut PrintNodeLabel::new(input.base.base.p())),
                            ),
                            Ptr::new(rt::literal(b")\0")),
                        ),
                        Ptr::new(rt::literal(b": Converting phi input with a ChangeInt32ToFloat64\0")),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
            } else {
                rt::dcheck!(matches!(repr, ValueRepresentation::HoleyFloat64));
                phi.change_input(input_index, self.add_new_node_no_input_conversion_at_block_end::<ChangeInt32ToHoleyFloat64, 0, { NodeBase::OPCODE_OF_CHANGE_INT32_TO_HOLEY_FLOAT64 as u16 }>(phi.predecessor_at(input_index), initializer_list::of(&[input_phi.cast()])).cast());
                if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    shl::<_, 56>(
                        shl::<_, 2>(
                            shl_3::<_, Ptr<PrintNodeLabel>>(
                                shl::<_, 3>(
                                    shl_2(shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))), input_index),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::to(&mut PrintNodeLabel::new(input.base.base.p())),
                            ),
                            Ptr::new(rt::literal(b")\0")),
                        ),
                        Ptr::new(rt::literal(b": Converting phi input with a ChangeInt32ToHoleyFloat64\0")),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
            }
            return;
        }
        if truncating {
            rt::dcheck!(matches!(repr, ValueRepresentation::Int32));
            if matches!(from_repr, ValueRepresentation::Float64) {
                phi.change_input(input_index, self.add_new_node_no_input_conversion_at_block_end::<TruncateFloat64ToInt32, 0, { NodeBase::OPCODE_OF_TRUNCATE_FLOAT64_TO_INT32 as u16 }>(phi.predecessor_at(input_index), initializer_list::of(&[input_phi.cast()])).cast());
                if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    shl::<_, 53>(
                        shl::<_, 2>(
                            shl_3::<_, Ptr<PrintNodeLabel>>(
                                shl::<_, 3>(
                                    shl_2(shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))), input_index),
                                    Ptr::new(rt::literal(b" (\0")),
                                ),
                                Ptr::to(&mut PrintNodeLabel::new(input.base.base.p())),
                            ),
                            Ptr::new(rt::literal(b")\0")),
                        ),
                        Ptr::new(rt::literal(b": Converting phi input with a TruncateFloat64ToInt32\0")),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
                return;
            }
            rt::dcheck!(matches!(from_repr, ValueRepresentation::HoleyFloat64));
            phi.change_input(input_index, self.add_new_node_no_input_conversion_at_block_end::<TruncateHoleyFloat64ToInt32, 0, { NodeBase::OPCODE_OF_TRUNCATE_HOLEY_FLOAT64_TO_INT32 as u16 }>(phi.predecessor_at(input_index), initializer_list::of(&[input_phi.cast()])).cast());
            if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 58>(
                    shl::<_, 2>(
                        shl_3::<_, Ptr<PrintNodeLabel>>(
                            shl::<_, 3>(
                                shl_2(shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))), input_index),
                                Ptr::new(rt::literal(b" (\0")),
                            ),
                            Ptr::to(&mut PrintNodeLabel::new(input.base.base.p())),
                        ),
                        Ptr::new(rt::literal(b")\0")),
                    ),
                    Ptr::new(rt::literal(b": Converting phi input with a TruncateHoleyFloat64ToInt32\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            return;
        }
        rt::dcheck!(
            matches!(from_repr, ValueRepresentation::Float64) && matches!(repr, ValueRepresentation::HoleyFloat64)
        );
        phi.change_input(input_index, self.add_new_node_no_input_conversion_at_block_end::<ChangeFloat64ToHoleyFloat64, 0, { NodeBase::OPCODE_OF_CHANGE_FLOAT64_TO_HOLEY_FLOAT64 as u16 }>(phi.predecessor_at(input_index), initializer_list::of(&[input_phi.cast()])).cast());
        if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 58>(
                shl::<_, 2>(
                    shl_3::<_, Ptr<PrintNodeLabel>>(
                        shl::<_, 3>(
                            shl_2(shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))), input_index),
                            Ptr::new(rt::literal(b" (\0")),
                        ),
                        Ptr::to(&mut PrintNodeLabel::new(input.base.base.p())),
                    ),
                    Ptr::new(rt::literal(b")\0")),
                ),
                Ptr::new(rt::literal(b": Converting phi input with a ChangeFloat64ToHoleyFloat64\0")),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
    }

    /// Update the inputs of {phi} so that they all have {repr} representation, and
    /// updates {phi}'s representation to {repr}.
    pub unsafe fn convert_tagged_phi_to(
        &self,
        phi: Ptr<Phi>,
        repr: ValueRepresentation,
        untagging_kinds: Ptr<SmallVector<UntaggingKind, 8>>,
        truncating: bool,
    ) {
        rt::dcheck!(!truncating || matches!(repr, ValueRepresentation::Int32));
        // We currently only support Int32, Float64, and holey_float64 untagged phis.
        rt::dcheck!(matches!(
            repr,
            ValueRepresentation::Int32 | ValueRepresentation::Float64 | ValueRepresentation::HoleyFloat64
        ));
        phi.change_representation(repr);
        let mut input_index: i32 = 0;
        while input_index < phi.input_count() {
            let input = phi.input_mut(input_index).node();
            match *untagging_kinds.index(input_index as usize) {
                UntaggingKind::SmiConstant => {
                    self.untag_smi_constant_input(phi, repr, input_index, (*input).cast_mut::<SmiConstant>());
                }
                UntaggingKind::HeapNumberConstant => {
                    self.untag_constant_input(phi, repr, truncating, input_index, (*input).cast_mut::<HeapConstant>());
                }
                UntaggingKind::UndefinedConstant => 'switch: {
                    if truncating {
                        // Truncated phis have no tagged and no deopt-frame uses (those
                        // record kTagged/kNonTruncated hints, which prevent truncated
                        // untagging), so the undefined value cannot be observed and can be
                        // replaced by its truncation:
                        // to_int32(ToNumber(undefined)) = to_int32(NaN) = 0.
                        rt::dcheck!(matches!(repr, ValueRepresentation::Int32));
                        if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                            rt::object!(t = StdoutStream::construct());
                            shl::<_, 38>(
                                shl::<_, 2>(
                                    shl_3::<_, Ptr<PrintNodeLabel>>(
                                        shl::<_, 3>(
                                            shl_2(
                                                shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))),
                                                input_index,
                                            ),
                                            Ptr::new(rt::literal(b" (\0")),
                                        ),
                                        Ptr::to(&mut PrintNodeLabel::new(input.base.base.p())),
                                    ),
                                    Ptr::new(rt::literal(b")\0")),
                                ),
                                Ptr::new(rt::literal(b": Making Int32 0 instead of undefined\0")),
                            )
                            .cast::<ostream>()
                            .shl(Some(endl_plain));
                        }
                        phi.change_input(input_index, self.graph.get_int32_constant(0).cast());
                        break 'switch;
                    }
                    rt::dcheck!(matches!(repr, ValueRepresentation::HoleyFloat64));
                    if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                        rt::object!(t = StdoutStream::construct());
                        shl::<_, 61>(
                            shl::<_, 2>(
                                shl_3::<_, Ptr<PrintNodeLabel>>(
                                    shl::<_, 3>(
                                        shl_2(shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))), input_index),
                                        Ptr::new(rt::literal(b" (\0")),
                                    ),
                                    Ptr::to(&mut PrintNodeLabel::new(input.base.base.p())),
                                ),
                                Ptr::new(rt::literal(b")\0")),
                            ),
                            Ptr::new(rt::literal(b": Making undefined-pattern HoleyFloat64 instead of undefined\0")),
                        )
                        .cast::<ostream>()
                        .shl(Some(endl_plain));
                    }
                    phi.change_input(
                        input_index,
                        self.graph.get_holey_float64_constant(Float64::undefined_nan()).base.base.base.base.p(),
                    );
                }
                UntaggingKind::Conversion => {
                    // DCHECK(input->is_conversion() || input->Is<ReturnedValue>());
                    self.untag_conversion_input(phi, repr, truncating, input_index, input);
                }
                UntaggingKind::UntaggedPhi => {
                    self.untag_untagged_phi_input(phi, repr, truncating, input_index, (*input).cast_mut::<Phi>());
                }
                UntaggingKind::SelfBackedge => {
                    // Nothing to do.
                    rt::dcheck!(input.value_representation() == repr);
                    // DCHECK(input->Is<Phi>());
                    rt::dcheck!(phi.is_backedge_offset(input_index));
                }
                UntaggingKind::SpeculativePhiBackedge => {
                    self.untag_backedge_phi_input(phi, repr, input_index, (*input).cast_mut::<Phi>());
                }
                UntaggingKind::KnownSmi
                | UntaggingKind::KnownNumber
                | UntaggingKind::SpeculativeAny
                | UntaggingKind::SpeculativeOSRValue => {
                    self.untag_input_with_hoisted_untagging(
                        phi,
                        repr,
                        truncating,
                        input_index,
                        input,
                        *untagging_kinds.index(input_index as usize),
                    );
                }
                UntaggingKind::None => {
                    if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                        rt::object!(t = StdoutStream::construct());
                        shl::<_, 33>(
                            shl::<_, 2>(
                                shl_3::<_, Ptr<PrintNodeLabel>>(
                                    shl::<_, 3>(
                                        shl_2(shl::<_, 13>(t, Ptr::new(rt::literal(b"    @ Input \0"))), input_index),
                                        Ptr::new(rt::literal(b" (\0")),
                                    ),
                                    Ptr::to(&mut PrintNodeLabel::new(input.base.base.p())),
                                ),
                                Ptr::new(rt::literal(b")\0")),
                            ),
                            Ptr::new(rt::literal(b": Invalid input for untagged phi\0")),
                        )
                        .cast::<ostream>()
                        .shl(Some(endl_plain));
                    }
                    unreachable!();
                }
            }
            input_index = input_index.wrapping_add(1);
        }
    }

    /// Updates {old_untagging} to reflect that its Phi input has been untagged and
    /// that a different conversion is now needed.
    pub unsafe fn update_untagging_of_phi(
        &self,
        phi: Ptr<Phi>,
        old_untagging: Ptr<ValueNode>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::dcheck!(NodeBase::input_count(&*old_untagging) == 1);
        // DCHECK(old_untagging->input(0).node()->Is<Phi>());
        let from_repr = old_untagging.input_mut(0).node().value_representation();
        let to_repr = old_untagging.value_representation();
        // Since initially Phis are tagged, it would make not sense for
        // {old_conversion} to convert a Phi to a Tagged value.
        rt::dcheck!(!matches!(to_repr, ValueRepresentation::Tagged));
        // The graph builder never inserts Tagged->Uint32 conversions (and thus, we
        // don't handle them in GetOpcodeForCheckedConversion).
        rt::dcheck!(!matches!(to_repr, ValueRepresentation::Uint32));
        if matches!(from_repr, ValueRepresentation::Tagged) {
            // The Phi hasn't been untagged, so we leave the conversion as it is.
            return ProcessResult::Continue;
        }
        if old_untagging.is::<{ NodeBase::OPCODE_OF_CHECKED_SMI_UNTAG as u16 }>() && smi_values_are31_bits() {
            if matches!(self.get_retagging_kind_for_phi(phi), RetaggingKind::HeapNumber) {
                // Similar to CheckSmi, the CheckedSmiUntag **must** fail if the Phi has a
                // non-Smi type (cf comment in UpdateNodePhiInput(CheckSmi)).
                return self.emit_unconditional_deopt(old_untagging.base.base.p(), DeoptimizeReason::NotASmi);
            }
            // CheckedSmiUntag serves a dual-purpose: it untags a Smi but it also
            // ensures that this value is a Smi (and is therefore in Smi range). We need
            // to make sure to preserve both of these aspects.
            rt::dcheck!(matches!(to_repr, ValueRepresentation::Int32));
            match from_repr {
                ValueRepresentation::Int32 => {
                    old_untagging.overwrite_with::<CheckedSmiSizedInt32, { NodeBase::OPCODE_OF_CHECKED_SMI_SIZED_INT32 as u16 }, CheckedSmiSizedInt32>();
                }
                ValueRepresentation::Float64 => {
                    old_untagging.overwrite_with::<CheckedFloat64ToSmiSizedInt32, { NodeBase::OPCODE_OF_CHECKED_FLOAT64_TO_SMI_SIZED_INT32 as u16 }, CheckedFloat64ToSmiSizedInt32>();
                }
                ValueRepresentation::HoleyFloat64 => {
                    old_untagging.overwrite_with::<CheckedHoleyFloat64ToSmiSizedInt32, { NodeBase::OPCODE_OF_CHECKED_HOLEY_FLOAT64_TO_SMI_SIZED_INT32 as u16 }, CheckedHoleyFloat64ToSmiSizedInt32>();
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
            // DCHECK_IMPLIES(smi_values_are31_bits(), !old_untagging->Is<CheckedSmiUntag>());
            old_untagging.overwrite_with::<Identity, { NodeBase::OPCODE_OF_IDENTITY as u16 }, Identity>();
            // All uses (except deopt frame ones) of this identity node will by bypassed
            // in update_non_untagging_node_inputs. The node does not need to be in the
            // graph.
            return ProcessResult::Remove;
        }
        if old_untagging.is::<{ NodeBase::OPCODE_OF_UNSAFE_SMI_UNTAG as u16 }>() {
            // UnsafeSmiTag are only inserted when the node is a known Smi. If the
            // current phi has a Float64/Uint32 representation, then we can safely
            // truncate it to Int32, because we know that the Float64/Uint32 fits in a
            // Smi, and therefore in an Int32.
            if matches!(from_repr, ValueRepresentation::Float64) {
                old_untagging.overwrite_with::<UnsafeFloat64ToInt32, { NodeBase::OPCODE_OF_UNSAFE_FLOAT64_TO_INT32 as u16 }, UnsafeFloat64ToInt32>();
            } else if matches!(from_repr, ValueRepresentation::HoleyFloat64) {
                old_untagging.overwrite_with::<UnsafeHoleyFloat64ToInt32, { NodeBase::OPCODE_OF_UNSAFE_HOLEY_FLOAT64_TO_INT32 as u16 }, UnsafeHoleyFloat64ToInt32>();
            } else {
                rt::dcheck!(matches!(from_repr, ValueRepresentation::Int32));
                old_untagging.overwrite_with::<Identity, { NodeBase::OPCODE_OF_IDENTITY as u16 }, Identity>();
                // All uses (except deopt frame ones) of this identity node will by
                // bypassed in update_non_untagging_node_inputs. The node does not need to be
                // in the graph.
                return ProcessResult::Remove;
            }
            return ProcessResult::Continue;
        }
        if old_untagging.is::<{ NodeBase::OPCODE_OF_TRUNCATE_UNSAFE_NUMBER_AS_SAFE_INT_TO_INT32 as u16 }>()
            || old_untagging.is::<{ NodeBase::OPCODE_OF_TRUNCATE_CHECKED_NUMBER_AS_SAFE_INT_TO_INT32 as u16 }>()
        {
            // These conversions truncate to Int32 but must keep the
            // AdditiveSafeInteger range check: the truncation pass turned
            // Float64SpeculateSafeAdd chains into Int32 operations, which is only
            // value-equivalent as long as inputs stay in the safe integer range.
            // Using a fully checked Float64->Int32 conversion here instead would
            // deopt for any value outside Int32 range and cause deopt loops.
            if matches!(from_repr, ValueRepresentation::Float64) {
                old_untagging.overwrite_with::<TruncateFloat64AsSafeIntToInt32, { NodeBase::OPCODE_OF_TRUNCATE_FLOAT64_AS_SAFE_INT_TO_INT32 as u16 }, TruncateFloat64AsSafeIntToInt32>();
                return ProcessResult::Continue;
            }
            // A phi with holey-float64 inputs untags to holey_float64. The
            // holey_float64 variant keeps the safe_int range check (deopting on the hole,
            // which is not a safe_int) rather than falling through to the generic
            // CheckedHoleyFloat64ToInt32, which deopt-loops on safe integers outside
            // Int32 range.
            // holey_float64 is the only remaining possibility here: Tagged/Float64
            // returned above, and Int32 was folded to Identity by the from == to check.
            rt::dcheck!(matches!(from_repr, ValueRepresentation::HoleyFloat64));
            old_untagging.overwrite_with::<TruncateHoleyFloat64AsSafeIntToInt32, { NodeBase::OPCODE_OF_TRUNCATE_HOLEY_FLOAT64_AS_SAFE_INT_TO_INT32 as u16 }, TruncateHoleyFloat64AsSafeIntToInt32>();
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
        if old_untagging.is::<{ NodeBase::OPCODE_OF_TRUNCATE_UNSAFE_NUMBER_OR_ODDBALL_TO_INT32 as u16 }>() {
            conversion_is_truncating_float64 = true;
        } else if old_untagging.is::<{ NodeBase::OPCODE_OF_TRUNCATE_CHECKED_NUMBER_OR_ODDBALL_TO_INT32 as u16 }>() {
            if matches!(from_repr, ValueRepresentation::HoleyFloat64) {
                let truncate = (*old_untagging).cast_mut::<TruncateCheckedNumberOrOddballToInt32>();
                // A holey_float64 hole really means Undefined rather than the_hole:
                // whenever it gets rematerialized, it will always be rematerialized as
                // Undefined. Assumptions without Undefined need to deopt on
                // Hole/Undefined before truncating the Float64 value to Int32.
                if !node_type_can_be(truncate.assumed_input_type(), node_type::UNDEFINED) {
                    self.m().eager_deopt_frame = old_untagging.eager_deopt_info_mut().top_frame_mut();
                    self.add_new_node_no_input_conversion::<CheckHoleyFloat64NotHoleOrUndefined, 56, { NodeBase::OPCODE_OF_CHECK_HOLEY_FLOAT64_NOT_HOLE_OR_UNDEFINED as u16 }>(self.reducer.current_block(), BasicBlockPosition::at(state.node_index()), initializer_list::of(&[phi.cast()]));
                }
                // DCHECK_EQ(from_repr, ValueRepresentation::kFloat64);
            }
            conversion_is_truncating_float64 = true;
        }
        let mut needed_conversion = get_opcode_for_conversion(from_repr, to_repr, conversion_is_truncating_float64);
        if matches!(from_repr, ValueRepresentation::HoleyFloat64) {
            let number_untagging = old_untagging.try_cast_mut::<CheckedNumberOrOddballToFloat64, { NodeBase::OPCODE_OF_CHECKED_NUMBER_OR_ODDBALL_TO_FLOAT64 as u16 }>();
            if !number_untagging.is_null() {
                if node_type_is(
                    number_untagging.assumed_input_type(),
                    node_type::NUMBER_OR_BOOLEAN,
                    NodeTypeIsVariant::AllowNone,
                ) {
                    // {phi} is a holey_float64 (and thus, it could be a hole), but the
                    // original untagging did not allow holes.
                    needed_conversion = Opcode::CheckedHoleyFloat64ToFloat64;
                }
            } else if old_untagging.is::<{ NodeBase::OPCODE_OF_CHECKED_NUMBER_TO_FLOAT64 as u16 }>() {
                // {phi} is a holey_float64 (and thus, it could be a hole), but the
                // original untagging did not allow holes.
                needed_conversion = Opcode::CheckedHoleyFloat64ToFloat64;
            }
        }
        if needed_conversion != old_untagging.opcode() {
            old_untagging
                .overwrite_with_with_new_opcode(needed_conversion, OptionalOpProperties::from_nullopt_t(NULLOPT));
        }
        ProcessResult::Continue
    }

    pub unsafe fn update_node_phi_input(
        &self,
        node: Ptr<NumberToString>,
        phi: Ptr<Phi>,
        input_index: i32,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        match phi.cast::<ValueNode>().value_representation() {
            ValueRepresentation::Tagged => ProcessResult::Continue,
            ValueRepresentation::Int32 => {
                NodeBase::overwrite_with::<Int32ToString, { NodeBase::OPCODE_OF_INT32_TO_STRING as u16 }, Int32ToString>(
                    &*node,
                );
                ProcessResult::Continue
            }
            ValueRepresentation::Float64 => {
                NodeBase::overwrite_with::<
                    Float64ToString,
                    { NodeBase::OPCODE_OF_FLOAT64_TO_STRING as u16 },
                    Float64ToString,
                >(&*node);
                ProcessResult::Continue
            }
            ValueRepresentation::HoleyFloat64 => {
                // NumberToString is only emitted for inputs that are known to be numbers.
                let input = self.add_new_node_no_input_conversion::<UnsafeHoleyFloat64ToFloat64, 0, { NodeBase::OPCODE_OF_UNSAFE_HOLEY_FLOAT64_TO_FLOAT64 as u16 }>(self.reducer.current_block(), BasicBlockPosition::start(), initializer_list::of(&[phi.cast()])).cast::<ValueNode>();
                NodeBase::overwrite_with::<
                    Float64ToString,
                    { NodeBase::OPCODE_OF_FLOAT64_TO_STRING as u16 },
                    Float64ToString,
                >(&*node);
                NodeBase::change_input(&*node, input_index, input);
                ProcessResult::Continue
            }
            ValueRepresentation::Uint32
            | ValueRepresentation::IntPtr
            | ValueRepresentation::RawPtr
            | ValueRepresentation::None => unreachable!(),
        }
    }
}

rt::forward!(MaglevPhiRepresentationSelector as UpdateNodePhiInput<NumberToString>: update_node_phi_input(&self, node: Ptr<NumberToString>, phi: Ptr<Phi>, input_index: i32, state: Ptr<ProcessingState>) -> ProcessResult = Self::update_node_phi_input);

impl MaglevPhiRepresentationSelector {
    pub unsafe fn update_node_phi_input_check_smi(
        &self,
        node: Ptr<CheckSmi>,
        phi: Ptr<Phi>,
        input_index: i32,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::dcheck!(input_index == 0);
        if matches!(phi.cast::<ValueNode>().value_representation(), ValueRepresentation::Tagged) {
            // Note that it's important to get this case out of the way before the
            // `CHECK(node_type_can_be(...))` below, since with loop phis, we could end up
            // with a Phi with non-Smi static type flowing into this CheckSmi. With
            // Turbolev, the GraphOptimizer should replace such smi checks by
            // unconditional deopts, but with Maglev, the GraphOptimizer doesn't run so
            // we can end up in this situation.
            return ProcessResult::Continue;
        }
        if matches!(self.get_retagging_kind_for_phi(phi), RetaggingKind::HeapNumber) {
            // The retagging rule is that Phis whose type cannot be Smi are always
            // retagged to HeapNumber, and every other Phi is retagged to Number with
            // canonicalize_smi=true. So, if we somehow end up with a Phi with non-smi
            // type flowing into a CheckSmi, the CheckSmi **must** fail, even if the
            // value of the Phi is representable on a Smi. This should only happen if
            // non-eager optimizations earlier lead to a type-any value initially
            // flowing into the CheckSmi but then subsequent optimizations revealed that
            // the input had non-Smi type but didn't replace the CheckSmi by an
            // unconditional deopt.
            return self.emit_unconditional_deopt(node.base.base.base.base.base.p(), DeoptimizeReason::NotASmi);
        }
        match phi.cast::<ValueNode>().value_representation() {
            ValueRepresentation::Int32 => {
                if !smi_values_are32_bits() {
                    NodeBase::overwrite_with::<
                        CheckInt32IsSmi,
                        { NodeBase::OPCODE_OF_CHECK_INT32_IS_SMI as u16 },
                        CheckInt32IsSmi,
                    >(&*node);
                    ProcessResult::Continue
                } else {
                    ProcessResult::Remove
                }
            }
            ValueRepresentation::Float64 => {
                NodeBase::overwrite_with::<
                    CheckFloat64IsSmi,
                    { NodeBase::OPCODE_OF_CHECK_FLOAT64_IS_SMI as u16 },
                    CheckFloat64IsSmi,
                >(&*node);
                ProcessResult::Continue
            }
            ValueRepresentation::HoleyFloat64 => {
                NodeBase::overwrite_with::<
                    CheckHoleyFloat64IsSmi,
                    { NodeBase::OPCODE_OF_CHECK_HOLEY_FLOAT64_IS_SMI as u16 },
                    CheckHoleyFloat64IsSmi,
                >(&*node);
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

rt::forward!(MaglevPhiRepresentationSelector as UpdateNodePhiInput<CheckSmi>: update_node_phi_input(&self, node: Ptr<CheckSmi>, phi: Ptr<Phi>, input_index: i32, state: Ptr<ProcessingState>) -> ProcessResult = Self::update_node_phi_input_check_smi);

impl MaglevPhiRepresentationSelector {
    pub unsafe fn update_node_phi_input_check_number(
        &self,
        node: Ptr<CheckNumber>,
        phi: Ptr<Phi>,
        input_index: i32,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        match phi.cast::<ValueNode>().value_representation() {
            ValueRepresentation::Int32 | ValueRepresentation::Float64 => {
                // The phi was untagged to a Int32 or Float64, so we know that it's a
                // number. We thus remove this CheckNumber from the graph.
                ProcessResult::Remove
            }
            ValueRepresentation::HoleyFloat64 => {
                // We need to check that the phi is not the hole nan.
                NodeBase::overwrite_with::<
                    CheckHoleyFloat64NotHoleOrUndefined,
                    { NodeBase::OPCODE_OF_CHECK_HOLEY_FLOAT64_NOT_HOLE_OR_UNDEFINED as u16 },
                    CheckHoleyFloat64NotHoleOrUndefined,
                >(&*node);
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

rt::forward!(MaglevPhiRepresentationSelector as UpdateNodePhiInput<CheckNumber>: update_node_phi_input(&self, node: Ptr<CheckNumber>, phi: Ptr<Phi>, input_index: i32, state: Ptr<ProcessingState>) -> ProcessResult = Self::update_node_phi_input_check_number);

impl MaglevPhiRepresentationSelector {
    // DCHECK_EQ(input_index, 0);
    pub unsafe fn update_node_phi_input_assume_type(
        &self,
        node: Ptr<AssumeType>,
        phi: Ptr<Phi>,
        input_index: i32,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        ProcessResult::Continue
    }

    /// When a CheckedNumberOrOddballToUint8Clamped has an untagged Phi as input, we
    /// clamp the untagged value directly instead of retagging the Phi: an untagged
    /// phi is guaranteed to hold a number, except that holey_float64 phis may hold
    /// the hole or undefined NaN patterns, which clamp to 0 — exactly the result of
    /// clamping ToNumber(undefined) = NaN.
    pub unsafe fn update_node_phi_input_checked_number_or_oddball_to_uint8_clamped(
        &self,
        node: Ptr<CheckedNumberOrOddballToUint8Clamped>,
        phi: Ptr<Phi>,
        input_index: i32,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::dcheck!(input_index == 0);
        match phi.cast::<ValueNode>().value_representation() {
            ValueRepresentation::Int32 => {
                NodeBase::overwrite_with::<
                    Int32ToUint8Clamped,
                    { NodeBase::OPCODE_OF_INT32_TO_UINT8_CLAMPED as u16 },
                    Int32ToUint8Clamped,
                >(&*node);
                ProcessResult::Continue
            }
            ValueRepresentation::Float64 => {
                NodeBase::overwrite_with::<
                    Float64ToUint8Clamped,
                    { NodeBase::OPCODE_OF_FLOAT64_TO_UINT8_CLAMPED as u16 },
                    Float64ToUint8Clamped,
                >(&*node);
                ProcessResult::Continue
            }
            ValueRepresentation::HoleyFloat64 => {
                let input = self.add_new_node_no_input_conversion::<UnsafeHoleyFloat64ToFloat64, 0, { NodeBase::OPCODE_OF_UNSAFE_HOLEY_FLOAT64_TO_FLOAT64 as u16 }>(self.reducer.current_block(), BasicBlockPosition::start(), initializer_list::of(&[phi.cast()])).cast::<ValueNode>();
                NodeBase::overwrite_with::<
                    Float64ToUint8Clamped,
                    { NodeBase::OPCODE_OF_FLOAT64_TO_UINT8_CLAMPED as u16 },
                    Float64ToUint8Clamped,
                >(&*node);
                NodeBase::change_input(&*node, 0, input);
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

rt::forward!(MaglevPhiRepresentationSelector as UpdateNodePhiInput<CheckedNumberOrOddballToUint8Clamped>: update_node_phi_input(&self, node: Ptr<CheckedNumberOrOddballToUint8Clamped>, phi: Ptr<Phi>, input_index: i32, state: Ptr<ProcessingState>) -> ProcessResult = Self::update_node_phi_input_checked_number_or_oddball_to_uint8_clamped);

impl MaglevPhiRepresentationSelector {
    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        // DCHECK_EQ(block, reducer.current_block());
        self.reducer.flush_nodes_to_block();
        BlockProcessResult::Continue
    }

    /// When a BranchIfToBooleanTrue has an untagged Int32/Float64 Phi as input, we
    /// convert it to a BranchIfInt32ToBooleanTrue/BranchIfFloat6ToBooleanTrue to
    /// avoid retagging the Phi.
    pub unsafe fn update_node_phi_input_branch_if_to_boolean_true(
        &self,
        node: Ptr<BranchIfToBooleanTrue>,
        phi: Ptr<Phi>,
        input_index: i32,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        rt::dcheck!(input_index == 0);
        match phi.cast::<ValueNode>().value_representation() {
            ValueRepresentation::Int32 => {
                node.overwrite_with::<BranchIfInt32ToBooleanTrue, { NodeBase::OPCODE_OF_BRANCH_IF_INT32_TO_BOOLEAN_TRUE as u16 }, NodeBase>();
                ProcessResult::Continue
            }
            ValueRepresentation::Float64 => {
                node.overwrite_with::<BranchIfFloat64ToBooleanTrue, { NodeBase::OPCODE_OF_BRANCH_IF_FLOAT64_TO_BOOLEAN_TRUE as u16 }, NodeBase>();
                ProcessResult::Continue
            }
            ValueRepresentation::HoleyFloat64 => {
                node.overwrite_with::<BranchIfHoleyFloat64ToBooleanTrue, { NodeBase::OPCODE_OF_BRANCH_IF_HOLEY_FLOAT64_TO_BOOLEAN_TRUE as u16 }, NodeBase>();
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

rt::forward!(MaglevPhiRepresentationSelector as UpdateNodePhiInput<BranchIfToBooleanTrue>: update_node_phi_input(&self, node: Ptr<BranchIfToBooleanTrue>, phi: Ptr<Phi>, input_index: i32, state: Ptr<ProcessingState>) -> ProcessResult = Self::update_node_phi_input_branch_if_to_boolean_true);

impl MaglevPhiRepresentationSelector {
    /// When a ToBoolean/ToBooleanLogicalNot has an untagged Int32/Float64 Phi as
    /// input, we convert it to a Int32ToBoolean/Float6ToBoolean to avoid retagging
    /// the Phi. Note that it's not only for performance but also has a correctness
    /// aspect: the CheckType of the ToBoolean could become wrong because of phi
    /// untagging because retagging Float64s can produce Smis due to
    /// canonicalization.
    pub unsafe fn update_node_phi_input_to_boolean(
        &self,
        node: Ptr<ToBoolean>,
        phi: Ptr<Phi>,
        input_index: i32,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.update_node_phi_input_for_to_boolean_to_boolean(node, phi, input_index, /* flip= */ false)
    }
}

rt::forward!(MaglevPhiRepresentationSelector as UpdateNodePhiInput<ToBoolean>: update_node_phi_input(&self, node: Ptr<ToBoolean>, phi: Ptr<Phi>, input_index: i32, state: Ptr<ProcessingState>) -> ProcessResult = Self::update_node_phi_input_to_boolean);

impl MaglevPhiRepresentationSelector {
    pub unsafe fn update_node_phi_input_to_boolean_logical_not(
        &self,
        node: Ptr<ToBooleanLogicalNot>,
        phi: Ptr<Phi>,
        input_index: i32,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.update_node_phi_input_for_to_boolean_to_boolean_logical_not(node, phi, input_index, /* flip= */ true)
    }
}

rt::forward!(MaglevPhiRepresentationSelector as UpdateNodePhiInput<ToBooleanLogicalNot>: update_node_phi_input(&self, node: Ptr<ToBooleanLogicalNot>, phi: Ptr<Phi>, input_index: i32, state: Ptr<ProcessingState>) -> ProcessResult = Self::update_node_phi_input_to_boolean_logical_not);

impl MaglevPhiRepresentationSelector {
    /// When a BranchIfToBooleanTrue has an untagged Int32/Float64 Phi as input, we
    /// convert it to a BranchIfInt32ToBooleanTrue/BranchIfFloat6ToBooleanTrue to
    /// avoid retagging the Phi.
    pub unsafe fn update_node_phi_input_for_to_boolean_to_boolean(
        &self,
        node: Ptr<ToBoolean>,
        phi: Ptr<Phi>,
        input_index: i32,
        flip: bool,
    ) -> ProcessResult {
        // DCHECK_EQ(input_index, 0);
        match phi.cast::<ValueNode>().value_representation() {
            ValueRepresentation::Int32 => {
                NodeBase::overwrite_with::<Int32ToBoolean, { NodeBase::OPCODE_OF_INT32_TO_BOOLEAN as u16 }, NodeBase>(
                    &*node,
                )
                .set_flip(flip);
                ProcessResult::Continue
            }
            ValueRepresentation::Float64 => {
                NodeBase::overwrite_with::<Float64ToBoolean, { NodeBase::OPCODE_OF_FLOAT64_TO_BOOLEAN as u16 }, NodeBase>(&*node).set_flip(flip);
                ProcessResult::Continue
            }
            ValueRepresentation::HoleyFloat64 => {
                // Note that the ToBoolean of the_hole is False, and
                // UnsafeHoleyFloat64ToFloat64(the_hole) produces NaN, whose ToBoolean is
                // also False.
                let input = self.add_new_node_no_input_conversion::<UnsafeHoleyFloat64ToFloat64, 0, { NodeBase::OPCODE_OF_UNSAFE_HOLEY_FLOAT64_TO_FLOAT64 as u16 }>(self.reducer.current_block(), BasicBlockPosition::start(), initializer_list::of(&[phi.cast()])).cast::<ValueNode>();
                NodeBase::overwrite_with::<Float64ToBoolean, { NodeBase::OPCODE_OF_FLOAT64_TO_BOOLEAN as u16 }, NodeBase>(&*node).set_flip(flip);
                NodeBase::change_input(&*node, 0, input);
                ProcessResult::Continue
            }
            ValueRepresentation::Tagged => {
                // The current phi isn't tagged, but it's possible for one of its input to
                // have been untagged and retagged to Smi instead of HeapObject. We thus
                // conservatively always set the CheckType of
                // ToBoolean/ToBooleanLogicalNot to CheckHeapObject here.
                node.set_check_type(CheckType::CheckHeapObject);
                ProcessResult::Continue
            }
            ValueRepresentation::Uint32
            | ValueRepresentation::IntPtr
            | ValueRepresentation::RawPtr
            | ValueRepresentation::None => unreachable!(),
        }
    }

    pub unsafe fn update_node_phi_input_for_to_boolean_to_boolean_logical_not(
        &self,
        node: Ptr<ToBooleanLogicalNot>,
        phi: Ptr<Phi>,
        input_index: i32,
        flip: bool,
    ) -> ProcessResult {
        // DCHECK_EQ(input_index, 0);
        match phi.cast::<ValueNode>().value_representation() {
            ValueRepresentation::Int32 => {
                NodeBase::overwrite_with::<Int32ToBoolean, { NodeBase::OPCODE_OF_INT32_TO_BOOLEAN as u16 }, NodeBase>(
                    &*node,
                )
                .set_flip(flip);
                ProcessResult::Continue
            }
            ValueRepresentation::Float64 => {
                NodeBase::overwrite_with::<Float64ToBoolean, { NodeBase::OPCODE_OF_FLOAT64_TO_BOOLEAN as u16 }, NodeBase>(&*node).set_flip(flip);
                ProcessResult::Continue
            }
            ValueRepresentation::HoleyFloat64 => {
                // Note that the ToBoolean of the_hole is False, and
                // UnsafeHoleyFloat64ToFloat64(the_hole) produces NaN, whose ToBoolean is
                // also False.
                let input = self.add_new_node_no_input_conversion::<UnsafeHoleyFloat64ToFloat64, 0, { NodeBase::OPCODE_OF_UNSAFE_HOLEY_FLOAT64_TO_FLOAT64 as u16 }>(self.reducer.current_block(), BasicBlockPosition::start(), initializer_list::of(&[phi.cast()])).cast::<ValueNode>();
                NodeBase::overwrite_with::<Float64ToBoolean, { NodeBase::OPCODE_OF_FLOAT64_TO_BOOLEAN as u16 }, NodeBase>(&*node).set_flip(flip);
                NodeBase::change_input(&*node, 0, input);
                ProcessResult::Continue
            }
            ValueRepresentation::Tagged => {
                // The current phi isn't tagged, but it's possible for one of its input to
                // have been untagged and retagged to Smi instead of HeapObject. We thus
                // conservatively always set the CheckType of
                // ToBoolean/ToBooleanLogicalNot to CheckHeapObject here.
                node.set_check_type(CheckType::CheckHeapObject);
                ProcessResult::Continue
            }
            ValueRepresentation::Uint32
            | ValueRepresentation::IntPtr
            | ValueRepresentation::RawPtr
            | ValueRepresentation::None => unreachable!(),
        }
    }

    /// {node} was using {phi} without any untagging, which means that it was using
    /// {phi} as a tagged value, so, if we've untagged {phi}, we need to re-tag it
    /// for {node}.
    pub unsafe fn update_node_phi_input_node_base(
        &self,
        node: Ptr<NodeBase>,
        phi: Ptr<Phi>,
        input_index: i32,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        if node.is_conversion()
            || is_truncating_to_int32(node.opcode())
            || node.is::<{ NodeBase::OPCODE_OF_RETURNED_VALUE as u16 }>()
        {
            // {node} can't be an Untagging if we reached this point (because
            // UpdateNodePhiInput is not called on untagging nodes).
            // DCHECK(!IsUntagging(node->opcode()));
            // So, {node} has to be a conversion that takes an input an untagged node,
            // and this input happens to be {phi}, which means that {node} is aware that
            // {phi} isn't tagged. This means that {node} was inserted during the
            // current phase. In this case, we don't do anything.
            rt::dcheck!(!matches!(phi.cast::<ValueNode>().value_representation(), ValueRepresentation::Tagged));
            // Since IsUntagging returns true for all Tagged->Int32 truncations, those
            // nodes will not reach this function. Furthermore, since the Phi is known
            // to be untagged (due to the prior DCHECK), and there are no Uint32 Phis,
            // any is_truncating_to_int32 node that reaches here must be a Float64->Int32
            // or a holey_float64->Int32 truncation.
            rt::dcheck!(
                !is_truncating_to_int32(node.opcode()) || phi.cast::<ValueNode>().is_float64_or_holey_float64()
            );
        // DCHECK_NE(new_nodes.find(node), new_nodes.end());
        } else {
            node.change_input(
                input_index,
                self.ensure_phi_tagged(
                    phi,
                    self.reducer.current_block(),
                    BasicBlockPosition::start(),
                    state,
                    optional_2::from_nullopt_t(NULLOPT),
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
    pub unsafe fn get_retagging_kind_for_phi(&self, phi: Ptr<Phi>) -> RetaggingKind {
        let static_type = phi.type_();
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
        &self,
        phi: Ptr<Phi>,
        block: Ptr<BasicBlock>,
        pos: BasicBlockPosition,
        state: Ptr<ProcessingState>,
        predecessor_index: optional_2<i32>,
    ) -> Ptr<ValueNode> {
        // DCHECK_IMPLIES(state == nullptr, pos == BasicBlockPosition::End());
        if matches!(phi.cast::<ValueNode>().value_representation(), ValueRepresentation::Tagged) {
            return phi.cast();
        }
        // Try to find an existing Tagged conversion for {phi} in {phi_taggings}.
        if self.has_key(phi) {
            let key = self.get_key(phi);
            if predecessor_index.has_value() {
                let tagging = *self.phi_taggings.get_predecessor_value(key, *predecessor_index.value_mut());
                if !tagging.is_null() {
                    return tagging;
                }
            } else {
                let tagging = *self.phi_taggings.get(key);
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

        let kind = self.get_retagging_kind_for_phi(phi);
        // We didn't already Tag {phi} on the current path; creating this tagging now.
        let tagged: Ptr<ValueNode> = match phi.cast::<ValueNode>().value_representation() {
            ValueRepresentation::Float64 => {
                if matches!(kind, RetaggingKind::Smi) {
                    self.add_new_node_no_input_conversion::<UnsafeSmiTagFloat64, 0, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_FLOAT64 as u16 }>(block, pos, initializer_list::of(&[phi.cast()])).cast()
                } else {
                    self.add_new_node_no_input_conversion_2::<Float64ToTagged, _, 8, { NodeBase::OPCODE_OF_FLOAT64_TO_TAGGED as u16 }>(block, pos, initializer_list::of(&[phi.cast()]), Ptr::to(&mut mode_for_retagging_kind(kind))).cast()
                }
            }
            ValueRepresentation::HoleyFloat64 => {
                if matches!(kind, RetaggingKind::Smi) {
                    self.add_new_node_no_input_conversion::<UnsafeSmiTagHoleyFloat64, 0, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_HOLEY_FLOAT64 as u16 }>(block, pos, initializer_list::of(&[phi.cast()])).cast()
                } else {
                    self.add_new_node_no_input_conversion_2::<HoleyFloat64ToTagged, _, 8, { NodeBase::OPCODE_OF_HOLEY_FLOAT64_TO_TAGGED as u16 }>(block, pos, initializer_list::of(&[phi.cast()]), Ptr::to(&mut mode_for_retagging_kind(kind))).cast()
                }
            }
            ValueRepresentation::Int32 => {
                if matches!(kind, RetaggingKind::Smi) {
                    self.add_new_node_no_input_conversion::<UnsafeSmiTagInt32, 0, { NodeBase::OPCODE_OF_UNSAFE_SMI_TAG_INT32 as u16 }>(block, pos, initializer_list::of(&[phi.cast()])).cast()
                } else {
                    self.add_new_node_no_input_conversion_2::<Int32ToNumber, _, 8, { NodeBase::OPCODE_OF_INT32_TO_NUMBER as u16 }>(block, pos, initializer_list::of(&[phi.cast()]), Ptr::to(&mut mode_for_retagging_kind(kind))).cast()
                }
            }
            ValueRepresentation::Tagged
            | ValueRepresentation::Uint32
            | ValueRepresentation::IntPtr
            | ValueRepresentation::RawPtr
            | ValueRepresentation::None => unreachable!(),
        };
        if predecessor_index.has_value() {
            // We inserted the new tagging node in a predecessor of the current block,
            // so we shouldn't update the snapshot table for the current block (and we
            // can't update it for the predecessor either since its snapshot is sealed).
            // DCHECK_IMPLIES(block == reducer.current_block(), block->is_loop() && block->successors().size() == 1 &&
            //     block->successors().at(0) == block);
            return tagged;
        }
        if self.has_key(phi) {
            // The Key already existed, but wasn't set on the current path.
            self.phi_taggings.set(self.get_key(phi), tagged);
        } else {
            // The Key didn't already exist, so we create it now.
            let key = self.phi_taggings.new_key::<32>(Ptr::null());
            self.set_key(phi, key);
            self.phi_taggings.set(key, tagged);
        }
        tagged
    }

    /// If {block} is the start of a loop header, fix_loop_phis_backedge inserts the
    /// necessary tagging on the backedge of the loop Phis of the loop header.
    /// Additionally, if {block} contains untagged loop phis whose backedges have
    /// been updated to Identity, fix_loop_phis_backedge unwraps those Identity.
    pub unsafe fn fix_loop_phis_backedge(&self, block: Ptr<BasicBlock>) {
        // TODO(dmercadier): it would be interesting to compute a fix point for loop
        // phis, or at least to go over the loop header twice.
        if !block.has_phi() {
            return;
        }
        let range = block.phis();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while !begin.eq(end) {
            let phi = *begin.deref();
            let backedge_index = phi.backedge_index();
            let backedge = phi.backedge();
            if matches!(phi.cast::<ValueNode>().value_representation(), ValueRepresentation::Tagged) {
                // If the backedge is a Phi that was untagged, but {phi} is tagged, then
                // we need to retag the backedge.

                // Identity nodes are used to replace outdated untagging nodes after a phi
                // has been untagged. Here, since the backedge was initially tagged, it
                // couldn't have been such an untagging node, so it shouldn't be an
                // Identity node now.
                // DCHECK(!backedge->Is<Identity>());
                if !matches!(backedge.value_representation(), ValueRepresentation::Tagged) {
                    // Since all Phi inputs are initially tagged, the fact that the backedge
                    // is not tagged means that it's a Phi that we recently untagged.
                    // DCHECK(backedge->Is<Phi>());
                    phi.change_input(
                        backedge_index,
                        self.ensure_phi_tagged(
                            (*backedge).cast_mut::<Phi>(),
                            self.reducer.current_block(),
                            BasicBlockPosition::end(),
                            /* state */ Ptr::null(),
                            optional_2::from_nullopt_t(/* predecessor_index */ NULLOPT),
                        ),
                    );
                }
            } else {
                // If {phi} was untagged and its backedge became Identity, then we need to
                // unwrap it.
                rt::dcheck!(!matches!(phi.cast::<ValueNode>().value_representation(), ValueRepresentation::Tagged));
                if backedge.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
                    // {backedge} should have the same representation as {phi}, although if
                    // {phi} has holey_float64 representation, the backedge is allowed to
                    // have Float64 representation rather than holey_float64.
                    rt::dcheck!(
                        NodeBase::input_mut(&*backedge, 0).node().value_representation()
                            == phi.cast::<ValueNode>().value_representation()
                            || (matches!(
                                NodeBase::input_mut(&*backedge, 0).node().value_representation(),
                                ValueRepresentation::Float64
                            ) && matches!(
                                phi.cast::<ValueNode>().value_representation(),
                                ValueRepresentation::HoleyFloat64
                            ))
                    );
                    phi.change_input(backedge_index, backedge.input_mut(0).node());
                }
            }
            begin.inc();
        }
    }

    pub unsafe fn prepare_phi_taggings(&self, old_block: Ptr<BasicBlock>, new_block: Ptr<BasicBlock>) {
        // Sealing and saving current snapshot
        if self.phi_taggings.is_sealed() {
            self.phi_taggings.start_new_snapshot_initializer_list(
                initializer_list::<SnapshotTableSnapshot<Ptr<ValueNode>>>::new(),
                Ptr::to(&mut NoChangeCallback { _empty: 0 }),
            );
            return;
        }
        let old_snapshot = self.phi_taggings.seal();
        if old_block.id() as usize >= self.snapshots.size() {
            self.snapshots.resize(self.graph.max_block_id() as usize);
        }
        let saved_snapshot = self.snapshots.index_mut(old_block.id() as usize);
        if !saved_snapshot.has_value() {
            saved_snapshot.set(old_snapshot);
        }
        // Setting up new snapshot
        self.predecessors.clear();
        let is_eager_maglev =
            !self.graph.compilation_info().is_turbolev() && !V8_FLAGS.maglev_non_eager_inlining.to_value();
        let get_predecessor_snapshot = move |pred: Ptr<BasicBlock>| -> SnapshotTableSnapshot<Ptr<ValueNode>> {
            check_not_null!(pred, c"(pred) != nullptr");
            check!(!pred.is_dead(), c"!pred->is_dead()");
            if is_eager_maglev {
                check_lt!(pred.id(), new_block.id(), c"pred->id() < new_block->id()");
            }
            let _cmp = (pred.id() as usize) < self.snapshots.size();
            rt::check!(_cmp, v8_fatal, c"pred->id() < snapshots_.size()");
            check!(self.snapshots.index_mut(pred.id() as usize).has_value(), c"snapshots_[pred->id()].has_value()");
            self.snapshots.index_mut(pred.id() as usize).value()
        };
        if !new_block.is_merge_block() {
            // A single predecessor, no merge required, we just reuse its snapshot.
            self.predecessors.push_back(Ptr::to(&mut get_predecessor_snapshot(new_block.predecessor())));
        } else if new_block.is_loop() {
            if !new_block.state().is_resumable_loop() {
                // Non-resumable loops have a single forward edge that dominates the loop;
                // we can thus just use it as the initial snapshot for the loop.
                rt::dcheck!(new_block.predecessor_count() == 2);
                let forward_predecessor_index: i32 = 0;
                self.predecessors.push_back(Ptr::to(&mut get_predecessor_snapshot(
                    new_block.predecessor_at(forward_predecessor_index),
                )));
            } else {
                // ... while resumable loops can be entered without going through the
                // header. In that case we don't even attempt to reuse taggings from the
                // predecessors and just start fresh. We're thus leaving {predecessors}
                // empty here.
                // DCHECK(predecessors.empty());
            }
        } else {
            // A regular merge, we'll create Phis for Keys that have a value in all
            // predecessors.
            let mut i: i32 = 0;
            while i < new_block.predecessor_count() {
                self.predecessors.push_back(Ptr::to(&mut get_predecessor_snapshot(new_block.predecessor_at(i))));
                i += 1;
            }
        }
        let merge_taggings = move |key: SnapshotTableKey<Ptr<ValueNode>, NoKeyData>,
                                   predecessors: Vector<Ptr<ValueNode>>|
              -> Ptr<ValueNode> {
            for node in rt::values(predecessors.begin(), predecessors.end()) {
                if node.is_null() {
                    // There is a predecessor that doesn't have this Tagging, so we'll
                    // return nullptr, and if we need it in the future, we'll have to
                    // recreate it. An alternative would be to eagerly insert this Tagging
                    // in all of the other predecesors, but it's possible that it's not used
                    // anymore or not on all future path, so this could also introduce
                    // unnecessary tagging.
                    return Ptr::null();
                }
            }
            // Only non-loop merge blocks should require Phis.
            rt::dcheck!(new_block.is_merge_block());
            rt::dcheck!(!new_block.is_loop());
            // DCHECK_EQ(new_block->predecessor_count(), predecessors.size());
            // We create a Phi to merge all of the existing taggings.
            let predecessor_count = new_block.predecessor_count();
            let phi = NodeBase::make_usize_with_2_args::<Phi, Ptr<MergePointInterpreterFrameState>, Register, _, _, 0, 0>(
                self.zone(),
                predecessor_count as usize,
                Ptr::to(&mut new_block.state()),
                Ptr::to(&mut Register::new(Register::INVALID_INDEX)),
            );
            for i in 0..predecessor_count {
                phi.set_input(i, *predecessors.index(i as usize));
            }
            if self.reducer.has_graph_labeller() {
                self.reducer.register_node(phi.base.base.p());
            }
            new_block.add_phi(phi);
            phi.cast()
        };
        self.phi_taggings.start_new_snapshot_closure_no_change_callback(
            vector_of(self.predecessors.p()).to_vector(),
            merge_taggings,
            Ptr::to(&mut NoChangeCallback { _empty: 0 }),
        );
    }

    pub unsafe fn emit_unconditional_deopt(&self, node: Ptr<NodeBase>, reason: DeoptimizeReason) -> ProcessResult {
        self.m().eager_deopt_frame = node.eager_deopt_info_mut().top_frame_mut();
        let result = self.reducer.emit_unconditional_deopt(reason);
        check!(result.is_done_with_abort(), c"result.IsDoneWithAbort()");
        ProcessResult::TruncateBlock
    }

    pub unsafe fn should_skip_untagging(&self, phi: Ptr<Phi>) -> bool {
        if V8_FLAGS.maglev_untagged_phis_bisect_limit.to_value() >= 0 {
            let current = SHOULD_SKIP_UNTAGGING_COUNTER.p().post_inc(0);
            if current >= V8_FLAGS.maglev_untagged_phis_bisect_limit.to_value() {
                if V8_FLAGS.trace_maglev_phi_untagging.to_value() && self.graph.is_tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    let a = shl::<_, 10>(
                        shl_2(
                            shl::<_, 51>(
                                t,
                                Ptr::new(rt::literal(b"[maglev-phi-untag-bisect] SKIPPING Untagging Phi #\0")),
                            ),
                            current,
                        ),
                        Ptr::new(rt::literal(b" (owner: \0")),
                    );
                    rt::temp!(t_2, string);
                    phi.owner().to_string(t_2.p());
                    shl_string_2(
                        shl::<_, 15>(shl_string_2(a, t_2.live()), Ptr::new(rt::literal(b") in function \0"))),
                        self.graph.compilation_info().function_name(),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
                return true;
            }
        }
        false
    }
}

pub static SHOULD_SKIP_UNTAGGING_COUNTER: rt::Global<atomic<i32, __atomic_base<i32>>> = rt::Global::zeroed();
