// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-phi-representation-selector.cc, src/maglev/maglev-phi-representation-selector.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_internal::{SmiValuesAre31Bits, SmiValuesAre32Bits};
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, atomic_i32};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_OpProperties_1};
use crate::lib::__ostream::basic_ostream::{
    endl_i8_char_traits_i8, op_shl_StdoutStream_PrintNodeLabel_0, op_shl_StdoutStream_UntaggingKind_0,
    op_shl_StdoutStream_e02d, op_shl_StdoutStream_fa68, op_shl_StdoutStream_i32_0, op_shl_StdoutStream_string_0,
    op_shl_i8_array_ref, op_shl_i8_ptr_ref, op_shl_u32_ref,
};
use crate::lib::initializer_list::{initializer_list, std__initializer_list_Snapshot_7f4a8};
use crate::lib::string::string;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, base_CmpEQImpl_T_T_424_3247d, kUnimplementedCodeMessage};
use crate::src::base::numbers::double::double_to_uint64;
use crate::src::base::small_vector::{SmallVector_BasicBlock_ptr_2, SmallVector_u8_8, base_kInlineSize_ff5f3};
use crate::src::base::threaded_list::{ThreadedListBase_Phi_EmptyBase, ThreadedListBase_Phi_EmptyBase_Iterator_};
use crate::src::base::vector::{base_VectorOf_T_256_de741, base_Vector_d161b};
use crate::src::compiler::heap_refs::{HeapNumberRef, ObjectRef};
use crate::src::compiler::turboshaft::snapshot_table::{
    NoChangeCallback, NoKeyData, SnapshotTableKey_ValueNode_ptr_NoKeyData, SnapshotTable_Snapshot,
    SnapshotTable_ValueNode_ptr,
};
use crate::src::copies::base::logging::CmpLTImpl_u32_u32;
use crate::src::deoptimizer::deoptimize_reason::{DeoptimizeReason, deoptimize_reason};
use crate::src::flags::flags::v8_flags;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::PrintNodeLabel;
use crate::src::maglev::maglev_graph_processor::{
    BlockProcessResult, ProcessResult, ProcessingState, block_process_result, process_result,
};
use crate::src::maglev::maglev_interpreter_frame_state::{
    LoopMergePointInterpreterFrameState, MergePointInterpreterFrameState,
};
use crate::src::maglev::maglev_ir::{
    AssumeType, BranchIfFloat64ToBooleanTrue, BranchIfHoleyFloat64ToBooleanTrue, BranchIfInt32ToBooleanTrue,
    BranchIfToBooleanTrue, ChangeFloat64ToHoleyFloat64, ChangeInt32ToFloat64, ChangeInt32ToHoleyFloat64,
    ChangeUint32ToFloat64, ChangeUint32ToHoleyFloat64, CheckHoleyFloat64NotHoleOrUndefined, CheckNumber, CheckSmi,
    CheckedFloat64ToInt32, CheckedNumberOrOddballToFloat64, CheckedNumberOrOddballToHoleyFloat64,
    CheckedNumberOrOddballToUint8Clamped, CheckedNumberToFloat64, CheckedNumberToInt32, CheckedSmiUntag,
    CheckpointedJump, Dead, DeoptFrame, DeoptInfo, FixedInputNodeTMixin, FixedInputNodeTMixin_1_0696,
    FixedInputNodeTMixin_1_0b1a, FixedInputNodeTMixin_1_1cab, FixedInputNodeTMixin_1_3b04, FixedInputNodeTMixin_1_4626,
    FixedInputNodeTMixin_1_710d, FixedInputNodeTMixin_1_d008, Float64ToBoolean, Float64ToTagged, HeapConstant,
    HoleyFloat64ToTagged, Int32ToBoolean, Int32ToNumber, IsTruncatingToInt32, JumpLoop, NodeBase, NumberConversionMode,
    NumberToString, OpProperties, Opcode, OpcodeToString, Phi, RootConstant, SmiConstant, ToBoolean,
    ToBooleanLogicalNot, TruncateCheckedNumberOrOddballToInt32, TruncateFloat64ToInt32, TruncateHoleyFloat64ToInt32,
    TruncateUint32ToInt32, TruncateUnsafeNumberOrOddballToInt32, UnconditionalControlNode, UnsafeHoleyFloat64ToFloat64,
    UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64, UnsafeSmiTagInt32, UnsafeSmiUntag, ValueNode,
    ValueRepresentation, check_type, maglev_kInputCount_faa03, number_conversion_mode, opcode, use_representation,
    value_representation,
};
use crate::src::maglev::maglev_node_type::{
    NodeType, NodeTypeCanBe, NodeTypeIs, NodeTypeIsSmi, node_type, node_type_is_variant,
};
use crate::src::maglev::maglev_reducer::{BasicBlockPosition, MaglevReducer_MaglevPhiRepresentationSelector};
use crate::src::numbers::conversions::DoubleToInt32;
use crate::src::roots::roots::root_index;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashMap_Phi_ptr_34c3, internal_ZoneVector_Snapshot_cde86};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy_u32_Snapshot, flat_hash_map_u32_Snapshot_9bbc,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::{
    container_internal_raw_hash_map_b3e01, raw_hash_map_408a,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_raw_hash_set_60269, raw_hash_set_9085,
};

pub unsafe fn op_shl(os: *mut ostream, kind: MaglevPhiRepresentationSelector_UntaggingKind) -> *mut ostream {
    match kind {
        maglev_phi_representation_selector_untagging_kind::kNone => {
            return op_shl_char_traits_i8_i8_ptr(os, c"None".as_ptr());
        }
        maglev_phi_representation_selector_untagging_kind::kSmiConstant => {
            return op_shl_char_traits_i8_i8_ptr(os, c"SmiConstant".as_ptr());
        }
        maglev_phi_representation_selector_untagging_kind::kHeapNumberConstant => {
            return op_shl_char_traits_i8_i8_ptr(os, c"HeapNumberConstant".as_ptr());
        }
        maglev_phi_representation_selector_untagging_kind::kUndefinedConstant => {
            return op_shl_char_traits_i8_i8_ptr(os, c"UndefinedConstant".as_ptr());
        }
        maglev_phi_representation_selector_untagging_kind::kConversion => {
            return op_shl_char_traits_i8_i8_ptr(os, c"Conversion".as_ptr());
        }
        maglev_phi_representation_selector_untagging_kind::kUntaggedPhi => {
            return op_shl_char_traits_i8_i8_ptr(os, c"UntaggedPhi".as_ptr());
        }
        maglev_phi_representation_selector_untagging_kind::kKnownSmi => {
            return op_shl_char_traits_i8_i8_ptr(os, c"KnownSmi".as_ptr());
        }
        maglev_phi_representation_selector_untagging_kind::kKnownNumber => {
            return op_shl_char_traits_i8_i8_ptr(os, c"KnownNumber".as_ptr());
        }
        maglev_phi_representation_selector_untagging_kind::kSelfBackedge => {
            return op_shl_char_traits_i8_i8_ptr(os, c"SelfBackedge".as_ptr());
        }
        maglev_phi_representation_selector_untagging_kind::kSpeculativePhiBackedge => {
            return op_shl_char_traits_i8_i8_ptr(os, c"SpeculativePhiBackedge".as_ptr());
        }
        maglev_phi_representation_selector_untagging_kind::kSpeculativeAny => {
            return op_shl_char_traits_i8_i8_ptr(os, c"SpeculativeAny".as_ptr());
        }
        maglev_phi_representation_selector_untagging_kind::kSpeculativeOSRValue => {
            return op_shl_char_traits_i8_i8_ptr(os, c"SpeculativeOSRValue".as_ptr());
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl MaglevPhiRepresentationSelector {
    pub unsafe fn ctor(this: *mut Self, graph: *mut Graph) {
        (*this).graph_ = graph;
        MaglevReducer_MaglevPhiRepresentationSelector::ctor(
            &raw mut (*this).reducer_,
            this,
            graph,
            std::ptr::null_mut::<MaglevCompilationUnit>(),
        );
        SnapshotTable_ValueNode_ptr::ctor(&raw mut (*this).phi_taggings_, Self::zone(this));
        (*this).predecessors_ = internal_ZoneVector_Snapshot_cde86::new(Self::zone(this));
        (*this).snapshots_ = flat_hash_map_u32_Snapshot_9bbc::absl_new_62f29();
        (*this).enable_truncated_int32_phis_ =
            (*MaglevCompilationInfo::flags(Graph::compilation_info(graph))).enable_truncated_int32_phis;
        ZoneAbslFlatHashMap_Phi_ptr_34c3::internal_ctor_Zone_ptr_usize_54ba1(
            &raw mut (*this).phi_keys_,
            Self::zone(this),
            0,
        );
        (*this).eager_deopt_frame_ = std::ptr::null_mut::<DeoptFrame>();
    }

    pub unsafe fn PreProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        let old_block = MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_);
        MaglevReducer_MaglevPhiRepresentationSelector::set_current_block(&raw mut (*this).reducer_, block);
        Self::PreparePhiTaggings(this, old_block, block);
        if BasicBlock::has_phi(block) {
            let phis = BasicBlock::phis(block);
            let mut first_retry = ThreadedListBase_Phi_EmptyBase::base_begin_1acd5(phis);
            let mut end_retry = first_retry;
            let mut any_change = false;
            let mut it = ThreadedListBase_Phi_EmptyBase::base_begin_1acd5(phis);
            while !{
                let a_1 = ThreadedListBase_Phi_EmptyBase::end(phis);
                it.op_eq(a_1)
            } {
                let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut it);
                match Self::ProcessPhi(this, phi) {
                    Self::kNone => {}
                    Self::kChanged => {
                        any_change = true;
                    }
                    Self::kRetryOnChange => {
                        if end_retry.op_eq(first_retry) {
                            first_retry = it;
                        }
                        end_retry = it;
                        ThreadedListBase_Phi_EmptyBase_Iterator_::base_op_inc_d23b0(&raw mut end_retry);
                    }
                    _ => {}
                }
                ThreadedListBase_Phi_EmptyBase_Iterator_::base_op_inc_d23b0(&raw mut it);
            }
            // Give it one more shot in case an earlier phi has a later one as input.
            if any_change {
                let mut it = first_retry;
                while !it.op_eq(end_retry) {
                    Self::ProcessPhi(this, *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut it));
                    ThreadedListBase_Phi_EmptyBase_Iterator_::base_op_inc_d23b0(&raw mut it);
                }
            }
        }
        // This forces the newly added nodes to be revisited.
        MaglevReducer_MaglevPhiRepresentationSelector::FlushNodesToBlock(&raw mut (*this).reducer_);
        block_process_result::kContinue
    }

    pub unsafe fn CanHoistUntaggingTo(this: *mut Self, block: *mut BasicBlock) -> bool {
        if {
            rt::temp!(t_1, SmallVector_BasicBlock_ptr_2);
            BasicBlock::successors(t_1.p(), block);
            SmallVector_BasicBlock_ptr_2::size(t_1.live()) != 1
        } {
            return false;
        }
        let next: *mut BasicBlock = {
            rt::temp!(t_2, SmallVector_BasicBlock_ptr_2);
            BasicBlock::successors(t_2.p(), block);
            *SmallVector_BasicBlock_ptr_2::op_index(t_2.live(), 0)
        };
        // A stateless successor is a peeled loop-header clone, never an edge-split.
        // To be able to hoist above resumable loops we would have to be able to
        // convert during resumption.
        !BasicBlock::has_state(next) || !MergePointInterpreterFrameState::is_resumable_loop(BasicBlock::state(next))
    }

    pub unsafe fn ProcessPhi(this: *mut Self, node: *mut Phi) -> MaglevPhiRepresentationSelector_ProcessPhiResult {
        if !ValueNode::is_tagged(node as *const ValueNode) {
            return Self::kNone;
        }
        if Phi::is_exception_phi(node) {
            // Exception phis have no inputs (or, at least, none accessible through
            // `node->input(...)`), so we don't know if the inputs could be untagged or
            // not, so we just keep those Phis tagged.
            return Self::kNone;
        }
        if NodeBase::input_count(&raw const (*node).base.base) == 1 {
            // Later passes unwrap single-input Phis to their input, so uses/deopt
            // frames may already bypass this Phi while earlier uses still point to it.
            // Keep it tagged so its representation cannot diverge from its input's.
            Self::EnsurePhiInputsTagged(this, node);
            return Self::kNone;
        }
        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_PrintNodeLabel_0(
                        op_shl_i8_array_ref::<StdoutStream, 28>(
                            t_1.live(),
                            c"Considering for untagging: ".as_ptr() as *const [i8; 28],
                        ),
                        &PrintNodeLabel::new(&raw const (*node).base.base),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        // {input_mask} represents the ValueRepresentation that {node} could have,
        // based on the ValueRepresentation of its inputs.
        let mut input_reprs = EnumSet::<u8, i8>::base_new_cc213();
        rt::local!(untagging_kinds, SmallVector_u8_8);
        SmallVector_u8_8::ctor::<{ base_kInlineSize_ff5f3 }>(untagging_kinds);
        let _untagging_kinds = rt::guard(untagging_kinds);
        SmallVector_u8_8::resize_T(
            untagging_kinds,
            NodeBase::input_count(&raw const (*node).base.base) as usize,
            &maglev_phi_representation_selector_untagging_kind::kNone,
        );
        let mut has_tagged_phi_input = false;
        let mut has_float64_constant_input = false;
        let mut i: i32 = 0;
        'outer: while i < NodeBase::input_count(&raw const (*node).base.base) {
            'next: {
                let input = NodeBase::input(&raw mut (*node).base.base, i).node();
                if NodeBase::Is::<{ NodeBase::opcode_of_SmiConstant }>(&raw const (*input).base.base) {
                    // Could be any representation. We treat such inputs as Int32, since we
                    // later allow ourselves to promote Int32 to Float64 if needed (but we
                    // never downgrade Float64 to Int32, as it could cause deopt loops).
                    EnumSet::<u8, i8>::Add_ValueRepresentation(&raw mut input_reprs, value_representation::kInt32);
                    *SmallVector_u8_8::op_index(untagging_kinds, i as usize) =
                        maglev_phi_representation_selector_untagging_kind::kSmiConstant;
                } else if NodeBase::Is::<{ NodeBase::opcode_of_Float64Constant }>(&raw const (*input).base.base) {
                    // TODO(victorgomes): maybe we should check if the float64 constant is
                    // actually an integer and treat it as such.
                    has_float64_constant_input = true;
                    EnumSet::<u8, i8>::Add_ValueRepresentation(&raw mut input_reprs, value_representation::kFloat64);
                    *SmallVector_u8_8::op_index(untagging_kinds, i as usize) =
                        maglev_phi_representation_selector_untagging_kind::kKnownNumber;
                } else {
                    let constant = NodeBase::TryCast::<HeapConstant, { NodeBase::opcode_of_HeapConstant }>(
                        &raw mut (*input).base.base,
                    );
                    if !constant.is_null() {
                        if ObjectRef::IsHeapNumber(&HeapConstant::object(constant).base) {
                            has_float64_constant_input = true;
                            EnumSet::<u8, i8>::Add_ValueRepresentation(
                                &raw mut input_reprs,
                                value_representation::kFloat64,
                            );
                            *SmallVector_u8_8::op_index(untagging_kinds, i as usize) =
                                maglev_phi_representation_selector_untagging_kind::kHeapNumberConstant;
                        } else if ObjectRef::IsUndefined(&HeapConstant::object(constant).base) {
                            // 'undefined' can flow into a HoleyFloat64 phi as the undefined NaN
                            // pattern, which retagging and deopt materialization convert back to
                            // 'undefined'.
                            EnumSet::<u8, i8>::Add_ValueRepresentation(
                                &raw mut input_reprs,
                                value_representation::kHoleyFloat64,
                            );
                            *SmallVector_u8_8::op_index(untagging_kinds, i as usize) =
                                maglev_phi_representation_selector_untagging_kind::kUndefinedConstant;
                        } else {
                            // Not a HeapConstant that we can untag.
                            EnumSet::<u8, i8>::RemoveAll(&raw mut input_reprs);
                            break 'outer;
                        }
                    } else if NodeBase::Is::<{ NodeBase::opcode_of_RootConstant }>(&raw const (*input).base.base)
                        && RootConstant::index(NodeBase::Cast::<RootConstant>(&raw mut (*input).base.base))
                            == root_index::kUndefinedValue
                    {
                        // Same as HeapConstant 'undefined' above.
                        EnumSet::<u8, i8>::Add_ValueRepresentation(
                            &raw mut input_reprs,
                            value_representation::kHoleyFloat64,
                        );
                        *SmallVector_u8_8::op_index(untagging_kinds, i as usize) =
                            maglev_phi_representation_selector_untagging_kind::kUndefinedConstant;
                    } else if NodeBase::is_conversion(&raw const (*input).base.base)
                        || NodeBase::Is::<{ NodeBase::opcode_of_ReturnedValue }>(&raw const (*input).base.base)
                    {
                        // The graph builder tags all Phi inputs, so this conversion should
                        // produce a tagged value.
                        // If we want to untag {node}, then we'll drop the conversion and use its
                        // input instead.
                        let unwrapped_conv_input =
                            ValueNode::UnwrapIdentities(NodeBase::input(&raw mut (*input).base.base, 0).node());
                        EnumSet::<u8, i8>::Add_ValueRepresentation(
                            &raw mut input_reprs,
                            NodeBase::properties(&raw const (*unwrapped_conv_input).base.base).value_representation(),
                        );
                        *SmallVector_u8_8::op_index(untagging_kinds, i as usize) =
                            maglev_phi_representation_selector_untagging_kind::kConversion;
                    } else {
                        let input_phi =
                            NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*input).base.base);
                        if !input_phi.is_null() {
                            if !ValueNode::is_tagged(input_phi as *const ValueNode) {
                                // An untagged phi is an input of the current phi.
                                EnumSet::<u8, i8>::Add_ValueRepresentation(
                                    &raw mut input_reprs,
                                    ValueNode::value_representation(input_phi as *const ValueNode),
                                );
                                *SmallVector_u8_8::op_index(untagging_kinds, i as usize) =
                                    maglev_phi_representation_selector_untagging_kind::kUntaggedPhi;
                                break 'next;
                            } else if Phi::is_backedge_offset(node, i) && input_phi == node {
                                // This is a backedge that is the Phi itself. We can skip it when
                                // deciding to untag or not: if we untag the Phi, the backedge will be
                                // automatically untagged as well.
                                // TODO(dmercadier): if there are only 2 inputs and the backedge
                                // points to the Phi itself, then we should just remove this Phi and
                                // replace it with an Identity to its first input.
                                *SmallVector_u8_8::op_index(untagging_kinds, i as usize) =
                                    maglev_phi_representation_selector_untagging_kind::kSelfBackedge;
                                break 'outer;
                            } else if Phi::is_backedge_offset(node, i)
                                && MergePointInterpreterFrameState::is_loop_with_peeled_iteration(Phi::merge_state(
                                    node,
                                ))
                            {
                                // This is the backedge of a loop that has a peeled iteration. We
                                // ignore it and speculatively assume that it will be the same as
                                // the 1st input.
                                *SmallVector_u8_8::op_index(untagging_kinds, i as usize) =
                                    maglev_phi_representation_selector_untagging_kind::kSpeculativePhiBackedge;
                                break 'outer;
                            }
                        }
                        // If the node has a known static type, we can easily untag it (at the
                        // code of inserting an untagging node in a predecessor).
                        // TODO(dmercadier): this can lead to untagging multiple times the same
                        // node. We should figure out a way to avoid this. Either by recording
                        // untagged alternatives during graph building somewhere. Or caching the
                        // new untagged nodes when we emit the untagging during phi untagging.
                        let static_type = ValueNode::GetStaticType(input, Graph::broker((*this).graph_));
                        if NodeTypeIs(static_type, node_type::kSmi, node_type_is_variant::kAllowNone) {
                            EnumSet::<u8, i8>::Add_ValueRepresentation(
                                &raw mut input_reprs,
                                value_representation::kInt32,
                            );
                            *SmallVector_u8_8::op_index(untagging_kinds, i as usize) =
                                maglev_phi_representation_selector_untagging_kind::kKnownSmi;
                            break 'next;
                        }
                        if NodeTypeIs(static_type, node_type::kNumber, node_type_is_variant::kAllowNone) {
                            EnumSet::<u8, i8>::Add_ValueRepresentation(
                                &raw mut input_reprs,
                                value_representation::kFloat64,
                            );
                            *SmallVector_u8_8::op_index(untagging_kinds, i as usize) =
                                maglev_phi_representation_selector_untagging_kind::kKnownNumber;
                            break 'next;
                        }
                        // This is the case where we don't have an existing conversion to attach
                        // the untagging to. In the general case we give up, however in the
                        // special case of the value originating from the loop entry branch, we
                        // can try to hoist untagging out of the loop.
                        // Since this hoisting can skip over several blocks we must guarantee
                        // that we are not hoisting over a resumable loop.
                        if Graph::is_osr((*this).graph_)
                            && (*v8_flags.p()).maglev_hoist_osr_value_phi_untagging.to_bool()
                            && NodeBase::Is::<{ NodeBase::opcode_of_InitialValue }>(&raw const (*input).base.base)
                            && Self::CanHoistUntaggingTo(this, *Graph::begin((*this).graph_))
                            && !Graph::has_resumable_generator((*this).graph_)
                        {
                            *SmallVector_u8_8::op_index(untagging_kinds, i as usize) =
                                maglev_phi_representation_selector_untagging_kind::kSpeculativeOSRValue;
                            break 'next;
                        }
                        // TODO(olivf): Unless we untag OSR values, speculatively untagging
                        // could end us in deopt loops. To enable this by default we need to
                        // add some feedback to be able to back off. Or, ideally find the
                        // respective checked conversion from within the loop to wire up the
                        // feedback collection.
                        if (*v8_flags.p()).maglev_speculative_hoist_phi_untagging.to_bool() {
                            if Phi::is_loop_phi(node) && !Phi::is_backedge_offset(node, i) {
                                let pred = MergePointInterpreterFrameState::predecessor_at(Phi::merge_state(node), i);
                                if Self::CanHoistUntaggingTo(this, pred) {
                                    // TODO(olivf): Currently there is no hard guarantee that the phi
                                    // merge state has a checkpointed jump.
                                    if NodeBase::Is::<{ NodeBase::opcode_of_CheckpointedJump }>(
                                        BasicBlock::control_node(pred) as *const NodeBase,
                                    ) {
                                        *SmallVector_u8_8::op_index(untagging_kinds, i as usize) =
                                            maglev_phi_representation_selector_untagging_kind::kSpeculativeAny;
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
                        EnumSet::<u8, i8>::RemoveAll(&raw mut input_reprs);
                        if NodeBase::Is::<{ NodeBase::opcode_of_Phi }>(&raw const (*input).base.base) {
                            has_tagged_phi_input = true;
                        }
                        break 'outer;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        let default_result: MaglevPhiRepresentationSelector_ProcessPhiResult =
            if has_tagged_phi_input { Self::kRetryOnChange } else { Self::kNone };
        // Since TruncatedInt32 is not reversible, we should always consider all uses.
        let mut use_reprs: EnumSet<u8, i8>;
        if Phi::is_loop_phi(node)
            && !Phi::same_loop_use_repr_hints(node).base_empty_const_d2af7()
            && !Phi::same_loop_use_repr_hints(node).contains_only(use_representation::kTruncatedInt32)
        {
            // {node} is a loop phi that has uses inside the loop; we will tag/untag
            // based on those uses, ignoring uses after the loop.
            use_reprs = Phi::same_loop_use_repr_hints(node);
            if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                {
                    rt::temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 18>(
                            op_shl_StdoutStream_e02d(
                                op_shl_i8_array_ref::<StdoutStream, 17>(
                                    t_2.live(),
                                    c"  + use_reprs : ".as_ptr() as *const [i8; 17],
                                ),
                                use_reprs,
                            ),
                            c" (same loop only)".as_ptr() as *const [i8; 18],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
        } else {
            use_reprs = Phi::use_repr_hints(node);
            if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                {
                    rt::temp!(t_3, StdoutStream);
                    StdoutStream::ctor(t_3.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 12>(
                            op_shl_StdoutStream_e02d(
                                op_shl_i8_array_ref::<StdoutStream, 18>(
                                    t_3.live(),
                                    c"  + use_reprs  : ".as_ptr() as *const [i8; 18],
                                ),
                                use_reprs,
                            ),
                            c" (all uses)".as_ptr() as *const [i8; 12],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
        }
        let mut has_ignored_tagged_use = false;
        if !input_reprs.base_contains_any_T_const_87d5d(EnumSet::<u8, i8> { bits_: 24, _of: std::marker::PhantomData })
        {
            // If we don't have any Float64/HoleyFloat64 inputs, we ignore Tagged uses
            // because retagging should be cheap. This isn't fully accurate: it's
            // possible for Int32 phis to not fit in Smi range, but we're trying to be
            // optimistic here!
            EnumSet::<u8, i8>::Remove(&raw mut use_reprs, use_representation::kTagged);
            // We need to remember that we removed a Tagged use when we later consider
            // untagging to TruncatedInt32: tagged uses prevent this untagging.
            has_ignored_tagged_use = true;
        }
        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
            {
                rt::temp!(t_4, StdoutStream);
                StdoutStream::ctor(t_4.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_fa68(
                        op_shl_i8_array_ref::<StdoutStream, 18>(
                            t_4.live(),
                            c"  + input_reprs: ".as_ptr() as *const [i8; 18],
                        ),
                        input_reprs,
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
            {
                rt::temp!(t_5, StdoutStream);
                StdoutStream::ctor(t_5.p());
                op_shl_i8_array_ref::<StdoutStream, 19>(t_5.live(), c"Untagging kinds: {".as_ptr() as *const [i8; 19]);
            }
            let mut is_first = true;
            let mut i: i32 = 0;
            while i < NodeBase::input_count(&raw const (*node).base.base) {
                if !is_first {
                    {
                        rt::temp!(t_6, StdoutStream);
                        StdoutStream::ctor(t_6.p());
                        op_shl_i8_array_ref::<StdoutStream, 3>(t_6.live(), c", ".as_ptr() as *const [i8; 3]);
                    }
                }
                is_first = false;
                {
                    rt::temp!(t_7, StdoutStream);
                    StdoutStream::ctor(t_7.p());
                    op_shl_StdoutStream_UntaggingKind_0(
                        t_7.live(),
                        *SmallVector_u8_8::op_index(untagging_kinds, i as usize),
                    );
                }
                i = i.wrapping_add(1);
            }
            {
                rt::temp!(t_8, StdoutStream);
                StdoutStream::ctor(t_8.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 2>(t_8.live(), c"}".as_ptr() as *const [i8; 2]) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        if use_reprs.base_contains_T_const_8b8d1(use_representation::kTagged)
            || use_reprs.base_contains_T_const_8b8d1(use_representation::kUint32)
            || use_reprs.base_empty_const_d2af7()
        {
            // We don't untag phis that are used as tagged (because we'd have to retag
            // them later). We also ignore phis that are used as Uint32, because this is
            // a fairly rare case and supporting it doesn't improve performance all that
            // much but will increase code complexity.
            if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                {
                    rt::temp!(t_9, StdoutStream);
                    StdoutStream::ctor(t_9.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 40>(
                            t_9.live(),
                            c"  => Leaving tagged [incompatible uses]".as_ptr() as *const [i8; 40],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            Self::EnsurePhiInputsTagged(this, node);
            return default_result;
        }
        if input_reprs.base_contains_T_const_8b8d1(value_representation::kTagged)
            || input_reprs.base_contains_T_const_8b8d1(value_representation::kIntPtr)
            || input_reprs.base_empty_const_d2af7()
        {
            if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                {
                    rt::temp!(t_10, StdoutStream);
                    StdoutStream::ctor(t_10.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 46>(
                            t_10.live(),
                            c"  => Leaving tagged [tagged or intptr inputs]".as_ptr() as *const [i8; 46],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            Self::EnsurePhiInputsTagged(this, node);
            return default_result;
        }
        // Only allowed to have Uint32, Int32, Float64 and HoleyFloat64
        // inputs from here.
        // The rules for untagging are that we can only widen input representations,
        // i.e. promote Int32 -> Float64 -> HoleyFloat64. We cannot convert from Int32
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

        let possible_inputs: EnumSet<u8, i8> =
            if input_reprs.base_contains_T_const_8b8d1(value_representation::kHoleyFloat64) {
                EnumSet::<u8, i8> { bits_: 16, _of: std::marker::PhantomData }
            } else if input_reprs.base_contains_T_const_8b8d1(value_representation::kFloat64)
                || input_reprs.base_contains_T_const_8b8d1(value_representation::kUint32)
            {
                EnumSet::<u8, i8> { bits_: 24, _of: std::marker::PhantomData }
            } else {
                EnumSet::<u8, i8> { bits_: 26, _of: std::marker::PhantomData }
            };
        let allowed_inputs_for_uses: EnumSet<u8, i8> =
            if use_reprs.base_contains_T_const_8b8d1(use_representation::kTaggedForNumberToString) {
                EnumSet::<u8, i8> { bits_: 10, _of: std::marker::PhantomData }
            } else if use_reprs.base_contains_T_const_8b8d1(use_representation::kInt32) {
                EnumSet::<u8, i8> { bits_: 2, _of: std::marker::PhantomData }
            } else if use_reprs.base_contains_T_const_8b8d1(use_representation::kFloat64) {
                // A Float64 use can also consume a HoleyFloat64 input, so a Phi with
                // HoleyFloat64 inputs need not be kept tagged.
                EnumSet::<u8, i8> { bits_: 26, _of: std::marker::PhantomData }
            } else {
                EnumSet::<u8, i8> { bits_: 26, _of: std::marker::PhantomData }
            };
        let intersection = possible_inputs.op_and(allowed_inputs_for_uses);
        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
            {
                rt::temp!(t_11, StdoutStream);
                StdoutStream::ctor(t_11.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_fa68(
                        op_shl_i8_array_ref::<StdoutStream, 25>(
                            t_11.live(),
                            c"  + intersection reprs: ".as_ptr() as *const [i8; 25],
                        ),
                        intersection,
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        if Self::ShouldSkipUntagging(this, node) {
            Self::EnsurePhiInputsTagged(this, node);
            return default_result;
        }
        if intersection.base_contains_T_const_8b8d1(value_representation::kInt32)
            && use_reprs.base_contains_any_T_const_87d5d(EnumSet::<u8, i8> { bits_: 14, _of: std::marker::PhantomData })
        {
            if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                {
                    rt::temp!(t_12, StdoutStream);
                    StdoutStream::ctor(t_12.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 24>(
                            t_12.live(),
                            c"  => Untagging to Int32".as_ptr() as *const [i8; 24],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            Self::ConvertTaggedPhiTo(this, node, value_representation::kInt32, untagging_kinds, false);
            return Self::kChanged;
        } else if (*this).enable_truncated_int32_phis_
            && !has_ignored_tagged_use
            && !has_float64_constant_input
            && use_reprs.contains_only(use_representation::kTruncatedInt32)
        {
            // If the input is Float64/HoleyFloat64 we emit a check truncating
            // conversion, but if we know it is a float64 constant, we know we cannot
            // truncate it.
            if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                {
                    rt::temp!(t_13, StdoutStream);
                    StdoutStream::ctor(t_13.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 33>(
                            t_13.live(),
                            c"  => Untagging to TruncatedInt32".as_ptr() as *const [i8; 33],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            Self::ConvertTaggedPhiTo(
                this,
                node,
                value_representation::kInt32,
                untagging_kinds,
                /* truncating= */ true,
            );
            return Self::kChanged;
        } else if intersection.base_contains_T_const_8b8d1(value_representation::kFloat64) {
            if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                {
                    rt::temp!(t_14, StdoutStream);
                    StdoutStream::ctor(t_14.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 27>(
                            t_14.live(),
                            c"  => Untagging to kFloat64".as_ptr() as *const [i8; 27],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            Self::ConvertTaggedPhiTo(this, node, value_representation::kFloat64, untagging_kinds, false);
            return Self::kChanged;
        } else if intersection.base_contains_T_const_8b8d1(value_representation::kHoleyFloat64) {
            if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                {
                    rt::temp!(t_15, StdoutStream);
                    StdoutStream::ctor(t_15.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 31>(
                            t_15.live(),
                            c"  => Untagging to HoleyFloat64".as_ptr() as *const [i8; 31],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            Self::ConvertTaggedPhiTo(this, node, value_representation::kHoleyFloat64, untagging_kinds, false);
            return Self::kChanged;
        }
        // We don't untag the Phi.
        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
            {
                rt::temp!(t_16, StdoutStream);
                StdoutStream::ctor(t_16.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 47>(
                        t_16.live(),
                        c"  => Leaving tagged [incompatible inputs/uses]".as_ptr() as *const [i8; 47],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        Self::EnsurePhiInputsTagged(this, node);
        default_result
    }

    pub unsafe fn EnsurePhiInputsTagged(this: *mut Self, phi: *mut Phi) {
        // Since we are untagging some Phis, it's possible that one of the inputs of
        // {phi} is an untagged Phi. However, if this function is called, then we've
        // decided that {phi} is going to stay tagged, and thus, all of its inputs
        // should be tagged. We'll thus insert tagging operation on the untagged phi
        // inputs of {phi}.

        let skip_backedge: i32 = if Phi::is_loop_phi(phi) { 1 } else { 0 };
        let mut i: i32 = 0;
        while i < NodeBase::input_count(&raw const (*phi).base.base).wrapping_sub(skip_backedge) {
            let input = NodeBase::input(&raw mut (*phi).base.base, i).node();
            let phi_input = NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*input).base.base);
            if !phi_input.is_null() {
                NodeBase::change_input(
                    &raw mut (*phi).base.base,
                    i,
                    Self::EnsurePhiTagged(
                        this,
                        phi_input,
                        Phi::predecessor_at(phi, i),
                        BasicBlockPosition::End(),
                        std::ptr::null::<ProcessingState>(),
                        __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(i),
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

pub unsafe fn GetOpcodeForConversion(from: ValueRepresentation, to: ValueRepresentation, truncating: bool) -> Opcode {
    match from {
        value_representation::kInt32
        | value_representation::kUint32
        | value_representation::kFloat64
        | value_representation::kHoleyFloat64
        | value_representation::kTagged
        | value_representation::kIntPtr
        | value_representation::kRawPtr
        | value_representation::kNone => {
            'case: {
                'case2: {
                    'case3: {
                        'case4: {
                            match from {
                                value_representation::kInt32 => {}
                                value_representation::kUint32 => break 'case4,
                                value_representation::kFloat64 => break 'case3,
                                value_representation::kHoleyFloat64 => break 'case2,
                                _ => break 'case,
                            }
                            match to {
                                value_representation::kUint32 => return opcode::kCheckedInt32ToUint32,
                                value_representation::kFloat64 => return opcode::kChangeInt32ToFloat64,
                                value_representation::kHoleyFloat64 => return opcode::kChangeInt32ToHoleyFloat64,
                                value_representation::kInt32
                                | value_representation::kTagged
                                | value_representation::kIntPtr
                                | value_representation::kRawPtr
                                | value_representation::kNone => {
                                    rt::fatal!(V8_Fatal, c"unreachable code");
                                }
                                _ => {}
                            }
                        }
                        match to {
                            value_representation::kInt32 => {
                                if truncating {
                                    return opcode::kTruncateUint32ToInt32;
                                }
                                return opcode::kCheckedUint32ToInt32;
                            }
                            value_representation::kFloat64 => return opcode::kChangeUint32ToFloat64,
                            value_representation::kHoleyFloat64 => return opcode::kChangeUint32ToHoleyFloat64,
                            value_representation::kUint32
                            | value_representation::kTagged
                            | value_representation::kIntPtr
                            | value_representation::kRawPtr
                            | value_representation::kNone => {
                                rt::fatal!(V8_Fatal, c"unreachable code");
                            }
                            _ => {}
                        }
                    }
                    match to {
                        value_representation::kInt32 => {
                            if truncating {
                                return opcode::kTruncateFloat64ToInt32;
                            }
                            return opcode::kCheckedFloat64ToInt32;
                        }
                        value_representation::kUint32 => {
                            // The graph builder never inserts Tagged->Uint32 conversions, so we
                            // don't have to handle this case.
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                        value_representation::kHoleyFloat64 => {
                            // When converting to kHoleyFloat64 representation, we need to turn
                            // those NaN patterns that have a special interpretation in
                            // HoleyFloat64 (e.g. undefined and hole) into the canonical NaN so
                            // that they keep representing NaNs in the new representation.
                            return opcode::kChangeFloat64ToHoleyFloat64;
                        }
                        value_representation::kFloat64
                        | value_representation::kTagged
                        | value_representation::kIntPtr
                        | value_representation::kRawPtr
                        | value_representation::kNone => {
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                        _ => {}
                    }
                }
                match to {
                    value_representation::kInt32 => {
                        // Holes are NaNs, so we can truncate them to int32 same as real NaNs.
                        if truncating {
                            return opcode::kTruncateHoleyFloat64ToInt32;
                        }
                        return opcode::kCheckedHoleyFloat64ToInt32;
                    }
                    value_representation::kUint32 => {
                        // The graph builder never inserts Tagged->Uint32 conversions, so we
                        // don't have to handle this case.
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    value_representation::kFloat64 => return opcode::kUnsafeHoleyFloat64ToFloat64,
                    value_representation::kHoleyFloat64
                    | value_representation::kTagged
                    | value_representation::kIntPtr
                    | value_representation::kRawPtr
                    | value_representation::kNone => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    _ => {}
                }
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl MaglevPhiRepresentationSelector {
    pub unsafe fn UntagInputWithHoistedUntagging(
        this: *mut Self,
        phi: *mut Phi,
        repr: ValueRepresentation,
        truncating: bool,
        input_index: i32,
        input: *mut ValueNode,
        hoist_type: MaglevPhiRepresentationSelector_UntaggingKind,
    ) {
        let _cmp = base_CmpEQImpl_T_T_424_3247d(ValueNode::value_representation(input), value_representation::kTagged);
        rt::check!(_cmp, V8_Fatal, c"input->value_representation() == ValueRepresentation::kTagged");
        let mut block = std::ptr::null_mut::<BasicBlock>();
        let GetDeoptFrame = MaglevPhiRepresentationSelector_UntagInputWithHoistedUntagging_Lambda { _empty: 0 };
        match hoist_type {
            maglev_phi_representation_selector_untagging_kind::kKnownSmi
            | maglev_phi_representation_selector_untagging_kind::kKnownNumber => {
                block = MergePointInterpreterFrameState::predecessor_at(Phi::merge_state(phi), input_index);
                (*this).eager_deopt_frame_ = std::ptr::null_mut::<DeoptFrame>();
            }
            maglev_phi_representation_selector_untagging_kind::kSpeculativeAny => {
                block = MergePointInterpreterFrameState::predecessor_at(Phi::merge_state(phi), input_index);
                (*this).eager_deopt_frame_ =
                    MaglevPhiRepresentationSelector_UntagInputWithHoistedUntagging_Lambda::call(
                        &raw const GetDeoptFrame,
                        block,
                    );
            }
            maglev_phi_representation_selector_untagging_kind::kSpeculativeOSRValue => {
                // We untag OSR values in the prologue (= the first block of the graph).
                block = *Graph::begin((*this).graph_);
                (*this).eager_deopt_frame_ =
                    MaglevPhiRepresentationSelector_UntagInputWithHoistedUntagging_Lambda::call(
                        &raw const GetDeoptFrame,
                        block,
                    );
            }
            maglev_phi_representation_selector_untagging_kind::kSmiConstant
            | maglev_phi_representation_selector_untagging_kind::kHeapNumberConstant
            | maglev_phi_representation_selector_untagging_kind::kUndefinedConstant
            | maglev_phi_representation_selector_untagging_kind::kConversion
            | maglev_phi_representation_selector_untagging_kind::kUntaggedPhi
            | maglev_phi_representation_selector_untagging_kind::kSelfBackedge
            | maglev_phi_representation_selector_untagging_kind::kSpeculativePhiBackedge
            | maglev_phi_representation_selector_untagging_kind::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        let mut untagged = std::ptr::null_mut::<ValueNode>();
        match repr {
            value_representation::kInt32 => {
                if (*this).eager_deopt_frame_.is_null() {
                    if truncating {
                        untagged = Self::AddNewNodeNoInputConversionAtBlockEnd_585f(
                            this,
                            block,
                            initializer_list::<*mut ValueNode> {
                                __begin_: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                                __size_: 1,
                            },
                            &mut node_type::kNumber,
                        ) as *mut ValueNode;
                    } else {
                        untagged = Self::AddNewNodeNoInputConversionAtBlockEnd_UnsafeSmiUntag(
                            this,
                            block,
                            initializer_list::<*mut ValueNode> {
                                __begin_: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                                __size_: 1,
                            },
                        ) as *mut ValueNode;
                    }
                } else if truncating {
                    untagged = Self::AddNewNodeNoInputConversionAtBlockEnd_1d6e(
                        this,
                        block,
                        initializer_list::<*mut ValueNode> {
                            __begin_: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size_: 1,
                        },
                        &mut node_type::kNumber,
                    ) as *mut ValueNode;
                } else {
                    // TODO(victorgomes): Why not CheckedNumberToInt32?
                    untagged = Self::AddNewNodeNoInputConversionAtBlockEnd_CheckedNumberToFloat64(
                        this,
                        block,
                        initializer_list::<*mut ValueNode> {
                            __begin_: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size_: 1,
                        },
                    ) as *mut ValueNode;
                    untagged = Self::AddNewNodeNoInputConversionAtBlockEnd_CheckedFloat64ToInt32(
                        this,
                        block,
                        initializer_list::<*mut ValueNode> {
                            __begin_: &[untagged] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size_: 1,
                        },
                    ) as *mut ValueNode;
                }
            }
            value_representation::kFloat64 | value_representation::kHoleyFloat64 => {
                if (*this).eager_deopt_frame_.is_null() {
                    untagged = Self::AddNewNodeNoInputConversionAtBlockEnd_UnsafeNumberToFloat64(
                        this,
                        block,
                        initializer_list::<*mut ValueNode> {
                            __begin_: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size_: 1,
                        },
                    ) as *mut ValueNode;
                } else {
                    untagged = Self::AddNewNodeNoInputConversionAtBlockEnd_CheckedNumberToFloat64(
                        this,
                        block,
                        initializer_list::<*mut ValueNode> {
                            __begin_: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size_: 1,
                        },
                    ) as *mut ValueNode;
                }
                if repr == value_representation::kHoleyFloat64 {
                    untagged = Self::AddNewNodeNoInputConversionAtBlockEnd_ChangeFloat64ToHoleyFloat64(
                        this,
                        block,
                        initializer_list::<*mut ValueNode> {
                            __begin_: &[untagged] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size_: 1,
                        },
                    ) as *mut ValueNode;
                }
            }
            value_representation::kTagged
            | value_representation::kUint32
            | value_representation::kIntPtr
            | value_representation::kRawPtr
            | value_representation::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        NodeBase::change_input(&raw mut (*phi).base.base, input_index, untagged);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPhiRepresentationSelector_UntagInputWithHoistedUntagging_Lambda {
    pub _empty: u8,
}

impl MaglevPhiRepresentationSelector_UntagInputWithHoistedUntagging_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, block: *mut BasicBlock) -> *mut DeoptFrame {
        DeoptInfo::top_frame(NodeBase::eager_deopt_info(NodeBase::Cast::<CheckpointedJump>(BasicBlock::control_node(
            block,
        ) as *mut NodeBase) as *mut NodeBase) as *mut DeoptInfo)
    }
}

impl MaglevPhiRepresentationSelector {
    pub unsafe fn UntagSmiConstantInput(
        this: *mut Self,
        phi: *mut Phi,
        repr: ValueRepresentation,
        input_index: i32,
        smi_constant: *const SmiConstant,
    ) {
        let input = NodeBase::Cast_const::<ValueNode>(&raw const (*smi_constant).base.base.base.base.base.base); // For easy tracing
        match repr {
            value_representation::kInt32 => {
                if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                    {
                        rt::temp!(t_1, StdoutStream);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_i8_array_ref::<StdoutStream, 30>(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_StdoutStream_PrintNodeLabel_0(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_i32_0(
                                                op_shl_i8_array_ref::<StdoutStream, 13>(
                                                    t_1.live(),
                                                    c"    @ Input ".as_ptr() as *const [i8; 13],
                                                ),
                                                input_index,
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        &PrintNodeLabel::new(&raw const (*input).base.base),
                                    ),
                                    c")".as_ptr() as *const [i8; 2],
                                ),
                                c": Making Int32 instead of Smi".as_ptr() as *const [i8; 30],
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                NodeBase::change_input(
                    &raw mut (*phi).base.base,
                    input_index,
                    Graph::GetInt32Constant((*this).graph_, SmiConstant::value(smi_constant).value()) as *mut ValueNode,
                );
            }
            value_representation::kFloat64 => {
                if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                    {
                        rt::temp!(t_2, StdoutStream);
                        StdoutStream::ctor(t_2.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_i8_array_ref::<StdoutStream, 32>(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_StdoutStream_PrintNodeLabel_0(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_i32_0(
                                                op_shl_i8_array_ref::<StdoutStream, 13>(
                                                    t_2.live(),
                                                    c"    @ Input ".as_ptr() as *const [i8; 13],
                                                ),
                                                input_index,
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        &PrintNodeLabel::new(&raw const (*input).base.base),
                                    ),
                                    c")".as_ptr() as *const [i8; 2],
                                ),
                                c": Making Float64 instead of Smi".as_ptr() as *const [i8; 32],
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                NodeBase::change_input(
                    &raw mut (*phi).base.base,
                    input_index,
                    &raw mut (*Graph::GetFloat64Constant(
                        (*this).graph_,
                        SmiConstant::value(smi_constant).value() as f64,
                    ))
                    .base
                    .base
                    .base
                    .base,
                );
            }
            value_representation::kHoleyFloat64 => {
                if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                    {
                        rt::temp!(t_3, StdoutStream);
                        StdoutStream::ctor(t_3.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_i8_array_ref::<StdoutStream, 37>(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_StdoutStream_PrintNodeLabel_0(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_i32_0(
                                                op_shl_i8_array_ref::<StdoutStream, 13>(
                                                    t_3.live(),
                                                    c"    @ Input ".as_ptr() as *const [i8; 13],
                                                ),
                                                input_index,
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        &PrintNodeLabel::new(&raw const (*input).base.base),
                                    ),
                                    c")".as_ptr() as *const [i8; 2],
                                ),
                                c": Making HoleyFloat64 instead of Smi".as_ptr() as *const [i8; 37],
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                NodeBase::change_input(
                    &raw mut (*phi).base.base,
                    input_index,
                    &raw mut (*Graph::GetHoleyFloat64Constant(
                        (*this).graph_,
                        Float64::new_f64(SmiConstant::value(smi_constant).value() as f64),
                    ))
                    .base
                    .base
                    .base
                    .base,
                );
            }
            value_representation::kUint32 => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn UntagConstantInput(
        this: *mut Self,
        phi: *mut Phi,
        repr: ValueRepresentation,
        truncating: bool,
        input_index: i32,
        constant: *const HeapConstant,
    ) {
        let input = NodeBase::Cast_const::<ValueNode>(&raw const (*constant).base.base.base.base.base.base); // For easy tracing
        if repr == value_representation::kFloat64 {
            if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                {
                    rt::temp!(t_1, StdoutStream);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 41>(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_PrintNodeLabel_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_i32_0(
                                            op_shl_i8_array_ref::<StdoutStream, 13>(
                                                t_1.live(),
                                                c"    @ Input ".as_ptr() as *const [i8; 13],
                                            ),
                                            input_index,
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                c")".as_ptr() as *const [i8; 2],
                            ),
                            c": Making Float64 instead of HeapConstant".as_ptr() as *const [i8; 41],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            NodeBase::change_input(
                &raw mut (*phi).base.base,
                input_index,
                &raw mut (*Graph::GetFloat64Constant(
                    (*this).graph_,
                    HeapNumberRef::value(&ObjectRef::AsHeapNumber(&HeapConstant::object(constant).base)),
                ))
                .base
                .base
                .base
                .base,
            );
        } else if repr == value_representation::kHoleyFloat64 {
            if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                {
                    rt::temp!(t_2, StdoutStream);
                    StdoutStream::ctor(t_2.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 46>(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_PrintNodeLabel_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_i32_0(
                                            op_shl_i8_array_ref::<StdoutStream, 13>(
                                                t_2.live(),
                                                c"    @ Input ".as_ptr() as *const [i8; 13],
                                            ),
                                            input_index,
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                c")".as_ptr() as *const [i8; 2],
                            ),
                            c": Making HoleyFloat64 instead of HeapConstant".as_ptr() as *const [i8; 46],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            let mut f64_ = Float64::FromBits(double_to_uint64(HeapNumberRef::value(&ObjectRef::AsHeapNumber(
                &HeapConstant::object(constant).base,
            ))));
            // We need to silence hole and undefined patterns as their
            // interpretation will now change. Any other signalling NaN has to go too,
            // so that a HoleyFloat64 only ever carries those two.
            if Float64::is_signalling_nan(&raw const f64_) {
                f64_ = f64_.to_quiet_nan();
            }
            NodeBase::change_input(
                &raw mut (*phi).base.base,
                input_index,
                &raw mut (*Graph::GetHoleyFloat64Constant((*this).graph_, f64_)).base.base.base.base,
            );
        } else if truncating {
            if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                {
                    rt::temp!(t_3, StdoutStream);
                    StdoutStream::ctor(t_3.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 48>(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_PrintNodeLabel_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_i32_0(
                                            op_shl_i8_array_ref::<StdoutStream, 13>(
                                                t_3.live(),
                                                c"    @ Input ".as_ptr() as *const [i8; 13],
                                            ),
                                            input_index,
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                c")".as_ptr() as *const [i8; 2],
                            ),
                            c": Making TruncatedInt32 instead of HeapConstant".as_ptr() as *const [i8; 48],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            let value = HeapNumberRef::value(&ObjectRef::AsHeapNumber(&HeapConstant::object(constant).base));
            let truncated_value = DoubleToInt32(value);
            NodeBase::change_input(
                &raw mut (*phi).base.base,
                input_index,
                Graph::GetInt32Constant((*this).graph_, truncated_value) as *mut ValueNode,
            );
        } else {
            if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                {
                    rt::temp!(t_4, StdoutStream);
                    StdoutStream::ctor(t_4.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 39>(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_PrintNodeLabel_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_i32_0(
                                            op_shl_i8_array_ref::<StdoutStream, 13>(
                                                t_4.live(),
                                                c"    @ Input ".as_ptr() as *const [i8; 13],
                                            ),
                                            input_index,
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                c")".as_ptr() as *const [i8; 2],
                            ),
                            c": Making Int32 instead of HeapConstant".as_ptr() as *const [i8; 39],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            let value = HeapNumberRef::value(&ObjectRef::AsHeapNumber(&HeapConstant::object(constant).base));
            NodeBase::change_input(
                &raw mut (*phi).base.base,
                input_index,
                Graph::GetInt32Constant((*this).graph_, rt::f64_to_i32(value)) as *mut ValueNode,
            );
        }
    }

    pub unsafe fn UntagConversionInput(
        this: *mut Self,
        phi: *mut Phi,
        repr: ValueRepresentation,
        truncating: bool,
        input_index: i32,
        input: *mut ValueNode,
    ) {
        // Unwrapping the conversion.
        // Needs to insert a new conversion.
        let bypassed_input = ValueNode::UnwrapIdentities(NodeBase::input(&raw mut (*input).base.base, 0).node());
        let from_repr = ValueNode::value_representation(bypassed_input);
        let new_input: *mut ValueNode = if from_repr == repr {
            // A HoleyFloat64ToTagged we bypass here converts holes to undefined, but
            // the two are the same value: only stores tell them apart, and those
            // canonicalize the bits themselves.
            if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                {
                    rt::temp!(t_1, StdoutStream);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 23>(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_PrintNodeLabel_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_i32_0(
                                            op_shl_i8_array_ref::<StdoutStream, 13>(
                                                t_1.live(),
                                                c"    @ Input ".as_ptr() as *const [i8; 13],
                                            ),
                                            input_index,
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                c")".as_ptr() as *const [i8; 2],
                            ),
                            c": Bypassing conversion".as_ptr() as *const [i8; 23],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            bypassed_input
        } else {
            let conv_opcode = GetOpcodeForConversion(from_repr, repr, truncating);
            match conv_opcode {
                opcode::kChangeInt32ToFloat64 => Self::GetReplacementForPhiInputConversion_ChangeInt32ToFloat64(
                    this,
                    bypassed_input,
                    phi,
                    input_index as u32,
                ),
                opcode::kChangeInt32ToHoleyFloat64 => {
                    Self::GetReplacementForPhiInputConversion_ChangeInt32ToHoleyFloat64(
                        this,
                        bypassed_input,
                        phi,
                        input_index as u32,
                    )
                }
                opcode::kChangeUint32ToFloat64 => Self::GetReplacementForPhiInputConversion_ChangeUint32ToFloat64(
                    this,
                    bypassed_input,
                    phi,
                    input_index as u32,
                ),
                opcode::kChangeUint32ToHoleyFloat64 => {
                    Self::GetReplacementForPhiInputConversion_ChangeUint32ToHoleyFloat64(
                        this,
                        bypassed_input,
                        phi,
                        input_index as u32,
                    )
                }
                opcode::kChangeFloat64ToHoleyFloat64 => {
                    Self::GetReplacementForPhiInputConversion_ChangeFloat64ToHoleyFloat64(
                        this,
                        bypassed_input,
                        phi,
                        input_index as u32,
                    )
                }
                opcode::kTruncateHoleyFloat64ToInt32 => {
                    Self::GetReplacementForPhiInputConversion_TruncateHoleyFloat64ToInt32(
                        this,
                        bypassed_input,
                        phi,
                        input_index as u32,
                    )
                }
                opcode::kTruncateFloat64ToInt32 => Self::GetReplacementForPhiInputConversion_TruncateFloat64ToInt32(
                    this,
                    bypassed_input,
                    phi,
                    input_index as u32,
                ),
                opcode::kTruncateUint32ToInt32 => Self::GetReplacementForPhiInputConversion_TruncateUint32ToInt32(
                    this,
                    bypassed_input,
                    phi,
                    input_index as u32,
                ),
                opcode::kIdentity => {
                    if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_)
                    {
                        {
                            rt::temp!(t_2, StdoutStream);
                            StdoutStream::ctor(t_2.p());
                            ostream::__Cr_op_shl_fn_54236(
                                op_shl_i8_array_ref::<StdoutStream, 23>(
                                    op_shl_i8_array_ref::<StdoutStream, 2>(
                                        op_shl_StdoutStream_PrintNodeLabel_0(
                                            op_shl_i8_array_ref::<StdoutStream, 3>(
                                                op_shl_StdoutStream_i32_0(
                                                    op_shl_i8_array_ref::<StdoutStream, 13>(
                                                        t_2.live(),
                                                        c"    @ Input ".as_ptr() as *const [i8; 13],
                                                    ),
                                                    input_index,
                                                ),
                                                c" (".as_ptr() as *const [i8; 3],
                                            ),
                                            &PrintNodeLabel::new(&raw const (*input).base.base),
                                        ),
                                        c")".as_ptr() as *const [i8; 2],
                                    ),
                                    c": Bypassing conversion".as_ptr() as *const [i8; 23],
                                ) as *mut ostream,
                                Some(endl_i8_char_traits_i8),
                            );
                        }
                    }
                    bypassed_input
                }
                _ => rt::fatal!(V8_Fatal, c"unreachable code"),
            }
        };
        NodeBase::change_input(&raw mut (*phi).base.base, input_index, new_input);
    }

    pub unsafe fn UntagBackedgePhiInput(
        this: *mut Self,
        phi: *mut Phi,
        repr: ValueRepresentation,
        input_index: i32,
        input_phi: *mut Phi,
    ) {
        let input = NodeBase::Cast::<ValueNode>(&raw mut (*input_phi).base.base) as *const ValueNode; // For easy tracing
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
        (*this).eager_deopt_frame_ = LoopMergePointInterpreterFrameState::backedge_deopt_frame(
            MergePointInterpreterFrameState::AsLoopHeader(Phi::merge_state(phi)),
        );
        match repr {
            value_representation::kInt32 => {
                if NodeTypeIs(Phi::type_(phi), node_type::kSmi, node_type_is_variant::kAllowNone) {
                    // To preserve the Smi type we conservatively add a Smi check on the
                    // backedge.
                    // TODO(dmercadier): Consider removing this CheckedSmiUntag since there
                    // should be an earlier check guaranteeing that we have a Smi, meaning
                    // that an UnsafeSmiUntag should be enough.
                    NodeBase::change_input(
                        &raw mut (*phi).base.base,
                        input_index,
                        Self::AddNewNodeNoInputConversionAtBlockEnd_CheckedSmiUntag(
                            this,
                            Phi::predecessor_at(phi, input_index),
                            initializer_list::<*mut ValueNode> {
                                __begin_: &[input_phi as *mut ValueNode] as *const [*mut ValueNode; 1]
                                    as *const *mut ValueNode,
                                __size_: 1,
                            },
                        ) as *mut ValueNode,
                    );
                } else {
                    NodeBase::change_input(
                        &raw mut (*phi).base.base,
                        input_index,
                        Self::AddNewNodeNoInputConversionAtBlockEnd_CheckedNumberToInt32(
                            this,
                            Phi::predecessor_at(phi, input_index),
                            initializer_list::<*mut ValueNode> {
                                __begin_: &[input_phi as *mut ValueNode] as *const [*mut ValueNode; 1]
                                    as *const *mut ValueNode,
                                __size_: 1,
                            },
                        ) as *mut ValueNode,
                    );
                }
            }
            value_representation::kFloat64 => {
                NodeBase::change_input(
                    &raw mut (*phi).base.base,
                    input_index,
                    Self::AddNewNodeNoInputConversionAtBlockEnd_CheckedNumberToFloat64(
                        this,
                        Phi::predecessor_at(phi, input_index),
                        initializer_list::<*mut ValueNode> {
                            __begin_: &[input_phi as *mut ValueNode] as *const [*mut ValueNode; 1]
                                as *const *mut ValueNode,
                            __size_: 1,
                        },
                    ) as *mut ValueNode,
                );
            }
            value_representation::kHoleyFloat64 => {
                NodeBase::change_input(
                    &raw mut (*phi).base.base,
                    input_index,
                    Self::AddNewNodeNoInputConversionAtBlockEnd_cfd5(
                        this,
                        Phi::predecessor_at(phi, input_index),
                        initializer_list::<*mut ValueNode> {
                            __begin_: &[input_phi as *mut ValueNode] as *const [*mut ValueNode; 1]
                                as *const *mut ValueNode,
                            __size_: 1,
                        },
                        &mut node_type::kNumberOrUndefined,
                    ) as *mut ValueNode,
                );
            }
            value_representation::kTagged
            | value_representation::kIntPtr
            | value_representation::kUint32
            | value_representation::kRawPtr
            | value_representation::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 36>(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_PrintNodeLabel_0(
                                op_shl_i8_array_ref::<StdoutStream, 3>(
                                    op_shl_StdoutStream_i32_0(
                                        op_shl_i8_array_ref::<StdoutStream, 13>(
                                            t_1.live(),
                                            c"    @ Input ".as_ptr() as *const [i8; 13],
                                        ),
                                        input_index,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &PrintNodeLabel::new(&raw const (*input).base.base),
                            ),
                            c")".as_ptr() as *const [i8; 2],
                        ),
                        c": Eagerly untagging Phi on backedge".as_ptr() as *const [i8; 36],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }

    pub unsafe fn UntagUntaggedPhiInput(
        this: *mut Self,
        phi: *mut Phi,
        repr: ValueRepresentation,
        truncating: bool,
        input_index: i32,
        input_phi: *mut Phi,
    ) {
        let input = NodeBase::Cast::<ValueNode>(&raw mut (*input_phi).base.base) as *const ValueNode; // For easy tracing
        let from_repr = ValueNode::value_representation(input_phi as *const ValueNode);
        if from_repr == repr {
            if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                {
                    rt::temp!(t_1, StdoutStream);
                    StdoutStream::ctor(t_1.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 35>(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_PrintNodeLabel_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_i32_0(
                                            op_shl_i8_array_ref::<StdoutStream, 13>(
                                                t_1.live(),
                                                c"    @ Input ".as_ptr() as *const [i8; 13],
                                            ),
                                            input_index,
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                c")".as_ptr() as *const [i8; 2],
                            ),
                            c": Keeping untagged Phi input as-is".as_ptr() as *const [i8; 35],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return;
        }
        if from_repr == value_representation::kInt32 {
            // We allow widening of Int32 inputs to Float64, which can lead to the
            // current Phi having a Float64 representation but having some Int32
            // inputs, which will require an Int32ToFloat64 conversion.
            if repr == value_representation::kFloat64 {
                NodeBase::change_input(
                    &raw mut (*phi).base.base,
                    input_index,
                    Self::AddNewNodeNoInputConversionAtBlockEnd_ChangeInt32ToFloat64(
                        this,
                        Phi::predecessor_at(phi, input_index),
                        initializer_list::<*mut ValueNode> {
                            __begin_: &[input_phi as *mut ValueNode] as *const [*mut ValueNode; 1]
                                as *const *mut ValueNode,
                            __size_: 1,
                        },
                    ) as *mut ValueNode,
                );
                if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                    {
                        rt::temp!(t_2, StdoutStream);
                        StdoutStream::ctor(t_2.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_i8_array_ref::<StdoutStream, 51>(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_StdoutStream_PrintNodeLabel_0(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_i32_0(
                                                op_shl_i8_array_ref::<StdoutStream, 13>(
                                                    t_2.live(),
                                                    c"    @ Input ".as_ptr() as *const [i8; 13],
                                                ),
                                                input_index,
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        &PrintNodeLabel::new(&raw const (*input).base.base),
                                    ),
                                    c")".as_ptr() as *const [i8; 2],
                                ),
                                c": Converting phi input with a ChangeInt32ToFloat64".as_ptr() as *const [i8; 51],
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
            } else {
                NodeBase::change_input(
                    &raw mut (*phi).base.base,
                    input_index,
                    Self::AddNewNodeNoInputConversionAtBlockEnd_ChangeInt32ToHoleyFloat64(
                        this,
                        Phi::predecessor_at(phi, input_index),
                        initializer_list::<*mut ValueNode> {
                            __begin_: &[input_phi as *mut ValueNode] as *const [*mut ValueNode; 1]
                                as *const *mut ValueNode,
                            __size_: 1,
                        },
                    ) as *mut ValueNode,
                );
                if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                    {
                        rt::temp!(t_3, StdoutStream);
                        StdoutStream::ctor(t_3.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_i8_array_ref::<StdoutStream, 56>(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_StdoutStream_PrintNodeLabel_0(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_i32_0(
                                                op_shl_i8_array_ref::<StdoutStream, 13>(
                                                    t_3.live(),
                                                    c"    @ Input ".as_ptr() as *const [i8; 13],
                                                ),
                                                input_index,
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        &PrintNodeLabel::new(&raw const (*input).base.base),
                                    ),
                                    c")".as_ptr() as *const [i8; 2],
                                ),
                                c": Converting phi input with a ChangeInt32ToHoleyFloat64".as_ptr() as *const [i8; 56],
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
            }
            return;
        }
        if truncating {
            if from_repr == value_representation::kFloat64 {
                NodeBase::change_input(
                    &raw mut (*phi).base.base,
                    input_index,
                    Self::AddNewNodeNoInputConversionAtBlockEnd_TruncateFloat64ToInt32(
                        this,
                        Phi::predecessor_at(phi, input_index),
                        initializer_list::<*mut ValueNode> {
                            __begin_: &[input_phi as *mut ValueNode] as *const [*mut ValueNode; 1]
                                as *const *mut ValueNode,
                            __size_: 1,
                        },
                    ) as *mut ValueNode,
                );
                if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                    {
                        rt::temp!(t_4, StdoutStream);
                        StdoutStream::ctor(t_4.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_i8_array_ref::<StdoutStream, 53>(
                                op_shl_i8_array_ref::<StdoutStream, 2>(
                                    op_shl_StdoutStream_PrintNodeLabel_0(
                                        op_shl_i8_array_ref::<StdoutStream, 3>(
                                            op_shl_StdoutStream_i32_0(
                                                op_shl_i8_array_ref::<StdoutStream, 13>(
                                                    t_4.live(),
                                                    c"    @ Input ".as_ptr() as *const [i8; 13],
                                                ),
                                                input_index,
                                            ),
                                            c" (".as_ptr() as *const [i8; 3],
                                        ),
                                        &PrintNodeLabel::new(&raw const (*input).base.base),
                                    ),
                                    c")".as_ptr() as *const [i8; 2],
                                ),
                                c": Converting phi input with a TruncateFloat64ToInt32".as_ptr() as *const [i8; 53],
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                return;
            }
            NodeBase::change_input(
                &raw mut (*phi).base.base,
                input_index,
                Self::AddNewNodeNoInputConversionAtBlockEnd_TruncateHoleyFloat64ToInt32(
                    this,
                    Phi::predecessor_at(phi, input_index),
                    initializer_list::<*mut ValueNode> {
                        __begin_: &[input_phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size_: 1,
                    },
                ) as *mut ValueNode,
            );
            if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                {
                    rt::temp!(t_5, StdoutStream);
                    StdoutStream::ctor(t_5.p());
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 58>(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_PrintNodeLabel_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_StdoutStream_i32_0(
                                            op_shl_i8_array_ref::<StdoutStream, 13>(
                                                t_5.live(),
                                                c"    @ Input ".as_ptr() as *const [i8; 13],
                                            ),
                                            input_index,
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                c")".as_ptr() as *const [i8; 2],
                            ),
                            c": Converting phi input with a TruncateHoleyFloat64ToInt32".as_ptr() as *const [i8; 58],
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    );
                }
            }
            return;
        }
        NodeBase::change_input(
            &raw mut (*phi).base.base,
            input_index,
            Self::AddNewNodeNoInputConversionAtBlockEnd_ChangeFloat64ToHoleyFloat64(
                this,
                Phi::predecessor_at(phi, input_index),
                initializer_list::<*mut ValueNode> {
                    __begin_: &[input_phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                    __size_: 1,
                },
            ) as *mut ValueNode,
        );
        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
            {
                rt::temp!(t_6, StdoutStream);
                StdoutStream::ctor(t_6.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_array_ref::<StdoutStream, 58>(
                        op_shl_i8_array_ref::<StdoutStream, 2>(
                            op_shl_StdoutStream_PrintNodeLabel_0(
                                op_shl_i8_array_ref::<StdoutStream, 3>(
                                    op_shl_StdoutStream_i32_0(
                                        op_shl_i8_array_ref::<StdoutStream, 13>(
                                            t_6.live(),
                                            c"    @ Input ".as_ptr() as *const [i8; 13],
                                        ),
                                        input_index,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &PrintNodeLabel::new(&raw const (*input).base.base),
                            ),
                            c")".as_ptr() as *const [i8; 2],
                        ),
                        c": Converting phi input with a ChangeFloat64ToHoleyFloat64".as_ptr() as *const [i8; 58],
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
    }

    /// Update the inputs of {phi} so that they all have {repr} representation, and
    /// updates {phi}'s representation to {repr}.
    pub unsafe fn ConvertTaggedPhiTo(
        this: *mut Self,
        phi: *mut Phi,
        repr: ValueRepresentation,
        untagging_kinds: *const SmallVector_u8_8,
        truncating: bool,
    ) {
        // We currently only support Int32, Float64, and HoleyFloat64 untagged phis.
        NodeBase::change_representation(&raw mut (*phi).base.base, repr);
        let mut input_index: i32 = 0;
        while input_index < NodeBase::input_count(&raw const (*phi).base.base) {
            let input = NodeBase::input(&raw mut (*phi).base.base, input_index).node();
            match *SmallVector_u8_8::op_index_const(untagging_kinds, input_index as usize) {
                maglev_phi_representation_selector_untagging_kind::kSmiConstant => {
                    Self::UntagSmiConstantInput(
                        this,
                        phi,
                        repr,
                        input_index,
                        NodeBase::Cast::<SmiConstant>(&raw mut (*input).base.base),
                    );
                }
                maglev_phi_representation_selector_untagging_kind::kHeapNumberConstant => {
                    Self::UntagConstantInput(
                        this,
                        phi,
                        repr,
                        truncating,
                        input_index,
                        NodeBase::Cast::<HeapConstant>(&raw mut (*input).base.base),
                    );
                }
                maglev_phi_representation_selector_untagging_kind::kUndefinedConstant => 'switch: {
                    if truncating {
                        // Truncated phis have no tagged and no deopt-frame uses (those
                        // record kTagged/kNonTruncated hints, which prevent truncated
                        // untagging), so the undefined value cannot be observed and can be
                        // replaced by its truncation:
                        // ToInt32(ToNumber(undefined)) = ToInt32(NaN) = 0.
                        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool()
                            && Graph::is_tracing_enabled((*this).graph_)
                        {
                            {
                                rt::temp!(t_1, StdoutStream);
                                StdoutStream::ctor(t_1.p());
                                ostream::__Cr_op_shl_fn_54236(
                                    op_shl_i8_array_ref::<StdoutStream, 38>(
                                        op_shl_i8_array_ref::<StdoutStream, 2>(
                                            op_shl_StdoutStream_PrintNodeLabel_0(
                                                op_shl_i8_array_ref::<StdoutStream, 3>(
                                                    op_shl_StdoutStream_i32_0(
                                                        op_shl_i8_array_ref::<StdoutStream, 13>(
                                                            t_1.live(),
                                                            c"    @ Input ".as_ptr() as *const [i8; 13],
                                                        ),
                                                        input_index,
                                                    ),
                                                    c" (".as_ptr() as *const [i8; 3],
                                                ),
                                                &PrintNodeLabel::new(&raw const (*input).base.base),
                                            ),
                                            c")".as_ptr() as *const [i8; 2],
                                        ),
                                        c": Making Int32 0 instead of undefined".as_ptr() as *const [i8; 38],
                                    ) as *mut ostream,
                                    Some(endl_i8_char_traits_i8),
                                );
                            }
                        }
                        NodeBase::change_input(
                            &raw mut (*phi).base.base,
                            input_index,
                            Graph::GetInt32Constant((*this).graph_, 0) as *mut ValueNode,
                        );
                        break 'switch;
                    }
                    if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_)
                    {
                        {
                            rt::temp!(t_2, StdoutStream);
                            StdoutStream::ctor(t_2.p());
                            ostream::__Cr_op_shl_fn_54236(
                                op_shl_i8_array_ref::<StdoutStream, 61>(
                                    op_shl_i8_array_ref::<StdoutStream, 2>(
                                        op_shl_StdoutStream_PrintNodeLabel_0(
                                            op_shl_i8_array_ref::<StdoutStream, 3>(
                                                op_shl_StdoutStream_i32_0(
                                                    op_shl_i8_array_ref::<StdoutStream, 13>(
                                                        t_2.live(),
                                                        c"    @ Input ".as_ptr() as *const [i8; 13],
                                                    ),
                                                    input_index,
                                                ),
                                                c" (".as_ptr() as *const [i8; 3],
                                            ),
                                            &PrintNodeLabel::new(&raw const (*input).base.base),
                                        ),
                                        c")".as_ptr() as *const [i8; 2],
                                    ),
                                    c": Making undefined-pattern HoleyFloat64 instead of undefined".as_ptr()
                                        as *const [i8; 61],
                                ) as *mut ostream,
                                Some(endl_i8_char_traits_i8),
                            );
                        }
                    }
                    NodeBase::change_input(
                        &raw mut (*phi).base.base,
                        input_index,
                        &raw mut (*Graph::GetHoleyFloat64Constant((*this).graph_, Float64::undefined_nan()))
                            .base
                            .base
                            .base
                            .base,
                    );
                }
                maglev_phi_representation_selector_untagging_kind::kConversion => {
                    Self::UntagConversionInput(this, phi, repr, truncating, input_index, input);
                }
                maglev_phi_representation_selector_untagging_kind::kUntaggedPhi => {
                    Self::UntagUntaggedPhiInput(
                        this,
                        phi,
                        repr,
                        truncating,
                        input_index,
                        NodeBase::Cast::<Phi>(&raw mut (*input).base.base),
                    );
                }
                maglev_phi_representation_selector_untagging_kind::kSelfBackedge => {
                    // Nothing to do.
                }
                maglev_phi_representation_selector_untagging_kind::kSpeculativePhiBackedge => {
                    Self::UntagBackedgePhiInput(
                        this,
                        phi,
                        repr,
                        input_index,
                        NodeBase::Cast::<Phi>(&raw mut (*input).base.base),
                    );
                }
                maglev_phi_representation_selector_untagging_kind::kKnownSmi
                | maglev_phi_representation_selector_untagging_kind::kKnownNumber
                | maglev_phi_representation_selector_untagging_kind::kSpeculativeAny
                | maglev_phi_representation_selector_untagging_kind::kSpeculativeOSRValue => {
                    Self::UntagInputWithHoistedUntagging(
                        this,
                        phi,
                        repr,
                        truncating,
                        input_index,
                        input,
                        *SmallVector_u8_8::op_index_const(untagging_kinds, input_index as usize),
                    );
                }
                maglev_phi_representation_selector_untagging_kind::kNone => {
                    if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_)
                    {
                        {
                            rt::temp!(t_3, StdoutStream);
                            StdoutStream::ctor(t_3.p());
                            ostream::__Cr_op_shl_fn_54236(
                                op_shl_i8_array_ref::<StdoutStream, 33>(
                                    op_shl_i8_array_ref::<StdoutStream, 2>(
                                        op_shl_StdoutStream_PrintNodeLabel_0(
                                            op_shl_i8_array_ref::<StdoutStream, 3>(
                                                op_shl_StdoutStream_i32_0(
                                                    op_shl_i8_array_ref::<StdoutStream, 13>(
                                                        t_3.live(),
                                                        c"    @ Input ".as_ptr() as *const [i8; 13],
                                                    ),
                                                    input_index,
                                                ),
                                                c" (".as_ptr() as *const [i8; 3],
                                            ),
                                            &PrintNodeLabel::new(&raw const (*input).base.base),
                                        ),
                                        c")".as_ptr() as *const [i8; 2],
                                    ),
                                    c": Invalid input for untagged phi".as_ptr() as *const [i8; 33],
                                ) as *mut ostream,
                                Some(endl_i8_char_traits_i8),
                            );
                        }
                    }
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
            input_index = input_index.wrapping_add(1);
        }
    }

    pub unsafe fn GetReplacementForPhiInputConversion_ChangeFloat64ToHoleyFloat64(
        this: *mut Self,
        input: *mut ValueNode,
        phi: *mut Phi,
        input_index: u32,
    ) -> *mut ValueNode {
        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_ptr_ref::<StdoutStream>(
                        op_shl_i8_array_ref::<StdoutStream, 35>(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_PrintNodeLabel_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_u32_ref::<StdoutStream>(
                                            op_shl_i8_array_ref::<StdoutStream, 13>(
                                                t_1.live(),
                                                c"    @ Input ".as_ptr() as *const [i8; 13],
                                            ),
                                            input_index,
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                c")".as_ptr() as *const [i8; 2],
                            ),
                            c": Replacing old conversion with a ".as_ptr() as *const [i8; 35],
                        ),
                        OpcodeToString(NodeBase::opcode_of_ChangeFloat64ToHoleyFloat64),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        Self::AddNewNodeNoInputConversionAtBlockEnd_ChangeFloat64ToHoleyFloat64(
            this,
            Phi::predecessor_at(phi, input_index as i32),
            initializer_list::<*mut ValueNode> {
                __begin_: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size_: 1,
            },
        ) as *mut ValueNode
    }

    pub unsafe fn GetReplacementForPhiInputConversion_ChangeInt32ToFloat64(
        this: *mut Self,
        input: *mut ValueNode,
        phi: *mut Phi,
        input_index: u32,
    ) -> *mut ValueNode {
        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_ptr_ref::<StdoutStream>(
                        op_shl_i8_array_ref::<StdoutStream, 35>(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_PrintNodeLabel_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_u32_ref::<StdoutStream>(
                                            op_shl_i8_array_ref::<StdoutStream, 13>(
                                                t_1.live(),
                                                c"    @ Input ".as_ptr() as *const [i8; 13],
                                            ),
                                            input_index,
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                c")".as_ptr() as *const [i8; 2],
                            ),
                            c": Replacing old conversion with a ".as_ptr() as *const [i8; 35],
                        ),
                        OpcodeToString(NodeBase::opcode_of_ChangeInt32ToFloat64),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        Self::AddNewNodeNoInputConversionAtBlockEnd_ChangeInt32ToFloat64(
            this,
            Phi::predecessor_at(phi, input_index as i32),
            initializer_list::<*mut ValueNode> {
                __begin_: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size_: 1,
            },
        ) as *mut ValueNode
    }

    pub unsafe fn GetReplacementForPhiInputConversion_ChangeInt32ToHoleyFloat64(
        this: *mut Self,
        input: *mut ValueNode,
        phi: *mut Phi,
        input_index: u32,
    ) -> *mut ValueNode {
        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_ptr_ref::<StdoutStream>(
                        op_shl_i8_array_ref::<StdoutStream, 35>(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_PrintNodeLabel_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_u32_ref::<StdoutStream>(
                                            op_shl_i8_array_ref::<StdoutStream, 13>(
                                                t_1.live(),
                                                c"    @ Input ".as_ptr() as *const [i8; 13],
                                            ),
                                            input_index,
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                c")".as_ptr() as *const [i8; 2],
                            ),
                            c": Replacing old conversion with a ".as_ptr() as *const [i8; 35],
                        ),
                        OpcodeToString(NodeBase::opcode_of_ChangeInt32ToHoleyFloat64),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        Self::AddNewNodeNoInputConversionAtBlockEnd_ChangeInt32ToHoleyFloat64(
            this,
            Phi::predecessor_at(phi, input_index as i32),
            initializer_list::<*mut ValueNode> {
                __begin_: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size_: 1,
            },
        ) as *mut ValueNode
    }

    pub unsafe fn GetReplacementForPhiInputConversion_ChangeUint32ToFloat64(
        this: *mut Self,
        input: *mut ValueNode,
        phi: *mut Phi,
        input_index: u32,
    ) -> *mut ValueNode {
        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_ptr_ref::<StdoutStream>(
                        op_shl_i8_array_ref::<StdoutStream, 35>(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_PrintNodeLabel_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_u32_ref::<StdoutStream>(
                                            op_shl_i8_array_ref::<StdoutStream, 13>(
                                                t_1.live(),
                                                c"    @ Input ".as_ptr() as *const [i8; 13],
                                            ),
                                            input_index,
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                c")".as_ptr() as *const [i8; 2],
                            ),
                            c": Replacing old conversion with a ".as_ptr() as *const [i8; 35],
                        ),
                        OpcodeToString(NodeBase::opcode_of_ChangeUint32ToFloat64),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        Self::AddNewNodeNoInputConversionAtBlockEnd_ChangeUint32ToFloat64(
            this,
            Phi::predecessor_at(phi, input_index as i32),
            initializer_list::<*mut ValueNode> {
                __begin_: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size_: 1,
            },
        ) as *mut ValueNode
    }

    pub unsafe fn GetReplacementForPhiInputConversion_ChangeUint32ToHoleyFloat64(
        this: *mut Self,
        input: *mut ValueNode,
        phi: *mut Phi,
        input_index: u32,
    ) -> *mut ValueNode {
        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_ptr_ref::<StdoutStream>(
                        op_shl_i8_array_ref::<StdoutStream, 35>(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_PrintNodeLabel_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_u32_ref::<StdoutStream>(
                                            op_shl_i8_array_ref::<StdoutStream, 13>(
                                                t_1.live(),
                                                c"    @ Input ".as_ptr() as *const [i8; 13],
                                            ),
                                            input_index,
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                c")".as_ptr() as *const [i8; 2],
                            ),
                            c": Replacing old conversion with a ".as_ptr() as *const [i8; 35],
                        ),
                        OpcodeToString(NodeBase::opcode_of_ChangeUint32ToHoleyFloat64),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        Self::AddNewNodeNoInputConversionAtBlockEnd_ChangeUint32ToHoleyFloat64(
            this,
            Phi::predecessor_at(phi, input_index as i32),
            initializer_list::<*mut ValueNode> {
                __begin_: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size_: 1,
            },
        ) as *mut ValueNode
    }

    pub unsafe fn GetReplacementForPhiInputConversion_TruncateFloat64ToInt32(
        this: *mut Self,
        input: *mut ValueNode,
        phi: *mut Phi,
        input_index: u32,
    ) -> *mut ValueNode {
        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_ptr_ref::<StdoutStream>(
                        op_shl_i8_array_ref::<StdoutStream, 35>(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_PrintNodeLabel_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_u32_ref::<StdoutStream>(
                                            op_shl_i8_array_ref::<StdoutStream, 13>(
                                                t_1.live(),
                                                c"    @ Input ".as_ptr() as *const [i8; 13],
                                            ),
                                            input_index,
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                c")".as_ptr() as *const [i8; 2],
                            ),
                            c": Replacing old conversion with a ".as_ptr() as *const [i8; 35],
                        ),
                        OpcodeToString(NodeBase::opcode_of_TruncateFloat64ToInt32),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        Self::AddNewNodeNoInputConversionAtBlockEnd_TruncateFloat64ToInt32(
            this,
            Phi::predecessor_at(phi, input_index as i32),
            initializer_list::<*mut ValueNode> {
                __begin_: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size_: 1,
            },
        ) as *mut ValueNode
    }

    pub unsafe fn GetReplacementForPhiInputConversion_TruncateHoleyFloat64ToInt32(
        this: *mut Self,
        input: *mut ValueNode,
        phi: *mut Phi,
        input_index: u32,
    ) -> *mut ValueNode {
        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_ptr_ref::<StdoutStream>(
                        op_shl_i8_array_ref::<StdoutStream, 35>(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_PrintNodeLabel_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_u32_ref::<StdoutStream>(
                                            op_shl_i8_array_ref::<StdoutStream, 13>(
                                                t_1.live(),
                                                c"    @ Input ".as_ptr() as *const [i8; 13],
                                            ),
                                            input_index,
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                c")".as_ptr() as *const [i8; 2],
                            ),
                            c": Replacing old conversion with a ".as_ptr() as *const [i8; 35],
                        ),
                        OpcodeToString(NodeBase::opcode_of_TruncateHoleyFloat64ToInt32),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        Self::AddNewNodeNoInputConversionAtBlockEnd_TruncateHoleyFloat64ToInt32(
            this,
            Phi::predecessor_at(phi, input_index as i32),
            initializer_list::<*mut ValueNode> {
                __begin_: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size_: 1,
            },
        ) as *mut ValueNode
    }

    pub unsafe fn GetReplacementForPhiInputConversion_TruncateUint32ToInt32(
        this: *mut Self,
        input: *mut ValueNode,
        phi: *mut Phi,
        input_index: u32,
    ) -> *mut ValueNode {
        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_i8_ptr_ref::<StdoutStream>(
                        op_shl_i8_array_ref::<StdoutStream, 35>(
                            op_shl_i8_array_ref::<StdoutStream, 2>(
                                op_shl_StdoutStream_PrintNodeLabel_0(
                                    op_shl_i8_array_ref::<StdoutStream, 3>(
                                        op_shl_u32_ref::<StdoutStream>(
                                            op_shl_i8_array_ref::<StdoutStream, 13>(
                                                t_1.live(),
                                                c"    @ Input ".as_ptr() as *const [i8; 13],
                                            ),
                                            input_index,
                                        ),
                                        c" (".as_ptr() as *const [i8; 3],
                                    ),
                                    &PrintNodeLabel::new(&raw const (*input).base.base),
                                ),
                                c")".as_ptr() as *const [i8; 2],
                            ),
                            c": Replacing old conversion with a ".as_ptr() as *const [i8; 35],
                        ),
                        OpcodeToString(NodeBase::opcode_of_TruncateUint32ToInt32),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        Self::AddNewNodeNoInputConversionAtBlockEnd_TruncateUint32ToInt32(
            this,
            Phi::predecessor_at(phi, input_index as i32),
            initializer_list::<*mut ValueNode> {
                __begin_: &[input] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                __size_: 1,
            },
        ) as *mut ValueNode
    }

    /// Updates {old_untagging} to reflect that its Phi input has been untagged and
    /// that a different conversion is now needed.
    pub unsafe fn UpdateUntaggingOfPhi(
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
        if from_repr == value_representation::kTagged {
            // The Phi hasn't been untagged, so we leave the conversion as it is.
            return process_result::kContinue;
        }
        if NodeBase::Is::<{ NodeBase::opcode_of_CheckedSmiUntag }>(&raw const (*old_untagging).base.base)
            && SmiValuesAre31Bits()
        {
            if Self::GetRetaggingKindForPhi(this, phi) == maglev_phi_representation_selector_retagging_kind::kHeapNumber
            {
                // Similar to CheckSmi, the CheckedSmiUntag **must** fail if the Phi has a
                // non-Smi type (cf comment in UpdateNodePhiInput(CheckSmi)).
                return Self::EmitUnconditionalDeopt(
                    this,
                    &raw mut (*old_untagging).base.base,
                    deoptimize_reason::kNotASmi,
                );
            }
            // CheckedSmiUntag serves a dual-purpose: it untags a Smi but it also
            // ensures that this value is a Smi (and is therefore in Smi range). We need
            // to make sure to preserve both of these aspects.
            match from_repr {
                value_representation::kInt32 => {
                    NodeBase::OverwriteWith_CheckedSmiSizedInt32(&raw mut (*old_untagging).base.base);
                }
                value_representation::kFloat64 => {
                    NodeBase::OverwriteWith_CheckedFloat64ToSmiSizedInt32(&raw mut (*old_untagging).base.base);
                }
                value_representation::kHoleyFloat64 => {
                    NodeBase::OverwriteWith_31ee(&raw mut (*old_untagging).base.base);
                }
                value_representation::kUint32
                | value_representation::kIntPtr
                | value_representation::kRawPtr
                | value_representation::kTagged
                | value_representation::kNone => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
            return process_result::kContinue;
        }
        if from_repr == to_repr {
            // CheckedSmiUntag needs special handling when Smis are 31 bits, cf above.
            NodeBase::OverwriteWith_Identity(&raw mut (*old_untagging).base.base);
            // All uses (except deopt frame ones) of this identity node will by bypassed
            // in UpdateNonUntaggingNodeInputs. The node does not need to be in the
            // graph.
            return process_result::kRemove;
        }
        if NodeBase::Is::<{ NodeBase::opcode_of_UnsafeSmiUntag }>(&raw const (*old_untagging).base.base) {
            // UnsafeSmiTag are only inserted when the node is a known Smi. If the
            // current phi has a Float64/Uint32 representation, then we can safely
            // truncate it to Int32, because we know that the Float64/Uint32 fits in a
            // Smi, and therefore in an Int32.
            if from_repr == value_representation::kFloat64 {
                NodeBase::OverwriteWith_UnsafeFloat64ToInt32(&raw mut (*old_untagging).base.base);
            } else if from_repr == value_representation::kHoleyFloat64 {
                NodeBase::OverwriteWith_UnsafeHoleyFloat64ToInt32(&raw mut (*old_untagging).base.base);
            } else {
                NodeBase::OverwriteWith_Identity(&raw mut (*old_untagging).base.base);
                // All uses (except deopt frame ones) of this identity node will by
                // bypassed in UpdateNonUntaggingNodeInputs. The node does not need to be
                // in the graph.
                return process_result::kRemove;
            }
            return process_result::kContinue;
        }
        if NodeBase::Is::<{ NodeBase::opcode_of_9ed0 }>(&raw const (*old_untagging).base.base)
            || NodeBase::Is::<{ NodeBase::opcode_of_9f02 }>(&raw const (*old_untagging).base.base)
        {
            // These conversions truncate to Int32 but must keep the
            // AdditiveSafeInteger range check: the truncation pass turned
            // Float64SpeculateSafeAdd chains into Int32 operations, which is only
            // value-equivalent as long as inputs stay in the safe integer range.
            // Using a fully checked Float64->Int32 conversion here instead would
            // deopt for any value outside Int32 range and cause deopt loops.
            if from_repr == value_representation::kFloat64 {
                NodeBase::OverwriteWith_TruncateFloat64AsSafeIntToInt32(&raw mut (*old_untagging).base.base);
                return process_result::kContinue;
            }
            // A phi with holey-float64 inputs untags to HoleyFloat64. The
            // HoleyFloat64 variant keeps the SafeInt range check (deopting on the hole,
            // which is not a SafeInt) rather than falling through to the generic
            // CheckedHoleyFloat64ToInt32, which deopt-loops on safe integers outside
            // Int32 range.
            // HoleyFloat64 is the only remaining possibility here: Tagged/Float64
            // returned above, and Int32 was folded to Identity by the from == to check.
            NodeBase::OverwriteWith_a82d(&raw mut (*old_untagging).base.base);
            return process_result::kContinue;
        }
        // To be safe, GetOpcodeForConversion (called below) always return a
        // conversion that deopts when converting a non-int32 float64 to int32 (eg,
        // when attempting to convert 3.35 to int32). However, some Float64->Int32 and
        // HoleyFloat64->Int32 conversions are truncating, and thus don't care about
        // loss of precision. For such cases, we set
        // {conversion_is_truncating_float64} to true, which will cause
        // GetOpcodeForConversion to return a truncating conversion that doesn't deopt
        // when losing precision.
        let mut conversion_is_truncating_float64 = false;
        if NodeBase::Is::<{ NodeBase::opcode_of_c1d8 }>(&raw const (*old_untagging).base.base) {
            conversion_is_truncating_float64 = true;
        } else if NodeBase::Is::<{ NodeBase::opcode_of_45c8 }>(&raw const (*old_untagging).base.base) {
            if from_repr == value_representation::kHoleyFloat64 {
                let truncate =
                    NodeBase::Cast::<TruncateCheckedNumberOrOddballToInt32>(&raw mut (*old_untagging).base.base)
                        as *const TruncateCheckedNumberOrOddballToInt32;
                // A HoleyFloat64 hole really means Undefined rather than the_hole:
                // whenever it gets rematerialized, it will always be rematerialized as
                // Undefined. Assumptions without Undefined need to deopt on
                // Hole/Undefined before truncating the Float64 value to Int32.
                if !NodeTypeCanBe(
                    TruncateCheckedNumberOrOddballToInt32::assumed_input_type(truncate),
                    node_type::kUndefined,
                ) {
                    (*this).eager_deopt_frame_ = DeoptInfo::top_frame(NodeBase::eager_deopt_info(
                        &raw mut (*old_untagging).base.base,
                    ) as *mut DeoptInfo);
                    Self::AddNewNodeNoInputConversion_e5ec(
                        this,
                        MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_),
                        BasicBlockPosition::At(ProcessingState::node_index(state)),
                        initializer_list::<*mut ValueNode> {
                            __begin_: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size_: 1,
                        },
                    );
                }
            }
            conversion_is_truncating_float64 = true;
        }
        let mut needed_conversion = GetOpcodeForConversion(from_repr, to_repr, conversion_is_truncating_float64);
        if from_repr == value_representation::kHoleyFloat64 {
            let number_untagging = NodeBase::TryCast::<
                CheckedNumberOrOddballToFloat64,
                { NodeBase::opcode_of_CheckedNumberOrOddballToFloat64 },
            >(&raw mut (*old_untagging).base.base);
            if !number_untagging.is_null() {
                if NodeTypeIs(
                    CheckedNumberOrOddballToFloat64::assumed_input_type(number_untagging),
                    node_type::kNumberOrBoolean,
                    node_type_is_variant::kAllowNone,
                ) {
                    // {phi} is a HoleyFloat64 (and thus, it could be a hole), but the
                    // original untagging did not allow holes.
                    needed_conversion = opcode::kCheckedHoleyFloat64ToFloat64;
                }
            } else if NodeBase::Is::<{ NodeBase::opcode_of_CheckedNumberToFloat64 }>(
                &raw const (*old_untagging).base.base,
            ) {
                // {phi} is a HoleyFloat64 (and thus, it could be a hole), but the
                // original untagging did not allow holes.
                needed_conversion = opcode::kCheckedHoleyFloat64ToFloat64;
            }
        }
        if needed_conversion != NodeBase::opcode(&raw const (*old_untagging).base.base) {
            NodeBase::OverwriteWith_Opcode(
                &raw mut (*old_untagging).base.base,
                needed_conversion,
                __Cr_optional_695cf::<OpProperties, __optional_move_base_OpProperties_1>::__Cr_new_nullopt_t_5c5bd(
                    nullopt,
                ),
            );
        }
        process_result::kContinue
    }

    pub unsafe fn UpdateNodePhiInput_NumberToString_ptr(
        this: *mut Self,
        node: *mut NumberToString,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        match ValueNode::value_representation(phi as *const ValueNode) {
            value_representation::kTagged => return process_result::kContinue,
            value_representation::kInt32 => {
                NodeBase::OverwriteWith_Int32ToString(&raw mut (*node).base.base.base.base.base.base);
                return process_result::kContinue;
            }
            value_representation::kFloat64 => {
                NodeBase::OverwriteWith_Float64ToString(&raw mut (*node).base.base.base.base.base.base);
                return process_result::kContinue;
            }
            value_representation::kHoleyFloat64 => {
                // NumberToString is only emitted for inputs that are known to be numbers.
                let input = Self::AddNewNodeNoInputConversion_UnsafeHoleyFloat64ToFloat64(
                    this,
                    MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_),
                    BasicBlockPosition::Start(),
                    initializer_list::<*mut ValueNode> {
                        __begin_: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size_: 1,
                    },
                ) as *mut ValueNode;
                NodeBase::OverwriteWith_Float64ToString(&raw mut (*node).base.base.base.base.base.base);
                NodeBase::change_input(&raw mut (*node).base.base.base.base.base.base, input_index, input);
                return process_result::kContinue;
            }
            value_representation::kUint32
            | value_representation::kIntPtr
            | value_representation::kRawPtr
            | value_representation::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn UpdateNodePhiInput(
        this: *mut Self,
        node: *mut CheckSmi,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if ValueNode::value_representation(phi as *const ValueNode) == value_representation::kTagged {
            // Note that it's important to get this case out of the way before the
            // `CHECK(NodeTypeCanBe(...))` below, since with loop phis, we could end up
            // with a Phi with non-Smi static type flowing into this CheckSmi. With
            // Turbolev, the GraphOptimizer should replace such smi checks by
            // unconditional deopts, but with Maglev, the GraphOptimizer doesn't run so
            // we can end up in this situation.
            return process_result::kContinue;
        }
        if Self::GetRetaggingKindForPhi(this, phi) == maglev_phi_representation_selector_retagging_kind::kHeapNumber {
            // The retagging rule is that Phis whose type cannot be Smi are always
            // retagged to HeapNumber, and every other Phi is retagged to Number with
            // CanonicalizeSmi=true. So, if we somehow end up with a Phi with non-smi
            // type flowing into a CheckSmi, the CheckSmi **must** fail, even if the
            // value of the Phi is representable on a Smi. This should only happen if
            // non-eager optimizations earlier lead to a type-any value initially
            // flowing into the CheckSmi but then subsequent optimizations revealed that
            // the input had non-Smi type but didn't replace the CheckSmi by an
            // unconditional deopt.
            return Self::EmitUnconditionalDeopt(
                this,
                &raw mut (*node).base.base.base.base.base,
                deoptimize_reason::kNotASmi,
            );
        }
        match ValueNode::value_representation(phi as *const ValueNode) {
            value_representation::kInt32 => {
                if !SmiValuesAre32Bits() {
                    NodeBase::OverwriteWith_CheckInt32IsSmi(&raw mut (*node).base.base.base.base.base);
                    return process_result::kContinue;
                } else {
                    return process_result::kRemove;
                }
            }
            value_representation::kFloat64 => {
                NodeBase::OverwriteWith_CheckFloat64IsSmi(&raw mut (*node).base.base.base.base.base);
                return process_result::kContinue;
            }
            value_representation::kHoleyFloat64 => {
                NodeBase::OverwriteWith_CheckHoleyFloat64IsSmi(&raw mut (*node).base.base.base.base.base);
                return process_result::kContinue;
            }
            // kTagged is handled at the beginning of this function.
            value_representation::kTagged
            | value_representation::kUint32
            | value_representation::kIntPtr
            | value_representation::kRawPtr
            | value_representation::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn UpdateNodePhiInput_CheckNumber_ptr(
        this: *mut Self,
        node: *mut CheckNumber,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        match ValueNode::value_representation(phi as *const ValueNode) {
            value_representation::kInt32 | value_representation::kFloat64 => {
                // The phi was untagged to a Int32 or Float64, so we know that it's a
                // number. We thus remove this CheckNumber from the graph.
                return process_result::kRemove;
            }
            value_representation::kHoleyFloat64 => {
                // We need to check that the phi is not the hole nan.
                NodeBase::OverwriteWith_9247(&raw mut (*node).base.base.base.base.base);
                return process_result::kContinue;
            }
            value_representation::kTagged => {
                // {phi} wasn't untagged, so we don't need to do anything.
                return process_result::kContinue;
            }
            value_representation::kUint32
            | value_representation::kIntPtr
            | value_representation::kRawPtr
            | value_representation::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn UpdateNodePhiInput_AssumeType_ptr(
        this: *mut Self,
        node: *mut AssumeType,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        process_result::kContinue
    }

    /// When a CheckedNumberOrOddballToUint8Clamped has an untagged Phi as input, we
    /// clamp the untagged value directly instead of retagging the Phi: an untagged
    /// phi is guaranteed to hold a number, except that HoleyFloat64 phis may hold
    /// the hole or undefined NaN patterns, which clamp to 0 — exactly the result of
    /// clamping ToNumber(undefined) = NaN.
    pub unsafe fn UpdateNodePhiInput_CheckedNumberOrOddballToUint8Clamped_ptr(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        match ValueNode::value_representation(phi as *const ValueNode) {
            value_representation::kInt32 => {
                NodeBase::OverwriteWith_Int32ToUint8Clamped(&raw mut (*node).base.base.base.base.base.base);
                return process_result::kContinue;
            }
            value_representation::kFloat64 => {
                NodeBase::OverwriteWith_Float64ToUint8Clamped(&raw mut (*node).base.base.base.base.base.base);
                return process_result::kContinue;
            }
            value_representation::kHoleyFloat64 => {
                let input = Self::AddNewNodeNoInputConversion_UnsafeHoleyFloat64ToFloat64(
                    this,
                    MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_),
                    BasicBlockPosition::Start(),
                    initializer_list::<*mut ValueNode> {
                        __begin_: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size_: 1,
                    },
                ) as *mut ValueNode;
                NodeBase::OverwriteWith_Float64ToUint8Clamped(&raw mut (*node).base.base.base.base.base.base);
                NodeBase::change_input(&raw mut (*node).base.base.base.base.base.base, 0, input);
                return process_result::kContinue;
            }
            value_representation::kTagged => {
                // {phi} wasn't untagged, so we don't need to do anything.
                return process_result::kContinue;
            }
            value_representation::kUint32
            | value_representation::kIntPtr
            | value_representation::kRawPtr
            | value_representation::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn PostProcessBasicBlock(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        MaglevReducer_MaglevPhiRepresentationSelector::FlushNodesToBlock(&raw mut (*this).reducer_);
        block_process_result::kContinue
    }

    /// When a BranchIfToBooleanTrue has an untagged Int32/Float64 Phi as input, we
    /// convert it to a BranchIfInt32ToBooleanTrue/BranchIfFloat6ToBooleanTrue to
    /// avoid retagging the Phi.
    pub unsafe fn UpdateNodePhiInput_BranchIfToBooleanTrue_ptr(
        this: *mut Self,
        node: *mut BranchIfToBooleanTrue,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        match ValueNode::value_representation(phi as *const ValueNode) {
            value_representation::kInt32 => {
                NodeBase::maglev_OverwriteWith_2355_5ae89::<
                    BranchIfInt32ToBooleanTrue,
                    { NodeBase::opcode_of_BranchIfInt32ToBooleanTrue },
                >(&raw mut (*node).base.base.base.base.base.base.base);
                return process_result::kContinue;
            }
            value_representation::kFloat64 => {
                NodeBase::maglev_OverwriteWith_2355_5ae89::<
                    BranchIfFloat64ToBooleanTrue,
                    { NodeBase::opcode_of_BranchIfFloat64ToBooleanTrue },
                >(&raw mut (*node).base.base.base.base.base.base.base);
                return process_result::kContinue;
            }
            value_representation::kHoleyFloat64 => {
                NodeBase::maglev_OverwriteWith_2355_5ae89::<
                    BranchIfHoleyFloat64ToBooleanTrue,
                    { NodeBase::opcode_of_a9ee },
                >(&raw mut (*node).base.base.base.base.base.base.base);
                return process_result::kContinue;
            }
            value_representation::kTagged => return process_result::kContinue,
            value_representation::kUint32
            | value_representation::kIntPtr
            | value_representation::kRawPtr
            | value_representation::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// When a ToBoolean/ToBooleanLogicalNot has an untagged Int32/Float64 Phi as
    /// input, we convert it to a Int32ToBoolean/Float6ToBoolean to avoid retagging
    /// the Phi. Note that it's not only for performance but also has a correctness
    /// aspect: the CheckType of the ToBoolean could become wrong because of phi
    /// untagging because retagging Float64s can produce Smis due to
    /// canonicalization.
    pub unsafe fn UpdateNodePhiInput_ToBoolean_ptr(
        this: *mut Self,
        node: *mut ToBoolean,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateNodePhiInputForToBoolean_ToBoolean(this, node, phi, input_index, /* flip= */ false)
    }

    pub unsafe fn UpdateNodePhiInput_ToBooleanLogicalNot_ptr(
        this: *mut Self,
        node: *mut ToBooleanLogicalNot,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateNodePhiInputForToBoolean_ToBooleanLogicalNot(this, node, phi, input_index, /* flip= */ true)
    }

    /// When a BranchIfToBooleanTrue has an untagged Int32/Float64 Phi as input, we
    /// convert it to a BranchIfInt32ToBooleanTrue/BranchIfFloat6ToBooleanTrue to
    /// avoid retagging the Phi.
    pub unsafe fn UpdateNodePhiInputForToBoolean_ToBoolean(
        this: *mut Self,
        node: *mut ToBoolean,
        phi: *mut Phi,
        input_index: i32,
        flip: bool,
    ) -> ProcessResult {
        match ValueNode::value_representation(phi as *const ValueNode) {
            value_representation::kInt32 => {
                Int32ToBoolean::set_flip(
                    NodeBase::maglev_OverwriteWith_2355_5ae89::<Int32ToBoolean, { NodeBase::opcode_of_Int32ToBoolean }>(
                        node as *mut NodeBase,
                    ),
                    flip,
                );
                return process_result::kContinue;
            }
            value_representation::kFloat64 => {
                Float64ToBoolean::set_flip(
                    NodeBase::maglev_OverwriteWith_2355_5ae89::<
                        Float64ToBoolean,
                        { NodeBase::opcode_of_Float64ToBoolean },
                    >(node as *mut NodeBase),
                    flip,
                );
                return process_result::kContinue;
            }
            value_representation::kHoleyFloat64 => {
                // Note that the ToBoolean of the_hole is False, and
                // UnsafeHoleyFloat64ToFloat64(the_hole) produces NaN, whose ToBoolean is
                // also False.
                let input = Self::AddNewNodeNoInputConversion_UnsafeHoleyFloat64ToFloat64(
                    this,
                    MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_),
                    BasicBlockPosition::Start(),
                    initializer_list::<*mut ValueNode> {
                        __begin_: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size_: 1,
                    },
                ) as *mut ValueNode;
                Float64ToBoolean::set_flip(
                    NodeBase::maglev_OverwriteWith_2355_5ae89::<
                        Float64ToBoolean,
                        { NodeBase::opcode_of_Float64ToBoolean },
                    >(node as *mut NodeBase),
                    flip,
                );
                NodeBase::change_input(node as *mut NodeBase, 0, input);
                return process_result::kContinue;
            }
            value_representation::kTagged => {
                // The current phi isn't tagged, but it's possible for one of its input to
                // have been untagged and retagged to Smi instead of HeapObject. We thus
                // conservatively always set the CheckType of
                // ToBoolean/ToBooleanLogicalNot to CheckHeapObject here.
                ToBoolean::set_check_type(node, check_type::kCheckHeapObject);
                return process_result::kContinue;
            }
            value_representation::kUint32
            | value_representation::kIntPtr
            | value_representation::kRawPtr
            | value_representation::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn UpdateNodePhiInputForToBoolean_ToBooleanLogicalNot(
        this: *mut Self,
        node: *mut ToBooleanLogicalNot,
        phi: *mut Phi,
        input_index: i32,
        flip: bool,
    ) -> ProcessResult {
        match ValueNode::value_representation(phi as *const ValueNode) {
            value_representation::kInt32 => {
                Int32ToBoolean::set_flip(
                    NodeBase::maglev_OverwriteWith_2355_5ae89::<Int32ToBoolean, { NodeBase::opcode_of_Int32ToBoolean }>(
                        node as *mut NodeBase,
                    ),
                    flip,
                );
                return process_result::kContinue;
            }
            value_representation::kFloat64 => {
                Float64ToBoolean::set_flip(
                    NodeBase::maglev_OverwriteWith_2355_5ae89::<
                        Float64ToBoolean,
                        { NodeBase::opcode_of_Float64ToBoolean },
                    >(node as *mut NodeBase),
                    flip,
                );
                return process_result::kContinue;
            }
            value_representation::kHoleyFloat64 => {
                // Note that the ToBoolean of the_hole is False, and
                // UnsafeHoleyFloat64ToFloat64(the_hole) produces NaN, whose ToBoolean is
                // also False.
                let input = Self::AddNewNodeNoInputConversion_UnsafeHoleyFloat64ToFloat64(
                    this,
                    MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_),
                    BasicBlockPosition::Start(),
                    initializer_list::<*mut ValueNode> {
                        __begin_: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                        __size_: 1,
                    },
                ) as *mut ValueNode;
                Float64ToBoolean::set_flip(
                    NodeBase::maglev_OverwriteWith_2355_5ae89::<
                        Float64ToBoolean,
                        { NodeBase::opcode_of_Float64ToBoolean },
                    >(node as *mut NodeBase),
                    flip,
                );
                NodeBase::change_input(node as *mut NodeBase, 0, input);
                return process_result::kContinue;
            }
            value_representation::kTagged => {
                // The current phi isn't tagged, but it's possible for one of its input to
                // have been untagged and retagged to Smi instead of HeapObject. We thus
                // conservatively always set the CheckType of
                // ToBoolean/ToBooleanLogicalNot to CheckHeapObject here.
                ToBooleanLogicalNot::set_check_type(node, check_type::kCheckHeapObject);
                return process_result::kContinue;
            }
            value_representation::kUint32
            | value_representation::kIntPtr
            | value_representation::kRawPtr
            | value_representation::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// {node} was using {phi} without any untagging, which means that it was using
    /// {phi} as a tagged value, so, if we've untagged {phi}, we need to re-tag it
    /// for {node}.
    pub unsafe fn UpdateNodePhiInput_NodeBase_ptr(
        this: *mut Self,
        node: *mut NodeBase,
        phi: *mut Phi,
        input_index: i32,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if NodeBase::is_conversion(node)
            || IsTruncatingToInt32(NodeBase::opcode(node))
            || NodeBase::Is::<{ NodeBase::opcode_of_ReturnedValue }>(node)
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
            // any IsTruncatingToInt32 node that reaches here must be a Float64->Int32
            // or a HoleyFloat64->Int32 truncation.
        } else {
            NodeBase::change_input(
                node,
                input_index,
                Self::EnsurePhiTagged(
                    this,
                    phi,
                    MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_),
                    BasicBlockPosition::Start(),
                    state,
                    __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt),
                ),
            );
        }
        process_result::kContinue
    }
}

pub unsafe fn ModeForRetaggingKind(kind: MaglevPhiRepresentationSelector_RetaggingKind) -> NumberConversionMode {
    match kind {
        maglev_phi_representation_selector_retagging_kind::kSmi => {
            // If the RetaggingKind is kSmi, we should use a conversion that always
            // forces Smis rather than relying on one that could potentially
            // introduce a HeapNumber (like all of the conversions that have a
            // NumberConversionMode do).
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        maglev_phi_representation_selector_retagging_kind::kHeapNumber => {
            return number_conversion_mode::kForceHeapNumber;
        }
        maglev_phi_representation_selector_retagging_kind::kAnyNumber => {
            return number_conversion_mode::kCanonicalizeSmi;
        }
        _ => {}
    }
    rt::unreachable()
}

impl MaglevPhiRepresentationSelector {
    pub unsafe fn GetRetaggingKindForPhi(
        this: *mut Self,
        phi: *mut Phi,
    ) -> MaglevPhiRepresentationSelector_RetaggingKind {
        let static_type = Phi::type_(phi);
        if NodeTypeIsSmi(static_type, node_type_is_variant::kAllowNone) {
            maglev_phi_representation_selector_retagging_kind::kSmi
        } else if !NodeTypeCanBe(static_type, node_type::kSmi) {
            maglev_phi_representation_selector_retagging_kind::kHeapNumber
        } else {
            maglev_phi_representation_selector_retagging_kind::kAnyNumber
        }
    }

    /// Returns a tagged node that represents a tagged version of {phi}.
    /// If we are calling EnsurePhiTagged to ensure a Phi input of a Phi is tagged,
    /// then {predecessor_index} should be set to the id of this input (ie, 0 for
    /// the 1st input, 1 for the 2nd, etc.), so that we can use the SnapshotTable
    /// to find existing tagging for {phi} in the {predecessor_index}th predecessor
    /// of the current block. If {force_smi} is true, then the inserted tagging
    /// will produce a Smi or deopt (eg, instead of a Int32ToNumber we'll insert a
    /// CheckedSmiTagInt32).
    pub unsafe fn EnsurePhiTagged(
        this: *mut Self,
        phi: *mut Phi,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        state: *const ProcessingState,
        mut predecessor_index: __Cr_optional_15d95<i32>,
    ) -> *mut ValueNode {
        if ValueNode::value_representation(phi as *const ValueNode) == value_representation::kTagged {
            return phi as *mut ValueNode;
        }
        // Try to find an existing Tagged conversion for {phi} in {phi_taggings_}.
        if Self::HasKey(this, phi) {
            let key = Self::GetKey(this, phi);
            if predecessor_index.base.base.base.base.base.__Cr_has_value_const_bef97() {
                let tagging = *SnapshotTable_ValueNode_ptr::turboshaft_GetPredecessorValue_T_i32_3cf25(
                    &raw mut (*this).phi_taggings_,
                    key,
                    *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut predecessor_index),
                );
                if !tagging.is_null() {
                    return tagging;
                }
            } else {
                let tagging =
                    *SnapshotTable_ValueNode_ptr::turboshaft_Get_T_const_c099d(&raw const (*this).phi_taggings_, key);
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
        //      range, and we'll call Int32ToNumber with kCanonicalizeSmi, which is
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
        //      true, and we'll pass kForceHeapNumber to all conversions.
        //
        //   b. Or, we've seen a CheckHeapObject earlier, except that we don't have
        //      any special rule for "UpdateNodePhiInput(CheckHeapObject" which means
        //      that we'll call EnsurePhiTagged on the input of the CheckHeapObject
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
        //      the {phi_taggings_} SnapshotTable, optimizing CheckHeapObject would
        //      just mean that we emit the tagged conversion later, which doesn't
        //      really make anything better.
        //
        // 3. Or, the graph builder didn't care about Sminess/HeapObjectness of this
        //    Phi, and so we can retag the phi however we want here. If possible,
        //    we'll use kCanonicalizeSmi in that case.

        let kind = Self::GetRetaggingKindForPhi(this, phi);
        // We didn't already Tag {phi} on the current path; creating this tagging now.
        let mut tagged: *mut ValueNode = std::ptr::null_mut::<ValueNode>();
        match ValueNode::value_representation(phi as *const ValueNode) {
            value_representation::kFloat64 => {
                if kind == maglev_phi_representation_selector_retagging_kind::kSmi {
                    tagged = Self::AddNewNodeNoInputConversion_UnsafeSmiTagFloat64(
                        this,
                        block,
                        pos,
                        initializer_list::<*mut ValueNode> {
                            __begin_: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size_: 1,
                        },
                    ) as *mut ValueNode;
                } else {
                    tagged = Self::AddNewNodeNoInputConversion_Float64ToTagged_a6b2(
                        this,
                        block,
                        pos,
                        initializer_list::<*mut ValueNode> {
                            __begin_: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size_: 1,
                        },
                        &mut ModeForRetaggingKind(kind),
                    ) as *mut ValueNode;
                }
            }
            value_representation::kHoleyFloat64 => {
                if kind == maglev_phi_representation_selector_retagging_kind::kSmi {
                    tagged = Self::AddNewNodeNoInputConversion_UnsafeSmiTagHoleyFloat64(
                        this,
                        block,
                        pos,
                        initializer_list::<*mut ValueNode> {
                            __begin_: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size_: 1,
                        },
                    ) as *mut ValueNode;
                } else {
                    tagged = Self::AddNewNodeNoInputConversion_55ac(
                        this,
                        block,
                        pos,
                        initializer_list::<*mut ValueNode> {
                            __begin_: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size_: 1,
                        },
                        &mut ModeForRetaggingKind(kind),
                    ) as *mut ValueNode;
                }
            }
            value_representation::kInt32 => {
                if kind == maglev_phi_representation_selector_retagging_kind::kSmi {
                    tagged = Self::AddNewNodeNoInputConversion_UnsafeSmiTagInt32(
                        this,
                        block,
                        pos,
                        initializer_list::<*mut ValueNode> {
                            __begin_: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size_: 1,
                        },
                    ) as *mut ValueNode;
                } else {
                    tagged = Self::AddNewNodeNoInputConversion_Int32ToNumber_a9de(
                        this,
                        block,
                        pos,
                        initializer_list::<*mut ValueNode> {
                            __begin_: &[phi as *mut ValueNode] as *const [*mut ValueNode; 1] as *const *mut ValueNode,
                            __size_: 1,
                        },
                        &mut ModeForRetaggingKind(kind),
                    ) as *mut ValueNode;
                }
            }
            // Already handled at the begining of this function.
            value_representation::kTagged
            | value_representation::kUint32
            | value_representation::kIntPtr
            | value_representation::kRawPtr
            | value_representation::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        if predecessor_index.base.base.base.base.base.__Cr_has_value_const_bef97() {
            // We inserted the new tagging node in a predecessor of the current block,
            // so we shouldn't update the snapshot table for the current block (and we
            // can't update it for the predecessor either since its snapshot is sealed).
            return tagged;
        }
        if Self::HasKey(this, phi) {
            // The Key already existed, but wasn't set on the current path.
            SnapshotTable_ValueNode_ptr::Set_SnapshotTableKey_ValueNode_ptr_NoKeyData(
                &raw mut (*this).phi_taggings_,
                Self::GetKey(this, phi),
                tagged,
            );
        } else {
            // The Key didn't already exist, so we create it now.
            let key = SnapshotTable_ValueNode_ptr::turboshaft_NewKey_T_ba651::<32>(
                &raw mut (*this).phi_taggings_,
                std::ptr::null_mut::<ValueNode>(),
            );
            Self::SetKey(this, phi, key);
            SnapshotTable_ValueNode_ptr::Set_SnapshotTableKey_ValueNode_ptr_NoKeyData(
                &raw mut (*this).phi_taggings_,
                key,
                tagged,
            );
        }
        tagged
    }

    /// If {block} is the start of a loop header, FixLoopPhisBackedge inserts the
    /// necessary tagging on the backedge of the loop Phis of the loop header.
    /// Additionally, if {block} contains untagged loop phis whose backedges have
    /// been updated to Identity, FixLoopPhisBackedge unwraps those Identity.
    pub unsafe fn FixLoopPhisBackedge(this: *mut Self, block: *mut BasicBlock) {
        // TODO(dmercadier): it would be interesting to compute a fix point for loop
        // phis, or at least to go over the loop header twice.
        if !BasicBlock::has_phi(block) {
            return;
        }
        let range_1 = BasicBlock::phis(block);
        let mut begin_1 = ThreadedListBase_Phi_EmptyBase::base_begin_1acd5(range_1);
        let end_1 = ThreadedListBase_Phi_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let phi = *ThreadedListBase_Phi_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            let backedge_index = Phi::backedge_index(phi);
            let backedge = Phi::backedge(phi);
            if ValueNode::value_representation(phi as *const ValueNode) == value_representation::kTagged {
                // If the backedge is a Phi that was untagged, but {phi} is tagged, then
                // we need to retag the backedge.

                // Identity nodes are used to replace outdated untagging nodes after a phi
                // has been untagged. Here, since the backedge was initially tagged, it
                // couldn't have been such an untagging node, so it shouldn't be an
                // Identity node now.
                if ValueNode::value_representation(backedge) != value_representation::kTagged {
                    // Since all Phi inputs are initially tagged, the fact that the backedge
                    // is not tagged means that it's a Phi that we recently untagged.
                    NodeBase::change_input(
                        &raw mut (*phi).base.base,
                        backedge_index,
                        Self::EnsurePhiTagged(
                            this,
                            NodeBase::Cast::<Phi>(&raw mut (*backedge).base.base),
                            MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_),
                            BasicBlockPosition::End(),
                            /* state */ std::ptr::null::<ProcessingState>(),
                            __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(/* predecessor_index */ nullopt),
                        ),
                    );
                }
            } else {
                // If {phi} was untagged and its backedge became Identity, then we need to
                // unwrap it.
                if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(&raw const (*backedge).base.base) {
                    // {backedge} should have the same representation as {phi}, although if
                    // {phi} has HoleyFloat64 representation, the backedge is allowed to
                    // have Float64 representation rather than HoleyFloat64.
                    NodeBase::change_input(
                        &raw mut (*phi).base.base,
                        backedge_index,
                        NodeBase::input(&raw mut (*backedge).base.base, 0).node(),
                    );
                }
            }
            ThreadedListBase_Phi_EmptyBase_Iterator_::base_op_inc_d23b0(&raw mut begin_1);
        }
    }

    pub unsafe fn AddNewNodeNoInputConversion_ChangeFloat64ToHoleyFloat64(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut ChangeFloat64ToHoleyFloat64 {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut ChangeFloat64ToHoleyFloat64 = if block
            == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_)
        {
            MaglevReducer_MaglevPhiRepresentationSelector::maglev_AddNewNodeNoInputConversion_ChangeFloat64ToHoleyFloat64_initializer_list_ValueNode_ptr_184_d1b0d(&raw mut (*this).reducer_, inputs)
        } else {
            MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_ChangeFloat64ToHoleyFloat64(&raw mut (*this).reducer_, block, inputs)
        };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_ChangeInt32ToFloat64(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut ChangeInt32ToFloat64 {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut ChangeInt32ToFloat64 = if block
            == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_)
        {
            MaglevReducer_MaglevPhiRepresentationSelector::AddNewNodeNoInputConversion(
                &raw mut (*this).reducer_,
                inputs,
            )
        } else {
            MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_ChangeInt32ToFloat64(
                &raw mut (*this).reducer_,
                block,
                inputs,
            )
        };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_ChangeInt32ToHoleyFloat64(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut ChangeInt32ToHoleyFloat64 {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut ChangeInt32ToHoleyFloat64 = if block
            == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_)
        {
            MaglevReducer_MaglevPhiRepresentationSelector::AddNewNodeNoInputConversion_ChangeInt32ToHoleyFloat64(
                &raw mut (*this).reducer_,
                inputs,
            )
        } else {
            MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_ChangeInt32ToHoleyFloat64(&raw mut (*this).reducer_, block, inputs)
        };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_ChangeUint32ToFloat64(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut ChangeUint32ToFloat64 {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut ChangeUint32ToFloat64 = if block
            == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_)
        {
            MaglevReducer_MaglevPhiRepresentationSelector::maglev_AddNewNodeNoInputConversion_ChangeUint32ToFloat64_initializer_list_ValueNode_ptr_184_531f6(&raw mut (*this).reducer_, inputs)
        } else {
            MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_ChangeUint32ToFloat64(
                &raw mut (*this).reducer_,
                block,
                inputs,
            )
        };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_ChangeUint32ToHoleyFloat64(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut ChangeUint32ToHoleyFloat64 {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut ChangeUint32ToHoleyFloat64 = if block
            == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_)
        {
            MaglevReducer_MaglevPhiRepresentationSelector::AddNewNodeNoInputConversion_ChangeUint32ToHoleyFloat64(
                &raw mut (*this).reducer_,
                inputs,
            )
        } else {
            MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_ChangeUint32ToHoleyFloat64(&raw mut (*this).reducer_, block, inputs)
        };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_e5ec(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut CheckHoleyFloat64NotHoleOrUndefined {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut CheckHoleyFloat64NotHoleOrUndefined =
            if block == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_) {
                MaglevReducer_MaglevPhiRepresentationSelector::AddNewNodeNoInputConversion_6f21(
                    &raw mut (*this).reducer_,
                    inputs,
                )
            } else {
                MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_4df6(
                    &raw mut (*this).reducer_,
                    block,
                    inputs,
                )
            };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_CheckedFloat64ToInt32(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut CheckedFloat64ToInt32 {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut CheckedFloat64ToInt32 = if block
            == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_)
        {
            MaglevReducer_MaglevPhiRepresentationSelector::maglev_AddNewNodeNoInputConversion_CheckedFloat64ToInt32_initializer_list_ValueNode_ptr_184_02bc7(&raw mut (*this).reducer_, inputs)
        } else {
            MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_CheckedFloat64ToInt32(
                &raw mut (*this).reducer_,
                block,
                inputs,
            )
        };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_7e13(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut NodeType,
    ) -> *mut CheckedNumberOrOddballToHoleyFloat64 {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut CheckedNumberOrOddballToHoleyFloat64 =
            if block == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_) {
                MaglevReducer_MaglevPhiRepresentationSelector::AddNewNodeNoInputConversion_f236(
                    &raw mut (*this).reducer_,
                    inputs,
                    args,
                )
            } else {
                MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_5df6(
                    &raw mut (*this).reducer_,
                    block,
                    inputs,
                    args,
                )
            };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_CheckedNumberToFloat64(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut CheckedNumberToFloat64 {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut CheckedNumberToFloat64 = if block
            == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_)
        {
            MaglevReducer_MaglevPhiRepresentationSelector::AddNewNodeNoInputConversion_CheckedNumberToFloat64(
                &raw mut (*this).reducer_,
                inputs,
            )
        } else {
            MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_CheckedNumberToFloat64(
                &raw mut (*this).reducer_,
                block,
                inputs,
            )
        };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_CheckedNumberToInt32(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut CheckedNumberToInt32 {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut CheckedNumberToInt32 = if block
            == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_)
        {
            MaglevReducer_MaglevPhiRepresentationSelector::maglev_AddNewNodeNoInputConversion_CheckedNumberToInt32_initializer_list_ValueNode_ptr_184_d4a8b(&raw mut (*this).reducer_, inputs)
        } else {
            MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_CheckedNumberToInt32(
                &raw mut (*this).reducer_,
                block,
                inputs,
            )
        };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_CheckedSmiUntag(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut CheckedSmiUntag {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut CheckedSmiUntag = if block
            == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_)
        {
            MaglevReducer_MaglevPhiRepresentationSelector::maglev_AddNewNodeNoInputConversion_CheckedSmiUntag_initializer_list_ValueNode_ptr_184_b9a21(&raw mut (*this).reducer_, inputs)
        } else {
            MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_CheckedSmiUntag(
                &raw mut (*this).reducer_,
                block,
                inputs,
            )
        };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_Float64ToTagged_a6b2(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut NumberConversionMode,
    ) -> *mut Float64ToTagged {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut Float64ToTagged = if block
            == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_)
        {
            MaglevReducer_MaglevPhiRepresentationSelector::AddNewNodeNoInputConversion_Float64ToTagged_3cbe(
                &raw mut (*this).reducer_,
                inputs,
                args,
            )
        } else {
            MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_Float64ToTagged_9521(
                &raw mut (*this).reducer_,
                block,
                inputs,
                args,
            )
        };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_55ac(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut NumberConversionMode,
    ) -> *mut HoleyFloat64ToTagged {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut HoleyFloat64ToTagged =
            if block == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_) {
                MaglevReducer_MaglevPhiRepresentationSelector::AddNewNodeNoInputConversion_029b(
                    &raw mut (*this).reducer_,
                    inputs,
                    args,
                )
            } else {
                MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_7033(
                    &raw mut (*this).reducer_,
                    block,
                    inputs,
                    args,
                )
            };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_Int32ToNumber_a9de(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut NumberConversionMode,
    ) -> *mut Int32ToNumber {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut Int32ToNumber =
            if block == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_) {
                MaglevReducer_MaglevPhiRepresentationSelector::AddNewNodeNoInputConversion_Int32ToNumber_70b4(
                    &raw mut (*this).reducer_,
                    inputs,
                    args,
                )
            } else {
                MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_Int32ToNumber_7db7(
                    &raw mut (*this).reducer_,
                    block,
                    inputs,
                    args,
                )
            };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_683e(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut NodeType,
    ) -> *mut TruncateCheckedNumberOrOddballToInt32 {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut TruncateCheckedNumberOrOddballToInt32 =
            if block == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_) {
                MaglevReducer_MaglevPhiRepresentationSelector::AddNewNodeNoInputConversion_e267(
                    &raw mut (*this).reducer_,
                    inputs,
                    args,
                )
            } else {
                MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_add8(
                    &raw mut (*this).reducer_,
                    block,
                    inputs,
                    args,
                )
            };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_TruncateFloat64ToInt32(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut TruncateFloat64ToInt32 {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut TruncateFloat64ToInt32 = if block
            == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_)
        {
            MaglevReducer_MaglevPhiRepresentationSelector::maglev_AddNewNodeNoInputConversion_TruncateFloat64ToInt32_initializer_list_ValueNode_ptr_184_f57cb(&raw mut (*this).reducer_, inputs)
        } else {
            MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_TruncateFloat64ToInt32(
                &raw mut (*this).reducer_,
                block,
                inputs,
            )
        };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_TruncateHoleyFloat64ToInt32(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut TruncateHoleyFloat64ToInt32 {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut TruncateHoleyFloat64ToInt32 = if block
            == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_)
        {
            MaglevReducer_MaglevPhiRepresentationSelector::maglev_AddNewNodeNoInputConversion_TruncateHoleyFloat64ToInt32_initializer_list_ValueNode_ptr_184_2d6ef(&raw mut (*this).reducer_, inputs)
        } else {
            MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_TruncateHoleyFloat64ToInt32(&raw mut (*this).reducer_, block, inputs)
        };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_TruncateUint32ToInt32(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut TruncateUint32ToInt32 {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut TruncateUint32ToInt32 = if block
            == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_)
        {
            MaglevReducer_MaglevPhiRepresentationSelector::maglev_AddNewNodeNoInputConversion_TruncateUint32ToInt32_initializer_list_ValueNode_ptr_184_8317f(&raw mut (*this).reducer_, inputs)
        } else {
            MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_TruncateUint32ToInt32(
                &raw mut (*this).reducer_,
                block,
                inputs,
            )
        };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_caaf(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut NodeType,
    ) -> *mut TruncateUnsafeNumberOrOddballToInt32 {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut TruncateUnsafeNumberOrOddballToInt32 =
            if block == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_) {
                MaglevReducer_MaglevPhiRepresentationSelector::AddNewNodeNoInputConversion_c5b1(
                    &raw mut (*this).reducer_,
                    inputs,
                    args,
                )
            } else {
                MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_844c(
                    &raw mut (*this).reducer_,
                    block,
                    inputs,
                    args,
                )
            };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_UnsafeHoleyFloat64ToFloat64(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut UnsafeHoleyFloat64ToFloat64 {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut UnsafeHoleyFloat64ToFloat64 = if block
            == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_)
        {
            MaglevReducer_MaglevPhiRepresentationSelector::maglev_AddNewNodeNoInputConversion_UnsafeHoleyFloat64ToFloat64_initializer_list_ValueNode_ptr_184_25bb6(&raw mut (*this).reducer_, inputs)
        } else {
            MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_UnsafeHoleyFloat64ToFloat64(&raw mut (*this).reducer_, block, inputs)
        };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_UnsafeNumberToFloat64(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut UnsafeNumberToFloat64 {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut UnsafeNumberToFloat64 = if block
            == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_)
        {
            MaglevReducer_MaglevPhiRepresentationSelector::AddNewNodeNoInputConversion_UnsafeNumberToFloat64(
                &raw mut (*this).reducer_,
                inputs,
            )
        } else {
            MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_UnsafeNumberToFloat64(
                &raw mut (*this).reducer_,
                block,
                inputs,
            )
        };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_UnsafeSmiTagFloat64(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut UnsafeSmiTagFloat64 {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut UnsafeSmiTagFloat64 = if block
            == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_)
        {
            MaglevReducer_MaglevPhiRepresentationSelector::maglev_AddNewNodeNoInputConversion_UnsafeSmiTagFloat64_initializer_list_ValueNode_ptr_184_4bf8c(&raw mut (*this).reducer_, inputs)
        } else {
            MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_UnsafeSmiTagFloat64(
                &raw mut (*this).reducer_,
                block,
                inputs,
            )
        };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_UnsafeSmiTagHoleyFloat64(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut UnsafeSmiTagHoleyFloat64 {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut UnsafeSmiTagHoleyFloat64 = if block
            == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_)
        {
            MaglevReducer_MaglevPhiRepresentationSelector::maglev_AddNewNodeNoInputConversion_UnsafeSmiTagHoleyFloat64_initializer_list_ValueNode_ptr_184_bf46e(&raw mut (*this).reducer_, inputs)
        } else {
            MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_UnsafeSmiTagHoleyFloat64(&raw mut (*this).reducer_, block, inputs)
        };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_UnsafeSmiTagInt32(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut UnsafeSmiTagInt32 {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut UnsafeSmiTagInt32 = if block
            == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_)
        {
            MaglevReducer_MaglevPhiRepresentationSelector::maglev_AddNewNodeNoInputConversion_UnsafeSmiTagInt32_initializer_list_ValueNode_ptr_184_0e21c(&raw mut (*this).reducer_, inputs)
        } else {
            MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_UnsafeSmiTagInt32(
                &raw mut (*this).reducer_,
                block,
                inputs,
            )
        };
        new_node
    }

    pub unsafe fn AddNewNodeNoInputConversion_UnsafeSmiUntag(
        this: *mut Self,
        block: *mut BasicBlock,
        pos: BasicBlockPosition,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut UnsafeSmiUntag {
        MaglevReducer_MaglevPhiRepresentationSelector::SetNewNodePosition(&raw mut (*this).reducer_, pos);
        let new_node: *mut UnsafeSmiUntag = if block
            == MaglevReducer_MaglevPhiRepresentationSelector::current_block(&raw const (*this).reducer_)
        {
            MaglevReducer_MaglevPhiRepresentationSelector::maglev_AddNewNodeNoInputConversion_UnsafeSmiUntag_initializer_list_ValueNode_ptr_184_c1587(&raw mut (*this).reducer_, inputs)
        } else {
            MaglevReducer_MaglevPhiRepresentationSelector::AddUnbufferedNewNodeNoInputConversion_UnsafeSmiUntag(
                &raw mut (*this).reducer_,
                block,
                inputs,
            )
        };
        new_node
    }

    pub unsafe fn PreparePhiTaggings(this: *mut Self, old_block: *mut BasicBlock, mut new_block: *const BasicBlock) {
        // Sealing and saving current snapshot
        if SnapshotTable_ValueNode_ptr::IsSealed(&raw mut (*this).phi_taggings_) {
            SnapshotTable_ValueNode_ptr::StartNewSnapshot_initializer_list_Snapshot(
                &raw mut (*this).phi_taggings_,
                std__initializer_list_Snapshot_7f4a8::new(),
                &NoChangeCallback { _empty: 0 },
            );
            return;
        }
        container_internal_raw_hash_set_60269::<FlatHashMapPolicy_u32_Snapshot>::emplace_u32_Snapshot_0(
            &raw mut (*this).snapshots_.base.base,
            &mut BasicBlock::id(old_block),
            &mut SnapshotTable_ValueNode_ptr::turboshaft_Seal_94597(&raw mut (*this).phi_taggings_),
        );
        // Setting up new snapshot
        internal_ZoneVector_Snapshot_cde86::internal_clear_b4641(&raw mut (*this).predecessors_);
        let mut is_eager_maglev = !MaglevCompilationInfo::is_turbolev(Graph::compilation_info((*this).graph_))
            && !(*v8_flags.p()).maglev_non_eager_inlining.to_bool();
        let get_predecessor_snapshot = MaglevPhiRepresentationSelector_PreparePhiTaggings_Lambda_1791 {
            is_eager_maglev: &raw mut is_eager_maglev,
            new_block: &raw mut new_block,
            this_: this,
        };
        if !BasicBlock::is_merge_block(new_block) {
            // A single predecessor, no merge required, we just reuse its snapshot.
            internal_ZoneVector_Snapshot_cde86::internal_push_back_T_ed28d(
                &raw mut (*this).predecessors_,
                &mut MaglevPhiRepresentationSelector_PreparePhiTaggings_Lambda_1791::call(
                    &raw const get_predecessor_snapshot,
                    BasicBlock::predecessor(new_block),
                ),
            );
        } else if BasicBlock::is_loop(new_block) {
            if !MergePointInterpreterFrameState::is_resumable_loop(BasicBlock::state(new_block)) {
                // Non-resumable loops have a single forward edge that dominates the loop;
                // we can thus just use it as the initial snapshot for the loop.
                let kForwardPredecessorIndex: i32 = 0;
                internal_ZoneVector_Snapshot_cde86::internal_push_back_T_ed28d(
                    &raw mut (*this).predecessors_,
                    &mut MaglevPhiRepresentationSelector_PreparePhiTaggings_Lambda_1791::call(
                        &raw const get_predecessor_snapshot,
                        BasicBlock::predecessor_at(new_block, kForwardPredecessorIndex),
                    ),
                );
            } else {
                // ... while resumable loops can be entered without going through the
                // header. In that case we don't even attempt to reuse taggings from the
                // predecessors and just start fresh. We're thus leaving {predecessors_}
                // empty here.
            }
        } else {
            // A regular merge, we'll create Phis for Keys that have a value in all
            // predecessors.
            let mut i: i32 = 0;
            while i < BasicBlock::predecessor_count(new_block) {
                internal_ZoneVector_Snapshot_cde86::internal_push_back_T_ed28d(
                    &raw mut (*this).predecessors_,
                    &mut MaglevPhiRepresentationSelector_PreparePhiTaggings_Lambda_1791::call(
                        &raw const get_predecessor_snapshot,
                        BasicBlock::predecessor_at(new_block, i),
                    ),
                );
                i = i.wrapping_add(1);
            }
        }
        let merge_taggings = MaglevPhiRepresentationSelector_PreparePhiTaggings_Lambda_1829 {
            new_block: &raw mut new_block,
            this_: this,
        };
        SnapshotTable_ValueNode_ptr::turboshaft_StartNewSnapshot_Lambda_NoChangeCallback_Vector_const_Snapshot_Lambda_ref_NoChangeCallba_af356(&raw mut (*this).phi_taggings_, base_VectorOf_T_256_de741::<SnapshotTable_Snapshot<*mut ValueNode, NoKeyData>>(&raw mut (*this).predecessors_).to_Vector_const_Snapshot(), &raw const merge_taggings, &NoChangeCallback { _empty: 0 });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPhiRepresentationSelector_PreparePhiTaggings_Lambda_1791 {
    pub is_eager_maglev: *mut bool,
    pub new_block: *mut *const BasicBlock,
    pub this_: *mut MaglevPhiRepresentationSelector,
}

impl MaglevPhiRepresentationSelector_PreparePhiTaggings_Lambda_1791 {
    #[inline]
    pub unsafe fn call(this: *const Self, pred: *mut BasicBlock) -> SnapshotTable_Snapshot<*mut ValueNode, NoKeyData> {
        rt::check!(!pred.is_null(), V8_Fatal, c"(pred) != nullptr");
        rt::check!(!BasicBlock::is_dead(pred), V8_Fatal, c"!pred->is_dead()");
        if *(*this).is_eager_maglev {
            let _cmp = CmpLTImpl_u32_u32(BasicBlock::id(pred), BasicBlock::id(*(*this).new_block));
            rt::check!(_cmp, V8_Fatal, c"pred->id() < new_block->id()");
        }
        rt::check!(
            container_internal_raw_hash_set_60269::<FlatHashMapPolicy_u32_Snapshot>::contains_u32(
                &raw const (*(*this).this_).snapshots_.base.base,
                &BasicBlock::id(pred)
            ),
            V8_Fatal,
            c"snapshots_.contains(pred->id())"
        );
        *container_internal_raw_hash_map_b3e01::<FlatHashMapPolicy_u32_Snapshot>::at_u32_7f64(
            &raw mut (*(*this).this_).snapshots_.base,
            &BasicBlock::id(pred),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPhiRepresentationSelector_PreparePhiTaggings_Lambda_1829 {
    pub new_block: *mut *const BasicBlock,
    pub this_: *mut MaglevPhiRepresentationSelector,
}

impl MaglevPhiRepresentationSelector_PreparePhiTaggings_Lambda_1829 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey_ValueNode_ptr_NoKeyData,
        predecessors: base_Vector_d161b<*mut ValueNode>,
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
        let phi = NodeBase::maglev_New_Zone_ptr_usize_MergePointInterpreterFrameState__b0367(
            MaglevPhiRepresentationSelector::zone((*this).this_),
            predecessor_count as usize,
            &mut BasicBlock::state(*(*this).new_block),
            &mut Register::new(Register::kInvalidIndex),
        );
        for i in 0..predecessor_count {
            NodeBase::set_input(&raw mut (*phi).base.base, i, *predecessors.op_index(i as usize));
        }
        if MaglevReducer_MaglevPhiRepresentationSelector::has_graph_labeller(&raw const (*(*this).this_).reducer_) {
            MaglevReducer_MaglevPhiRepresentationSelector::RegisterNode(
                &raw mut (*(*this).this_).reducer_,
                &raw mut (*phi).base.base,
            );
        }
        BasicBlock::AddPhi(*(*this).new_block, phi);
        phi as *mut ValueNode
    }
}

impl MaglevPhiRepresentationSelector {
    pub unsafe fn EmitUnconditionalDeopt(
        this: *mut Self,
        node: *mut NodeBase,
        reason: DeoptimizeReason,
    ) -> ProcessResult {
        (*this).eager_deopt_frame_ = DeoptInfo::top_frame(NodeBase::eager_deopt_info(node) as *mut DeoptInfo);
        let result =
            MaglevReducer_MaglevPhiRepresentationSelector::maglev_EmitUnconditionalDeopt_DeoptimizeReason_7097e(
                &raw mut (*this).reducer_,
                reason,
            );
        rt::check!(result.base.IsDoneWithAbort(), V8_Fatal, c"result.IsDoneWithAbort()");
        process_result::kTruncateBlock
    }

    pub unsafe fn ShouldSkipUntagging(this: *mut Self, phi: *mut Phi) -> bool {
        if (*v8_flags.p()).maglev_untagged_phis_bisect_limit.to_i32() >= 0 {
            let current = __Cr___atomic_base_b8bb1::<i32>::__Cr_op_post_inc_i32_e96f3(
                MaglevPhiRepresentationSelector_ShouldSkipUntagging_counter.p() as *mut __Cr___atomic_base_b8bb1<i32>,
                0,
            );
            if current >= (*v8_flags.p()).maglev_untagged_phis_bisect_limit.to_i32() {
                if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() && Graph::is_tracing_enabled((*this).graph_) {
                    {
                        rt::temp!(t_1, StdoutStream);
                        let mut t_3 = rt::room!(Register);
                        rt::temp!(t_2, string);
                        StdoutStream::ctor(t_1.p());
                        ostream::__Cr_op_shl_fn_54236(
                            op_shl_StdoutStream_string_0(
                                op_shl_i8_array_ref::<StdoutStream, 15>(
                                    op_shl_StdoutStream_string_0(
                                        op_shl_i8_array_ref::<StdoutStream, 10>(
                                            op_shl_StdoutStream_i32_0(
                                                op_shl_i8_array_ref::<StdoutStream, 51>(
                                                    t_1.live(),
                                                    c"[maglev-phi-untag-bisect] SKIPPING Untagging Phi #".as_ptr()
                                                        as *const [i8; 51],
                                                ),
                                                current,
                                            ),
                                            c" (owner: ".as_ptr() as *const [i8; 10],
                                        ),
                                        {
                                            Register::ToString(t_2.p(), {
                                                t_3 = Phi::owner(phi);
                                                &raw const t_3
                                            });
                                            t_2.live()
                                        },
                                    ),
                                    c") in function ".as_ptr() as *const [i8; 15],
                                ),
                                MaglevCompilationInfo::function_name(Graph::compilation_info((*this).graph_)),
                            ) as *mut ostream,
                            Some(endl_i8_char_traits_i8),
                        );
                    }
                }
                return true;
            }
        }
        false
    }
}

pub static MaglevPhiRepresentationSelector_ShouldSkipUntagging_counter: rt::Global<atomic_i32> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevPhiRepresentationSelector {
    pub graph_: *mut Graph,
    pub reducer_: MaglevReducer_MaglevPhiRepresentationSelector,
    /// {phi_taggings_} is a SnapshotTable containing mappings from untagged Phis
    /// to Tagged alternatives for those phis.
    pub phi_taggings_: SnapshotTable_ValueNode_ptr,
    /// {predecessors_} is used during merging, but we use an instance variable for
    /// it, in order to save memory and not reallocate it for each merge.
    pub predecessors_: internal_ZoneVector_Snapshot_cde86,
    pub snapshots_: flat_hash_map_u32_Snapshot_9bbc,
    pub enable_truncated_int32_phis_: bool,
    pub phi_keys_: ZoneAbslFlatHashMap_Phi_ptr_34c3,
    pub eager_deopt_frame_: *mut DeoptFrame,
}

impl rt::Destroy for MaglevPhiRepresentationSelector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevPhiRepresentationSelector) { MaglevPhiRepresentationSelector::dtor(this) }
}

impl MaglevPhiRepresentationSelector {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneAbslFlatHashMap_Phi_ptr_34c3::internal_dtor_1bb87(&raw mut (*this).phi_keys_);
        flat_hash_map_u32_Snapshot_9bbc::absl_dtor_7a24f(&raw mut (*this).snapshots_);
        SnapshotTable_ValueNode_ptr::dtor::<32, 32>(&raw mut (*this).phi_taggings_);
        MaglevReducer_MaglevPhiRepresentationSelector::dtor(&raw mut (*this).reducer_);
    }

    #[inline]
    pub unsafe fn PreProcessGraph(this: *mut Self, graph: *mut Graph) {
        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                op_shl_i8_array_ref::<StdoutStream, 34>(
                    t_1.live(),
                    c"\nMaglevPhiRepresentationSelector\n".as_ptr() as *const [i8; 34],
                );
            }
        }
        (*this).graph_ = graph;
    }

    #[inline]
    pub unsafe fn PostProcessGraph(this: *mut Self, graph: *mut Graph) {
        if (*v8_flags.p()).trace_maglev_phi_untagging.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                op_shl_i8_array_ref::<StdoutStream, 2>(t_1.live(), c"\n".as_ptr() as *const [i8; 2]);
            }
        }
    }
}

pub type MaglevPhiRepresentationSelector_ProcessPhiResult = u32;
impl MaglevPhiRepresentationSelector {
    pub const kNone: MaglevPhiRepresentationSelector_ProcessPhiResult = 0;
    pub const kRetryOnChange: MaglevPhiRepresentationSelector_ProcessPhiResult = 1;
    pub const kChanged: MaglevPhiRepresentationSelector_ProcessPhiResult = 2;

    /// The visitor method is a no-op since phis are processed in
    /// PreProcessBasicBlock.
    #[inline]
    pub unsafe fn Process(this: *mut Self, node: *mut Phi, p2: *const ProcessingState) -> ProcessResult {
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_JumpLoop_ptr(
        this: *mut Self,
        node: *mut JumpLoop,
        p2: *const ProcessingState,
    ) -> ProcessResult {
        (*this).eager_deopt_frame_ = DeoptInfo::top_frame(NodeBase::eager_deopt_info(
            &raw mut (*node).base.base.base.base.base.base,
        ) as *mut DeoptInfo);
        Self::FixLoopPhisBackedge(this, UnconditionalControlNode::target(&raw const (*node).base.base.base.base));
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_Dead_ptr(this: *mut Self, node: *mut Dead, p2: *const ProcessingState) -> ProcessResult {
        process_result::kRemove
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_94_c4ccf<
        NodeT: Copy,
        const N: usize,
        T: Copy,
        const M: usize,
    >(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::maglev_UpdateNodeInputs_T_ProcessingState_ptr_215_59f09::<NodeT, N, T, M>(this, node, state)
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_94_7fef1<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::maglev_UpdateNodeInputs_T_ProcessingState_ptr_215_9c865::<NodeT>(this, node, state)
    }

    #[inline]
    pub unsafe fn maglev_Process_T_ProcessingState_ref_94_adeeb<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateNodeInputs::<NodeT>(this, node, state)
    }

    /// Since this pass changes the representation of Phis, it makes some untagging
    /// operations outdated: if we've decided that a Phi should have Int32
    /// representation, then we don't need to do a kCheckedSmiUntag before using
    /// it. UpdateNodeInputs(n) removes such untagging from {n}'s input (and insert
    /// new conversions if needed, from Int32 to Float64 for instance).
    #[inline]
    pub unsafe fn UpdateNodeInputs<UntaggingNodeT: Copy>(
        this: *mut Self,
        node: *mut UntaggingNodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        if NodeBase::Is::<{ NodeBase::opcode_of_Phi }>(
            &raw const (*NodeBase::input(node as *mut NodeBase, 0).node()).base.base,
        ) && ValueNode::value_representation(NodeBase::input(node as *mut NodeBase, 0).node())
            != value_representation::kTagged
        {
            // This untagging conversion is outdated, since its input has been
            // untagged. Depending on the conversion, it might need to be replaced
            // by another untagged->untagged conversion, or it might need to be
            // removed altogether (or rather, replaced by an identity node).
            return Self::UpdateUntaggingOfPhi(
                this,
                NodeBase::Cast::<Phi>(&raw mut (*NodeBase::input(node as *mut NodeBase, 0).node()).base.base),
                NodeBase::Cast::<ValueNode>(node as *mut NodeBase),
                state,
            );
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_UpdateNodeInputs_T_ProcessingState_ptr_215_59f09<
        NodeT: Copy,
        const N: usize,
        T: Copy,
        const M: usize,
    >(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::maglev_UpdateNonUntaggingNodeInputs_T_ProcessingState_ptr_220_088dd::<NodeT, N, T, M>(this, node, state)
    }

    #[inline]
    pub unsafe fn maglev_UpdateNodeInputs_T_ProcessingState_ptr_215_9c865<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::maglev_UpdateNonUntaggingNodeInputs_T_ProcessingState_ptr_220_8936f::<NodeT>(this, node, state)
    }

    #[inline]
    pub unsafe fn maglev_UpdateNonUntaggingNodeInputs_T_ProcessingState_ptr_220_088dd<
        NodeT: Copy,
        const N: usize,
        T: Copy,
        const M: usize,
    >(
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
            if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(&raw const (*input).base.base) {
                // Bypassing the identity
                NodeBase::change_input(
                    node as *mut NodeBase,
                    i,
                    NodeBase::input(&raw mut (*input).base.base, 0).node(),
                );
            } else {
                let phi = NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*input).base.base);
                if !phi.is_null() {
                    // If the input is a Phi and it was used without any untagging, then
                    // we need to retag it (with some additional checks/changes for some
                    // nodes, cf the overload of UpdateNodePhiInput).
                    let result = Self::UpdateNodePhiInput_NodeBase_ptr(this, node as *mut NodeBase, phi, i, state);
                    if result != process_result::kContinue {
                        return result;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn maglev_UpdateNonUntaggingNodeInputs_T_ProcessingState_ptr_220_8936f<NodeT: Copy>(
        this: *mut Self,
        node: *mut NodeT,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // It would be bad to re-tag the input of an untagging node, so this
        // function should never be called on untagging nodes.
        let mut i: i32 = 0;
        while i < NodeBase::input_count(node as *const NodeBase) {
            let input = NodeBase::input(node as *mut NodeBase, i).node();
            if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(&raw const (*input).base.base) {
                // Bypassing the identity
                NodeBase::change_input(
                    node as *mut NodeBase,
                    i,
                    NodeBase::input(&raw mut (*input).base.base, 0).node(),
                );
            } else {
                let phi = NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*input).base.base);
                if !phi.is_null() {
                    // If the input is a Phi and it was used without any untagging, then
                    // we need to retag it (with some additional checks/changes for some
                    // nodes, cf the overload of UpdateNodePhiInput).
                    let result = Self::UpdateNodePhiInput_NodeBase_ptr(this, node as *mut NodeBase, phi, i, state);
                    if result != process_result::kContinue {
                        return result;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn Process_AssumeType(
        this: *mut Self,
        node: *mut AssumeType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateNodeInputs_AssumeType(this, node, state)
    }

    #[inline]
    pub unsafe fn Process_BranchIfToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateNodeInputs_BranchIfToBooleanTrue(this, node, state)
    }

    #[inline]
    pub unsafe fn Process_CheckNumber(
        this: *mut Self,
        node: *mut CheckNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateNodeInputs_CheckNumber(this, node, state)
    }

    #[inline]
    pub unsafe fn Process_CheckSmi(
        this: *mut Self,
        node: *mut CheckSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateNodeInputs_CheckSmi(this, node, state)
    }

    #[inline]
    pub unsafe fn Process_b012(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateNodeInputs_c6cb(this, node, state)
    }

    #[inline]
    pub unsafe fn Process_NumberToString(
        this: *mut Self,
        node: *mut NumberToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateNodeInputs_NumberToString(this, node, state)
    }

    #[inline]
    pub unsafe fn Process_ToBoolean(
        this: *mut Self,
        node: *mut ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateNodeInputs_ToBoolean(this, node, state)
    }

    #[inline]
    pub unsafe fn Process_ToBooleanLogicalNot(
        this: *mut Self,
        node: *mut ToBooleanLogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateNodeInputs_ToBooleanLogicalNot(this, node, state)
    }

    #[inline]
    pub unsafe fn GetDeoptFrameForEagerDeopt(this: *mut Self) -> *mut DeoptFrame { (*this).eager_deopt_frame_ }
}

pub type MaglevPhiRepresentationSelector_UntaggingKind = u8;
pub mod maglev_phi_representation_selector_untagging_kind {
    pub const kNone: u8 = 0;
    /// SmiConstants can trivially be turned into Int32Constant or
    /// Float64Constant.
    pub const kSmiConstant: u8 = 1;
    /// HeapNumberConstants can be turned into Float64Constant and sometimes
    /// Int32Constants as well.
    pub const kHeapNumberConstant: u8 = 2;
    /// The 'undefined' constant can be turned into the undefined NaN pattern
    /// when untagging to HoleyFloat64.
    pub const kUndefinedConstant: u8 = 3;
    /// Untagged inputs can be retrieved by taking the input of a conversion
    /// nodes.
    pub const kConversion: u8 = 4;
    /// Already untagged phis are by definition untagged.
    pub const kUntaggedPhi: u8 = 5;
    /// Nodes with static untaggable type (like kSmi or kNumber) can be untagged
    /// by inserting unchecked conversion nodes in the corresponding
    /// predecessors.
    pub const kKnownSmi: u8 = 6;
    pub const kKnownNumber: u8 = 7;
    /// A backedge that is equal to the Phi itself. Something like
    /// `n10 = Phi(n3, n10)`.
    pub const kSelfBackedge: u8 = 8;
    /// Note that the following cases can currently lead to deopt loops (but we
    /// accept that since in general they do improve performance).
    ///
    /// We allow speculative untagging of backedge phis in loops with a peeled
    /// iteration (if the forward edge (which is actually the peeled backedge) is
    /// itself untaggable: we take this as a strong signal that the backedge can
    /// be untagged without deopting).
    pub const kSpeculativePhiBackedge: u8 = 9;
    /// Speculatively untagging loop phi input (in predecessor) without any
    /// specific knowledge that this makes sense (except for the fact that the
    /// other inputs should look untaggable and the use hints should also look
    /// compatible with untagging).
    pub const kSpeculativeAny: u8 = 10;
    /// InitialValues in OSR graphs can be speculatively untagged, in which case
    /// the untagging goes into the prologue.
    pub const kSpeculativeOSRValue: u8 = 11;
}

pub type MaglevPhiRepresentationSelector_RetaggingKind = i32;
pub mod maglev_phi_representation_selector_retagging_kind {
    /// Input guaranteed to be in Smi range, so we'll use an Unsafe
    /// conversion.
    pub const kSmi: i32 = 0;
    pub const kHeapNumber: i32 = 1;
    pub const kAnyNumber: i32 = 2;
}

impl MaglevPhiRepresentationSelector {
    #[inline]
    pub unsafe fn UpdateNodeInputs_AssumeType(
        this: *mut Self,
        node: *mut AssumeType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateNonUntaggingNodeInputs_AssumeType(this, node, state)
    }

    #[inline]
    pub unsafe fn UpdateNodeInputs_BranchIfToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateNonUntaggingNodeInputs_BranchIfToBooleanTrue(this, node, state)
    }

    #[inline]
    pub unsafe fn UpdateNodeInputs_CheckNumber(
        this: *mut Self,
        node: *mut CheckNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateNonUntaggingNodeInputs_CheckNumber(this, node, state)
    }

    #[inline]
    pub unsafe fn UpdateNodeInputs_CheckSmi(
        this: *mut Self,
        node: *mut CheckSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateNonUntaggingNodeInputs_CheckSmi(this, node, state)
    }

    #[inline]
    pub unsafe fn UpdateNodeInputs_c6cb(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateNonUntaggingNodeInputs_6e42(this, node, state)
    }

    #[inline]
    pub unsafe fn UpdateNodeInputs_NumberToString(
        this: *mut Self,
        node: *mut NumberToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateNonUntaggingNodeInputs_NumberToString(this, node, state)
    }

    #[inline]
    pub unsafe fn UpdateNodeInputs_ToBoolean(
        this: *mut Self,
        node: *mut ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateNonUntaggingNodeInputs_ToBoolean(this, node, state)
    }

    #[inline]
    pub unsafe fn UpdateNodeInputs_ToBooleanLogicalNot(
        this: *mut Self,
        node: *mut ToBooleanLogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        Self::UpdateNonUntaggingNodeInputs_ToBooleanLogicalNot(this, node, state)
    }

    #[inline]
    pub unsafe fn UpdateNonUntaggingNodeInputs_AssumeType(
        this: *mut Self,
        node: *mut AssumeType,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // It would be bad to re-tag the input of an untagging node, so this
        // function should never be called on untagging nodes.
        let mut i: i32 = 0;
        while i < NodeBase::input_count(node as *const NodeBase) {
            let input = NodeBase::input(node as *mut NodeBase, i).node();
            if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(&raw const (*input).base.base) {
                // Bypassing the identity
                NodeBase::change_input(
                    node as *mut NodeBase,
                    i,
                    NodeBase::input(&raw mut (*input).base.base, 0).node(),
                );
            } else {
                let phi = NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*input).base.base);
                if !phi.is_null() {
                    // If the input is a Phi and it was used without any untagging, then
                    // we need to retag it (with some additional checks/changes for some
                    // nodes, cf the overload of UpdateNodePhiInput).
                    let result = Self::UpdateNodePhiInput_AssumeType_ptr(this, node, phi, i, state);
                    if result != process_result::kContinue {
                        return result;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn UpdateNonUntaggingNodeInputs_BranchIfToBooleanTrue(
        this: *mut Self,
        node: *mut BranchIfToBooleanTrue,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // It would be bad to re-tag the input of an untagging node, so this
        // function should never be called on untagging nodes.
        let mut i: i32 = 0;
        while i < FixedInputNodeTMixin_1_1cab::input_count::<{ maglev_kInputCount_faa03 }>(
            node as *const FixedInputNodeTMixin_1_1cab,
        ) as i32
        {
            let input = NodeBase::input(node as *mut NodeBase, i).node();
            if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(&raw const (*input).base.base) {
                // Bypassing the identity
                NodeBase::change_input(
                    node as *mut NodeBase,
                    i,
                    NodeBase::input(&raw mut (*input).base.base, 0).node(),
                );
            } else {
                let phi = NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*input).base.base);
                if !phi.is_null() {
                    // If the input is a Phi and it was used without any untagging, then
                    // we need to retag it (with some additional checks/changes for some
                    // nodes, cf the overload of UpdateNodePhiInput).
                    let result = Self::UpdateNodePhiInput_BranchIfToBooleanTrue_ptr(this, node, phi, i, state);
                    if result != process_result::kContinue {
                        return result;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn UpdateNonUntaggingNodeInputs_CheckNumber(
        this: *mut Self,
        node: *mut CheckNumber,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // It would be bad to re-tag the input of an untagging node, so this
        // function should never be called on untagging nodes.
        let mut i: i32 = 0;
        while i < FixedInputNodeTMixin_1_d008::input_count::<{ maglev_kInputCount_faa03 }>(
            node as *const FixedInputNodeTMixin_1_d008,
        ) as i32
        {
            let input = NodeBase::input(node as *mut NodeBase, i).node();
            if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(&raw const (*input).base.base) {
                // Bypassing the identity
                NodeBase::change_input(
                    node as *mut NodeBase,
                    i,
                    NodeBase::input(&raw mut (*input).base.base, 0).node(),
                );
            } else {
                let phi = NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*input).base.base);
                if !phi.is_null() {
                    // If the input is a Phi and it was used without any untagging, then
                    // we need to retag it (with some additional checks/changes for some
                    // nodes, cf the overload of UpdateNodePhiInput).
                    let result = Self::UpdateNodePhiInput_CheckNumber_ptr(this, node, phi, i, state);
                    if result != process_result::kContinue {
                        return result;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn UpdateNonUntaggingNodeInputs_CheckSmi(
        this: *mut Self,
        node: *mut CheckSmi,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // It would be bad to re-tag the input of an untagging node, so this
        // function should never be called on untagging nodes.
        let mut i: i32 = 0;
        while i < FixedInputNodeTMixin_1_3b04::input_count::<{ maglev_kInputCount_faa03 }>(
            node as *const FixedInputNodeTMixin_1_3b04,
        ) as i32
        {
            let input = NodeBase::input(node as *mut NodeBase, i).node();
            if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(&raw const (*input).base.base) {
                // Bypassing the identity
                NodeBase::change_input(
                    node as *mut NodeBase,
                    i,
                    NodeBase::input(&raw mut (*input).base.base, 0).node(),
                );
            } else {
                let phi = NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*input).base.base);
                if !phi.is_null() {
                    // If the input is a Phi and it was used without any untagging, then
                    // we need to retag it (with some additional checks/changes for some
                    // nodes, cf the overload of UpdateNodePhiInput).
                    let result = Self::UpdateNodePhiInput(this, node, phi, i, state);
                    if result != process_result::kContinue {
                        return result;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn UpdateNonUntaggingNodeInputs_6e42(
        this: *mut Self,
        node: *mut CheckedNumberOrOddballToUint8Clamped,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // It would be bad to re-tag the input of an untagging node, so this
        // function should never be called on untagging nodes.
        let mut i: i32 = 0;
        while i < FixedInputNodeTMixin_1_0696::input_count::<{ maglev_kInputCount_faa03 }>(
            node as *const FixedInputNodeTMixin_1_0696,
        ) as i32
        {
            let input = NodeBase::input(node as *mut NodeBase, i).node();
            if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(&raw const (*input).base.base) {
                // Bypassing the identity
                NodeBase::change_input(
                    node as *mut NodeBase,
                    i,
                    NodeBase::input(&raw mut (*input).base.base, 0).node(),
                );
            } else {
                let phi = NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*input).base.base);
                if !phi.is_null() {
                    // If the input is a Phi and it was used without any untagging, then
                    // we need to retag it (with some additional checks/changes for some
                    // nodes, cf the overload of UpdateNodePhiInput).
                    let result =
                        Self::UpdateNodePhiInput_CheckedNumberOrOddballToUint8Clamped_ptr(this, node, phi, i, state);
                    if result != process_result::kContinue {
                        return result;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn UpdateNonUntaggingNodeInputs_NumberToString(
        this: *mut Self,
        node: *mut NumberToString,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // It would be bad to re-tag the input of an untagging node, so this
        // function should never be called on untagging nodes.
        let mut i: i32 = 0;
        while i < FixedInputNodeTMixin_1_4626::input_count::<{ maglev_kInputCount_faa03 }>(
            node as *const FixedInputNodeTMixin_1_4626,
        ) as i32
        {
            let input = NodeBase::input(node as *mut NodeBase, i).node();
            if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(&raw const (*input).base.base) {
                // Bypassing the identity
                NodeBase::change_input(
                    node as *mut NodeBase,
                    i,
                    NodeBase::input(&raw mut (*input).base.base, 0).node(),
                );
            } else {
                let phi = NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*input).base.base);
                if !phi.is_null() {
                    // If the input is a Phi and it was used without any untagging, then
                    // we need to retag it (with some additional checks/changes for some
                    // nodes, cf the overload of UpdateNodePhiInput).
                    let result = Self::UpdateNodePhiInput_NumberToString_ptr(this, node, phi, i, state);
                    if result != process_result::kContinue {
                        return result;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn UpdateNonUntaggingNodeInputs_ToBoolean(
        this: *mut Self,
        node: *mut ToBoolean,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // It would be bad to re-tag the input of an untagging node, so this
        // function should never be called on untagging nodes.
        let mut i: i32 = 0;
        while i < FixedInputNodeTMixin_1_710d::input_count::<{ maglev_kInputCount_faa03 }>(
            node as *const FixedInputNodeTMixin_1_710d,
        ) as i32
        {
            let input = NodeBase::input(node as *mut NodeBase, i).node();
            if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(&raw const (*input).base.base) {
                // Bypassing the identity
                NodeBase::change_input(
                    node as *mut NodeBase,
                    i,
                    NodeBase::input(&raw mut (*input).base.base, 0).node(),
                );
            } else {
                let phi = NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*input).base.base);
                if !phi.is_null() {
                    // If the input is a Phi and it was used without any untagging, then
                    // we need to retag it (with some additional checks/changes for some
                    // nodes, cf the overload of UpdateNodePhiInput).
                    let result = Self::UpdateNodePhiInput_ToBoolean_ptr(this, node, phi, i, state);
                    if result != process_result::kContinue {
                        return result;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn UpdateNonUntaggingNodeInputs_ToBooleanLogicalNot(
        this: *mut Self,
        node: *mut ToBooleanLogicalNot,
        state: *const ProcessingState,
    ) -> ProcessResult {
        // It would be bad to re-tag the input of an untagging node, so this
        // function should never be called on untagging nodes.
        let mut i: i32 = 0;
        while i < FixedInputNodeTMixin_1_0b1a::input_count::<{ maglev_kInputCount_faa03 }>(
            node as *const FixedInputNodeTMixin_1_0b1a,
        ) as i32
        {
            let input = NodeBase::input(node as *mut NodeBase, i).node();
            if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(&raw const (*input).base.base) {
                // Bypassing the identity
                NodeBase::change_input(
                    node as *mut NodeBase,
                    i,
                    NodeBase::input(&raw mut (*input).base.base, 0).node(),
                );
            } else {
                let phi = NodeBase::TryCast::<Phi, { NodeBase::opcode_of_Phi }>(&raw mut (*input).base.base);
                if !phi.is_null() {
                    // If the input is a Phi and it was used without any untagging, then
                    // we need to retag it (with some additional checks/changes for some
                    // nodes, cf the overload of UpdateNodePhiInput).
                    let result = Self::UpdateNodePhiInput_ToBooleanLogicalNot_ptr(this, node, phi, i, state);
                    if result != process_result::kContinue {
                        return result;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        process_result::kContinue
    }

    #[inline]
    pub unsafe fn AddNewNodeNoInputConversionAtBlockEnd_ChangeFloat64ToHoleyFloat64(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut ChangeFloat64ToHoleyFloat64 {
        Self::AddNewNodeNoInputConversion_ChangeFloat64ToHoleyFloat64(this, block, BasicBlockPosition::End(), inputs)
    }

    #[inline]
    pub unsafe fn AddNewNodeNoInputConversionAtBlockEnd_ChangeInt32ToFloat64(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut ChangeInt32ToFloat64 {
        Self::AddNewNodeNoInputConversion_ChangeInt32ToFloat64(this, block, BasicBlockPosition::End(), inputs)
    }

    #[inline]
    pub unsafe fn AddNewNodeNoInputConversionAtBlockEnd_ChangeInt32ToHoleyFloat64(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut ChangeInt32ToHoleyFloat64 {
        Self::AddNewNodeNoInputConversion_ChangeInt32ToHoleyFloat64(this, block, BasicBlockPosition::End(), inputs)
    }

    #[inline]
    pub unsafe fn AddNewNodeNoInputConversionAtBlockEnd_ChangeUint32ToFloat64(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut ChangeUint32ToFloat64 {
        Self::AddNewNodeNoInputConversion_ChangeUint32ToFloat64(this, block, BasicBlockPosition::End(), inputs)
    }

    #[inline]
    pub unsafe fn AddNewNodeNoInputConversionAtBlockEnd_ChangeUint32ToHoleyFloat64(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut ChangeUint32ToHoleyFloat64 {
        Self::AddNewNodeNoInputConversion_ChangeUint32ToHoleyFloat64(this, block, BasicBlockPosition::End(), inputs)
    }

    #[inline]
    pub unsafe fn AddNewNodeNoInputConversionAtBlockEnd_CheckedFloat64ToInt32(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut CheckedFloat64ToInt32 {
        Self::AddNewNodeNoInputConversion_CheckedFloat64ToInt32(this, block, BasicBlockPosition::End(), inputs)
    }

    #[inline]
    pub unsafe fn AddNewNodeNoInputConversionAtBlockEnd_cfd5(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut NodeType,
    ) -> *mut CheckedNumberOrOddballToHoleyFloat64 {
        Self::AddNewNodeNoInputConversion_7e13(this, block, BasicBlockPosition::End(), inputs, args)
    }

    #[inline]
    pub unsafe fn AddNewNodeNoInputConversionAtBlockEnd_CheckedNumberToFloat64(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut CheckedNumberToFloat64 {
        Self::AddNewNodeNoInputConversion_CheckedNumberToFloat64(this, block, BasicBlockPosition::End(), inputs)
    }

    #[inline]
    pub unsafe fn AddNewNodeNoInputConversionAtBlockEnd_CheckedNumberToInt32(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut CheckedNumberToInt32 {
        Self::AddNewNodeNoInputConversion_CheckedNumberToInt32(this, block, BasicBlockPosition::End(), inputs)
    }

    #[inline]
    pub unsafe fn AddNewNodeNoInputConversionAtBlockEnd_CheckedSmiUntag(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut CheckedSmiUntag {
        Self::AddNewNodeNoInputConversion_CheckedSmiUntag(this, block, BasicBlockPosition::End(), inputs)
    }

    #[inline]
    pub unsafe fn AddNewNodeNoInputConversionAtBlockEnd_1d6e(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut NodeType,
    ) -> *mut TruncateCheckedNumberOrOddballToInt32 {
        Self::AddNewNodeNoInputConversion_683e(this, block, BasicBlockPosition::End(), inputs, args)
    }

    #[inline]
    pub unsafe fn AddNewNodeNoInputConversionAtBlockEnd_TruncateFloat64ToInt32(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut TruncateFloat64ToInt32 {
        Self::AddNewNodeNoInputConversion_TruncateFloat64ToInt32(this, block, BasicBlockPosition::End(), inputs)
    }

    #[inline]
    pub unsafe fn AddNewNodeNoInputConversionAtBlockEnd_TruncateHoleyFloat64ToInt32(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut TruncateHoleyFloat64ToInt32 {
        Self::AddNewNodeNoInputConversion_TruncateHoleyFloat64ToInt32(this, block, BasicBlockPosition::End(), inputs)
    }

    #[inline]
    pub unsafe fn AddNewNodeNoInputConversionAtBlockEnd_TruncateUint32ToInt32(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut TruncateUint32ToInt32 {
        Self::AddNewNodeNoInputConversion_TruncateUint32ToInt32(this, block, BasicBlockPosition::End(), inputs)
    }

    #[inline]
    pub unsafe fn AddNewNodeNoInputConversionAtBlockEnd_585f(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
        args: *mut NodeType,
    ) -> *mut TruncateUnsafeNumberOrOddballToInt32 {
        Self::AddNewNodeNoInputConversion_caaf(this, block, BasicBlockPosition::End(), inputs, args)
    }

    #[inline]
    pub unsafe fn AddNewNodeNoInputConversionAtBlockEnd_UnsafeNumberToFloat64(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut UnsafeNumberToFloat64 {
        Self::AddNewNodeNoInputConversion_UnsafeNumberToFloat64(this, block, BasicBlockPosition::End(), inputs)
    }

    #[inline]
    pub unsafe fn AddNewNodeNoInputConversionAtBlockEnd_UnsafeSmiUntag(
        this: *mut Self,
        block: *mut BasicBlock,
        inputs: initializer_list<*mut ValueNode>,
    ) -> *mut UnsafeSmiUntag {
        Self::AddNewNodeNoInputConversion_UnsafeSmiUntag(this, block, BasicBlockPosition::End(), inputs)
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { Graph::zone((*this).graph_) }

    #[inline]
    pub unsafe fn HasKey(this: *const Self, phi: *mut Phi) -> bool {
        raw_hash_set_9085::container_internal_contains_T_const_3528_22b05(
            &raw const (*this).phi_keys_.base.base.base,
            &raw const phi,
        )
    }

    #[inline]
    pub unsafe fn GetKey(this: *const Self, phi: *mut Phi) -> SnapshotTableKey_ValueNode_ptr_NoKeyData {
        *raw_hash_map_408a::at_Phi_ptr_7722(&raw const (*this).phi_keys_.base.base, &raw const phi)
    }

    #[inline]
    pub unsafe fn SetKey(this: *mut Self, mut phi: *mut Phi, key: SnapshotTableKey_ValueNode_ptr_NoKeyData) {
        *raw_hash_map_408a::op_index_Phi_ptr_ref_d1db(&raw mut (*this).phi_keys_.base.base, &raw mut phi) = key;
    }
}
