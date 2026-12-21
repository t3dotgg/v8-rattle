// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-truncation.cc, src/maglev/maglev-truncation.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalOpProperties, eq};
use crate::lib::ostream::{ostream, shl, shl_2, shl_3, shl_4};
use crate::lib::ranges::eq_iterator;
use crate::src::base::logging::{check_not_null, unreachable};
use crate::src::base::small_vector::SmallVector;
use crate::src::common::globals::{MAX_SAFE_INTEGER_UINT64, MAX_UINT32, MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK};
use crate::src::common::operation::Operation;
use crate::src::common::scoped_modification::ScopedModification;
use crate::src::copies::base::small_vector::INLINE_SIZE_16;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::PrintNodeBrief;
use crate::src::maglev::maglev_graph_processor::{BlockProcessResult, ProcessResult, ProcessingState};
use crate::src::maglev::maglev_ir::{
    AllocateElementsArray, ChangeInt32ToFloat64, CheckCacheIndicesNotCleared, ControlNode, Dead, DeoptFrame,
    Float64Add, Float64BinaryNode, Float64Constant, Float64Divide, Float64Ieee754Binary, Float64Multiply,
    Float64SpeculateSafeAdd, Float64Subtract, HasProperties, Identity, Int32Add, Int32AddWithOverflow, Int32BinaryNode,
    Int32BitwiseAnd, Int32BitwiseOr, Int32BitwiseXor, Int32Divide, Int32Multiply, Int32MultiplyWithOverflow,
    Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical, Int32Subtract, Int32SubtractWithOverflow,
    MaybeGrowFastElements, Node, NodeBase, NodeTMixin, Opcode, Phi, ReduceInterruptBudgetForLoop, ReturnedValue,
    TruncateCheckedNumberAsSafeIntToInt32, TruncateFloat64AsSafeIntToInt32, TruncateFloat64ToInt32,
    TruncateHoleyFloat64ToInt32, TruncateUnsafeNumberAsSafeIntToInt32, UnsafeFloat64ToInt32, UnsafeHoleyFloat64ToInt32,
    UpdateJSArrayLength, ValueNode, ValueRepresentation, int32_identity_with_opcode, is_commutative_node,
    is_int32_bitwise_binary_operation_node, opcode_to_string,
};
use crate::src::maglev::maglev_range::Range;
use crate::src::maglev::maglev_reducer::{BasicBlockPosition, MaglevReducerTruncationProcessor};
use crate::src::numbers::conversions::double_to_int32;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone_containers::ZoneAbslFlatHashMapIsize;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::RawHashSetIsize;
use rt::{Place as _, Ptr, Text as _};

/// Truncating an operation to Int32 replaces a rounded Number result by an
/// exact wrapping one, so it is only value equivalent while every intermediate
/// it is computed from stays exactly representable as a double. One past
/// Number.MAX_SAFE_INTEGER: 2^53 is still exactly representable.
pub const MAX_EXACTLY_REPRESENTABLE_VALUE: isize = MAX_SAFE_INTEGER_UINT64 as isize + 1;

pub const MAX_SATURATED_VALUE: isize = MAX_EXACTLY_REPRESENTABLE_VALUE + 1;

#[inline]
pub unsafe fn refined_input_range(mut node: Ptr<ValueNode>) -> Range {
    node = node.unwrap_identities_mut();
    let mut refined = Range::all();
    match node.opcode() {
        Opcode::Int32BitwiseAnd => {
            for i in 0..2i32 {
                let mask = node.try_get_int32_constant_input(i);
                if mask.to_bool() && *mask.deref_mut() >= 0 {
                    refined = Range::with_max(0, *mask.deref_mut() as isize);
                    break;
                }
            }
        }
        Opcode::Int32ShiftRight => {
            let shift = node.try_get_int32_constant_input(1);
            if shift.to_bool() {
                let s = *shift.deref_mut() & 0x1f;
                refined = Range::with_max((-2147483647i32 - 1) as isize >> s, 2147483647 >> s);
            }
        }
        Opcode::Int32ShiftRightLogical => {
            let shift = node.try_get_int32_constant_input(1);
            if shift.to_bool() {
                let s = *shift.deref_mut() & 0x1f;
                refined = Range::with_max(0, 4294967295 >> s);
            }
        }
        _ => {}
    }
    Range::intersect(refined, node.get_static_range())
}

#[inline]
pub unsafe fn get_max_exact_value_of_range(range: Range) -> isize {
    if range.is_empty() {
        return MAX_SATURATED_VALUE;
    }
    let min = range.min();
    let max = range.max();
    if !min.has_value() || !max.has_value() {
        return MAX_SATURATED_VALUE;
    }
    if *min.deref_mut() < -MAX_EXACTLY_REPRESENTABLE_VALUE || *max.deref_mut() > MAX_EXACTLY_REPRESENTABLE_VALUE {
        return MAX_SATURATED_VALUE;
    }
    (*min.deref_mut()).wrapping_neg().max(*max.deref_mut())
}

#[inline]
pub unsafe fn is_additive_operation(opcode: Opcode) -> bool {
    match opcode {
        Opcode::Float64Add
        | Opcode::Float64Subtract
        | Opcode::Float64SpeculateSafeAdd
        | Opcode::Int32Add
        | Opcode::Int32Subtract
        | Opcode::Int32AddWithOverflow
        | Opcode::Int32SubtractWithOverflow => true,
        _ => false,
    }
}

/// This pass propagates updates for the `CanTruncateToInt32` flag.
/// At the end of the pass, if a node has `CanTruncateToInt32` then all its uses
/// can handle the node's output being truncated to an int32. IMPORTANT: This is
/// a necessary, but not sufficient, condition. The actual truncation will only
/// occur if all of the node's inputs can be truncated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropagateTruncationProcessor {
    /// Memoised get_max_exact_value of every node it has been asked about.
    pub max_exact_value: ZoneAbslFlatHashMapIsize,
}

impl PropagateTruncationProcessor {
    #[inline]
    pub unsafe fn destroy(&self) { self.max_exact_value.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, graph: Ptr<Graph>) { self.max_exact_value.construct(graph.zone(), 0); }

    #[inline]
    pub unsafe fn pre_process_graph(&self, graph: Ptr<Graph>) {
        // Escape analysis makes Float64 Phis for the double fields of the objects
        // that it removes. They aren't truncated, so neither are their inputs. This
        // comes first since the input from a backedge is visited before its Phi.
        let range = graph.blocks();
        for block in rt::values(range.begin_mut(), range.end_mut()) {
            if !block.has_phi() {
                continue;
            }
            let range_2 = block.phis();
            let begin = range_2.begin_mut();
            let end = range_2.end_mut();
            while !begin.eq(end) {
                'next: {
                    let phi = *begin.deref();
                    if phi.cast::<ValueNode>().is_tagged() {
                        break 'next;
                    }
                    let range_3 = phi.inputs_mut();
                    let begin_2 = range_3.begin();
                    let end_2 = range_3.end();
                    while !eq_iterator(begin_2, end_2) {
                        let input = begin_2.deref();
                        self.unset_can_truncate_to_int32_for_deopt_frame_input(input.node());
                        begin_2.inc();
                    }
                }
                begin.inc();
            }
        }
    }

    #[inline]
    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_allocate_elements_array(&self, node: Ptr<AllocateElementsArray>) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        node.eager_deopt_info_mut().for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, AllocateElementsArray>, AllocateElementsArray>>()
                .opcode::<{ NodeBase::OPCODE_OF_ALLOCATE_ELEMENTS_ARRAY as u16 }>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        self.unset_can_truncate_to_int32_inputs_2(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_5<NodeT: Copy, T: Copy, const N: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        if is_int32_bitwise_binary_operation_node(node.cast::<NodeTMixin<T, NodeT>>().opcode::<N>()) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_2<NodeT: Copy, const N: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().opcode::<N>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_16<NodeT: Copy, const N: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        node.cast::<NodeBase>().eager_deopt_info_mut().for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        node.cast::<NodeBase>().lazy_deopt_info_mut().for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().opcode::<N>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_3<NodeT: Copy, const N: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().opcode::<N>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        self.unset_can_truncate_to_int32_inputs_2(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_9<NodeT: Copy, const N: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().opcode::<N>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        self.unset_can_truncate_to_int32_inputs_3(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_17<NodeT: Copy, const N: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        node.cast::<NodeBase>().eager_deopt_info_mut().for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        node.cast::<NodeBase>().lazy_deopt_info_mut().for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().opcode::<N>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_8<NodeT: Copy, const N: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        node.cast::<NodeBase>().lazy_deopt_info_mut().for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().opcode::<N>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy, const N: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        node.cast::<NodeBase>().lazy_deopt_info_mut().for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().opcode::<N>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_4<NodeT: Copy, const N: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        node.cast::<NodeBase>().eager_deopt_info_mut().for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().opcode::<N>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        self.unset_can_truncate_to_int32_inputs_2(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_7<NodeT: Copy, const N: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        node.cast::<NodeBase>().eager_deopt_info_mut().for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().opcode::<N>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_12<NodeT: Copy, const N: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        node.cast::<NodeBase>().eager_deopt_info_mut().for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().opcode::<N>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_11<NodeT: Copy, const N: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().opcode::<N>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        if node.cast::<ValueNode>().can_truncate_to_int32() {
            if self.get_max_exact_value(node.cast()) > MAX_EXACTLY_REPRESENTABLE_VALUE {
                node.cast::<ValueNode>().set_can_truncate_to_int32(false);
                self.unset_can_truncate_to_int32_inputs(node);
                return ProcessResult::Continue;
            }
            // Otherwise don't unset truncation...
            return ProcessResult::Continue;
        }
        self.unset_can_truncate_to_int32_inputs(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_6<NodeT: Copy, const N: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().opcode::<N>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        self.unset_can_truncate_to_int32_inputs(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_18<NodeT: Copy, const N: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().opcode::<N>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        self.unset_can_truncate_to_int32_inputs_2(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_13<NodeT: Copy, const N: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        node.cast::<NodeBase>().eager_deopt_info_mut().for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().opcode::<N>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        if node.cast::<ValueNode>().can_truncate_to_int32() {
            if self.get_max_exact_value(node.cast()) > MAX_EXACTLY_REPRESENTABLE_VALUE {
                node.cast::<ValueNode>().set_can_truncate_to_int32(false);
                self.unset_can_truncate_to_int32_inputs(node);
                return ProcessResult::Continue;
            }
            // Otherwise don't unset truncation...
            return ProcessResult::Continue;
        }
        self.unset_can_truncate_to_int32_inputs(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_19<NodeT: Copy, const N: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        node.cast::<NodeBase>().lazy_deopt_info_mut().for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().opcode::<N>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        self.unset_can_truncate_to_int32_inputs_2(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_14<NodeT: Copy, const N: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        node.cast::<NodeBase>().eager_deopt_info_mut().for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().opcode::<N>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        self.unset_can_truncate_to_int32_inputs(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_10<NodeT: Copy, const N: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().opcode::<N>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        self.unset_can_truncate_to_int32_inputs_4(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_15<NodeT: Copy, const N: u16>(&self, node: Ptr<NodeT>) -> ProcessResult {
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().opcode::<N>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        self.unset_can_truncate_to_int32_inputs_3(node);
        ProcessResult::Continue
    }

    /// Non-value nodes.
    #[inline]
    pub unsafe fn process_20<NodeT: Copy>(&self, node: Ptr<NodeT>) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_26<NodeT: Copy>(&self, node: Ptr<NodeT>) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        self.unset_can_truncate_to_int32_inputs(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_22<NodeT: Copy>(&self, node: Ptr<NodeT>) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        self.unset_can_truncate_to_int32_inputs_2(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_21<NodeT: Copy>(&self, node: Ptr<NodeT>) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        node.cast::<NodeBase>().eager_deopt_info_mut().for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_24<NodeT: Copy>(&self, node: Ptr<NodeT>) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        node.cast::<NodeBase>().eager_deopt_info_mut().for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        self.unset_can_truncate_to_int32_inputs_2(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_28<NodeT: Copy>(&self, node: Ptr<NodeT>) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        node.cast::<NodeBase>().eager_deopt_info_mut().for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        self.unset_can_truncate_to_int32_inputs(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_23<NodeT: Copy>(&self, node: Ptr<NodeT>) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        node.cast::<NodeBase>().lazy_deopt_info_mut().for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_29<NodeT: Copy>(&self, node: Ptr<NodeT>) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        self.unset_can_truncate_to_int32_inputs_5(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_27<NodeT: Copy>(&self, node: Ptr<NodeT>) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        self.unset_can_truncate_to_int32_inputs_4(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_25<NodeT: Copy>(&self, node: Ptr<NodeT>) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        self.unset_can_truncate_to_int32_inputs_3(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_for_fixed_input_nodes<NodeT: Copy, const I: i32>(
        &self,
        node: Ptr<NodeT>,
    ) {
        node.cast::<NodeBase>().input_mut(I).node().set_can_truncate_to_int32(false);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_for_fixed_input_nodes_2<NodeT: Copy, const I: i32, const N: i32>(
        &self,
        node: Ptr<NodeT>,
    ) {
        node.cast::<NodeBase>().input_mut(I).node().set_can_truncate_to_int32(false);
        self.unset_can_truncate_to_int32_for_fixed_input_nodes::<_, N>(node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_for_fixed_input_nodes_3<NodeT: Copy, const N: i32>(
        &self,
        node: Ptr<NodeT>,
    ) {
        self.unset_can_truncate_to_int32_for_fixed_input_nodes::<_, N>(node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_for_fixed_input_nodes_4<NodeT: Copy, const N: i32, const M: i32>(
        &self,
        node: Ptr<NodeT>,
    ) {
        self.unset_can_truncate_to_int32_for_fixed_input_nodes_2::<_, N, M>(node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_for_fixed_input_nodes_0<NodeT: Copy>(&self, node: Ptr<NodeT>) {
        self.unset_can_truncate_to_int32_for_fixed_input_nodes_1(node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_for_fixed_input_nodes_1<NodeT: Copy>(&self, node: Ptr<NodeT>) {
        node.cast::<NodeBase>().input_mut(1).node().set_can_truncate_to_int32(false);
        self.unset_can_truncate_to_int32_for_fixed_input_nodes_2::<_, 2, 3>(node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_inputs_2<NodeT: Copy>(&self, node: Ptr<NodeT>) {
        self.unset_can_truncate_to_int32_for_fixed_input_nodes::<_, 0>(node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_inputs<NodeT: Copy>(&self, node: Ptr<NodeT>) {
        self.unset_can_truncate_to_int32_for_fixed_input_nodes_2::<_, 0, 1>(node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_inputs_3<NodeT: Copy>(&self, node: Ptr<NodeT>) {
        self.unset_can_truncate_to_int32_for_fixed_input_nodes_3::<_, 1>(node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_inputs_4<NodeT: Copy>(&self, node: Ptr<NodeT>) {
        self.unset_can_truncate_to_int32_for_fixed_input_nodes_4::<_, 1, 2>(node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_inputs_5<NodeT: Copy>(&self, node: Ptr<NodeT>) {
        self.unset_can_truncate_to_int32_for_fixed_input_nodes_0(node);
    }

    #[inline]
    pub unsafe fn process_float64_ieee754_binary(&self, node: Ptr<Float64Ieee754Binary>) -> ProcessResult {
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, Float64Ieee754Binary>, Float64Ieee754Binary>>()
                .opcode::<{ NodeBase::OPCODE_OF_FLOAT64_IEEE754_BINARY as u16 }>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        self.unset_can_truncate_to_int32_inputs(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_maybe_grow_fast_elements(&self, node: Ptr<MaybeGrowFastElements>) -> ProcessResult {
        // Note that we don't know yet if the framestates of CheckpointedJumps
        // will eventually be used or not. We have to assume that it might
        // eventually be used, in which case it must prevent truncations of its
        // inputs (which is why we check `has_eager_deopt_info` rather than
        // `can_eager_deopt` in the condition above).
        node.eager_deopt_info_mut().for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        if is_int32_bitwise_binary_operation_node(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, MaybeGrowFastElements>, MaybeGrowFastElements>>()
                .opcode::<{ NodeBase::OPCODE_OF_MAYBE_GROW_FAST_ELEMENTS as u16 }>(),
        ) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        self.unset_can_truncate_to_int32_inputs_maybe_grow_fast_elements(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_update_js_array_length(&self, node: Ptr<UpdateJSArrayLength>) -> ProcessResult {
        if is_int32_bitwise_binary_operation_node(NodeTMixin::<
            NodeTMixin<ValueNode, UpdateJSArrayLength>,
            UpdateJSArrayLength,
        >::opcode::<{ NodeBase::OPCODE_OF_UPDATE_JS_ARRAY_LENGTH as u16 }>(
            &*node
        )) {
            return ProcessResult::Continue;
        }
        // An addition composes linearly with its operands, so a truncatable result
        // makes them truncatable too, as long as the value it stands for stays
        // exactly representable. This covers the Int32 forms as well, including the
        // WithOverflow variants, since TruncationProcessor overwrites truncatable
        // ones with the plain operation.
        // TODO(marja): We can add a limited version of that, to support cases where
        // one of the operands is a constant and thus we can be sure the result
        // stays in the safe range.

        self.unset_can_truncate_to_int32_inputs_update_js_array_length(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_change_int32_to_float64(&self, node: Ptr<ChangeInt32ToFloat64>) -> ProcessResult {
        if !ValueNode::can_truncate_to_int32(&*node) {
            self.unset_can_truncate_to_int32_inputs_2(node);
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_check_cache_indices_not_cleared(
        &self,
        node: Ptr<CheckCacheIndicesNotCleared>,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        NodeBase::eager_deopt_info_mut(&*node).for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        self.unset_can_truncate_to_int32_inputs_3(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_reduce_interrupt_budget_for_loop(
        &self,
        node: Ptr<ReduceInterruptBudgetForLoop>,
    ) -> ProcessResult {
        // Non value nodes does not need to be truncated, but we should
        // propagate that we do not want to truncate its inputs.
        NodeBase::eager_deopt_info_mut(&*node).for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        NodeBase::lazy_deopt_info_mut(&*node).for_each_input::<ValueNode>(move |node: Ptr<ValueNode>| {
            self.unset_can_truncate_to_int32_for_deopt_frame_input(node);
        });
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_identity(&self, node: Ptr<Identity>) -> ProcessResult {
        self.process_single_input_special_node(node.base.base.base.base.p())
    }

    #[inline]
    pub unsafe fn process_returned_value(&self, node: Ptr<ReturnedValue>) -> ProcessResult {
        self.process_single_input_special_node(node.base.base.p())
    }

    #[inline]
    pub unsafe fn process_dead(&self, node: Ptr<Dead>) -> ProcessResult { ProcessResult::Continue }

    // TODO(victorgomes): We can only truncate CheckedHoleyFloat64ToInt32
    // inputs if we statically know they are in Int32 range.

    #[inline]
    pub unsafe fn process_truncate_float64_to_int32(&self, node: Ptr<TruncateFloat64ToInt32>) -> ProcessResult {
        // We can always truncate the input of this node.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_holey_float64_to_int32(
        &self,
        node: Ptr<TruncateHoleyFloat64ToInt32>,
    ) -> ProcessResult {
        // We can always truncate the input of this node.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_float64_to_int32(&self, node: Ptr<UnsafeFloat64ToInt32>) -> ProcessResult {
        // We can always truncate the input of this node.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_unsafe_holey_float64_to_int32(&self, node: Ptr<UnsafeHoleyFloat64ToInt32>) -> ProcessResult {
        // We can always truncate the input of this node.
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn unwrap_for_truncation(mut node: Ptr<ValueNode>) -> Ptr<ValueNode> {
        node = node.unwrap_identities_mut();
        if node.is::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }>() {
            return node.input_node_mut(0).unwrap_identities_mut();
        }
        node
    }

    #[inline]
    pub unsafe fn is_truncatable_additive_operation(node: Ptr<ValueNode>) -> bool {
        node.can_truncate_to_int32() && is_additive_operation(node.opcode())
    }

    /// Largest absolute value an input can hold, as an operand of `user_opcode`.
    #[inline]
    pub unsafe fn get_max_exact_input_value(user_opcode: Opcode, mut node: Ptr<ValueNode>) -> isize {
        node = Self::unwrap_for_truncation(node);
        let constant = node.try_cast_mut::<Float64Constant, { NodeBase::OPCODE_OF_FLOAT64_CONSTANT as u16 }>();
        if !constant.is_null() {
            return get_max_exact_value_of_range(ValueNode::get_static_range(&*constant));
        }
        // A multiply this pass truncates keeps only the low 32 bits of a product
        // that its own safe integer check bounds by 2^53, so charge the product.
        if (matches!(node.opcode(), Opcode::Int32MultiplyWithOverflow)
            || matches!(node.opcode(), Opcode::Float64Multiply))
            && node.can_truncate_to_int32()
        {
            return get_max_exact_value_of_range(Range::mul(
                refined_input_range(node.input_node_mut(0)),
                refined_input_range(node.input_node_mut(1)),
            ));
        }
        if node.is_int32() || node.is_uint32() {
            return MAX_UINT32 as isize;
        }
        // An operand the pass leaves untruncated has nothing truncated below it
        // either, since refusing a node also refuses everything it is computed
        // from, so its static range still describes the value it holds.
        let mut max_abs_value = get_max_exact_value_of_range(node.get_static_range());
        if matches!(user_opcode, Opcode::Float64SpeculateSafeAdd) {
            // Speculative truncation reaches a Float64 operand through a conversion
            // that range checks it against the additive safe integer feedback range,
            // so that check bounds it too.
            max_abs_value = max_abs_value.min(-MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK);
        }
        max_abs_value
    }

    /// Largest absolute value this node can reach before truncation wraps it.
    /// Addition composes linearly, so looking through every truncatable
    /// addition down to the operands they are built from, and summing those,
    /// bounds the whole subgraph and with it every intermediate the pass never
    /// checks.
    #[inline]
    pub unsafe fn get_max_exact_value(&self, root: Ptr<ValueNode>) -> isize {
        // Anything above the largest exactly representable value is
        // indistinguishable for our purposes, so saturate there rather than risk
        // overflowing the sum.
        let add_saturated = |a: isize, b: isize| -> isize {
            if a > MAX_EXACTLY_REPRESENTABLE_VALUE.wrapping_sub(b) {
                return MAX_SATURATED_VALUE;
            }
            a.wrapping_add(b)
        };
        // The additions walked here are acyclic: a value cycle passes through a
        // Phi, and a Phi is not an additive operation, so it ends the walk as an
        // operand.
        rt::object!(
            SmallVector<Ptr<ValueNode>, 16>,
            stack = <SmallVector<Ptr<ValueNode>, 16>>::construct_with_init::<{ INLINE_SIZE_16 }>(
                initializer_list::of(&[root]),
                rt::zeroed!(allocator<Ptr<ValueNode>>)
            )
        );
        while !stack.empty() {
            let mut node = *stack.back_mut();
            if RawHashSetIsize::contains::<Ptr<ValueNode>, map_slot_type<Ptr<ValueNode>, isize>>(
                &self.max_exact_value,
                node.p(),
            ) {
                stack.pop_back(1);
                continue;
            }
            // Resolve first: queue up every operand still missing a bound, and come
            // back to this node once they all have one.
            let mut has_pending_input = false;
            let mut i: i32 = 0;
            while i < node.input_count() {
                let input = Self::unwrap_for_truncation(node.input_node_mut(i));
                if Self::is_truncatable_additive_operation(input)
                    && !RawHashSetIsize::contains::<Ptr<ValueNode>, map_slot_type<Ptr<ValueNode>, isize>>(
                        &self.max_exact_value,
                        input.p(),
                    )
                {
                    stack.push_back(input);
                    has_pending_input = true;
                }
                i += 1;
            }
            if has_pending_input {
                continue;
            }
            // Every operand is bounded now, so this node's bound is their sum.
            let mut max_abs_value: isize = 0;
            let mut i: i32 = 0;
            while i < node.input_count() {
                let input = Self::unwrap_for_truncation(node.input_node_mut(i));
                max_abs_value = add_saturated(
                    max_abs_value,
                    if Self::is_truncatable_additive_operation(input) {
                        *raw_hash_map::<RawHashSetIsize>::at_mut::<Ptr<ValueNode>>(&self.max_exact_value, input.p())
                    } else {
                        Self::get_max_exact_input_value(node.opcode(), input)
                    },
                );
                i += 1;
            }
            stack.pop_back(1);
            RawHashSetIsize::emplace::<Ptr<isize>, ()>(&self.max_exact_value, node.p(), max_abs_value.p());
        }
        *raw_hash_map::<RawHashSetIsize>::at_mut::<Ptr<ValueNode>>(&self.max_exact_value, root.p())
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_for_fixed_input_nodes_maybe_grow_fast_elements(
        &self,
        node: Ptr<MaybeGrowFastElements>,
    ) {
        self.unset_can_truncate_to_int32_for_fixed_input_nodes_4::<_, 2, 3>(node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_for_fixed_input_nodes_update_js_array_length(
        &self,
        node: Ptr<UpdateJSArrayLength>,
    ) {
        NodeBase::input_mut(&*node, 0).node().set_can_truncate_to_int32(false);
        self.unset_can_truncate_to_int32_for_fixed_input_nodes_3::<_, 2>(node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_inputs_maybe_grow_fast_elements(&self, node: Ptr<MaybeGrowFastElements>) {
        self.unset_can_truncate_to_int32_for_fixed_input_nodes_maybe_grow_fast_elements(node);
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_inputs_update_js_array_length(&self, node: Ptr<UpdateJSArrayLength>) {
        self.unset_can_truncate_to_int32_for_fixed_input_nodes_update_js_array_length(node);
    }

    #[inline]
    pub unsafe fn process_single_input_special_node(&self, node: Ptr<ValueNode>) -> ProcessResult {
        if !node.can_truncate_to_int32() {
            let input_node = node.input_node_mut(0);
            if !matches!(input_node.value_representation(), ValueRepresentation::Tagged) {
                input_node.set_can_truncate_to_int32(false);
            }
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn unset_can_truncate_to_int32_for_deopt_frame_input(&self, node: Ptr<ValueNode>) {
        // TODO(victorgomes): Technically if node is in the int32 range, this use
        // would still allow truncation.
        if !node.is_tagged() {
            node.set_can_truncate_to_int32(false);
        }
    }
}

/// This pass performs the truncation optimization by replacing floating-point
/// operations with their more efficient integer-based equivalents.
///
/// A node is truncated if, and only if, both of these conditions are met:
///  1. It is marked with the `CanTruncateToInt32` flag.
///  2. All of its inputs have already been converted/truncated to int32.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TruncationProcessor {
    pub reducer: MaglevReducerTruncationProcessor,
    pub current_node_index: i32,
    pub current_node: Ptr<NodeBase>,
}

impl TruncationProcessor {
    #[inline]
    pub unsafe fn destroy(&self) { self.reducer.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, graph: Ptr<Graph>) {
        self.reducer.construct(self.p(), graph, Ptr::null());
        self.m().current_node_index = 0;
    }

    #[inline]
    pub unsafe fn process<NodeT: Copy, T: Copy>(&self, node: Ptr<NodeT>, state: Ptr<ProcessingState>) -> ProcessResult
    where
        Self: PreProcessNode<T> + PostProcessNode<T>,
    {
        <Self as PreProcessNode<T>>::pre_process_node(self, node.cast(), state);
        <Self as PostProcessNode<T>>::post_process_node(self, node.cast());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_binary_op<NodeT: Copy, InputNodeT: Copy, const N: u16, const M: u8>(
        &self,
        node: Ptr<InputNodeT>,
    ) where
        Int32BinaryNode<NodeT, M>: HasProperties,
    {
        if !node.cast::<ValueNode>().can_truncate_to_int32() {
            return;
        }
        let on = self.non_int32_input_count(node.cast());
        match on {
            0 => {
                // All inputs are Int32, truncate node.
                self.ensure_truncated_int32_inputs(node.cast());
                if V8_FLAGS.trace_maglev_truncation.to_value() && self.is_tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    shl_4(
                        shl::<_, 5>(
                            shl_3::<_, Ptr<PrintNodeBrief>>(
                                shl::<_, 12>(
                                    shl::<_, 21>(t, Ptr::new(rt::literal(b"[maglev-truncation] \0"))),
                                    Ptr::new(rt::literal(b"truncating \0")),
                                ),
                                Ptr::to(&mut PrintNodeBrief::new(node.cast())),
                            ),
                            Ptr::new(rt::literal(b" to \0")),
                        ),
                        opcode_to_string(Opcode::from_raw(N)),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
                node.cast::<NodeBase>().overwrite_with::<NodeT, N, Int32BinaryNode<NodeT, M>>();
            }
            1 | 2 => {
                if on == 1 {
                    // Convert nodes back to float64 and don't truncate.
                    self.convert_inputs_to_float64(node.cast());
                }
                // Don't truncate. Either a direct input (case 1) or a transitive
                // descendant of a Float64 input that hit case 1 (case 2) may have been
                // truncated to Int32, shifting its value by multiples of 2^32 and
                // invalidating the pre-truncation range cached on this node during
                // graph building. Since at least one input is not Int32, the new static
                // range would be wider than Int32 anyway, so reset it.
                node.cast::<Float64BinaryNode<InputNodeT, M>>().set_range(Range::all());
            }
            _ => {
                unreachable!();
            }
        }
    }

    #[inline]
    pub unsafe fn process_int32_arithmetic_operation_with_overflow<NodeT: Copy, const N: u16>(&self, node: Ptr<NodeT>) {
        if !node.cast::<ValueNode>().can_truncate_to_int32() {
            return;
        }
        if matches!(
            node.cast::<NodeTMixin<NodeTMixin<ValueNode, NodeT>, NodeT>>().opcode::<N>(),
            Opcode::Int32AddWithOverflow
        ) {
            if V8_FLAGS.trace_maglev_truncation.to_value() && self.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 13>(
                    shl_3::<_, Ptr<PrintNodeBrief>>(
                        shl::<_, 12>(
                            shl::<_, 21>(t, Ptr::new(rt::literal(b"[maglev-truncation] \0"))),
                            Ptr::new(rt::literal(b"truncating \0")),
                        ),
                        Ptr::to(&mut PrintNodeBrief::new(node.cast())),
                    ),
                    Ptr::new(rt::literal(b" to Int32Add\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            node.cast::<NodeBase>()
                .overwrite_with_with_new_opcode(Opcode::Int32Add, OptionalOpProperties::from_nullopt_t(NULLOPT));
        } else {
            // DCHECK_EQ(node->opcode(), Opcode::Int32SubtractWithOverflow);
            if V8_FLAGS.trace_maglev_truncation.to_value() && self.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 18>(
                    shl_3::<_, Ptr<PrintNodeBrief>>(
                        shl::<_, 12>(
                            shl::<_, 21>(t, Ptr::new(rt::literal(b"[maglev-truncation] \0"))),
                            Ptr::new(rt::literal(b"truncating \0")),
                        ),
                        Ptr::to(&mut PrintNodeBrief::new(node.cast())),
                    ),
                    Ptr::new(rt::literal(b" to Int32Subtract\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            node.cast::<NodeBase>()
                .overwrite_with_with_new_opcode(Opcode::Int32Subtract, OptionalOpProperties::from_nullopt_t(NULLOPT));
        }
        // TODO(marja): To support Int32DivideWithOverflow, we need to be able to
        // reason about ranges.
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_binary_operation<NodeT: Copy, const N: u16>(
        &self,
        node: Ptr<NodeT>,
    ) -> ProcessResult {
        if is_commutative_node(Opcode::from_raw(N)) {
            let left = node.cast::<NodeBase>().try_get_int32_constant_input(0);
            if left.to_bool() && eq(left.p(), Ptr::to(&mut int32_identity_with_opcode(Opcode::from_raw(N)))) {
                if V8_FLAGS.trace_maglev_truncation.to_value() && self.is_tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    shl::<_, 17>(
                        shl_3::<_, Ptr<PrintNodeBrief>>(
                            shl::<_, 18>(
                                shl::<_, 21>(t, Ptr::new(rt::literal(b"[maglev-truncation] \0"))),
                                Ptr::new(rt::literal(b"eliding identity \0")),
                            ),
                            Ptr::to(&mut PrintNodeBrief::new(node.cast())),
                        ),
                        Ptr::new(rt::literal(b" with left input\0")),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
                node.cast::<NodeBase>().overwrite_with_identity_to(node.cast::<NodeBase>().input_node_mut(1));
                return ProcessResult::Remove;
            }
        }
        let right = node.cast::<NodeBase>().try_get_int32_constant_input(1);
        if right.to_bool() && eq(right.p(), Ptr::to(&mut int32_identity_with_opcode(Opcode::from_raw(N)))) {
            if V8_FLAGS.trace_maglev_truncation.to_value() && self.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl::<_, 18>(
                    shl_3::<_, Ptr<PrintNodeBrief>>(
                        shl::<_, 18>(
                            shl::<_, 21>(t, Ptr::new(rt::literal(b"[maglev-truncation] \0"))),
                            Ptr::new(rt::literal(b"eliding identity \0")),
                        ),
                        Ptr::to(&mut PrintNodeBrief::new(node.cast())),
                    ),
                    Ptr::new(rt::literal(b" with right input\0")),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            node.cast::<NodeBase>().overwrite_with_identity_to(node.cast::<NodeBase>().input_node_mut(0));
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_phi(&self, node: Ptr<Phi>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.pre_process_node_phi(node, state);
        self.post_process_node_phi(node);
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_add(&self, node: Ptr<Float64Add>, state: Ptr<ProcessingState>) -> ProcessResult {
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        self.process_float64_binary_op::<Int32Add, _, { NodeBase::OPCODE_OF_INT32_ADD as u16 }, { Operation::Add as u8 }>(node);
        self.post_process_node(node.base.base.base.base.base.base.p());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_subtract(
        &self,
        node: Ptr<Float64Subtract>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        self.process_float64_binary_op::<Int32Subtract, _, { NodeBase::OPCODE_OF_INT32_SUBTRACT as u16 }, { Operation::Subtract as u8 }>(node);
        self.post_process_node(node.base.base.base.base.base.base.p());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_multiply(
        &self,
        node: Ptr<Float64Multiply>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        self.process_float64_binary_op::<Int32Multiply, _, { NodeBase::OPCODE_OF_INT32_MULTIPLY as u16 }, { Operation::Multiply as u8 }>(node);
        self.post_process_node(node.base.base.base.base.base.base.p());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_float64_divide(
        &self,
        node: Ptr<Float64Divide>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        self.process_float64_binary_op::<Int32Divide, _, { NodeBase::OPCODE_OF_INT32_DIVIDE as u16 }, { Operation::Divide as u8 }>(node);
        self.post_process_node(node.base.base.base.base.base.base.p());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_truncate_float64_to_int32(
        &self,
        node: Ptr<TruncateFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.process_truncated_conversion(node.base.base.base.base.p());
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_truncate_holey_float64_to_int32(
        &self,
        node: Ptr<TruncateHoleyFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.process_truncated_conversion(node.base.base.base.base.p());
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_float64_to_int32(
        &self,
        node: Ptr<UnsafeFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.process_truncated_conversion(node.base.base.base.base.p());
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_unsafe_holey_float64_to_int32(
        &self,
        node: Ptr<UnsafeHoleyFloat64ToInt32>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self.process_truncated_conversion(node.base.base.base.base.p());
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_add_with_overflow(
        &self,
        node: Ptr<Int32AddWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        self.process_int32_arithmetic_operation_with_overflow::<_, { NodeBase::OPCODE_OF_INT32_ADD_WITH_OVERFLOW as u16 }>(node);
        self.post_process_node(node.base.base.base.base.base.base.p());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_subtract_with_overflow(
        &self,
        node: Ptr<Int32SubtractWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        self.process_int32_arithmetic_operation_with_overflow::<_, { NodeBase::OPCODE_OF_INT32_SUBTRACT_WITH_OVERFLOW as u16 }>(node);
        self.post_process_node(node.base.base.base.base.base.base.p());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_multiply_with_overflow_(
        &self,
        node: Ptr<Int32MultiplyWithOverflow>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        self.process_int32_multiply_with_overflow(node);
        self.post_process_node(node.base.base.base.base.base.base.p());
        ProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_and(
        &self,
        node: Ptr<Int32BitwiseAnd>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result =
            self.process_int32_bitwise_binary_operation::<_, { NodeBase::OPCODE_OF_INT32_BITWISE_AND as u16 }>(node);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_or(
        &self,
        node: Ptr<Int32BitwiseOr>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result =
            self.process_int32_bitwise_binary_operation::<_, { NodeBase::OPCODE_OF_INT32_BITWISE_OR as u16 }>(node);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_shift_left(
        &self,
        node: Ptr<Int32ShiftLeft>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result =
            self.process_int32_bitwise_binary_operation::<_, { NodeBase::OPCODE_OF_INT32_SHIFT_LEFT as u16 }>(node);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_bitwise_xor(
        &self,
        node: Ptr<Int32BitwiseXor>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result =
            self.process_int32_bitwise_binary_operation::<_, { NodeBase::OPCODE_OF_INT32_BITWISE_XOR as u16 }>(node);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_shift_right(
        &self,
        node: Ptr<Int32ShiftRight>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        let result =
            self.process_int32_bitwise_binary_operation::<_, { NodeBase::OPCODE_OF_INT32_SHIFT_RIGHT as u16 }>(node);
        self.post_process_node(node.base.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_int32_shift_right_logical(
        &self,
        node: Ptr<Int32ShiftRightLogical>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        self.pre_process_node(node.base.base.base.base.base.p(), state);
        let result = self
            .process_int32_bitwise_binary_operation::<_, { NodeBase::OPCODE_OF_INT32_SHIFT_RIGHT_LOGICAL as u16 }>(
                node,
            );
        self.post_process_node(node.base.base.base.base.base.p());
        result
    }

    #[inline]
    pub unsafe fn process_float64_speculate_safe_add_(
        &self,
        node: Ptr<Float64SpeculateSafeAdd>,
        state: Ptr<ProcessingState>,
    ) -> ProcessResult {
        let _current_node =
            rt::scoped(ScopedModification::new(self.current_node.p(), node.base.base.base.base.base.base.base.p()));
        self.pre_process_node(node.base.base.base.base.base.base.p(), state);
        self.process_float64_speculate_safe_add(node);
        self.post_process_node(node.base.base.base.base.base.base.p());
        ProcessResult::Continue
    }

    #[inline]
    // DCHECK(can_eager_deopt());
    pub unsafe fn get_deopt_frame_for_eager_deopt(&self) -> Ptr<DeoptFrame> {
        self.current_node().eager_deopt_info_mut().top_frame_mut()
    }

    #[inline]
    pub unsafe fn current_node(&self) -> Ptr<NodeBase> {
        check_not_null!(self.current_node, c"(current_node_) != nullptr");
        self.current_node
    }

    #[inline]
    pub unsafe fn is_safe_int_input_or_phi(&self, node: Ptr<ValueNode>, index: i32) -> bool {
        let input = node.input_node_mut(index);
        let phi = input.try_cast_mut::<Phi, { NodeBase::OPCODE_OF_PHI as u16 }>();
        if !phi.is_null() {
            return !Self::will_be_float64(phi);
        }
        if input.is_conversion() {
            return self.is_safe_int_input_or_phi(input, 0);
        }
        input.get_static_range().is_safe_int()
    }

    /// Phi untagging can't make an Int32 out of a Phi that has a Float64 input,
    /// except of a loop Phi.
    #[inline]
    pub unsafe fn will_be_float64(phi: Ptr<Phi>) -> bool {
        if phi.cast::<ValueNode>().is_float64_or_holey_float64() {
            return true;
        }
        if phi.is_loop_phi() {
            return false;
        }
        let range = phi.inputs_mut();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            let input = begin.deref();
            match input.node().unwrap_identities_mut().opcode() {
                Opcode::Float64ToTagged | Opcode::HoleyFloat64ToTagged => return true,
                _ => {}
            }
            begin.inc();
        }
        false
    }

    #[inline]
    pub unsafe fn process_float64_speculate_safe_add(&self, node: Ptr<Float64SpeculateSafeAdd>) {
        if !ValueNode::can_truncate_to_int32(&*node) {
            // Don't truncate this node.
            NodeBase::overwrite_with::<
                Float64Add,
                { NodeBase::OPCODE_OF_FLOAT64_ADD as u16 },
                Float64BinaryNode<Float64Add, { Operation::Add as u8 }>,
            >(&*node);
            return;
        }
        // DCHECK(!IsUnsafeIntConstant(node, 0) && !IsUnsafeIntConstant(node, 1));
        if node.range().is_safe_int() {
            // Non-speculating truncation.
            self.process_float64_binary_op::<Int32Add, _, { NodeBase::OPCODE_OF_INT32_ADD as u16 }, { Operation::Add as u8 }>(node);
            return;
        }
        // Checking both inputs are usually expensive, so we only speculate if one
        // of the inputs is already a safe int. However since truncation happens
        // before phi representation selector, we also speculate if we see a phi.
        if !self.is_safe_int_input_or_phi(node.base.base.base.base.base.p(), 0)
            && !self.is_safe_int_input_or_phi(node.base.base.base.base.base.p(), 1)
        {
            // Don't truncate this node.
            NodeBase::overwrite_with::<
                Float64Add,
                { NodeBase::OPCODE_OF_FLOAT64_ADD as u16 },
                Float64BinaryNode<Float64Add, { Operation::Add as u8 }>,
            >(&*node);
            return;
        }
        // Speculating truncation.
        let mut i: i32 = 0;
        while i < node.input_count() as i32 {
            NodeBase::change_input(
                &*node,
                i,
                self.get_speculated_truncated_int32_input(node.base.base.base.base.base.p(), i),
            );
            i += 1;
        }
        NodeBase::overwrite_with::<
            Int32Add,
            { NodeBase::OPCODE_OF_INT32_ADD as u16 },
            Int32BinaryNode<Int32Add, { Operation::Add as u8 }>,
        >(&*node);
    }

    /// The product provably fits the safe-integer range, so the wrapping Int32
    /// multiply matches Number multiplication followed by to_int32 (which is how a
    /// truncatable result is consumed, also erasing the minus-zero distinction).
    /// Above 2^53 the two diverge, since the Number product would round.
    #[inline]
    pub unsafe fn process_int32_multiply_with_overflow(&self, node: Ptr<Int32MultiplyWithOverflow>) {
        if !ValueNode::can_truncate_to_int32(&*node) {
            return;
        }
        let product = Range::mul(
            refined_input_range(NodeBase::input_node_mut(&*node, 0)),
            refined_input_range(NodeBase::input_node_mut(&*node, 1)),
        );
        if !product.is_safe_int() {
            return;
        }
        if V8_FLAGS.trace_maglev_truncation.to_value() && self.is_tracing_enabled() {
            rt::object!(t = StdoutStream::construct());
            shl::<_, 18>(
                shl_3::<_, Ptr<PrintNodeBrief>>(
                    shl::<_, 12>(
                        shl::<_, 21>(t, Ptr::new(rt::literal(b"[maglev-truncation] \0"))),
                        Ptr::new(rt::literal(b"truncating \0")),
                    ),
                    Ptr::to(&mut PrintNodeBrief::new(node.base.base.base.base.base.base.base.p())),
                ),
                Ptr::new(rt::literal(b" to Int32Multiply\0")),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        NodeBase::overwrite_with_with_new_opcode(
            &*node,
            Opcode::Int32Multiply,
            OptionalOpProperties::from_nullopt_t(NULLOPT),
        );
    }
}

pub trait PreProcessNode<T>: Sized {
    unsafe fn pre_process_node(&self, node: Ptr<T>, state: Ptr<ProcessingState>);
}

pub trait PostProcessNode<T>: Sized {
    unsafe fn post_process_node(&self, p1: Ptr<T>);
}

impl TruncationProcessor {
    pub unsafe fn unwrap_inputs(&self, node: Ptr<NodeBase>) {
        let mut i: i32 = 0;
        while i < node.input_count() {
            'next: {
                let input = node.input_mut(i).node();
                if input.is_null() {
                    break 'next;
                }
                let unwrapped = input.unwrap_identities_mut();
                if unwrapped != input {
                    if V8_FLAGS.trace_maglev_truncation.to_value() && self.is_tracing_enabled() {
                        rt::object!(t = StdoutStream::construct());
                        shl_3::<_, Ptr<PrintNodeBrief>>(
                            shl::<_, 5>(
                                shl_3::<_, Ptr<PrintNodeBrief>>(
                                    shl::<_, 7>(
                                        shl_3::<_, Ptr<PrintNodeBrief>>(
                                            shl::<_, 5>(
                                                shl_2(
                                                    shl::<_, 18>(
                                                        shl::<_, 21>(
                                                            t,
                                                            Ptr::new(rt::literal(b"[maglev-truncation] \0")),
                                                        ),
                                                        Ptr::new(rt::literal(b"unwrapping input \0")),
                                                    ),
                                                    i,
                                                ),
                                                Ptr::new(rt::literal(b" of \0")),
                                            ),
                                            Ptr::to(&mut PrintNodeBrief::new(node)),
                                        ),
                                        Ptr::new(rt::literal(b" from \0")),
                                    ),
                                    Ptr::to(&mut PrintNodeBrief::new(input.base.base.p())),
                                ),
                                Ptr::new(rt::literal(b" to \0")),
                            ),
                            Ptr::to(&mut PrintNodeBrief::new(unwrapped.base.base.p())),
                        )
                        .cast::<ostream>()
                        .shl(Some(endl_plain));
                    }
                    node.change_input(i, unwrapped);
                }
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn pre_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        self.reducer.set_current_block(block);
        self.m().current_node_index = 0;
        BlockProcessResult::Continue
    }

    pub unsafe fn post_process_basic_block(&self, block: Ptr<BasicBlock>) -> BlockProcessResult {
        self.reducer.flush_nodes_to_block();
        BlockProcessResult::Continue
    }

    pub unsafe fn pre_process_node(&self, node: Ptr<Node>, state: Ptr<ProcessingState>) {
        if self.reducer.has_graph_labeller() {
            self.reducer.set_current_provenance(*self.reducer.graph_labeller().get_node_provenance(node.cast()));
        }
        self.reducer.set_new_node_position(BasicBlockPosition::at(state.node_index()));
        self.unwrap_inputs(node.cast());
    }
}

rt::forward!(TruncationProcessor as PreProcessNode<Node>: pre_process_node(&self, node: Ptr<Node>, state: Ptr<ProcessingState>) = Self::pre_process_node);

impl TruncationProcessor {
    pub unsafe fn post_process_node(&self, p1: Ptr<Node>) {}
}

rt::forward!(TruncationProcessor as PostProcessNode<Node>: post_process_node(&self, p1: Ptr<Node>) = Self::post_process_node);

impl TruncationProcessor {
    /// Phis are treated differently since they are not stored directly in the
    /// basic block.
    pub unsafe fn pre_process_node_phi(&self, node: Ptr<Phi>, state: Ptr<ProcessingState>) {
        self.unwrap_inputs(node.base.base.p());
    }

    pub unsafe fn post_process_node_phi(&self, p1: Ptr<Phi>) {}

    /// Control nodes are singletons in the basic block.
    pub unsafe fn pre_process_node_control_node(&self, node: Ptr<ControlNode>, state: Ptr<ProcessingState>) {
        self.unwrap_inputs(node.cast());
        self.reducer.set_new_node_position(BasicBlockPosition::end());
    }
}

rt::forward!(TruncationProcessor as PreProcessNode<ControlNode>: pre_process_node(&self, node: Ptr<ControlNode>, state: Ptr<ProcessingState>) = Self::pre_process_node_control_node);

impl TruncationProcessor {
    pub unsafe fn post_process_node_control_node(&self, p1: Ptr<ControlNode>) {}
}

rt::forward!(TruncationProcessor as PostProcessNode<ControlNode>: post_process_node(&self, p1: Ptr<ControlNode>) = Self::post_process_node_control_node);

impl TruncationProcessor {
    pub unsafe fn non_int32_input_count(&self, node: Ptr<ValueNode>) -> i32 {
        let mut non_int32_input_count: i32 = 0;
        let range = node.inputs_mut();
        let begin = range.begin();
        let end = range.end();
        while !eq_iterator(begin, end) {
            'next: {
                let input = begin.deref();
                let input_node = input.node();
                if !input_node.is_int32() {
                    if input_node.is::<{ NodeBase::OPCODE_OF_FLOAT64_CONSTANT as u16 }>()
                        && input_node.get_static_range().is_safe_int()
                    {
                        // We can truncate Float64 constants if they're in the safe integer
                        // range.
                        break 'next;
                    }
                    if input_node.is::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }>() {
                        // We can always truncate this safe conversion.
                        break 'next;
                    }
                    non_int32_input_count = non_int32_input_count.wrapping_add(1);
                }
            }
            begin.inc();
        }
        non_int32_input_count
    }

    pub unsafe fn convert_inputs_to_float64(&self, node: Ptr<ValueNode>) {
        let mut i: i32 = 0;
        while i < node.input_count() {
            let input = node.input_node_mut(i);
            if input.is_int32() {
                let converted_input = self.reducer.add_new_node_no_input_conversion_value_node::<ChangeInt32ToFloat64, 0, { NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }>(initializer_list::of(&[input])).cast::<ValueNode>();
                if V8_FLAGS.trace_maglev_truncation.to_value() && self.is_tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    shl_3::<_, Ptr<PrintNodeBrief>>(
                        shl::<_, 5>(
                            shl_3::<_, Ptr<PrintNodeBrief>>(
                                shl::<_, 5>(
                                    shl_2(
                                        shl::<_, 18>(
                                            shl::<_, 21>(t, Ptr::new(rt::literal(b"[maglev-truncation] \0"))),
                                            Ptr::new(rt::literal(b"converting input \0")),
                                        ),
                                        i,
                                    ),
                                    Ptr::new(rt::literal(b" of \0")),
                                ),
                                Ptr::to(&mut PrintNodeBrief::new(node.base.base.p())),
                            ),
                            Ptr::new(rt::literal(b" to \0")),
                        ),
                        Ptr::to(&mut PrintNodeBrief::new(converted_input.base.base.p())),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
                node.change_input(i, converted_input);
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn get_truncated_int32_input(&self, node: Ptr<ValueNode>, index: i32) -> Ptr<ValueNode> {
        let mut input = node.input_node_mut(index);
        let f64_cst = input.try_cast_mut::<Float64Constant, { NodeBase::OPCODE_OF_FLOAT64_CONSTANT as u16 }>();
        if !f64_cst.is_null() {
            rt::dcheck!(input.get_static_range().is_safe_int());
            input = self.get_truncated_int32_constant(f64_cst.value().get_scalar());
        } else if input.is::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }>() {
            input = input.input_mut(0).node();
        }
        rt::dcheck!(input.is_int32());
        input
    }

    pub unsafe fn get_speculated_truncated_int32_input(&self, node: Ptr<ValueNode>, index: i32) -> Ptr<ValueNode> {
        let mut input = node.input_node_mut(index);
        let f64_cst = input.try_cast_mut::<Float64Constant, { NodeBase::OPCODE_OF_FLOAT64_CONSTANT as u16 }>();
        if !f64_cst.is_null() {
            rt::dcheck!(input.get_static_range().is_safe_int());
            input = self.get_truncated_int32_constant(f64_cst.value().get_scalar());
        } else if input.is::<{ NodeBase::OPCODE_OF_CHANGE_INT32_TO_FLOAT64 as u16 }>() {
            input = input.input_mut(0).node();
        } else if input.is::<{ NodeBase::OPCODE_OF_UNSAFE_NUMBER_TO_FLOAT64 as u16 }>() {
            input = self.reducer.add_new_node_no_input_conversion_value_node::<TruncateUnsafeNumberAsSafeIntToInt32, 56, { NodeBase::OPCODE_OF_TRUNCATE_UNSAFE_NUMBER_AS_SAFE_INT_TO_INT32 as u16 }>(initializer_list::of(&[input.input_node_mut(0)])).cast();
        } else if input.is::<{ NodeBase::OPCODE_OF_CHECKED_NUMBER_TO_FLOAT64 as u16 }>() {
            input = self.reducer.add_new_node_no_input_conversion_value_node::<TruncateCheckedNumberAsSafeIntToInt32, 56, { NodeBase::OPCODE_OF_TRUNCATE_CHECKED_NUMBER_AS_SAFE_INT_TO_INT32 as u16 }>(initializer_list::of(&[input.input_node_mut(0)])).cast();
        } else if input.is_float64() {
            input = self.reducer.add_new_node_no_input_conversion_value_node::<TruncateFloat64AsSafeIntToInt32, 56, { NodeBase::OPCODE_OF_TRUNCATE_FLOAT64_AS_SAFE_INT_TO_INT32 as u16 }>(initializer_list::of(&[input])).cast();
        }
        rt::dcheck!(input.is_int32());
        input
    }

    pub unsafe fn ensure_truncated_int32_inputs(&self, node: Ptr<ValueNode>) {
        let mut i: i32 = 0;
        while i < node.input_count() {
            let input = node.input_node_mut(i);
            let truncated = self.get_truncated_int32_input(node, i);
            if input != truncated {
                if V8_FLAGS.trace_maglev_truncation.to_value() && self.is_tracing_enabled() {
                    rt::object!(t = StdoutStream::construct());
                    shl_3::<_, Ptr<PrintNodeBrief>>(
                        shl::<_, 5>(
                            shl_3::<_, Ptr<PrintNodeBrief>>(
                                shl::<_, 5>(
                                    shl_2(
                                        shl::<_, 18>(
                                            shl::<_, 21>(t, Ptr::new(rt::literal(b"[maglev-truncation] \0"))),
                                            Ptr::new(rt::literal(b"truncating input \0")),
                                        ),
                                        i,
                                    ),
                                    Ptr::new(rt::literal(b" of \0")),
                                ),
                                Ptr::to(&mut PrintNodeBrief::new(node.base.base.p())),
                            ),
                            Ptr::new(rt::literal(b" to \0")),
                        ),
                        Ptr::to(&mut PrintNodeBrief::new(truncated.base.base.p())),
                    )
                    .cast::<ostream>()
                    .shl(Some(endl_plain));
                }
                node.change_input(i, truncated);
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn process_truncated_conversion(&self, node: Ptr<ValueNode>) -> ProcessResult {
        if self.non_int32_input_count(node) == 0 {
            if V8_FLAGS.trace_maglev_truncation.to_value() && self.is_tracing_enabled() {
                rt::object!(t = StdoutStream::construct());
                shl_3::<_, Ptr<PrintNodeBrief>>(
                    shl::<_, 30>(
                        shl::<_, 21>(t, Ptr::new(rt::literal(b"[maglev-truncation] \0"))),
                        Ptr::new(rt::literal(b"eliding truncated conversion \0")),
                    ),
                    Ptr::to(&mut PrintNodeBrief::new(node.base.base.p())),
                )
                .cast::<ostream>()
                .shl(Some(endl_plain));
            }
            node.overwrite_with_identity_to(self.get_truncated_int32_input(node, 0));
            return ProcessResult::Remove;
        }
        ProcessResult::Continue
    }

    pub unsafe fn get_truncated_int32_constant(&self, constant: f64) -> Ptr<ValueNode> {
        if V8_FLAGS.trace_maglev_truncation.to_value() && self.is_tracing_enabled() {
            rt::object!(t = StdoutStream::construct());
            shl_2(
                shl::<_, 24>(
                    shl::<_, 21>(t, Ptr::new(rt::literal(b"[maglev-truncation] \0"))),
                    Ptr::new(rt::literal(b"created int32 constant \0")),
                ),
                double_to_int32(constant),
            )
            .cast::<ostream>()
            .shl(Some(endl_plain));
        }
        self.reducer.get_int32_constant(double_to_int32(constant)).cast()
    }

    pub unsafe fn is_tracing_enabled(&self) -> bool { self.reducer.is_tracing_enabled() }
}
